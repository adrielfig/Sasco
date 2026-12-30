//! The big play button in the middle of the video. It shows while the video is paused, and grows and
//! fades away when it plays.

use std::cell::Cell;

use windows::Win32::Foundation::{COLORREF, HWND, POINT, RECT, SIZE};
use windows::Win32::Graphics::Direct2D::Common::{
    D2D1_ALPHA_MODE_PREMULTIPLIED, D2D1_COLOR_F, D2D1_FIGURE_BEGIN_FILLED, D2D1_FIGURE_END_CLOSED,
    D2D1_PIXEL_FORMAT,
};
use windows::Win32::Graphics::Direct2D::*;
use windows::Win32::Graphics::Dxgi::Common::DXGI_FORMAT_B8G8R8A8_UNORM;
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::Result;
use windows_numerics::Vector2;

const STEPS: u32 = 18;
const STEP_MILLISECONDS: u32 = 15;
const TIMER: usize = 1;

thread_local! {
    /// From 0, when it shows, to `STEPS`, when it is gone.
    static FADE: Cell<u32> = const { Cell::new(STEPS) };
}

pub fn set_playing(button: HWND, playing: bool) {
    let fade = FADE.get();
    if playing && fade == 0 {
        unsafe { SetTimer(Some(button), TIMER, STEP_MILLISECONDS, None) };
    } else if !playing && fade > 0 {
        let _ = unsafe { KillTimer(Some(button), TIMER) };
        FADE.set(0);
        draw(button);
    }
}

/// The time of the next step has come.
pub fn fade(button: HWND) {
    FADE.set((FADE.get() + 1).min(STEPS));
    if FADE.get() == STEPS {
        let _ = unsafe { KillTimer(Some(button), TIMER) };
    }
    draw(button);
}

/// The clicks go through what is transparent, and so through all of it when it is gone.
pub fn draw(button: HWND) {
    let _ = unsafe { try_draw(button) };
}

unsafe fn try_draw(button: HWND) -> Result<()> {
    unsafe {
        let mut area = RECT::default();
        GetClientRect(button, &mut area)?;
        if area.right == 0 {
            return Ok(());
        }
        let format = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: area.right,
                biHeight: -area.bottom,
                biPlanes: 1,
                biBitCount: 32,
                ..Default::default()
            },
            ..Default::default()
        };
        let dc = CreateCompatibleDC(None);
        let bitmap =
            CreateDIBSection(None, &format, DIB_RGB_COLORS, &mut std::ptr::null_mut(), None, 0)?;
        let old = SelectObject(dc, bitmap.into());
        let drawn = draw_circle(dc, &area).and_then(|()| {
            let blend = BLENDFUNCTION {
                BlendOp: AC_SRC_OVER as u8,
                SourceConstantAlpha: 255,
                AlphaFormat: AC_SRC_ALPHA as u8,
                ..Default::default()
            };
            UpdateLayeredWindow(
                button,
                None,
                None,
                Some(&SIZE { cx: area.right, cy: area.bottom }),
                Some(dc),
                Some(&POINT::default()),
                COLORREF(0),
                Some(&blend),
                ULW_ALPHA,
            )
        });
        SelectObject(dc, old);
        let _ = DeleteObject(bitmap.into());
        let _ = DeleteDC(dc);
        drawn
    }
}

unsafe fn draw_circle(dc: HDC, area: &RECT) -> Result<()> {
    unsafe {
        let factory: ID2D1Factory = D2D1CreateFactory(D2D1_FACTORY_TYPE_SINGLE_THREADED, None)?;
        let target = factory.CreateDCRenderTarget(&D2D1_RENDER_TARGET_PROPERTIES {
            pixelFormat: D2D1_PIXEL_FORMAT {
                format: DXGI_FORMAT_B8G8R8A8_UNORM,
                alphaMode: D2D1_ALPHA_MODE_PREMULTIPLIED,
            },
            dpiX: 96.0,
            dpiY: 96.0,
            ..Default::default()
        })?;
        let faded = FADE.get() as f32 / STEPS as f32;
        let center = area.right as f32 / 2.0;
        let radius = center * (0.6 + 0.4 * faded);
        let color = |r, g, b, a: f32| D2D1_COLOR_F { r, g, b, a: a * (1.0 - faded) };
        let red = target.CreateSolidColorBrush(&color(0.85, 0.27, 0.23, 0.9), None)?;
        let white = target.CreateSolidColorBrush(&color(1.0, 1.0, 1.0, 1.0), None)?;

        let triangle = factory.CreatePathGeometry()?;
        let point = |x: f32, y: f32| Vector2::new(center + radius * x, center + radius * y);
        let lines = triangle.Open()?;
        lines.BeginFigure(point(-0.25, -0.42), D2D1_FIGURE_BEGIN_FILLED);
        lines.AddLine(point(0.46, 0.0));
        lines.AddLine(point(-0.25, 0.42));
        lines.EndFigure(D2D1_FIGURE_END_CLOSED);
        lines.Close()?;

        target.BindDC(dc, area)?;
        target.BeginDraw();
        target.Clear(None);
        let circle = D2D1_ELLIPSE { point: point(0.0, 0.0), radiusX: radius, radiusY: radius };
        target.FillEllipse(&circle, &red);
        target.FillGeometry(&triangle, &white, None);
        target.EndDraw(None, None)
    }
}
