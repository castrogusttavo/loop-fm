use crate::station::Result;
use rodio::{
    ChannelCount, Decoder, DeviceSinkBuilder, MixerDeviceSink, Player, SampleRate, Source,
    source::SeekError,
};
use std::{
    io::Cursor,
    sync::{
        Arc,
        atomic::{AtomicU32, Ordering},
    },
    time::Duration,
};

pub struct Audio {
    _device: MixerDeviceSink,
    player: Player,
    peak: Arc<AtomicU32>,
}

impl Audio {
    pub fn open() -> Result<Self> {
        let mut device = DeviceSinkBuilder::from_default_device()?
            .with_error_callback(|_| {})
            .open_sink_or_fallback()?;
        device.log_on_drop(false);
        let player = Player::connect_new(device.mixer());
        Ok(Self {
            _device: device,
            player,
            peak: Arc::default(),
        })
    }

    pub fn play(&mut self, ogg: Vec<u8>, offset: Duration, volume: f32) -> Result<()> {
        let len = ogg.len() as u64;
        let mut decoder = Decoder::builder()
            .with_data(Cursor::new(ogg))
            .with_byte_len(len)
            .with_seekable(true)
            .build()?;
        decoder.try_seek(offset)?;
        self.player.stop();
        self.player = Player::connect_new(self._device.mixer());
        self.player.set_volume(volume);
        self.player.append(Meter {
            inner: decoder,
            peak: self.peak.clone(),
        });
        Ok(())
    }

    pub fn stop(&self) {
        self.player.stop();
    }

    pub fn set_volume(&self, volume: f32) {
        self.player.set_volume(volume);
    }

    pub fn finished(&self) -> bool {
        self.player.empty()
    }

    pub fn elapsed(&self) -> Duration {
        self.player.get_pos()
    }

    pub fn take_peak(&self) -> f32 {
        f32::from_bits(self.peak.swap(0, Ordering::Relaxed))
    }
}

struct Meter<S> {
    inner: S,
    peak: Arc<AtomicU32>,
}

impl<S: Source> Iterator for Meter<S> {
    type Item = rodio::Sample;

    fn next(&mut self) -> Option<Self::Item> {
        let sample = self.inner.next()?;
        self.peak
            .fetch_max(sample.abs().to_bits(), Ordering::Relaxed);
        Some(sample)
    }
}

impl<S: Source> Source for Meter<S> {
    fn current_span_len(&self) -> Option<usize> {
        self.inner.current_span_len()
    }
    fn channels(&self) -> ChannelCount {
        self.inner.channels()
    }
    fn sample_rate(&self) -> SampleRate {
        self.inner.sample_rate()
    }
    fn total_duration(&self) -> Option<Duration> {
        self.inner.total_duration()
    }
    fn try_seek(&mut self, position: Duration) -> std::result::Result<(), SeekError> {
        self.inner.try_seek(position)
    }
}
