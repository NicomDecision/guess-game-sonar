use ndk_sys as aaudio;
use std::ptr::{NonNull, null_mut};

pub(super) struct Output {
  stream: NonNull<aaudio::AAudioStream>,
  rate: usize,
}

impl Output {
  pub(super) fn open() -> Option<Self> {
    unsafe {
      let mut builder = null_mut();
      if aaudio::AAudio_createStreamBuilder(&mut builder) != 0 || builder.is_null() {
        return None;
      }
      aaudio::AAudioStreamBuilder_setChannelCount(builder, 1);
      aaudio::AAudioStreamBuilder_setFormat(builder, aaudio::AAUDIO_FORMAT_PCM_I16 as i32);
      // Route to the media (STREAM_MUSIC) volume so the hardware keys work;
      // the default AAudio usage can leave them unbound.
      aaudio::AAudioStreamBuilder_setUsage(builder, aaudio::AAUDIO_USAGE_MEDIA as i32);
      aaudio::AAudioStreamBuilder_setContentType(builder, aaudio::AAUDIO_CONTENT_TYPE_MUSIC as i32);
      let mut stream = null_mut();
      let status = aaudio::AAudioStreamBuilder_openStream(builder, &mut stream);
      aaudio::AAudioStreamBuilder_delete(builder);
      if status != 0 {
        return None;
      }
      let mut output = Self {
        stream: NonNull::new(stream)?,
        rate: 0,
      };
      let rate = aaudio::AAudioStream_getSampleRate(stream);
      if !(8_000..=192_000).contains(&rate)
        || aaudio::AAudioStream_getChannelCount(stream) != 1
        || aaudio::AAudioStream_getFormat(stream) != aaudio::AAUDIO_FORMAT_PCM_I16 as i32
      {
        return None;
      }
      aaudio::AAudioStream_setBufferSizeInFrames(stream, rate / 25);
      if aaudio::AAudioStream_requestStart(stream) != 0 {
        return None;
      }
      output.rate = rate as usize;
      Some(output)
    }
  }

  pub(super) fn rate(&self) -> usize {
    self.rate
  }

  pub(super) fn write(&mut self, mut samples: &[i16]) -> Option<()> {
    while !samples.is_empty() {
      let written = unsafe {
        aaudio::AAudioStream_write(
          self.stream.as_ptr(),
          samples.as_ptr().cast(),
          samples.len() as i32,
          100_000_000,
        )
      };
      if written <= 0 {
        return None;
      }
      samples = samples.get(written as usize..)?;
    }
    Some(())
  }
}

impl Drop for Output {
  fn drop(&mut self) {
    unsafe { aaudio::AAudioStream_close(self.stream.as_ptr()) };
  }
}
