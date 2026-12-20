use std::sync::{
  Arc,
  atomic::{AtomicBool, Ordering::Relaxed},
  mpsc::{self, Receiver, SyncSender, TryRecvError},
};

#[cfg(target_os = "android")]
#[path = "audio/android.rs"]
mod output;
#[cfg(any(target_os = "macos", target_os = "ios"))]
#[path = "audio/apple.rs"]
mod output;
#[cfg(target_os = "linux")]
#[path = "audio/linux.rs"]
mod output;
#[cfg(not(any(
  target_os = "android",
  target_os = "macos",
  target_os = "ios",
  target_os = "linux"
)))]
mod output {
  pub(super) struct Output;
  impl Output {
    pub(super) fn open() -> Option<Self> {
      None
    }
    pub(super) fn rate(&self) -> usize {
      super::WAV_RATE
    }
    pub(super) fn write(&mut self, _: &[i16]) -> Option<()> {
      None
    }
  }
}

const WAV_RATE: usize = 22_050;
const QUEUE_LEN: usize = 8;
const AMBIENT: &[u8] = include_bytes!("audio/wav/ambient_loop.wav");

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cue {
  Click,
  Scan,
  Low,
  High,
  Hit,
  Win,
  Fail,
  Intro,
}

impl Cue {
  fn wav(self) -> &'static [u8] {
    match self {
      Self::Click => include_bytes!("audio/wav/click.wav"),
      Self::Scan => include_bytes!("audio/wav/scan.wav"),
      Self::Low => include_bytes!("audio/wav/low.wav"),
      Self::High => include_bytes!("audio/wav/high.wav"),
      Self::Hit => include_bytes!("audio/wav/hit.wav"),
      Self::Win => include_bytes!("audio/wav/win.wav"),
      Self::Fail => include_bytes!("audio/wav/fail.wav"),
      Self::Intro => include_bytes!("audio/wav/intro.wav"),
    }
  }
}

/// One frontend's audio controls. Disabled by default; device work never runs on the caller.
#[derive(Default)]
pub struct Audio {
  enabled: bool,
  ambient: bool,
  worker: Option<Worker>,
}

impl Audio {
  /// Disabling stops playback and forgets the ambient request. Enabling alone plays nothing.
  pub fn set_enabled(&mut self, enabled: bool) {
    self.enabled = enabled;
    if !enabled {
      self.worker = None;
      self.ambient = false;
    }
  }

  /// Plays an effect over the ambient loop, replacing any effect still playing.
  pub fn play(&mut self, cue: Cue) {
    if self.enabled {
      self.send(Some(cue));
    }
  }

  /// Starts or stops the loop without affecting effects. Ignored while disabled.
  pub fn set_ambient(&mut self, playing: bool) {
    if !self.enabled || self.ambient == playing {
      return;
    }
    self.ambient = playing;
    if let Some(worker) = &self.worker {
      worker.ambient.store(playing, Relaxed);
    }
    if playing {
      self.send(None);
    }
  }

  fn send(&mut self, cue: Option<Cue>) {
    if let Some(worker) = &self.worker {
      // Saturation drops effects. A disconnected worker stays silent until re-enabled.
      let _ = worker.send.try_send(cue);
    } else {
      self.worker = Worker::spawn(self.ambient, cue);
    }
  }
}

struct Worker {
  send: SyncSender<Option<Cue>>,
  ambient: Arc<AtomicBool>,
}

impl Worker {
  fn spawn(ambient: bool, cue: Option<Cue>) -> Option<Self> {
    let (send, receive) = mpsc::sync_channel(QUEUE_LEN);
    send.try_send(cue).ok()?;
    let ambient = Arc::new(AtomicBool::new(ambient));
    let state = ambient.clone();
    std::thread::Builder::new()
      .name("sonar-audio".into())
      .spawn(move || {
        let _ = run(&receive, &state);
      })
      .ok()?;
    Some(Self { send, ambient })
  }
}

fn run(receive: &Receiver<Option<Cue>>, ambient: &AtomicBool) -> Option<()> {
  loop {
    let mut effect = receive.recv().ok()?.and_then(|cue| Track::new(cue.wav()));
    let mut background = None;
    let mut output = None;
    let mut tail = 0;
    let mut buffer = [0; 1024];
    loop {
      for _ in 0..QUEUE_LEN {
        match receive.try_recv() {
          Ok(Some(cue)) => effect = Track::new(cue.wav()),
          Ok(None) => (),
          Err(TryRecvError::Empty) => break,
          Err(TryRecvError::Disconnected) => return None,
        }
      }
      if ambient.load(Relaxed) {
        if background.is_none() {
          background = Track::new(AMBIENT);
        }
      } else {
        background = None;
      }
      let active = effect.is_some() || background.is_some();
      if !active && tail == 0 {
        break;
      }
      if output.is_none() {
        output = Some(output::Output::open()?);
      }
      let device = output.as_mut()?;
      let rate = device.rate();
      let chunk = (rate / 100).clamp(1, buffer.len());
      let samples = &mut buffer[..chunk];
      mix(samples, rate, &mut background, &mut effect);
      device.write(samples)?;
      // Let queued samples reach the device before closing the idle stream.
      tail = if active {
        rate / 8
      } else {
        tail.saturating_sub(chunk)
      };
    }
  }
}

struct Track {
  pcm: &'static [u8],
  phase: u64,
}

impl Track {
  fn new(wav: &'static [u8]) -> Option<Self> {
    Some(Self {
      pcm: pcm_data(wav)?,
      phase: 0,
    })
  }

  fn next(&mut self, rate: usize) -> (i16, bool) {
    let rate = rate as u64;
    let index = (self.phase / rate) as usize * 2;
    let sample = i16::from_le_bytes([self.pcm[index], self.pcm[index + 1]]);
    self.phase += WAV_RATE as u64;
    let length = (self.pcm.len() / 2) as u64 * rate;
    let end = self.phase >= length;
    if end {
      self.phase %= length;
    }
    (sample, end)
  }
}

fn mix(samples: &mut [i16], rate: usize, ambient: &mut Option<Track>, effect: &mut Option<Track>) {
  for sample in samples {
    let background = ambient.as_mut().map_or(0, |track| track.next(rate).0 / 3);
    let mut foreground = 0;
    if let Some(track) = effect {
      let (next, end) = track.next(rate);
      foreground = next;
      if end {
        *effect = None;
      }
    }
    *sample = foreground.saturating_add(background);
  }
}

// Only the format used by the bundled assets is needed: mono 16-bit PCM at 22.05 kHz.
fn pcm_data(wav: &[u8]) -> Option<&[u8]> {
  if wav.get(..4)? != b"RIFF" || wav.get(8..12)? != b"WAVE" {
    return None;
  }
  let mut chunks = &wav[12..];
  let mut valid_format = false;
  while let Some(header) = chunks.get(..8) {
    let size = u32::from_le_bytes(header[4..].try_into().ok()?) as usize;
    let (data, rest) = chunks[8..].split_at_checked(size)?;
    match &header[..4] {
      b"fmt " => {
        valid_format =
          data.starts_with(&[1, 0, 1, 0, 0x22, 0x56, 0, 0, 0x44, 0xac, 0, 0, 2, 0, 16, 0]);
      }
      b"data" if valid_format && size > 0 && size.is_multiple_of(2) => return Some(data),
      _ => (),
    }
    chunks = rest.get(size % 2..)?;
  }
  None
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn disabled_audio_does_not_spawn_a_worker() {
    let mut audio = Audio::default();
    audio.play(Cue::Win);
    audio.set_ambient(true);
    audio.set_enabled(true);
    assert!(audio.worker.is_none());
    assert!(!audio.ambient);
  }

  #[test]
  fn every_bundled_wav_has_nonempty_pcm() {
    for cue in [
      Cue::Click,
      Cue::Scan,
      Cue::Low,
      Cue::High,
      Cue::Hit,
      Cue::Win,
      Cue::Fail,
      Cue::Intro,
    ] {
      let pcm = pcm_data(cue.wav()).unwrap();
      assert!(pcm.iter().any(|byte| *byte != 0), "{cue:?} is silent");
      assert!(pcm_data(&cue.wav()[..20]).is_none());
    }
    assert!(pcm_data(AMBIENT).unwrap().iter().any(|byte| *byte != 0));
  }

  #[test]
  fn mixer_resamples_the_cue_and_loops_the_ambient_without_overflow() {
    let mut ambient = Some(Track {
      pcm: &[0xff, 0x7f, 0, 0],
      phase: 0,
    });
    let mut effect = Some(Track {
      pcm: &[0xff, 0x7f],
      phase: 0,
    });
    let mut samples = [0; 5];
    mix(&mut samples, WAV_RATE * 2, &mut ambient, &mut effect);
    assert_eq!(samples, [i16::MAX, i16::MAX, 0, 0, i16::MAX / 3]);
    assert!(effect.is_none());
  }
}
