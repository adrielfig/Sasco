//! Plays the video files of the room, with the player that Windows has for its own programs.

use anyhow::Result;
use windows::Win32::Foundation::{HWND, RECT};
use windows::Win32::Media::Audio::eRender;
use windows::Win32::Media::MediaFoundation::{
    CLSID_MFMediaEngineClassFactory, IMFAttributes, IMFMediaEngineAudioEndpointId,
    IMFMediaEngineClassFactory, IMFMediaEngineEx, IMFMediaEngineNotify, IMFMediaEngineNotify_Impl,
    MF_E_CLOCK_STATE_ALREADY_SET, MF_MEDIA_ENGINE_CALLBACK, MF_MEDIA_ENGINE_EVENT_ERROR,
    MF_MEDIA_ENGINE_EVENT_LOADEDMETADATA, MF_MEDIA_ENGINE_PLAYBACK_HWND,
    MF_MEDIA_ENGINE_READY_HAVE_FUTURE_DATA, MFCreateAttributes,
};
use windows::Win32::System::Com::{CLSCTX_INPROC_SERVER, CoCreateInstance};
use windows::Win32::UI::WindowsAndMessaging::GetClientRect;
use windows::core::{BSTR, HSTRING, Interface, implement};

use crate::boost::Boost;
use crate::devices::{find_sound, id_of};
use crate::{Event, Events};

/// Closes when dropped.
pub struct Player {
    engine: IMFMediaEngineEx,
    boost: Boost,
    /// The id of the chosen audio device, or none for the default one of Windows.
    output: Option<HSTRING>,
    window: HWND,
}

impl Player {
    /// `output` is the id of the chosen audio device, or nothing for the default one of Windows.
    /// Tells `events` when the video is ready to play, or if it fails.
    pub fn open(
        url: &str,
        window: HWND,
        volume: f64,
        output: &str,
        events: Events,
    ) -> Result<Player> {
        unsafe {
            let mut attributes: Option<IMFAttributes> = None;
            MFCreateAttributes(&mut attributes, 2)?;
            let attributes = attributes.unwrap();
            let notify: IMFMediaEngineNotify = Notify(events).into();
            attributes.SetUnknown(&MF_MEDIA_ENGINE_CALLBACK, &notify)?;
            attributes.SetUINT64(&MF_MEDIA_ENGINE_PLAYBACK_HWND, window.0 as u64)?;

            let factory: IMFMediaEngineClassFactory =
                CoCreateInstance(&CLSID_MFMediaEngineClassFactory, None, CLSCTX_INPROC_SERVER)?;
            let engine: IMFMediaEngineEx = factory.CreateInstance(0, &attributes)?.cast()?;
            let boost = Boost::new(1.0);
            engine.InsertAudioEffect(&boost.effect(), true)?;
            let output = if output.is_empty() {
                None
            } else {
                Some(HSTRING::from(id_of(&find_sound(eRender, output)?)?))
            };
            let player = Player { engine, boost, output, window };
            player.use_output();
            player.engine.SetSource(&BSTR::from(url))?;
            player.set_volume(volume);
            Ok(player)
        }
    }

    pub fn time(&self) -> f64 {
        unsafe { self.engine.GetCurrentTime() }
    }

    pub fn is_paused(&self) -> bool {
        unsafe { self.engine.IsPaused() }.as_bool()
    }

    pub fn is_loading(&self) -> bool {
        unsafe {
            self.engine.IsSeeking().as_bool()
                || (self.engine.GetReadyState() as i32) < MF_MEDIA_ENGINE_READY_HAVE_FUTURE_DATA.0
        }
    }

    pub fn play(&self) {
        let _ = unsafe { self.engine.Play() };
    }

    pub fn pause(&self) {
        let _ = unsafe { self.engine.Pause() };
    }

    pub fn jump(&self, time: f64) {
        let _ = unsafe { self.engine.SetCurrentTime(time) };
    }

    pub fn set_speed(&self, speed: f64) {
        self.use_output();
        let _ = unsafe { self.engine.SetPlaybackRate(speed) };
    }

    /// A new speed makes the player open the audio device again, and it forgets which one.
    fn use_output(&self) {
        if let Some(output) = &self.output
            && let Ok(engine) = self.engine.cast::<IMFMediaEngineAudioEndpointId>()
        {
            let _ = unsafe { engine.SetAudioEndpointId(output) };
        }
    }

    /// Above 1, it is louder than the original.
    pub fn set_volume(&self, volume: f64) {
        let _ = unsafe { self.engine.SetVolume(volume.min(1.0)) };
        self.boost.set(volume.max(1.0) as f32);
    }

    /// Fits the picture to the window, whose size has changed.
    pub fn resize(&self) {
        unsafe {
            let mut area = RECT::default();
            let _ = GetClientRect(self.window, &mut area);
            let _ = self.engine.UpdateVideoStream(None, Some(&area), None);
        }
    }
}

impl Drop for Player {
    fn drop(&mut self) {
        let _ = unsafe { self.engine.Shutdown() };
    }
}

#[implement(IMFMediaEngineNotify)]
struct Notify(Events);

impl IMFMediaEngineNotify_Impl for Notify_Impl {
    fn EventNotify(&self, event: u32, _: usize, detail: u32) -> windows::core::Result<()> {
        if event == MF_MEDIA_ENGINE_EVENT_LOADEDMETADATA.0 as u32 {
            self.0.send(Event::PlayerReady);
        } else if event == MF_MEDIA_ENGINE_EVENT_ERROR.0 as u32
            // Comes from a pause in the middle of a jump, and the player goes on.
            && detail != MF_E_CLOCK_STATE_ALREADY_SET.0 as u32
        {
            self.0.send(Event::PlayerFailed(format!("{detail:#x}")));
        }
        Ok(())
    }
}
