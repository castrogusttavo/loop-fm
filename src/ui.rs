use crate::station::{Entry, Song};
use ratatui::{
    Frame,
    layout::{Constraint, Flex, Layout, Rect},
    style::{Color, Modifier, Style, Stylize},
    text::{Line, Span},
    widgets::{Block, BorderType, Paragraph},
};
use std::collections::VecDeque;

pub const WIDTH: u16 = 84;
const HEIGHT: u16 = 60;
const GLOW_MS: u64 = 420;
const BARS: [char; 8] = ['▁', '▂', '▃', '▄', '▅', '▆', '▇', '█'];

const AMBER: Color = Color::Rgb(255, 196, 61);
const TEXT: Color = Color::Rgb(214, 210, 202);
const DIM: Color = Color::Rgb(138, 133, 124);
const EDGE: Color = Color::Rgb(74, 70, 64);
const GREEN: Color = Color::Rgb(152, 195, 121);
const BLUE: Color = Color::Rgb(125, 174, 222);
const ROSE: Color = Color::Rgb(226, 125, 119);

pub struct View<'a> {
    pub song: Option<&'a Song>,
    pub next: Option<&'a Entry>,
    pub live: bool,
    pub position_ms: u64,
    pub loading: bool,
    pub error: Option<&'a str>,
    pub levels: &'a VecDeque<f32>,
    pub volume: f32,
    pub muted: bool,
}

struct Words {
    live: &'static str,
    picked: &'static str,
    back: &'static str,
    stopped: &'static str,
    tuning: &'static str,
    paused: &'static str,
    next: &'static str,
    muted: &'static str,
    small: &'static str,
    keys: [(&'static str, &'static str); 5],
}

const ENGLISH: Words = Words {
    live: "live",
    picked: "your pick",
    back: "live",
    stopped: "stopped",
    tuning: "Tuning in…",
    paused: "Press space to go back to live.",
    next: "up next",
    muted: "muted",
    small: "Make the window a bit larger.",
    keys: [
        ("space", "stop"),
        ("n/p", "next/back"),
        ("m", "mute"),
        ("↑↓", "volume"),
        ("q", "quit"),
    ],
};

const PORTUGUESE: Words = Words {
    live: "ao vivo",
    picked: "sua escolha",
    back: "ao vivo",
    stopped: "parada",
    tuning: "Sintonizando…",
    paused: "Aperte espaço para voltar ao vivo.",
    next: "a seguir",
    muted: "mudo",
    small: "Aumente um pouco a janela.",
    keys: [
        ("espaço", "para"),
        ("n/p", "troca"),
        ("m", "mudo"),
        ("↑↓", "volume"),
        ("q", "sai"),
    ],
};

pub struct Ui {
    words: &'static Words,
    top: usize,
}

impl Ui {
    pub fn new() -> Self {
        let locale = ["LC_ALL", "LC_MESSAGES", "LANG"]
            .iter()
            .find_map(|name| std::env::var(name).ok().filter(|v| !v.is_empty()))
            .unwrap_or_default();
        let words = if locale.starts_with("pt") {
            &PORTUGUESE
        } else {
            &ENGLISH
        };
        Self { words, top: 0 }
    }

    pub fn draw(&mut self, frame: &mut Frame, view: &View) {
        let area = center(frame.area());
        if area.width < 36 || area.height < 12 {
            frame.render_widget(Paragraph::new(self.words.small).fg(TEXT), area);
            return;
        }
        let (dot, state) = match view.song {
            Some(_) if view.live => (AMBER, self.words.live),
            Some(_) => (BLUE, self.words.picked),
            None => (DIM, self.words.stopped),
        };
        let block = Block::bordered()
            .border_type(BorderType::Rounded)
            .border_style(Style::new().fg(EDGE))
            .title(Line::from(" loop-fm ").fg(TEXT).bold())
            .title(Line::from(vec![" ● ".fg(dot), format!("{state} ").fg(TEXT)]).right_aligned())
            .title_bottom(self.keys(view.live));
        let inside = block.inner(area).inner(ratatui::layout::Margin::new(2, 1));
        frame.render_widget(block, area);

        let Some(song) = view.song else {
            let message = match view.error {
                Some(error) => error.fg(ROSE),
                None if view.loading => self.words.tuning.fg(TEXT),
                None => self.words.paused.fg(TEXT),
            };
            let text = Paragraph::new(message)
                .centered()
                .wrap(ratatui::widgets::Wrap { trim: true });
            let [row] = Layout::vertical([Constraint::Length(3)])
                .flex(Flex::Center)
                .areas(inside);
            frame.render_widget(text, row);
            return;
        };

        let [head, _, code, _, meter, foot] = Layout::vertical([
            Constraint::Length(2),
            Constraint::Length(1),
            Constraint::Min(3),
            Constraint::Length(1),
            Constraint::Length(1),
            Constraint::Length(1),
        ])
        .areas(inside);
        frame.render_widget(
            Paragraph::new(vec![
                Line::from(song.title.as_str().fg(AMBER).bold()),
                Line::from(vec![
                    song.artist.as_str().fg(TEXT),
                    "  ".into(),
                    song.style.as_str().fg(DIM),
                ]),
            ]),
            head,
        );
        self.draw_code(frame, code, song, view.position_ms);
        draw_meter(frame, meter, view.levels);
        self.draw_foot(frame, foot, song, view);
    }

    fn keys(&self, live: bool) -> Line<'static> {
        let mut spans = vec![Span::from(" ")];
        for (i, (key, action)) in self.words.keys.into_iter().enumerate() {
            let action = if i == 0 && !live {
                self.words.back
            } else {
                action
            };
            spans.extend([key.fg(TEXT), " ".into(), action.fg(DIM), "  ".into()]);
        }
        spans.pop();
        spans.push(" ".into());
        Line::from(spans)
    }

    fn draw_code(&mut self, frame: &mut Frame, area: Rect, song: &Song, position: u64) {
        let glow = glowing(&song.lines, position);
        let height = area.height as usize;
        let skipped = header_lines(&song.source);
        let code: Vec<&str> = song.source.lines().collect();
        let last_top = code.len().saturating_sub(height).max(skipped);
        self.top = self.top.clamp(skipped, last_top);
        let visible = |top: usize| {
            glow.iter()
                .any(|&(line, _)| (top + 1..=top + height).contains(&line))
        };
        if let Some(&(line, _)) = glow.first()
            && !visible(self.top)
        {
            self.top = line.saturating_sub(height / 2 + 1).clamp(skipped, last_top);
        }
        let rows = code
            .iter()
            .enumerate()
            .skip(self.top)
            .take(height)
            .map(|(i, text)| {
                let strength = glow
                    .iter()
                    .find(|(line, _)| *line == i + 1)
                    .map_or(0.0, |g| g.1);
                let mark = if strength > 0.0 { "▎" } else { " " };
                let mut spans = vec![
                    Span::from(mark).fg(AMBER),
                    Span::from(format!("{:>3}  ", i + 1)).fg(if strength > 0.0 {
                        AMBER
                    } else {
                        EDGE
                    }),
                ];
                spans.extend(highlight(text));
                let row = Line::from(spans);
                if strength > 0.0 {
                    row.style(Style::new().bg(warm(strength)))
                } else {
                    row
                }
            });
        frame.render_widget(Paragraph::new(rows.collect::<Vec<_>>()), area);
    }

    fn draw_foot(&self, frame: &mut Frame, area: Rect, song: &Song, view: &View) {
        let volume = if view.muted {
            self.words.muted.to_string()
        } else {
            format!("{:.0}%", view.volume * 100.0)
        };
        let clock = format!(
            "{} / {}   {volume}",
            time(view.position_ms.min(song.length_ms)),
            time(song.length_ms)
        );
        let [left, right] = Layout::horizontal([
            Constraint::Min(0),
            Constraint::Length(clock.chars().count() as u16),
        ])
        .spacing(2)
        .areas(area);
        if let Some(next) = view.next {
            let text = Line::from(vec![
                self.words.next.fg(DIM),
                "  ".into(),
                next.title.as_str().fg(TEXT),
                "  ".into(),
                next.artist.as_str().fg(DIM),
            ]);
            frame.render_widget(text, left);
        }
        frame.render_widget(Line::from(clock).fg(TEXT), right);
    }
}

fn draw_meter(frame: &mut Frame, area: Rect, levels: &VecDeque<f32>) {
    let width = area.width as usize;
    let recent = levels.iter().skip(levels.len().saturating_sub(width));
    let bars: String = recent
        .map(|&level| BARS[((level.clamp(0.0, 1.0) * 7.0).round()) as usize])
        .collect();
    let padding = " ".repeat(width.saturating_sub(bars.chars().count()));
    frame.render_widget(Line::from(vec![padding.into(), bars.fg(AMBER)]), area);
}

fn glowing(lines: &[(u64, usize)], position: u64) -> Vec<(usize, f32)> {
    let end = lines.partition_point(|&(at, _)| at <= position);
    let mut glow: Vec<(usize, f32)> = Vec::new();
    for &(at, line) in lines[..end].iter().rev() {
        let age = position - at;
        if age >= GLOW_MS {
            break;
        }
        if !glow.iter().any(|g| g.0 == line) {
            glow.push((line, 1.0 - age as f32 / GLOW_MS as f32));
        }
    }
    glow
}

fn header_lines(source: &str) -> usize {
    source
        .lines()
        .take_while(|l| l.starts_with('#') || l.trim().is_empty())
        .count()
}

fn warm(strength: f32) -> Color {
    let mix = |from: f32, to: f32| (from + (to - from) * strength) as u8;
    Color::Rgb(mix(30.0, 92.0), mix(27.0, 66.0), mix(20.0, 14.0))
}

fn highlight(text: &str) -> Vec<Span<'_>> {
    let mut spans = Vec::new();
    let mut rest = text;
    while let Some(first) = rest.chars().next() {
        let word = |c: char| c.is_alphanumeric() || c == '_';
        let (length, style) = match first {
            '#' => (
                rest.len(),
                Style::new().fg(DIM).add_modifier(Modifier::ITALIC),
            ),
            '\'' | '"' => {
                let end = rest[1..].find(first).map_or(rest.len(), |i| i + 2);
                (end, Style::new().fg(GREEN))
            }
            ':' if rest[1..].starts_with(word) => {
                (1 + run(&rest[1..], word), Style::new().fg(GREEN))
            }
            c if c.is_ascii_digit() => (
                run(rest, |c| c.is_ascii_digit() || c == '.'),
                Style::new().fg(BLUE),
            ),
            c if word(c) => {
                let length = run(rest, word);
                (length, Style::new().fg(word_color(&rest[..length])))
            }
            _ => (
                run(rest, |c| !word(c) && !matches!(c, '#' | '\'' | '"' | ':'))
                    .max(first.len_utf8()),
                Style::new().fg(DIM),
            ),
        };
        let (token, tail) = rest.split_at(length);
        spans.push(Span::styled(token, style));
        rest = tail;
    }
    spans
}

fn run(text: &str, accept: impl Fn(char) -> bool) -> usize {
    text.find(|c| !accept(c)).unwrap_or(text.len())
}

fn word_color(word: &str) -> Color {
    match word {
        "do" | "end" | "if" | "else" | "define" | "live_loop" | "in_thread" | "with_fx"
        | "times" | "each" => ROSE,
        "play" | "sample" | "synth" | "play_chord" | "sleep" | "sync" | "use_synth" | "use_bpm" => {
            AMBER
        }
        _ => TEXT,
    }
}

fn center(area: Rect) -> Rect {
    let [row] = Layout::vertical([Constraint::Max(HEIGHT)])
        .flex(Flex::Center)
        .areas(area);
    let [cell] = Layout::horizontal([Constraint::Max(WIDTH)])
        .flex(Flex::Center)
        .areas(row);
    cell
}

fn time(ms: u64) -> String {
    format!("{}:{:02}", ms / 60_000, ms / 1000 % 60)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_line_glows_when_played_and_fades_out() {
        let lines = [(0, 3), (500, 7), (500, 9)];
        assert_eq!(glowing(&lines, 0), [(3, 1.0)]);
        assert_eq!(glowing(&lines, 500), [(9, 1.0), (7, 1.0)]);
        assert!(glowing(&lines, 499).is_empty());
        assert!(glowing(&lines, 500 + GLOW_MS).is_empty());
    }

    #[test]
    fn highlighting_never_loses_or_panics_on_text() {
        for text in [
            "  play :e2, release: 0.3 # olá",
            "sample 'aberta",
            "x ? : 'é'",
            "",
            ":",
            "\"",
            "a::b → ção",
        ] {
            let joined: String = highlight(text).iter().map(|s| s.content.as_ref()).collect();
            assert_eq!(joined, text);
        }
    }

    #[test]
    fn the_song_header_is_hidden() {
        assert_eq!(header_lines("# title: a\n# style: b\n\nplay 60"), 3);
    }
}
