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
const MAX_DRIFT_MS: u64 = 2000;
const IDLE: Duration = Duration::from_millis(250);
const HELP: &str = "\
loop-fm, a radio for your terminal where every song is code

usage: loop-fm [--station <url or folder>] [--mute]

keys: space stop/back to live   n/p next/previous song   m mute   up/down volume   q quit";

type Loaded = Result<(Station, usize, Song, Vec<u8>)>;

#[derive(Clone, Copy, PartialEq)]
enum Cue {
    Live,
    Pick(usize),
}

struct Playing {
    index: usize,
    song: Song,
    offset: Duration,
    started_ms: u64,
}

impl Playing {
    fn scheduled_ms(&self) -> u64 {
        self.offset.as_millis() as u64 + now_ms().saturating_sub(self.started_ms)
    }
}

struct App {
    station: Station,
    audio: Audio,
    cue: Cue,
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
        cue: Cue::Live,
        levels: VecDeque::new(),
        volume: 0.8,
        muted,
    };
    app.tune(Cue::Live);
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
                KeyCode::Char(' ') if active && self.cue == Cue::Live => self.stop(),
                KeyCode::Char(' ') => self.tune(Cue::Live),
                KeyCode::Char('n') | KeyCode::Right => self.skip(Station::after),
                KeyCode::Char('p') | KeyCode::Left => self.skip(Station::before),
                KeyCode::Char('m') => self.set_volume(self.volume, !self.muted),
                KeyCode::Up => self.set_volume(self.volume + 0.05, false),
                KeyCode::Down => self.set_volume(self.volume - 0.05, false),
                _ => {}
            }
        }
    }

    fn skip(&mut self, step: fn(&Station, usize) -> usize) {
        let current = match (self.cue, &self.playing) {
            (Cue::Pick(index), _) => index,
            (Cue::Live, Some(playing)) => playing.index,
            (Cue::Live, None) => self.station.at(now_ms()).index,
        };
        self.tune(Cue::Pick(step(&self.station, current)));
    }

    fn tune(&mut self, cue: Cue) {
        self.stop();
        self.cue = cue;
        self.error = None;
        let mut station = self.station.clone();
        let (sender, receiver) = channel();
        thread::spawn(move || {
            let index = match cue {
                Cue::Live => {
                    station.refresh();
                    station.at(now_ms()).index
                }
                Cue::Pick(index) => index,
            };
            let next = station.after(index);
            let loaded = station.load(index);
            let ready = loaded.is_ok();
            let prefetch = station.clone();
            let sent = sender.send(loaded.map(|(song, ogg)| (station, index, song, ogg)));
            if sent.is_ok() && ready {
                let _ = prefetch.load(next);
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
                Ok((station, index, song, ogg)) => {
                    self.station = station;
                    self.start(index, song, ogg)?;
                }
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
        if let Cue::Pick(index) = self.cue {
            if self.audio.finished() {
                self.tune(Cue::Pick(self.station.after(index)));
            }
            return Ok(());
        }
        let scheduled = playing.scheduled_ms();
        let ended = scheduled >= playing.song.length_ms;
        let drifted = scheduled.abs_diff(self.position(playing).as_millis() as u64) > MAX_DRIFT_MS;
        if ended || drifted {
            self.tune(Cue::Live);
        }
        Ok(())
    }

    fn start(&mut self, index: usize, song: Song, ogg: Vec<u8>) -> Result<()> {
        let started_ms = now_ms();
        let offset = match self.cue {
            Cue::Pick(_) => Duration::ZERO,
            Cue::Live => {
                let slot = self.station.at(started_ms);
                if slot.index != index {
                    self.tune(Cue::Live);
                    return Ok(());
                }
                slot.offset
            }
        };
        self.audio.play(ogg, offset, self.output_volume())?;
        self.playing = Some(Playing {
            index,
            song,
            offset,
            started_ms,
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
            next: self
                .playing
                .as_ref()
                .map(|p| &self.station.playlist[self.station.after(p.index)]),
            live: self.cue == Cue::Live,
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
