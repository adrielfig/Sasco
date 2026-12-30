//! Turns the captured screen into the NV12 images that the encoder takes, in the graphics card.

use std::mem::ManuallyDrop;

use anyhow::{Context, Result};
use windows::Graphics::DirectX::Direct3D11::IDirect3DDevice;
use windows::Win32::Foundation::HMODULE;
use windows::Win32::Graphics::Direct3D::D3D_DRIVER_TYPE_HARDWARE;
use windows::Win32::Graphics::Direct3D11::*;
use windows::Win32::Graphics::Dxgi::Common::{
    DXGI_COLOR_SPACE_RGB_FULL_G22_NONE_P709, DXGI_COLOR_SPACE_YCBCR_STUDIO_G22_LEFT_P709,
    DXGI_FORMAT_NV12, DXGI_RATIONAL, DXGI_SAMPLE_DESC,
};
use windows::Win32::Graphics::Dxgi::IDXGIDevice;
use windows::Win32::System::WinRT::Direct3D11::CreateDirect3D11DeviceFromDXGIDevice;
use windows::core::Interface;

const MAX_HEIGHT: u32 = 1080;

pub fn create_device() -> Result<(ID3D11Device, IDirect3DDevice)> {
    unsafe {
        let mut device = None;
        D3D11CreateDevice(
            None,
            D3D_DRIVER_TYPE_HARDWARE,
            HMODULE::default(),
            D3D11_CREATE_DEVICE_BGRA_SUPPORT | D3D11_CREATE_DEVICE_VIDEO_SUPPORT,
            None,
            D3D11_SDK_VERSION,
            Some(&mut device),
            None,
            None,
        )?;
        let device: ID3D11Device = device.context("no graphics card")?;
        let windows_device = CreateDirect3D11DeviceFromDXGIDevice(&device.cast::<IDXGIDevice>()?)?;
        Ok((device, windows_device.cast()?))
    }
}

pub struct Converter {
    /// Of the result.
    pub width: u32,
    pub height: u32,
    context: ID3D11DeviceContext,
    video_device: ID3D11VideoDevice,
    video_context: ID3D11VideoContext1,
    enumerator: ID3D11VideoProcessorEnumerator,
    processor: ID3D11VideoProcessor,
    output: ID3D11Texture2D,
    output_view: ID3D11VideoProcessorOutputView,
    /// A copy that the processor can read.
    readable: ID3D11Texture2D,
}

impl Converter {
    pub fn new(device: &ID3D11Device, from_width: u32, from_height: u32) -> Result<Converter> {
        let scale = (MAX_HEIGHT as f64 / from_height as f64).min(1.0);
        // H.264 only has even sizes.
        let fit = |size: u32| ((size as f64 * scale) as u32 & !1).max(64);
        let (width, height) = (fit(from_width), fit(from_height));

        unsafe {
            let context = device.GetImmediateContext()?;
            let video_device: ID3D11VideoDevice = device.cast()?;
            let video_context: ID3D11VideoContext1 = context.cast()?;
            let rate = DXGI_RATIONAL { Numerator: 30, Denominator: 1 };
            let enumerator = video_device.CreateVideoProcessorEnumerator(
                &D3D11_VIDEO_PROCESSOR_CONTENT_DESC {
                    InputFrameFormat: D3D11_VIDEO_FRAME_FORMAT_PROGRESSIVE,
                    InputFrameRate: rate,
                    InputWidth: from_width,
                    InputHeight: from_height,
                    OutputFrameRate: rate,
                    OutputWidth: width,
                    OutputHeight: height,
                    Usage: D3D11_VIDEO_USAGE_OPTIMAL_SPEED,
                },
            )?;
            let processor = video_device.CreateVideoProcessor(&enumerator, 0)?;
            let screen_colors = DXGI_COLOR_SPACE_RGB_FULL_G22_NONE_P709;
            let video_colors = DXGI_COLOR_SPACE_YCBCR_STUDIO_G22_LEFT_P709;
            video_context.VideoProcessorSetStreamColorSpace1(&processor, 0, screen_colors);
            video_context.VideoProcessorSetOutputColorSpace1(&processor, video_colors);
            // Otherwise some cards "improve" the picture.
            video_context.VideoProcessorSetStreamAutoProcessingMode(&processor, 0, false);

            let mut desc = D3D11_TEXTURE2D_DESC {
                Width: width,
                Height: height,
                MipLevels: 1,
                ArraySize: 1,
                Format: DXGI_FORMAT_NV12,
                SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
                Usage: D3D11_USAGE_DEFAULT,
                BindFlags: D3D11_BIND_RENDER_TARGET.0 as u32,
                ..Default::default()
            };
            let (mut output, mut readable, mut output_view) = (None, None, None);
            device.CreateTexture2D(&desc, None, Some(&mut output))?;
            desc.Usage = D3D11_USAGE_STAGING;
            desc.BindFlags = 0;
            desc.CPUAccessFlags = D3D11_CPU_ACCESS_READ.0 as u32;
            device.CreateTexture2D(&desc, None, Some(&mut readable))?;
            let output: ID3D11Texture2D = output.context("no texture")?;
            video_device.CreateVideoProcessorOutputView(
                &output,
                &enumerator,
                &D3D11_VIDEO_PROCESSOR_OUTPUT_VIEW_DESC {
                    ViewDimension: D3D11_VPOV_DIMENSION_TEXTURE2D,
                    ..Default::default()
                },
                Some(&mut output_view),
            )?;
            Ok(Converter {
                width,
                height,
                context,
                video_device,
                video_context,
                enumerator,
                processor,
                output,
                output_view: output_view.context("no output")?,
                readable: readable.context("no texture")?,
            })
        }
    }

    pub fn convert(&self, picture: &ID3D11Texture2D, image: &mut Vec<u8>) -> Result<()> {
        unsafe {
            let mut input_view = None;
            self.video_device.CreateVideoProcessorInputView(
                picture,
                &self.enumerator,
                &D3D11_VIDEO_PROCESSOR_INPUT_VIEW_DESC {
                    ViewDimension: D3D11_VPIV_DIMENSION_TEXTURE2D,
                    ..Default::default()
                },
                Some(&mut input_view),
            )?;
            let mut stream = D3D11_VIDEO_PROCESSOR_STREAM {
                Enable: true.into(),
                pInputSurface: ManuallyDrop::new(input_view),
                ..Default::default()
            };
            let result = self.video_context.VideoProcessorBlt(
                &self.processor,
                &self.output_view,
                0,
                std::slice::from_ref(&stream),
            );
            ManuallyDrop::drop(&mut stream.pInputSurface);
            result?;

            self.context.CopyResource(&self.readable, &self.output);
            let mut mapped = D3D11_MAPPED_SUBRESOURCE::default();
            self.context.Map(&self.readable, 0, D3D11_MAP_READ, 0, Some(&mut mapped))?;
            let (width, height) = (self.width as usize, self.height as usize);
            image.clear();
            for row in 0..height * 3 / 2 {
                let line = mapped.pData.cast::<u8>().add(row * mapped.RowPitch as usize);
                image.extend_from_slice(std::slice::from_raw_parts(line, width));
            }
            self.context.Unmap(&self.readable, 0);
            Ok(())
        }
    }
}
