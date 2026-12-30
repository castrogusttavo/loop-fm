mod audio;
mod station;
mod ui;

use audio::Audio;
use ratatui::crossterm::event::{self, Event, KeyCode, KeyEventKind, KeyModifiers};
use station::{Result, Song, Station};
use std::{
    collections::VecDeque,
    sync::mpsc::{Receiver, channel},
    thread,
    time::{Duration, SystemTime, UNIX_EPOCH},
};
use ui::{Ui, View};

const DEFAULT_STATION: &str = "https://castrogusttavo.github.io/loop-fm";
const FRAME: Duration = Duration::from_millis(33);
const IDLE: Duration = Duration::from_millis(250);
const HELP: &str = "\
loop-fm, a radio for your terminal where every song is code

usage: loop-fm [--station <url or folder>] [--mute]

keys: space stop/back to live   m mute   up/down volume   q quit";

type Loaded = Result<(usize, Song, Vec<u8>)>;

struct Playing {
    index: usize,
    song: Song,
    offset: Duration,
}

struct App {
    station: Station,
    audio: Audio,
    playing: Option<Playing>,
    loading: Option<Receiver<Loaded>>,
    error: Option<String>,
    levels: VecDeque<f32>,
    volume: f32,
    muted: bool,
}

fn main() {
    if let Err(error) = run() {
        eprintln!("loop-fm: {error}");
        std::process::exit(1);
    }
}

fn run() -> Result<()> {
    let mut base = DEFAULT_STATION.to_string();
    let mut muted = false;
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--station" => base = args.next().ok_or("--station needs a url or folder")?,
            "--mute" => muted = true,
            "-h" | "--help" => {
                println!("{HELP}");
                return Ok(());
            }
            "-V" | "--version" => {
                println!("loop-fm {}", env!("CARGO_PKG_VERSION"));
                return Ok(());
            }
            other => return Err(format!("unknown option {other}, try --help").into()),
        }
    }
    let mut app = App {
        station: Station::tune(&base)?,
        audio: Audio::open()?,
        playing: None,
        loading: None,
        error: None,
        levels: VecDeque::new(),
        volume: 0.8,
        muted,
    };
    app.go_live();
    let mut terminal = ratatui::init();
    let outcome = app.run(&mut terminal);
    ratatui::restore();
    outcome
}

impl App {
    fn run(&mut self, terminal: &mut ratatui::DefaultTerminal) -> Result<()> {
        let mut ui = Ui::new();
        loop {
            self.advance()?;
            terminal.draw(|frame| ui.draw(frame, &self.view()))?;
            let active = self.playing.is_some() || self.loading.is_some();
            if !event::poll(if active { FRAME } else { IDLE })? {
                continue;
            }
            let Event::Key(key) = event::read()? else {
                continue;
            };
            if key.kind != KeyEventKind::Press {
                continue;
            }
            match key.code {
                KeyCode::Char('q') | KeyCode::Esc => return Ok(()),
                KeyCode::Char('c') if key.modifiers.contains(KeyModifiers::CONTROL) => {
                    return Ok(());
                }
                KeyCode::Char(' ') if active => self.stop(),
                KeyCode::Char(' ') => self.go_live(),
                KeyCode::Char('m') => self.set_volume(self.volume, !self.muted),
                KeyCode::Up => self.set_volume(self.volume + 0.05, false),
                KeyCode::Down => self.set_volume(self.volume - 0.05, false),
                _ => {}
            }
        }
    }

    fn go_live(&mut self) {
        self.error = None;
        let index = self.station.at(now_ms()).index;
        let station = self.station.clone();
        let (sender, receiver) = channel();
        thread::spawn(move || {
            let loaded = station.load(index).map(|(song, ogg)| (index, song, ogg));
            let ready = loaded.is_ok();
            if sender.send(loaded).is_ok() && ready {
                let _ = station.load((index + 1) % station.playlist.len());
            }
        });
        self.loading = Some(receiver);
    }

    fn stop(&mut self) {
        self.audio.stop();
        self.playing = None;
        self.loading = None;
        self.levels.clear();
    }

    fn advance(&mut self) -> Result<()> {
        if let Some(loaded) = self.loading.as_ref().and_then(|r| r.try_recv().ok()) {
            self.loading = None;
            match loaded {
                Ok((index, song, ogg)) => self.start(index, song, ogg)?,
                Err(error) => {
                    self.stop();
                    self.error = Some(error.to_string());
                }
            }
        }
        let Some(playing) = &self.playing else {
            return Ok(());
        };
        self.levels.push_back(self.audio.take_peak());
        if self.levels.len() > ui::WIDTH as usize {
            self.levels.pop_front();
        }
        let ended = self.position(playing).as_millis() as u64 >= playing.song.length_ms;
        if ended && self.loading.is_none() {
            self.playing = None;
            self.go_live();
        }
        Ok(())
    }

    fn start(&mut self, index: usize, song: Song, ogg: Vec<u8>) -> Result<()> {
        let slot = self.station.at(now_ms());
        if slot.index != index {
            self.go_live();
            return Ok(());
        }
        self.audio.play(ogg, slot.offset, self.output_volume())?;
        self.playing = Some(Playing {
            index,
            song,
            offset: slot.offset,
        });
        Ok(())
    }

    fn position(&self, playing: &Playing) -> Duration {
        playing.offset + self.audio.elapsed()
    }

    fn output_volume(&self) -> f32 {
        if self.muted { 0.0 } else { self.volume }
    }

    fn set_volume(&mut self, volume: f32, muted: bool) {
        self.volume = volume.clamp(0.0, 1.0);
        self.muted = muted;
        self.audio.set_volume(self.output_volume());
    }

    fn view(&self) -> View<'_> {
        View {
            song: self.playing.as_ref().map(|p| &p.song),
            next: self.playing.as_ref().map(|p| self.station.next(p.index)),
            position_ms: self
                .playing
                .as_ref()
                .map_or(0, |p| self.position(p).as_millis() as u64),
            loading: self.loading.is_some(),
            error: self.error.as_deref(),
            levels: &self.levels,
            volume: self.volume,
            muted: self.muted,
        }
    }
}

fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_millis() as u64)
}
