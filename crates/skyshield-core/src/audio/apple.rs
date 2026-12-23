use std::ffi::c_void;
use std::ptr::{NonNull, null, null_mut};
use std::sync::mpsc::{self, Receiver, SyncSender};
use std::time::Duration;

use super::OUTPUT_RATE;

const BUFFER_COUNT: usize = 3;

#[repr(C)]
struct StreamDescription {
  sample_rate: f64,
  format_id: u32,
  format_flags: u32,
  bytes_per_packet: u32,
  frames_per_packet: u32,
  bytes_per_frame: u32,
  channels_per_frame: u32,
  bits_per_channel: u32,
  reserved: u32,
}

#[repr(C)]
struct QueueBuffer {
  capacity: u32,
  data: *mut u8,
  size: u32,
}

#[link(name = "AudioToolbox", kind = "framework")]
unsafe extern "C" {
  fn AudioQueueNewOutput(
    format: *const StreamDescription,
    callback: unsafe extern "C" fn(*mut c_void, *mut c_void, *mut QueueBuffer),
    user: *mut c_void,
    run_loop: *const c_void,
    run_loop_mode: *const c_void,
    flags: u32,
    queue: *mut *mut c_void,
  ) -> i32;
  fn AudioQueueAllocateBuffer(queue: *mut c_void, size: u32, buffer: *mut *mut QueueBuffer) -> i32;
  fn AudioQueueEnqueueBuffer(
    queue: *mut c_void,
    buffer: *mut QueueBuffer,
    packets: u32,
    descriptions: *const c_void,
  ) -> i32;
  fn AudioQueueStart(queue: *mut c_void, time: *const c_void) -> i32;
  fn AudioQueueDispose(queue: *mut c_void, immediate: u8) -> i32;
}

struct Buffer(NonNull<QueueBuffer>);
// AudioQueue owns the allocation; only the worker writes it after the callback returns it.
unsafe impl Send for Buffer {}

unsafe extern "C" fn recycle(user: *mut c_void, _: *mut c_void, buffer: *mut QueueBuffer) {
  let sender = unsafe { &*user.cast::<SyncSender<Buffer>>() };
  if let Some(buffer) = NonNull::new(buffer) {
    let _ = sender.try_send(Buffer(buffer));
  }
}

pub(super) struct Output {
  queue: NonNull<c_void>,
  sender: *mut SyncSender<Buffer>,
  available: Receiver<Buffer>,
  primed: usize,
}

impl Output {
  pub(super) fn open() -> Option<Self> {
    let (sender, available) = mpsc::sync_channel(BUFFER_COUNT);
    let sender = Box::into_raw(Box::new(sender));
    let format = StreamDescription {
      sample_rate: OUTPUT_RATE as f64,
      format_id: u32::from_be_bytes(*b"lpcm"),
      format_flags: (1 << 2) | (1 << 3), // Signed integer, packed.
      bytes_per_packet: 2,
      frames_per_packet: 1,
      bytes_per_frame: 2,
      channels_per_frame: 1,
      bits_per_channel: 16,
      reserved: 0,
    };
    let mut queue = null_mut();
    let status = unsafe {
      AudioQueueNewOutput(
        &format,
        recycle,
        sender.cast(),
        null(),
        null(),
        0,
        &mut queue,
      )
    };
    let Some(queue) = NonNull::new(queue).filter(|_| status == 0) else {
      unsafe { drop(Box::from_raw(sender)) };
      return None;
    };
    let output = Self {
      queue,
      sender,
      available,
      primed: 0,
    };
    for _ in 0..BUFFER_COUNT {
      let mut buffer = null_mut();
      let status = unsafe {
        AudioQueueAllocateBuffer(queue.as_ptr(), (OUTPUT_RATE / 100 * 2) as u32, &mut buffer)
      };
      if status != 0 {
        return None;
      }
      unsafe { &*sender }
        .try_send(Buffer(NonNull::new(buffer)?))
        .ok()?;
    }
    Some(output)
  }

  pub(super) fn rate(&self) -> usize {
    OUTPUT_RATE
  }

  pub(super) fn write(&mut self, samples: &[i16]) -> Option<()> {
    let buffer = self
      .available
      .recv_timeout(Duration::from_millis(150))
      .ok()?
      .0
      .as_ptr();
    let size = std::mem::size_of_val(samples);
    unsafe {
      if size > (*buffer).capacity as usize {
        return None;
      }
      samples
        .as_ptr()
        .cast::<u8>()
        .copy_to_nonoverlapping((*buffer).data, size);
      (*buffer).size = size as u32;
      if AudioQueueEnqueueBuffer(self.queue.as_ptr(), buffer, 0, null()) != 0 {
        return None;
      }
      if self.primed < BUFFER_COUNT {
        self.primed += 1;
        if self.primed == BUFFER_COUNT && AudioQueueStart(self.queue.as_ptr(), null()) != 0 {
          return None;
        }
      }
    }
    Some(())
  }
}

impl Drop for Output {
  fn drop(&mut self) {
    // Synchronous disposal ends callbacks before freeing their context.
    unsafe {
      if AudioQueueDispose(self.queue.as_ptr(), 1) == 0 {
        drop(Box::from_raw(self.sender));
      }
    }
  }
}
