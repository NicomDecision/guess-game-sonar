use std::sync::{
  Arc, Mutex, Weak,
  atomic::{AtomicBool, AtomicU8, AtomicU16, Ordering::Relaxed},
  mpsc::{self, Receiver, SyncSender, TryRecvError},
};

use crate::settings::AmbientTrack;

#[cfg(target_os = "android")]
#[path = "audio/android.rs"]
mod output;
#[cfg(any(target_os = "macos", target_os = "ios"))]
#[path = "audio/apple.rs"]
mod output;
#[cfg(target_os = "linux")]
#[path = "audio/linux.rs"]
mod output;
#[cfg(target_os = "windows")]
mod output {
  use super::OUTPUT_RATE;
  use std::{
    cell::UnsafeCell,
    ffi::c_void,
    ptr::{addr_of_mut, null_mut},
    thread,
    time::{Duration, Instant},
  };

  const STILL_PLAYING: u32 = 33;
  const CHUNK: usize = OUTPUT_RATE / 100;

  #[repr(C, packed)]
  struct WaveFormat {
    tag: u16,
    channels: u16,
    rate: u32,
    bytes_per_second: u32,
    block_align: u16,
    bits: u16,
    extra_size: u16,
  }

  #[repr(C)]
  #[derive(Default)]
  struct WaveHeader {
    data: *mut i16,
    len: u32,
    recorded: u32,
    user: usize,
    flags: u32,
    loops: u32,
    next: *mut WaveHeader,
    reserved: usize,
  }

  #[link(name = "winmm")]
  unsafe extern "system" {
    fn waveOutOpen(
      device: *mut *mut c_void,
      id: u32,
      format: *const WaveFormat,
      callback: usize,
      instance: usize,
      flags: u32,
    ) -> u32;
    fn waveOutPrepareHeader(device: *mut c_void, header: *mut WaveHeader, size: u32) -> u32;
    fn waveOutWrite(device: *mut c_void, header: *mut WaveHeader, size: u32) -> u32;
    fn waveOutUnprepareHeader(device: *mut c_void, header: *mut WaveHeader, size: u32) -> u32;
    fn waveOutReset(device: *mut c_void) -> u32;
    fn waveOutClose(device: *mut c_void) -> u32;
  }

  const HEADER_SIZE: u32 = size_of::<WaveHeader>() as u32;

  struct Buffer {
    header: WaveHeader,
    samples: [i16; CHUNK],
  }

  pub(super) struct Output {
    device: *mut c_void,
    buffers: [Option<Box<UnsafeCell<Buffer>>>; 3],
    prepared: [bool; 3],
    next: usize,
  }

  impl Output {
    pub(super) fn open() -> Option<Self> {
      let format = WaveFormat {
        tag: 1,
        channels: 1,
        rate: OUTPUT_RATE as u32,
        bytes_per_second: (2 * OUTPUT_RATE) as u32,
        block_align: 2,
        bits: 16,
        extra_size: 0,
      };
      let mut device = null_mut();
      // WAVE_MAPPER selects the default device; no callback runs on the frontend.
      if unsafe { waveOutOpen(&mut device, u32::MAX, &format, 0, 0, 0) } != 0 {
        return None;
      }
      Some(Self {
        device,
        buffers: std::array::from_fn(|_| {
          Some(Box::new(UnsafeCell::new(Buffer {
            header: WaveHeader::default(),
            samples: [0; CHUNK],
          })))
        }),
        prepared: [false; 3],
        next: 0,
      })
    }

    pub(super) fn rate(&self) -> usize {
      OUTPUT_RATE
    }

    pub(super) fn write(&mut self, samples: &[i16]) -> Option<()> {
      if samples.len() > CHUNK {
        return None;
      }
      let index = self.next;
      let buffer = self.buffers[index].as_ref()?.get();
      let header = unsafe { addr_of_mut!((*buffer).header) };
      if self.prepared[index] {
        let deadline = Instant::now() + Duration::from_millis(100);
        loop {
          // WinMM owns the header and samples until unprepare succeeds.
          match unsafe { waveOutUnprepareHeader(self.device, header, HEADER_SIZE) } {
            0 => break,
            STILL_PLAYING if Instant::now() < deadline => thread::sleep(Duration::from_millis(1)),
            _ => return None,
          }
        }
        self.prepared[index] = false;
      }
      unsafe {
        let data = addr_of_mut!((*buffer).samples).cast::<i16>();
        data.copy_from_nonoverlapping(samples.as_ptr(), samples.len());
        header.write(WaveHeader {
          data,
          len: size_of_val(samples) as u32,
          ..WaveHeader::default()
        });
        if waveOutPrepareHeader(self.device, header, HEADER_SIZE) != 0 {
          return None;
        }
        self.prepared[index] = true;
        if waveOutWrite(self.device, header, HEADER_SIZE) != 0 {
          return None;
        }
      }
      self.next = (index + 1) % self.buffers.len();
      Some(())
    }
  }

  impl Drop for Output {
    fn drop(&mut self) {
      unsafe {
        waveOutReset(self.device);
        for (slot, prepared) in self.buffers.iter_mut().zip(self.prepared) {
          if let Some(buffer) = slot.take()
            && prepared
            && waveOutUnprepareHeader(
              self.device,
              addr_of_mut!((*buffer.get()).header),
              HEADER_SIZE,
            ) != 0
          {
            // A failed driver must not retain pointers into freed memory.
            std::mem::forget(buffer);
          }
        }
        waveOutClose(self.device);
      }
    }
  }
}
#[cfg(not(any(
  target_os = "windows",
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
      super::OUTPUT_RATE
    }
    pub(super) fn write(&mut self, _: &[i16]) -> Option<()> {
      None
    }
  }
}

// Fixed output rate for platforms that cannot report one; Android uses the device rate.
#[cfg(not(target_os = "android"))]
const OUTPUT_RATE: usize = 22_050;
const QUEUE_LEN: usize = 8;
const IMA_BLOCK_HEADER: usize = 4;
const IMA_STEP_TABLE: [i32; 89] = [
  7, 8, 9, 10, 11, 12, 13, 14, 16, 17, 19, 21, 23, 25, 28, 31, 34, 37, 41, 45, 50, 55, 60, 66, 73,
  80, 88, 97, 107, 118, 130, 143, 157, 173, 190, 209, 230, 253, 279, 307, 337, 371, 408, 449, 494,
  544, 598, 658, 724, 796, 876, 963, 1060, 1166, 1282, 1411, 1552, 1707, 1878, 2066, 2272, 2499,
  2749, 3024, 3327, 3660, 4026, 4428, 4871, 5358, 5894, 6484, 7132, 7845, 8630, 9493, 10442, 11487,
  12635, 13899, 15289, 16818, 18500, 20350, 22385, 24623, 27086, 29794, 32767,
];
const IMA_INDEX_TABLE: [i32; 8] = [-1, -1, -1, -1, 2, 4, 6, 8];

impl AmbientTrack {
  fn wav(self) -> &'static [u8] {
    match self {
      Self::FallNoMore => include_bytes!("audio/wav/ambient_fall_no_more.wav"),
      Self::TearsInRain => include_bytes!("audio/wav/ambient_tears_in_rain.wav"),
      Self::RetroWave => include_bytes!("audio/wav/ambient_retro_wave.wav"),
      Self::Phantom => include_bytes!("audio/wav/ambient_phantom.wav"),
      Self::Original => include_bytes!("audio/wav/ambient_loop.wav"),
    }
  }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cue {
  Click,
  Scan,
  Low,
  High,
  Hit,
  Win,
  Fail,
  Achievement,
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
      Self::Achievement => include_bytes!("audio/wav/achievement.wav"),
    }
  }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Availability {
  Checking,
  Available,
  Unavailable,
}

impl Default for Availability {
  fn default() -> Self {
    if cfg!(any(
      target_os = "windows",
      target_os = "android",
      target_os = "macos",
      target_os = "ios",
      target_os = "linux"
    )) {
      Self::Checking
    } else {
      Self::Unavailable
    }
  }
}

#[derive(Default)]
struct DeviceStatus {
  state: Mutex<(Availability, Option<std::task::Waker>)>,
  opening: Mutex<()>,
}

impl DeviceStatus {
  fn get(&self) -> Availability {
    self.state.lock().unwrap().0
  }

  fn set(&self, availability: Availability) {
    let mut state = self.state.lock().unwrap();
    if state.0 == availability || state.0 == Availability::Unavailable {
      return;
    }
    state.0 = availability;
    let wake = state.1.take();
    drop(state);
    if let Some(wake) = wake {
      wake.wake();
    }
  }

  fn try_open<T>(&self, open: impl FnOnce() -> Option<T>) -> Option<T> {
    if self.get() == Availability::Unavailable {
      return None;
    }
    let output = open();
    self.set(if output.is_some() {
      Availability::Available
    } else {
      Availability::Unavailable
    });
    output
  }
}

impl Drop for DeviceStatus {
  fn drop(&mut self) {
    if let Some(wake) = self.state.get_mut().unwrap().1.take() {
      wake.wake();
    }
  }
}

pub struct AvailabilityWatch(Weak<DeviceStatus>);

impl AvailabilityWatch {
  pub async fn changed(&self, previous: Availability) -> Option<Availability> {
    use std::task::Poll;
    std::future::poll_fn(|cx| {
      let Some(status) = self.0.upgrade() else {
        return Poll::Ready(None);
      };
      let mut state = status.state.lock().unwrap();
      if state.0 != previous {
        Poll::Ready(Some(state.0))
      } else {
        state.1 = Some(cx.waker().clone());
        Poll::Pending
      }
    })
    .await
  }
}

struct Volumes(AtomicU16);

impl Default for Volumes {
  fn default() -> Self {
    Self(AtomicU16::new(u16::from_le_bytes([
      crate::settings::default_music_volume(),
      crate::settings::default_effects_volume(),
    ])))
  }
}

/// One frontend's audio controls. Disabled by default; device work never runs on the caller.
#[derive(Default)]
pub struct Audio {
  enabled: bool,
  ambient: bool,
  ambient_track: AmbientTrack,
  worker: Option<Worker>,
  device: Arc<DeviceStatus>,
  watching: AtomicBool,
  volumes: Arc<Volumes>,
}

impl Audio {
  pub fn set_volumes(&self, music: u8, effects: u8) {
    self.volumes.0.store(
      u16::from_le_bytes([music.min(100), effects.min(100)]),
      Relaxed,
    );
  }

  pub fn availability(&self) -> Availability {
    self.device.get()
  }

  /// Starts the silent probe and supplies one observer for this frontend.
  pub fn watch_availability(&self) -> Option<AvailabilityWatch> {
    if self.availability() == Availability::Unavailable || self.watching.swap(true, Relaxed) {
      return None;
    }
    if self.availability() == Availability::Checking {
      let device = self.device.clone();
      if std::thread::Builder::new()
        .name("sonar-audio-probe".into())
        .spawn(move || {
          // Serialize the probe and playback opens on their worker threads only.
          let _opening = device.opening.lock().unwrap();
          if device.get() == Availability::Checking {
            drop(device.try_open(output::Output::open));
          }
        })
        .is_err()
      {
        self.device.set(Availability::Unavailable);
      }
    }
    Some(AvailabilityWatch(Arc::downgrade(&self.device)))
  }

  /// Disabling stops playback and forgets the ambient request. Enabling alone plays nothing.
  pub fn set_enabled(&mut self, enabled: bool) {
    self.enabled = enabled && self.availability() != Availability::Unavailable;
    if !self.enabled {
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

  /// Switches the loop for the next playing ambient track on the worker.
  pub fn set_ambient_track(&mut self, track: AmbientTrack) {
    if self.ambient_track == track {
      return;
    }
    self.ambient_track = track;
    if let Some(worker) = &self.worker {
      worker.ambient_track.store(track as u8, Relaxed);
    }
  }

  fn send(&mut self, cue: Option<Cue>) {
    if self.availability() == Availability::Unavailable {
      return;
    }
    if let Some(worker) = &self.worker {
      // Saturation drops effects.
      let _ = worker.send.try_send(cue);
    } else {
      self.worker = Worker::spawn(
        self.ambient,
        self.ambient_track,
        cue,
        self.device.clone(),
        self.volumes.clone(),
      );
      if self.worker.is_none() {
        self.device.set(Availability::Unavailable);
      }
    }
  }
}

struct Worker {
  send: SyncSender<Option<Cue>>,
  ambient: Arc<AtomicBool>,
  ambient_track: Arc<AtomicU8>,
}

impl Worker {
  fn spawn(
    ambient: bool,
    track: AmbientTrack,
    cue: Option<Cue>,
    device: Arc<DeviceStatus>,
    volumes: Arc<Volumes>,
  ) -> Option<Self> {
    let (send, receive) = mpsc::sync_channel(QUEUE_LEN);
    send.try_send(cue).ok()?;
    let ambient = Arc::new(AtomicBool::new(ambient));
    let ambient_track = Arc::new(AtomicU8::new(track as u8));
    let state = ambient.clone();
    let track_state = ambient_track.clone();
    std::thread::Builder::new()
      .name("sonar-audio".into())
      .spawn(move || {
        let _ = run(&receive, &state, &track_state, &device, &volumes);
      })
      .ok()?;
    Some(Self {
      send,
      ambient,
      ambient_track,
    })
  }
}

fn run(
  receive: &Receiver<Option<Cue>>,
  ambient: &AtomicBool,
  ambient_track: &AtomicU8,
  status: &DeviceStatus,
  volumes: &Volumes,
) -> Option<()> {
  loop {
    let mut effect = receive.recv().ok()?.and_then(|cue| Track::new(cue.wav()));
    let mut background = None;
    let mut playing_track = None;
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
        let track = AmbientTrack::from_u8(ambient_track.load(Relaxed));
        if playing_track != Some(track) {
          background = Track::new(track.wav());
          playing_track = Some(track);
        }
      } else {
        background = None;
        playing_track = None;
      }
      let active = effect.is_some() || background.is_some();
      if !active && tail == 0 {
        break;
      }
      if output.is_none() {
        let _opening = status.opening.lock().unwrap();
        output = Some(status.try_open(output::Output::open)?);
      }
      let device = output.as_mut()?;
      let rate = device.rate();
      let chunk = (rate / 100).clamp(1, buffer.len());
      let samples = &mut buffer[..chunk];
      mix(
        samples,
        rate,
        &mut background,
        &mut effect,
        volumes.0.load(Relaxed).to_le_bytes(),
      );
      if device.write(samples).is_none() {
        status.set(Availability::Unavailable);
        return None;
      }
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
  samples: Vec<i16>,
  rate: u32,
  phase: u64,
}

impl Track {
  fn new(wav: &'static [u8]) -> Option<Self> {
    let (samples, rate) = decode_ima_adpcm(wav)?;
    Some(Self {
      samples,
      rate,
      phase: 0,
    })
  }

  fn next(&mut self, rate: usize) -> (i16, bool) {
    let rate = rate as u64;
    let index = (self.phase / rate) as usize;
    let sample = self.samples[index];
    self.phase += u64::from(self.rate);
    let length = self.samples.len() as u64 * rate;
    let end = self.phase >= length;
    if end {
      self.phase %= length;
    }
    (sample, end)
  }
}

fn mix(
  samples: &mut [i16],
  rate: usize,
  ambient: &mut Option<Track>,
  effect: &mut Option<Track>,
  [music_volume, effects_volume]: [u8; 2],
) {
  for sample in samples {
    let background = ambient.as_mut().map_or(0, |track| {
      (i32::from(track.next(rate).0) * i32::from(music_volume) / 100) as i16
    });
    let mut foreground = 0;
    if let Some(track) = effect {
      let (next, end) = track.next(rate);
      foreground = (i32::from(next) * i32::from(effects_volume) / 100) as i16;
      if end {
        *effect = None;
      }
    }
    *sample = foreground.saturating_add(background);
  }
}

fn le_u16(bytes: &[u8], offset: usize) -> Option<u16> {
  Some(u16::from_le_bytes(
    bytes.get(offset..offset + 2)?.try_into().ok()?,
  ))
}

fn le_u32(bytes: &[u8], offset: usize) -> Option<u32> {
  Some(u32::from_le_bytes(
    bytes.get(offset..offset + 4)?.try_into().ok()?,
  ))
}

struct ImaFormat {
  rate: u32,
  block_align: usize,
}

// WAVE_FORMAT_IMA_ADPCM, mono, 4 bits, as written by script/compress_audio.py.
fn parse_ima_format(fmt: &[u8]) -> Option<ImaFormat> {
  let block_align = usize::from(le_u16(fmt, 12)?);
  let samples_per_block = (block_align.checked_sub(IMA_BLOCK_HEADER)?) * 2 + 1;
  if le_u16(fmt, 0)? != 0x0011
    || le_u16(fmt, 2)? != 1
    || le_u16(fmt, 14)? != 4
    || usize::from(le_u16(fmt, 18)?) != samples_per_block
  {
    return None;
  }
  Some(ImaFormat {
    rate: le_u32(fmt, 4)?,
    block_align,
  })
}

fn decode_ima_adpcm(wav: &[u8]) -> Option<(Vec<i16>, u32)> {
  if wav.get(..4)? != b"RIFF" || wav.get(8..12)? != b"WAVE" {
    return None;
  }
  let mut chunks = &wav[12..];
  let mut format = None;
  let mut total_samples = None;
  let mut data = None;
  while let Some(header) = chunks.get(..8) {
    let size = u32::from_le_bytes(header[4..].try_into().ok()?) as usize;
    let (chunk, rest) = chunks[8..].split_at_checked(size)?;
    match &header[..4] {
      b"fmt " => format = parse_ima_format(chunk),
      b"fact" => total_samples = le_u32(chunk, 0).map(|count| count as usize),
      b"data" => data = Some(chunk),
      _ => (),
    }
    chunks = rest.get(size % 2..)?;
  }
  let format = format?;
  let data = data?;
  let total = total_samples?;
  if total == 0 || data.is_empty() || !data.len().is_multiple_of(format.block_align) {
    return None;
  }
  let mut samples = Vec::with_capacity(total);
  for block in data.chunks_exact(format.block_align) {
    let mut predictor = i32::from(i16::from_le_bytes([block[0], block[1]]));
    let mut step_index = i32::from(block[2]).min(88);
    samples.push(predictor as i16);
    for byte in &block[IMA_BLOCK_HEADER..] {
      for nibble in [byte & 0x0f, byte >> 4] {
        let step = IMA_STEP_TABLE[step_index as usize];
        let mut diff = step >> 3;
        if nibble & 1 != 0 {
          diff += step >> 2;
        }
        if nibble & 2 != 0 {
          diff += step >> 1;
        }
        if nibble & 4 != 0 {
          diff += step;
        }
        if nibble & 8 != 0 {
          predictor -= diff;
        } else {
          predictor += diff;
        }
        predictor = predictor.clamp(i32::from(i16::MIN), i32::from(i16::MAX));
        step_index = (step_index + IMA_INDEX_TABLE[usize::from(nibble & 7)]).clamp(0, 88);
        samples.push(predictor as i16);
      }
    }
  }
  samples.truncate(total);
  Some((samples, format.rate))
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
  fn a_failed_audio_open_disables_playback_without_starting_another_worker() {
    let device = Arc::new(DeviceStatus {
      state: Mutex::new((Availability::Checking, None)),
      opening: Mutex::new(()),
    });
    assert_eq!(device.try_open(|| Some(())), Some(()));
    assert_eq!(device.get(), Availability::Available);
    assert_eq!(device.try_open(|| None::<()>), None);
    assert_eq!(device.get(), Availability::Unavailable);

    let mut audio = Audio {
      device,
      ..Audio::default()
    };
    audio.set_enabled(true);
    audio.set_ambient(true);
    audio.play(Cue::Win);
    assert!(!audio.enabled);
    assert!(!audio.ambient);
    assert!(audio.worker.is_none());
  }

  #[test]
  fn every_bundled_track_decodes_to_audible_samples() {
    for cue in [
      Cue::Click,
      Cue::Scan,
      Cue::Low,
      Cue::High,
      Cue::Hit,
      Cue::Win,
      Cue::Fail,
      Cue::Achievement,
    ] {
      let track = Track::new(cue.wav()).unwrap();
      assert!(
        track.samples.iter().any(|sample| *sample != 0),
        "{cue:?} is silent"
      );
      assert_eq!(track.rate, 22_050);
      assert!(Track::new(&cue.wav()[..20]).is_none());
    }
    for track in AmbientTrack::ALL {
      let wav = track.wav();
      let decoded = Track::new(wav).unwrap();
      assert!(
        decoded.samples.iter().any(|sample| *sample != 0),
        "{track:?} is silent"
      );
      assert_eq!(decoded.rate, 11_025);
      assert!(Track::new(&wav[..20]).is_none());
      assert_eq!(AmbientTrack::from_u8(track as u8), track);
    }
  }

  #[test]
  fn each_volume_can_mute_its_track_independently() {
    for (volumes, expected) in [([0, 70], 7000), ([50, 0], 5000), ([0, 0], 0)] {
      let track = || {
        Some(Track {
          samples: vec![0x2710],
          rate: 22_050,
          phase: 0,
        })
      };
      let mut samples = [0];
      mix(&mut samples, 22_050, &mut track(), &mut track(), volumes);
      assert_eq!(samples, [expected]);
    }
  }

  #[test]
  fn mixer_resamples_the_cue_and_loops_the_ambient_without_overflow() {
    let mut ambient = Some(Track {
      samples: vec![i16::MAX, 0],
      rate: 22_050,
      phase: 0,
    });
    let mut effect = Some(Track {
      samples: vec![i16::MAX],
      rate: 22_050,
      phase: 0,
    });
    let mut samples = [0; 5];
    mix(&mut samples, 44_100, &mut ambient, &mut effect, [50, 70]);
    assert_eq!(samples, [i16::MAX, i16::MAX, 0, 0, i16::MAX / 2]);
    assert!(effect.is_none());
  }
}
