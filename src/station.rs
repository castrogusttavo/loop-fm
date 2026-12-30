use serde::Deserialize;
use std::{fs, io::Read, path::PathBuf, time::Duration};

pub type Result<T> = std::result::Result<T, Box<dyn std::error::Error + Send + Sync>>;

const MAX_AUDIO_BYTES: u64 = 64 * 1024 * 1024;

#[derive(Deserialize, Clone)]
pub struct Entry {
    pub slug: String,
    pub title: String,
    pub artist: String,
    pub length_ms: u64,
    pub hash: String,
}

#[derive(Deserialize, Clone)]
pub struct Song {
    pub title: String,
    pub artist: String,
    pub style: String,
    pub length_ms: u64,
    pub source: String,
    pub lines: Vec<(u64, usize)>,
}

#[derive(Clone)]
pub struct Station {
    base: String,
    pub playlist: Vec<Entry>,
}

pub struct Slot {
    pub index: usize,
    pub offset: Duration,
}

impl Station {
    pub fn tune(base: &str) -> Result<Self> {
        let base = base.trim_end_matches('/').to_string();
        let playlist: Vec<Entry> = serde_json::from_slice(&fetch(&base, "station.json")?)?;
        let playable = |e: &Entry| e.length_ms > 0 && is_plain(&e.slug) && is_plain(&e.hash);
        if playlist.is_empty() || !playlist.iter().all(playable) {
            return Err("the station has no valid playlist".into());
        }
        Ok(Self { base, playlist })
    }

    pub fn refresh(&mut self) {
        if let Ok(latest) = Self::tune(&self.base) {
            *self = latest;
        }
    }

    pub fn at(&self, now_ms: u64) -> Slot {
        let total: u64 = self.playlist.iter().map(|e| e.length_ms).sum();
        let mut offset = now_ms % total;
        for (index, entry) in self.playlist.iter().enumerate() {
            if offset < entry.length_ms {
                return Slot {
                    index,
                    offset: Duration::from_millis(offset),
                };
            }
            offset -= entry.length_ms;
        }
        unreachable!()
    }

    pub fn after(&self, index: usize) -> usize {
        (index + 1) % self.playlist.len()
    }

    pub fn before(&self, index: usize) -> usize {
        (index + self.playlist.len() - 1) % self.playlist.len()
    }

    pub fn load(&self, index: usize) -> Result<(Song, Vec<u8>)> {
        let entry = &self.playlist[index];
        let song = serde_json::from_slice(&self.cached(entry, "json")?)?;
        Ok((song, self.cached(entry, "ogg")?))
    }

    fn cached(&self, entry: &Entry, extension: &str) -> Result<Vec<u8>> {
        let remote = format!("{}.{extension}", entry.slug);
        if !is_remote(&self.base) {
            return fetch(&self.base, &remote);
        }
        let dir = cache_dir();
        let path = dir.join(format!("{}-{}.{extension}", entry.slug, entry.hash));
        if let Ok(bytes) = fs::read(&path) {
            return Ok(bytes);
        }
        let bytes = fetch(&self.base, &remote)?;
        fs::create_dir_all(&dir)?;
        let partial = path.with_extension(format!("{}.part", std::process::id()));
        fs::write(&partial, &bytes)?;
        fs::rename(partial, path)?;
        Ok(bytes)
    }
}

fn is_plain(name: &str) -> bool {
    !name.is_empty() && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '-')
}

fn is_remote(base: &str) -> bool {
    base.starts_with("https://") || base.starts_with("http://")
}

fn fetch(base: &str, name: &str) -> Result<Vec<u8>> {
    if !is_remote(base) {
        let path = PathBuf::from(base).join(name);
        return fs::read(&path).map_err(|e| format!("{}: {e}", path.display()).into());
    }
    let mut bytes = Vec::new();
    ureq::get(format!("{base}/{name}"))
        .call()
        .map_err(|e| format!("could not reach the station at {base}: {e}"))?
        .into_body()
        .into_reader()
        .take(MAX_AUDIO_BYTES)
        .read_to_end(&mut bytes)?;
    Ok(bytes)
}

fn cache_dir() -> PathBuf {
    std::env::var_os("XDG_CACHE_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".cache")))
        .unwrap_or_else(std::env::temp_dir)
        .join("loop-fm")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn station(lengths: &[u64]) -> Station {
        let entry = |&length_ms: &u64| Entry {
            slug: "a".into(),
            title: String::new(),
            artist: String::new(),
            length_ms,
            hash: "0".into(),
        };
        Station {
            base: String::new(),
            playlist: lengths.iter().map(entry).collect(),
        }
    }

    #[test]
    fn everyone_hears_the_same_moment() {
        let s = station(&[1000, 3000]);
        for (now, index, offset) in [
            (0, 0, 0),
            (999, 0, 999),
            (1000, 1, 0),
            (3999, 1, 2999),
            (4000, 0, 0),
            (8500, 0, 500),
        ] {
            let slot = s.at(now);
            assert_eq!(
                (slot.index, slot.offset.as_millis()),
                (index, offset),
                "at {now}"
            );
        }
    }

    #[test]
    fn the_playlist_wraps_around() {
        let s = station(&[1000, 3000]);
        assert_eq!((s.after(0), s.after(1)), (1, 0));
        assert_eq!((s.before(1), s.before(0)), (0, 1));
    }

    #[test]
    fn names_from_the_network_cannot_leave_the_cache() {
        assert!(is_plain("posto-24-horas"));
        assert!(!is_plain("../../.ssh/id"));
        assert!(!is_plain(""));
    }
}
