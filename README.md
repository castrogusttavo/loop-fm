<h1 align="center">loop-fm</h1>

<p align="center">
  A radio for your terminal where every song is code.<br>
  Everyone hears the same moment, and you watch each line light up as it plays.
</p>

<p align="center">
  <a href="https://github.com/castrogusttavo/loop-fm/actions/workflows/ci.yml"><img alt="CI" src="https://github.com/castrogusttavo/loop-fm/actions/workflows/ci.yml/badge.svg"></a>
  <a href="https://github.com/castrogusttavo/loop-fm/releases/latest"><img alt="Release" src="https://img.shields.io/github/v/release/castrogusttavo/loop-fm"></a>
  <a href="LICENSE"><img alt="MIT license" src="https://img.shields.io/badge/license-MIT-blue"></a>
</p>

<p align="center"><a href="README.pt-BR.md">Português</a></p>

<p align="center"><img src="docs/demo.gif" alt="loop-fm playing a song: the lines of code light up as each note plays" width="760"></p>

## Install

Linux and macOS:

```sh
curl -fsSL https://raw.githubusercontent.com/castrogusttavo/loop-fm/main/install.sh | sh
```

Then run `loop-fm`. You do not need Sonic Pi to listen.

The script checks the download against its SHA-256 and puts one binary in `~/.local/bin`.
With Rust installed you can build it instead: `cargo install --locked --git https://github.com/castrogusttavo/loop-fm`
(on Linux this needs the ALSA headers: `alsa-lib` on Arch, `libasound2-dev` on Debian and Ubuntu).

## Keys

| Key | What it does |
| --- | --- |
| `space` | Stop, or go back to live |
| `n` `p` | Next or previous song, away from live until you press `space` |
| `m` | Mute |
| `↑` `↓` | Volume |
| `q` | Quit |

The interface follows your locale, in English or Portuguese.

## Put your song on the air

Songs are written in [Sonic Pi](https://sonic-pi.net) and live in [`songs/`](songs). Add one file and open a pull request:

```ruby
# title: My Song
# artist: your-github-name
# style: lofi
# length: 90

live_loop :bass do
  play :e2, release: 0.3
  sleep 0.5
end
```

When it is merged, it goes on the air by itself. The rules and how to hear it first are in [CONTRIBUTING.md](CONTRIBUTING.md).

**On the air now**

| Song | Style | By |
| --- | --- | --- |
| [Posto 24 Horas](songs/posto-24-horas.rb) | classic rock | [@castrogusttavo](https://github.com/castrogusttavo) |
| [Ganso na Garoa](songs/ganso-na-garoa.rb) | lofi | [@castrogusttavo](https://github.com/castrogusttavo) |

## How it works

```mermaid
flowchart LR
  A[song.rb] -->|pull request| B[Sonic Pi in a container]
  B --> C[audio + the time each line played]
  C --> D[GitHub Pages]
  D --> E[loop-fm in your terminal]
```

- **There is no streaming server.** The playlist is a loop, and the clock decides where it is.
  Two people who open the radio at 3:02 pm compute the same song at the same second. If your clock is off, so is your radio.
- **Songs are rendered once.** GitHub Actions plays each song in Sonic Pi with no window and no sound card,
  and records which line of code played every note. That is what lights up on your screen.
- **Songs are kept in `~/.cache/loop-fm`**, so each one is downloaded once.

## Run your own station

```sh
studio/render.sh              # needs Docker and jq, renders songs/ into dist/
loop-fm --station dist        # a folder or any URL that serves it
```

Rendering takes as long as the song lasts.

## License

[MIT](LICENSE) for the code and the songs in this repository. Not affiliated with Sonic Pi.
