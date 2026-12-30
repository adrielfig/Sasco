//! The speakers, microphones and cameras of this computer, for the person to choose.

use anyhow::Result;
use windows::Win32::Devices::FunctionDiscovery::PKEY_Device_FriendlyName;
use windows::Win32::Media::Audio::{
    DEVICE_STATE_ACTIVE, EDataFlow, IMMDevice, IMMDeviceEnumerator, MMDeviceEnumerator, eConsole,
};
use windows::Win32::Media::MediaFoundation::*;
use windows::Win32::System::Com::{CLSCTX_ALL, CoCreateInstance, CoTaskMemFree, STGM_READ};
use windows::core::{GUID, HSTRING, PWSTR};

pub struct Device {
    pub id: String,
    pub name: String,
}

/// `kind` is `eRender` for the speakers and `eCapture` for the microphones.
pub fn list_sound(kind: EDataFlow) -> Result<Vec<Device>> {
    unsafe {
        let found = enumerator()?.EnumAudioEndpoints(kind, DEVICE_STATE_ACTIVE)?;
        (0..found.GetCount()?)
            .map(|index| {
                let device = found.Item(index)?;
                let name =
                    device.OpenPropertyStore(STGM_READ)?.GetValue(&PKEY_Device_FriendlyName)?;
                Ok(Device { id: id_of(&device)?, name: name.to_string() })
            })
            .collect()
    }
}

/// The device with this id, or the default one of Windows if there is none, or not now.
pub fn find_sound(kind: EDataFlow, id: &str) -> Result<IMMDevice> {
    unsafe {
        let devices = enumerator()?;
        if !id.is_empty()
            && let Ok(device) = devices.GetDevice(&HSTRING::from(id))
            && device.GetState()? == DEVICE_STATE_ACTIVE
        {
            return Ok(device);
        }
        Ok(devices.GetDefaultAudioEndpoint(kind, eConsole)?)
    }
}

pub fn id_of(device: &IMMDevice) -> Result<String> {
    unsafe { take_text(device.GetId()?) }
}

fn enumerator() -> windows::core::Result<IMMDeviceEnumerator> {
    unsafe { CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL) }
}

pub fn list_cameras() -> Result<Vec<Device>> {
    unsafe {
        let (mut list, mut count) = (std::ptr::null_mut(), 0);
        MFEnumDeviceSources(&camera_attributes()?, &mut list, &mut count)?;
        let mut cameras = Vec::new();
        for index in 0..count as usize {
            let Some(camera) = list.add(index).read() else { continue };
            let text = |key: &GUID| {
                let (mut text, mut size) = (PWSTR::null(), 0);
                camera.GetAllocatedString(key, &mut text, &mut size)?;
                take_text(text)
            };
            cameras.push(Device {
                id: text(&MF_DEVSOURCE_ATTRIBUTE_SOURCE_TYPE_VIDCAP_SYMBOLIC_LINK)?,
                name: text(&MF_DEVSOURCE_ATTRIBUTE_FRIENDLY_NAME)?,
            });
        }
        CoTaskMemFree(Some(list.cast()));
        Ok(cameras)
    }
}

/// What Media Foundation needs to know that we speak of cameras.
pub fn camera_attributes() -> Result<IMFAttributes> {
    unsafe {
        let mut attributes = None;
        MFCreateAttributes(&mut attributes, 2)?;
        let attributes: IMFAttributes = attributes.unwrap();
        attributes.SetGUID(
            &MF_DEVSOURCE_ATTRIBUTE_SOURCE_TYPE,
            &MF_DEVSOURCE_ATTRIBUTE_SOURCE_TYPE_VIDCAP_GUID,
        )?;
        Ok(attributes)
    }
}

/// Copies a text that Windows allocated.
unsafe fn take_text(text: PWSTR) -> Result<String> {
    unsafe {
        let copy = text.to_string();
        CoTaskMemFree(Some(text.0.cast()));
        Ok(copy?)
    }
}
