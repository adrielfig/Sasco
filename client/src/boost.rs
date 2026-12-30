//! Makes the sound of a video louder than the original, which the player of Windows cannot do by
//! itself: it only takes effects, in the shape of a Media Foundation transform.

use std::mem::ManuallyDrop;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, Mutex};

use windows::Win32::Foundation::{E_NOTIMPL, E_POINTER};
use windows::Win32::Media::MediaFoundation::*;
use windows::core::{Ref, Result, implement};

/// How many times louder, shared with the effect that is playing.
#[derive(Clone)]
pub struct Boost(Arc<AtomicU32>);

impl Boost {
    pub fn new(times: f32) -> Boost {
        Boost(Arc::new(AtomicU32::new(times.to_bits())))
    }

    pub fn set(&self, times: f32) {
        self.0.store(times.to_bits(), Ordering::Relaxed);
    }

    pub fn effect(&self) -> IMFTransform {
        Effect { boost: self.clone(), state: Mutex::default() }.into()
    }

    fn apply(&self, sample: &IMFSample) -> Result<()> {
        let times = f32::from_bits(self.0.load(Ordering::Relaxed));
        if times == 1.0 {
            return Ok(());
        }
        unsafe {
            let buffer = sample.ConvertToContiguousBuffer()?;
            let (mut start, mut size) = (std::ptr::null_mut(), 0);
            buffer.Lock(&mut start, None, Some(&mut size))?;
            for value in std::slice::from_raw_parts_mut(start.cast::<f32>(), size as usize / 4) {
                *value *= times;
            }
            buffer.Unlock()
        }
    }
}

/// Takes one piece of sound and gives the same one back, louder.
#[implement(IMFTransform)]
struct Effect {
    boost: Boost,
    state: Mutex<State>,
}

#[derive(Default)]
struct State {
    /// The input and the output are always of the same type.
    kind: Option<IMFMediaType>,
    waiting: Option<IMFSample>,
}

// Media Foundation uses its samples and types in any thread.
unsafe impl Send for State {}

impl Effect_Impl {
    fn available_type(&self, index: u32) -> Result<IMFMediaType> {
        if index > 0 {
            return Err(MF_E_NO_MORE_TYPES.into());
        }
        if let Some(kind) = &self.state.lock().unwrap().kind {
            return Ok(kind.clone());
        }
        unsafe {
            let kind = MFCreateMediaType()?;
            kind.SetGUID(&MF_MT_MAJOR_TYPE, &MFMediaType_Audio)?;
            kind.SetGUID(&MF_MT_SUBTYPE, &MFAudioFormat_Float)?;
            Ok(kind)
        }
    }

    fn set_type(&self, kind: Ref<IMFMediaType>, flags: u32) -> Result<()> {
        if let Some(kind) = kind.as_ref()
            && unsafe { kind.GetGUID(&MF_MT_SUBTYPE)? } != MFAudioFormat_Float
        {
            return Err(MF_E_INVALIDMEDIATYPE.into());
        }
        if flags & MFT_SET_TYPE_TEST_ONLY.0 as u32 == 0 {
            self.state.lock().unwrap().kind = kind.cloned();
        }
        Ok(())
    }

    fn current_type(&self) -> Result<IMFMediaType> {
        self.state.lock().unwrap().kind.clone().ok_or(MF_E_TRANSFORM_TYPE_NOT_SET.into())
    }
}

impl IMFTransform_Impl for Effect_Impl {
    fn GetStreamLimits(
        &self,
        input_min: *mut u32,
        input_max: *mut u32,
        output_min: *mut u32,
        output_max: *mut u32,
    ) -> Result<()> {
        for count in [input_min, input_max, output_min, output_max] {
            unsafe { count.write(1) };
        }
        Ok(())
    }

    fn GetStreamCount(&self, inputs: *mut u32, outputs: *mut u32) -> Result<()> {
        unsafe {
            inputs.write(1);
            outputs.write(1);
        }
        Ok(())
    }

    fn GetInputStreamInfo(&self, _: u32, info: *mut MFT_INPUT_STREAM_INFO) -> Result<()> {
        let flags = MFT_INPUT_STREAM_WHOLE_SAMPLES.0 | MFT_INPUT_STREAM_PROCESSES_IN_PLACE.0;
        unsafe {
            info.write(MFT_INPUT_STREAM_INFO { dwFlags: flags as u32, ..Default::default() })
        };
        Ok(())
    }

    fn GetOutputStreamInfo(&self, _: u32) -> Result<MFT_OUTPUT_STREAM_INFO> {
        let flags = MFT_OUTPUT_STREAM_WHOLE_SAMPLES.0 | MFT_OUTPUT_STREAM_PROVIDES_SAMPLES.0;
        Ok(MFT_OUTPUT_STREAM_INFO { dwFlags: flags as u32, ..Default::default() })
    }

    fn GetInputAvailableType(&self, _: u32, index: u32) -> Result<IMFMediaType> {
        self.available_type(index)
    }

    fn GetOutputAvailableType(&self, _: u32, index: u32) -> Result<IMFMediaType> {
        self.available_type(index)
    }

    fn SetInputType(&self, _: u32, kind: Ref<IMFMediaType>, flags: u32) -> Result<()> {
        self.set_type(kind, flags)
    }

    fn SetOutputType(&self, _: u32, kind: Ref<IMFMediaType>, flags: u32) -> Result<()> {
        self.set_type(kind, flags)
    }

    fn GetInputCurrentType(&self, _: u32) -> Result<IMFMediaType> {
        self.current_type()
    }

    fn GetOutputCurrentType(&self, _: u32) -> Result<IMFMediaType> {
        self.current_type()
    }

    fn GetInputStatus(&self, _: u32) -> Result<u32> {
        let free = self.state.lock().unwrap().waiting.is_none();
        Ok(if free { MFT_INPUT_STATUS_ACCEPT_DATA.0 as u32 } else { 0 })
    }

    fn GetOutputStatus(&self) -> Result<u32> {
        let ready = self.state.lock().unwrap().waiting.is_some();
        Ok(if ready { MFT_OUTPUT_STATUS_SAMPLE_READY.0 as u32 } else { 0 })
    }

    fn ProcessMessage(&self, message: MFT_MESSAGE_TYPE, _: usize) -> Result<()> {
        if message == MFT_MESSAGE_COMMAND_FLUSH {
            self.state.lock().unwrap().waiting = None;
        }
        Ok(())
    }

    fn ProcessInput(&self, _: u32, sample: Ref<IMFSample>, _: u32) -> Result<()> {
        let mut state = self.state.lock().unwrap();
        if state.waiting.is_some() {
            return Err(MF_E_NOTACCEPTING.into());
        }
        let sample = sample.ok()?;
        self.boost.apply(sample)?;
        state.waiting = Some(sample.clone());
        Ok(())
    }

    fn ProcessOutput(
        &self,
        _: u32,
        _: u32,
        output: *mut MFT_OUTPUT_DATA_BUFFER,
        _: *mut u32,
    ) -> Result<()> {
        let output = unsafe { output.as_mut() }.ok_or(E_POINTER)?;
        let sample = self.state.lock().unwrap().waiting.take();
        output.pSample = ManuallyDrop::new(Some(sample.ok_or(MF_E_TRANSFORM_NEED_MORE_INPUT)?));
        Ok(())
    }

    // What an effect with one input and one output does not need

    fn GetStreamIDs(&self, _: u32, _: *mut u32, _: u32, _: *mut u32) -> Result<()> {
        Err(E_NOTIMPL.into())
    }

    fn GetAttributes(&self) -> Result<IMFAttributes> {
        Err(E_NOTIMPL.into())
    }

    fn GetInputStreamAttributes(&self, _: u32) -> Result<IMFAttributes> {
        Err(E_NOTIMPL.into())
    }

    fn GetOutputStreamAttributes(&self, _: u32) -> Result<IMFAttributes> {
        Err(E_NOTIMPL.into())
    }

    fn DeleteInputStream(&self, _: u32) -> Result<()> {
        Err(E_NOTIMPL.into())
    }

    fn AddInputStreams(&self, _: u32, _: *const u32) -> Result<()> {
        Err(E_NOTIMPL.into())
    }

    fn SetOutputBounds(&self, _: i64, _: i64) -> Result<()> {
        Err(E_NOTIMPL.into())
    }

    fn ProcessEvent(&self, _: u32, _: Ref<IMFMediaEvent>) -> Result<()> {
        Err(E_NOTIMPL.into())
    }
}
