use std::ffi::{c_char, c_int, c_void};
use std::ptr::null;

use libloading::Library;

use super::OUTPUT_RATE;
use skyshield_locales::{Lang, system_lang};

#[repr(C)]
struct SampleSpec {
  format: c_int,
  rate: u32,
  channels: u8,
}

#[repr(C)]
struct BufferAttr {
  maxlength: u32,
  tlength: u32,
  prebuf: u32,
  minreq: u32,
  fragsize: u32,
}

type New = unsafe extern "C" fn(
  *const c_char,
  *const c_char,
  c_int,
  *const c_char,
  *const c_char,
  *const SampleSpec,
  *const c_void,
  *const BufferAttr,
  *mut c_int,
) -> *mut c_void;
type Write = unsafe extern "C" fn(*mut c_void, *const c_void, usize, *mut c_int) -> c_int;
type Free = unsafe extern "C" fn(*mut c_void);

pub(super) struct Output {
  stream: *mut c_void,
  write: Write,
  free: Free,
  _library: Library,
}

impl Output {
  pub(super) fn open() -> Option<Self> {
    // The PulseAudio client also works with PipeWire's PulseAudio service.
    unsafe {
      let library = Library::new("libpulse-simple.so.0").ok()?;
      let new = *library.get::<New>(b"pa_simple_new\0").ok()?;
      let write = *library.get::<Write>(b"pa_simple_write\0").ok()?;
      let free = *library.get::<Free>(b"pa_simple_free\0").ok()?;
      let spec = SampleSpec {
        format: if cfg!(target_endian = "little") { 3 } else { 4 }, // PA_SAMPLE_S16LE / BE
        rate: OUTPUT_RATE as u32,
        channels: 1,
      };
      let attr = BufferAttr {
        maxlength: u32::MAX,
        tlength: (OUTPUT_RATE * 2 * 30 / 1000) as u32,
        prebuf: 0,
        minreq: u32::MAX,
        fragsize: u32::MAX,
      };
      let app_name = match system_lang() {
        Lang::Uk => c"НЕБОЩИТ",
        _ => c"Sky Shield",
      };
      let stream = new(
        null(),
        app_name.as_ptr(),
        1, // PA_STREAM_PLAYBACK
        null(),
        c"Game audio".as_ptr(),
        &spec,
        null(),
        &attr,
        std::ptr::null_mut(),
      );
      (!stream.is_null()).then(|| Self {
        stream,
        write,
        free,
        _library: library,
      })
    }
  }

  pub(super) fn rate(&self) -> usize {
    OUTPUT_RATE
  }

  pub(super) fn write(&mut self, samples: &[i16]) -> Option<()> {
    let status = unsafe {
      (self.write)(
        self.stream,
        samples.as_ptr().cast(),
        std::mem::size_of_val(samples),
        std::ptr::null_mut(),
      )
    };
    (status == 0).then_some(())
  }
}

impl Drop for Output {
  fn drop(&mut self) {
    unsafe { (self.free)(self.stream) };
  }
}
