//! The controls of Windows (buttons, text fields, sliders and labels), in the colors of Sasco.

use std::mem::ManuallyDrop;

use windows::Win32::Foundation::{COLORREF, HWND, LPARAM, LRESULT, RECT, WPARAM};
use windows::Win32::Graphics::Direct2D::Common::{
    D2D_RECT_F, D2D_SIZE_F, D2D1_ALPHA_MODE_IGNORE, D2D1_COLOR_F, D2D1_FIGURE_BEGIN_FILLED,
    D2D1_FIGURE_BEGIN_HOLLOW, D2D1_FIGURE_END_CLOSED, D2D1_FIGURE_END_OPEN, D2D1_PIXEL_FORMAT,
};
use windows::Win32::Graphics::Direct2D::*;
use windows::Win32::Graphics::Dxgi::Common::DXGI_FORMAT_B8G8R8A8_UNORM;
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::Controls::RichEdit::*;
use windows::Win32::UI::Controls::*;
use windows::Win32::UI::HiDpi::GetDpiForWindow;
use windows::Win32::UI::Input::KeyboardAndMouse::{TME_LEAVE, TRACKMOUSEEVENT, TrackMouseEvent};
use windows::Win32::UI::Shell::{DefSubclassProc, SetWindowSubclass};
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::{HSTRING, PCWSTR, w};
use windows_numerics::Vector2;

use crate::texts::t;

pub const HOUSE: COLORREF = color(0x17, 0x0c, 0x0e);
pub const SEAT: COLORREF = color(0x24, 0x13, 0x17);
const SEAT_LIT: COLORREF = color(0x33, 0x1d, 0x22);
const EDGE: COLORREF = color(0x44, 0x27, 0x2c);
pub const TEXT: COLORREF = color(0xf4, 0xe8, 0xdf);
pub const QUIET: COLORREF = color(0xbb, 0xa3, 0x9a);
pub const RED: COLORREF = color(0xd8, 0x44, 0x3a);
const RED_LIT: COLORREF = color(0xe5, 0x5a, 0x50);
pub const LAMP: COLORREF = color(0xff, 0xcf, 0x8f);

const fn color(red: u8, green: u8, blue: u8) -> COLORREF {
    COLORREF(red as u32 | (green as u32) << 8 | (blue as u32) << 16)
}

#[derive(Clone, Copy, PartialEq)]
pub enum Look {
    Normal,
    /// The main action.
    Primary,
    /// Just the text, without a border.
    Plain,
    Play,
    Pause,
    Back10,
    Forward10,
    FullScreen,
    Settings,
    // Of the title bar
    Minimize,
    Maximize,
    Restore,
    Close,
}

/// In the order of [`Look`].
const LOOKS: [Look; 13] = [
    Look::Normal,
    Look::Primary,
    Look::Plain,
    Look::Play,
    Look::Pause,
    Look::Back10,
    Look::Forward10,
    Look::FullScreen,
    Look::Settings,
    Look::Minimize,
    Look::Maximize,
    Look::Restore,
    Look::Close,
];

impl Look {
    /// The drawing of the button in the font of icons of Windows.
    fn icon(self) -> Option<u16> {
        match self {
            Look::Settings => Some(0xe713),
            Look::Minimize => Some(0xe921),
            Look::Maximize => Some(0xe922),
            Look::Restore => Some(0xe923),
            Look::Close => Some(0xe8bb),
            _ => None,
        }
    }

    fn in_title_bar(self) -> bool {
        matches!(self, Look::Minimize | Look::Maximize | Look::Restore | Look::Close)
    }
}

// From winuser.h and commctrl.h
/// The place of the original volume in a slider.
pub const VOLUME_STEPS: f64 = 100.0;

const SS_NOPREFIX: u32 = 0x80;
const TBM_GETPOS: u32 = WM_USER;

// Creation. Buttons keep their look, and labels their color, in GWLP_USERDATA.

fn child(parent: HWND, class: PCWSTR, style: u32, id: u16) -> HWND {
    let style = WINDOW_STYLE(style) | WS_CHILD | WS_CLIPSIBLINGS;
    let menu = HMENU(id as usize as _);
    unsafe {
        let instance = GetModuleHandleW(None).unwrap();
        let (class, at) = (class, WINDOW_EX_STYLE(0));
        CreateWindowExW(
            at,
            class,
            None,
            style,
            0,
            0,
            0,
            0,
            Some(parent),
            Some(menu),
            Some(instance.into()),
            None,
        )
        .unwrap()
    }
}

pub fn label(parent: HWND, color: COLORREF) -> HWND {
    let label = child(parent, w!("STATIC"), SS_NOPREFIX, 0);
    set_label_color(label, color);
    label
}

pub fn set_label_color(label: HWND, color: COLORREF) {
    unsafe {
        if SetWindowLongPtrW(label, GWLP_USERDATA, color.0 as isize) != color.0 as isize {
            let _ = InvalidateRect(Some(label), None, true);
        }
    }
}

pub fn button(parent: HWND, id: u16, look: Look) -> HWND {
    let button = child(parent, w!("BUTTON"), BS_OWNERDRAW as u32 | WS_TABSTOP.0, id);
    set_look(button, look);
    let _ = unsafe { SetWindowSubclass(button, Some(watch_mouse), 0, 0) };
    button
}

/// One of those in the corner of the window, which the Tab key skips.
pub fn title_bar_button(parent: HWND, id: u16, look: Look) -> HWND {
    let button = button(parent, id, look);
    unsafe {
        let style = GetWindowLongW(button, GWL_STYLE) as u32 & !WS_TABSTOP.0;
        SetWindowLongW(button, GWL_STYLE, style as i32);
    }
    button
}

pub fn set_look(button: HWND, look: Look) {
    unsafe {
        if SetWindowLongPtrW(button, GWLP_USERDATA, look as isize) != look as isize {
            let _ = InvalidateRect(Some(button), None, false);
        }
    }
}

pub fn edit(parent: HWND, id: u16, limit: usize, extra_style: i32) -> HWND {
    let style = (ES_AUTOHSCROLL | extra_style) as u32 | WS_TABSTOP.0;
    let edit = child(parent, w!("EDIT"), style, id);
    send(edit, EM_LIMITTEXT, limit, 0);
    edit
}

pub fn slider(parent: HWND, id: u16) -> HWND {
    let style = TBS_NOTICKS | TBS_FIXEDLENGTH;
    let slider = child(parent, TRACKBAR_CLASSW, style | WS_TABSTOP.0, id);
    let _ = unsafe { SetWindowSubclass(slider, Some(jump_to_click), 0, 0) };
    slider
}

/// It goes up to twice the original volume.
pub fn volume_slider(parent: HWND, id: u16) -> HWND {
    let slider = slider(parent, id);
    send(slider, TBM_SETRANGEMAX, 0, VOLUME_STEPS as isize * 2);
    send(slider, TBM_SETLINESIZE, 0, 10);
    // For `draw_slider`.
    unsafe { SetWindowLongPtrW(slider, GWLP_USERDATA, VOLUME_STEPS as isize) };
    slider
}

pub fn combo_box(parent: HWND, id: u16) -> HWND {
    let box_ = child(parent, w!("COMBOBOX"), CBS_DROPDOWNLIST as u32 | WS_TABSTOP.0, id);
    let _ = unsafe { SetWindowTheme(box_, w!("DarkMode_CFD"), None) };
    box_
}

pub fn progress_bar(parent: HWND) -> HWND {
    let bar = child(parent, PROGRESS_CLASSW, PBS_SMOOTH, 0);
    unsafe {
        // Without its theme, the bar takes the colors given here.
        let _ = SetWindowTheme(bar, w!(""), w!(""));
    }
    send(bar, PBM_SETBARCOLOR, 0, RED.0 as isize);
    send(bar, PBM_SETBKCOLOR, 0, SEAT.0 as isize);
    bar
}

/// Needs `Msftedit.dll` loaded.
pub fn chat(parent: HWND) -> HWND {
    let style = (ES_MULTILINE | ES_READONLY) as u32 | WS_VSCROLL.0;
    let chat = child(parent, MSFTEDIT_CLASS, style, 0);
    let _ = unsafe { SetWindowTheme(chat, w!("DarkMode_Explorer"), None) };
    send(chat, EM_SETBKGNDCOLOR, 0, HOUSE.0 as isize);
    chat
}

// Use

pub fn send(control: HWND, message: u32, wparam: usize, lparam: isize) -> isize {
    unsafe { SendMessageW(control, message, Some(WPARAM(wparam)), Some(LPARAM(lparam))).0 }
}

pub fn text(control: HWND) -> String {
    unsafe {
        let mut buffer = vec![0; GetWindowTextLengthW(control) as usize + 1];
        let size = GetWindowTextW(control, &mut buffer);
        String::from_utf16_lossy(&buffer[..size as usize])
    }
}

pub fn set_text(control: HWND, new: &str) {
    if text(control) == new {
        return;
    }
    unsafe {
        let _ = SetWindowTextW(control, &HSTRING::from(new));
        let _ = InvalidateRect(Some(control), None, true);
    }
}

pub fn slider_position(slider: HWND) -> f64 {
    send(slider, TBM_GETPOS, 0, 0) as f64
}

pub fn set_slider(slider: HWND, position: f64) {
    if slider_position(slider) != position.floor() {
        send(slider, TBM_SETPOS, 1, position as isize);
        redraw(slider);
    }
}

/// By itself, a slider only draws again the part around its button.
pub fn redraw(slider: HWND) {
    let _ = unsafe { InvalidateRect(Some(slider), None, false) };
}

/// The text that an empty field shows.
pub fn set_hint(edit: HWND, hint: &str) {
    send(edit, EM_SETCUEBANNER, 1, HSTRING::from(hint).as_ptr() as isize);
}

pub fn is_visible(control: HWND) -> bool {
    unsafe { GetWindowLongW(control, GWL_STYLE) as u32 & WS_VISIBLE.0 != 0 }
}

pub fn show(control: HWND, visible: bool) {
    if is_visible(control) != visible {
        let _ = unsafe { ShowWindow(control, if visible { SW_SHOWNA } else { SW_HIDE }) };
    }
}

pub fn place(control: HWND, x: i32, y: i32, width: i32, height: i32) {
    unsafe {
        let flags = SWP_NOZORDER | SWP_NOACTIVATE;
        let _ = SetWindowPos(control, None, x, y, width.max(0), height.max(0), flags);
    }
}

/// Puts a text field in the middle of the frame that [`frame_edits`] draws around it.
pub fn place_edit(edit: HWND, x: i32, y: i32, width: i32, height: i32) {
    let (_, line) = measure(edit, "X");
    let padding = edit_padding(edit);
    place(edit, x + padding, y + (height - line) / 2, width - padding * 2, line);
}

fn edit_padding(edit: HWND) -> i32 {
    unsafe { GetDpiForWindow(edit) as i32 * 12 / 96 }
}

/// The size of a text in the font of the control.
pub fn measure(control: HWND, text: &str) -> (i32, i32) {
    unsafe {
        let dc = GetDC(Some(control));
        let old = SelectObject(dc, HGDIOBJ(send(control, WM_GETFONT, 0, 0) as _));
        let mut size = Default::default();
        let _ = GetTextExtentPoint32W(dc, &HSTRING::from(text), &mut size);
        SelectObject(dc, old);
        ReleaseDC(Some(control), dc);
        (size.cx, size.cy)
    }
}

/// The height of a text that takes several lines in this width.
pub fn text_height(label: HWND, width: i32) -> i32 {
    let mut text: Vec<u16> = text(label).encode_utf16().collect();
    if text.is_empty() {
        return 0; // `DrawTextW` would read an address that does not exist
    }
    unsafe {
        let dc = GetDC(Some(label));
        let old = SelectObject(dc, HGDIOBJ(send(label, WM_GETFONT, 0, 0) as _));
        let mut area = RECT { right: width, ..Default::default() };
        DrawTextW(dc, &mut text, &mut area, DT_CALCRECT | DT_WORDBREAK | DT_NOPREFIX);
        SelectObject(dc, old);
        ReleaseDC(Some(label), dc);
        area.bottom
    }
}

pub fn set_font(control: HWND, font: HFONT) {
    send(control, WM_SETFONT, font.0 as usize, 1);
}

/// Windows would mix two fonts in Chinese and Japanese texts, so each language names its own.
pub fn create_font(points: i32, weight: FONT_WEIGHT, dpi: u32) -> HFONT {
    create_font_named(t("font"), points, weight, dpi)
}

fn create_font_named(name: &str, points: i32, weight: FONT_WEIGHT, dpi: u32) -> HFONT {
    unsafe {
        CreateFontW(
            -(points * dpi as i32 / 72),
            0,
            0,
            0,
            weight.0 as i32,
            0,
            0,
            0,
            DEFAULT_CHARSET,
            OUT_DEFAULT_PRECIS,
            CLIP_DEFAULT_PRECIS,
            CLEARTYPE_QUALITY,
            DEFAULT_PITCH.0 as u32,
            &HSTRING::from(name),
        )
    }
}

/// Writes a line at the end of the chat, with the first part in bold.
pub fn add_chat_line(chat: HWND, author: &str, message: &str) {
    let line_break = if send(chat, WM_GETTEXTLENGTH, 0, 0) > 0 { "\r\n" } else { "" };
    if author.is_empty() {
        add_chat_text(chat, &format!("{line_break}{message}"), QUIET, false);
    } else {
        add_chat_text(chat, &format!("{line_break}{author}  "), LAMP, true);
        add_chat_text(chat, message, TEXT, false);
    }
    send(chat, WM_VSCROLL, SB_BOTTOM.0 as usize, 0);
}

fn add_chat_text(chat: HWND, text: &str, color: COLORREF, bold: bool) {
    let mut format = CHARFORMAT2W::default();
    format.Base.cbSize = size_of::<CHARFORMAT2W>() as u32;
    format.Base.dwMask = CFM_COLOR | CFM_BOLD;
    format.Base.dwEffects = if bold { CFE_BOLD } else { CFE_EFFECTS(0) };
    format.Base.crTextColor = color;
    send(chat, EM_SETSEL, usize::MAX >> 1, -1);
    send(chat, EM_SETCHARFORMAT, SCF_SELECTION as usize, (&raw const format) as isize);
    send(chat, EM_REPLACESEL, 0, HSTRING::from(text).as_ptr() as isize);
}

// Drawing

thread_local! {
    // It is never released: that would happen as the program ends, when Direct2D is already gone,
    // and Windows would record a crash.
    static PAINTER: ManuallyDrop<ID2D1DCRenderTarget> = unsafe {
        let factory: ID2D1Factory =
            D2D1CreateFactory(D2D1_FACTORY_TYPE_SINGLE_THREADED, None).unwrap();
        let target = factory.CreateDCRenderTarget(&D2D1_RENDER_TARGET_PROPERTIES {
            pixelFormat: D2D1_PIXEL_FORMAT {
                format: DXGI_FORMAT_B8G8R8A8_UNORM,
                alphaMode: D2D1_ALPHA_MODE_IGNORE,
            },
            // At 96 dots per inch, the units of Direct2D are pixels.
            dpiX: 96.0,
            dpiY: 96.0,
            ..Default::default()
        });
        ManuallyDrop::new(target.unwrap())
    };
    pub static BACKGROUND: HBRUSH = unsafe { CreateSolidBrush(HOUSE) };
    pub static FIELD: HBRUSH = unsafe { CreateSolidBrush(SEAT) };
}

struct Box {
    left: f32,
    top: f32,
    right: f32,
    bottom: f32,
    radius: f32,
    fill: Option<COLORREF>,
    border: Option<COLORREF>,
}

fn solid(color: COLORREF) -> D2D1_COLOR_F {
    let part = |shift: u32| (color.0 >> shift & 0xff) as f32 / 255.0;
    D2D1_COLOR_F { r: part(0), g: part(8), b: part(16), a: 1.0 }
}

/// Draws smooth boxes, which GDI does not do.
fn draw_boxes(dc: HDC, area: &RECT, background: Option<COLORREF>, boxes: &[Box]) {
    PAINTER.with(|target| unsafe {
        if target.BindDC(dc, area).is_err() {
            return;
        }
        target.BeginDraw();
        if let Some(color) = background {
            target.Clear(Some(&solid(color)));
        }
        for shape in boxes {
            let rounded = D2D1_ROUNDED_RECT {
                rect: D2D_RECT_F {
                    left: shape.left,
                    top: shape.top,
                    right: shape.right,
                    bottom: shape.bottom,
                },
                radiusX: shape.radius,
                radiusY: shape.radius,
            };
            if let Some(brush) =
                shape.fill.and_then(|c| target.CreateSolidColorBrush(&solid(c), None).ok())
            {
                target.FillRoundedRectangle(&rounded, &brush);
            }
            if let Some(brush) =
                shape.border.and_then(|c| target.CreateSolidColorBrush(&solid(c), None).ok())
            {
                target.DrawRoundedRectangle(&rounded, &brush, 1.0, None);
            }
        }
        let _ = target.EndDraw(None, None);
    });
}

fn look_of(button: HWND) -> Look {
    let look = unsafe { GetWindowLongPtrW(button, GWLP_USERDATA) };
    LOOKS[look as usize]
}

const HOVER: PCWSTR = w!("SascoHover");

pub fn draw_button(item: &DRAWITEMSTRUCT) {
    let has = |state: ODS_FLAGS| item.itemState.0 & state.0 != 0;
    let button = item.hwndItem;
    let look = look_of(button);
    let is = |other: Look| look == other;
    let lit = unsafe { !GetPropW(button, HOVER).is_invalid() } || has(ODS_SELECTED);
    let scale = unsafe { GetDpiForWindow(button) } as f32 / 96.0;
    let (width, height) = (item.rcItem.right as f32, item.rcItem.bottom as f32);

    let (fill, border) = if is(Look::Primary) {
        (Some(if lit { RED_LIT } else { RED }), None)
    } else if is(Look::Normal) || is(Look::Settings) {
        (Some(if lit { SEAT_LIT } else { SEAT }), Some(EDGE))
    } else if is(Look::Close) {
        (lit.then_some(RED), None)
    } else if look.in_title_bar() {
        (lit.then_some(SEAT_LIT), None)
    } else {
        (lit.then_some(SEAT), None)
    };
    let focused = has(ODS_FOCUS) && !has(ODS_NOFOCUSRECT);
    let (margin, radius) = if look.in_title_bar() { (0.0, 0.0) } else { (0.5, 8.0 * scale) };
    let mut boxes = vec![Box {
        left: margin,
        top: margin,
        right: width - margin,
        bottom: height - margin,
        radius,
        fill,
        border: if focused { Some(LAMP) } else { border },
    }];
    let (x, y) = (width / 2.0, height / 2.0);
    let mut bar = |left: f32, top: f32, right: f32, bottom: f32| {
        boxes.push(Box {
            left: x + left * scale,
            top: y + top * scale,
            right: x + right * scale,
            bottom: y + bottom * scale,
            radius: 1.0 * scale,
            fill: Some(TEXT),
            border: None,
        });
    };
    if is(Look::Pause) {
        bar(-6.0, -8.0, -2.0, 8.0);
        bar(2.0, -8.0, 6.0, 8.0);
    } else if is(Look::FullScreen) {
        for (side_x, side_y) in [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
            let line = |a: f32, b: f32| (a.min(b), a.max(b));
            let (left, right) = line(side_x * 8.0, side_x * 3.0);
            let (top, bottom) = line(side_y * 7.0, side_y * 5.0);
            bar(left, top, right, bottom);
            let (left, right) = line(side_x * 8.0, side_x * 6.0);
            let (top, bottom) = line(side_y * 7.0, side_y * 2.0);
            bar(left, top, right, bottom);
        }
    }
    draw_boxes(item.hDC, &item.rcItem, Some(HOUSE), &boxes);

    unsafe {
        SetBkMode(item.hDC, TRANSPARENT);
        let disabled = has(ODS_DISABLED) || is(Look::Plain);
        SetTextColor(item.hDC, if disabled { QUIET } else { TEXT });
        if let Some(icon) = look.icon() {
            let points = if is(Look::Settings) { 11 } else { 8 };
            let dpi = GetDpiForWindow(button);
            let font = create_font_named("Segoe MDL2 Assets", points, FW_NORMAL, dpi);
            let old = SelectObject(item.hDC, font.into());
            let mut area = item.rcItem;
            DrawTextW(item.hDC, &mut [icon], &mut area, DT_CENTER | DT_VCENTER | DT_SINGLELINE);
            SelectObject(item.hDC, old);
            let _ = DeleteObject(font.into());
        } else if is(Look::Play) {
            let point = |dx: f32, dy: f32| windows::Win32::Foundation::POINT {
                x: (x + dx * scale) as i32,
                y: (y + dy * scale) as i32,
            };
            let old_brush = SelectObject(item.hDC, GetStockObject(DC_BRUSH));
            let old_pen = SelectObject(item.hDC, GetStockObject(NULL_PEN));
            SetDCBrushColor(item.hDC, TEXT);
            let _ = Polygon(item.hDC, &[point(-5.0, -8.0), point(8.0, 0.0), point(-5.0, 8.0)]);
            SelectObject(item.hDC, old_brush);
            SelectObject(item.hDC, old_pen);
        } else if is(Look::Back10) || is(Look::Forward10) {
            draw_round_arrow(item.hDC, &item.rcItem, scale, is(Look::Back10));
            let font = create_font_named("Segoe UI", 7, FW_BOLD, GetDpiForWindow(button));
            let old = SelectObject(item.hDC, font.into());
            let mut area = item.rcItem;
            area.top += (4.0 * scale) as i32;
            let flags = DT_CENTER | DT_VCENTER | DT_SINGLELINE;
            DrawTextW(item.hDC, &mut [b'1' as u16, b'0' as u16], &mut area, flags);
            SelectObject(item.hDC, old);
            let _ = DeleteObject(font.into());
        } else if !is(Look::Pause) && !is(Look::FullScreen) {
            let mut area = item.rcItem;
            let mut text: Vec<u16> = text(button).encode_utf16().chain([0]).collect();
            let flags = DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX | DT_END_ELLIPSIS;
            let end = text.len() - 1;
            DrawTextW(item.hDC, &mut text[..end], &mut area, flags);
        }
    }
}

/// Almost a circle, with an arrow at the top that points to the side of the skip.
fn draw_round_arrow(dc: HDC, area: &RECT, scale: f32, back: bool) {
    let side = if back { scale } else { -scale };
    let (x, y) = (area.right as f32 / 2.0, area.bottom as f32 / 2.0 + 2.0 * scale);
    let point = |dx: f32, dy: f32| Vector2::new(x + dx * side, y + dy * scale);
    let radius = 9.5;
    let draw = |target: &ID2D1DCRenderTarget| unsafe {
        let shape = target.GetFactory()?.CreatePathGeometry()?;
        let lines = shape.Open()?;
        lines.BeginFigure(point(0.0, -radius), D2D1_FIGURE_BEGIN_HOLLOW);
        lines.AddArc(&D2D1_ARC_SEGMENT {
            point: point(-radius, 0.0),
            size: D2D_SIZE_F { width: radius * scale, height: radius * scale },
            rotationAngle: 0.0,
            sweepDirection: if back {
                D2D1_SWEEP_DIRECTION_CLOCKWISE
            } else {
                D2D1_SWEEP_DIRECTION_COUNTER_CLOCKWISE
            },
            arcSize: D2D1_ARC_SIZE_LARGE,
        });
        lines.EndFigure(D2D1_FIGURE_END_OPEN);
        lines.Close()?;

        let head = target.GetFactory()?.CreatePathGeometry()?;
        let lines = head.Open()?;
        lines.BeginFigure(point(0.5, -radius - 4.5), D2D1_FIGURE_BEGIN_FILLED);
        lines.AddLine(point(-5.0, -radius));
        lines.AddLine(point(0.5, -radius + 4.5));
        lines.EndFigure(D2D1_FIGURE_END_CLOSED);
        lines.Close()?;

        target.BindDC(dc, area)?;
        let brush = target.CreateSolidColorBrush(&solid(TEXT), None)?;
        target.BeginDraw();
        target.DrawGeometry(&shape, &brush, 1.8 * scale, None);
        target.FillGeometry(&head, &brush, None);
        target.EndDraw(None, None)
    };
    let _ = PAINTER.with(|target| draw(target));
}

/// Answers the drawing notifications of a slider.
pub fn draw_slider(draw: &NMCUSTOMDRAW) -> u32 {
    if draw.dwDrawStage == CDDS_PREPAINT {
        return CDRF_NOTIFYITEMDRAW;
    }
    let slider = draw.hdr.hwndFrom;
    let scale = unsafe { GetDpiForWindow(slider) } as f32 / 96.0;
    match draw.dwItemSpec as u32 {
        TBCD_CHANNEL => {
            let (mut channel, mut thumb) = (RECT::default(), RECT::default());
            send(slider, TBM_GETCHANNELRECT, 0, (&raw mut channel) as isize);
            send(slider, TBM_GETTHUMBRECT, 0, (&raw mut thumb) as isize);
            let mut area = RECT::default();
            let _ = unsafe { GetClientRect(slider, &mut area) };
            let middle = area.bottom as f32 / 2.0;
            let line = |right: f32, color| Box {
                left: channel.left as f32,
                top: middle - 2.0 * scale,
                right,
                bottom: middle + 2.0 * scale,
                radius: 2.0 * scale,
                fill: Some(color),
                border: None,
            };
            let done = (thumb.left + thumb.right) as f32 / 2.0;
            let mut lines = vec![line(channel.right as f32, EDGE), line(done, RED)];
            // What is louder than the original has another color.
            let original = unsafe { GetWindowLongPtrW(slider, GWLP_USERDATA) } as f64;
            if original > 0.0 && slider_position(slider) > original {
                let middle = (channel.left + channel.right) as f32 / 2.0;
                lines = vec![line(channel.right as f32, EDGE), line(done, LAMP), line(middle, RED)];
            }
            draw_boxes(draw.hdc, &area, Some(HOUSE), &lines);
        }
        TBCD_THUMB => {
            let (width, height) =
                ((draw.rc.right - draw.rc.left) as f32, (draw.rc.bottom - draw.rc.top) as f32);
            let focused = draw.uItemState.contains(CDIS_FOCUS);
            let size = width.min(height) / 2.0;
            // Without a background, which would cover the line of the slider.
            draw_boxes(
                draw.hdc,
                &draw.rc,
                None,
                &[Box {
                    left: width / 2.0 - size,
                    top: height / 2.0 - size,
                    right: width / 2.0 + size,
                    bottom: height / 2.0 + size,
                    radius: size,
                    fill: Some(if focused { LAMP } else { TEXT }),
                    border: None,
                }],
            );
        }
        _ => {}
    }
    CDRF_SKIPDEFAULT
}

pub fn class_name(control: HWND) -> String {
    let mut class = [0; 32];
    let size = unsafe { GetClassNameW(control, &mut class) } as usize;
    String::from_utf16_lossy(&class[..size])
}

/// Draws the frame of each text field that is showing in the window.
pub fn frame_edits(window: HWND, dc: HDC) {
    unsafe {
        let mut control = GetWindow(window, GW_CHILD).unwrap_or_default();
        while !control.is_invalid() {
            if class_name(control) == "Edit" && is_visible(control) {
                let mut area = RECT::default();
                let _ = GetWindowRect(control, &mut area);
                let mut corners = [
                    windows::Win32::Foundation::POINT { x: area.left, y: area.top },
                    windows::Win32::Foundation::POINT { x: area.right, y: area.bottom },
                ];
                MapWindowPoints(None, Some(window), &mut corners);
                let padding = edit_padding(control);
                let inside = 9 * padding / 12;
                let area = RECT {
                    left: corners[0].x - padding,
                    top: corners[0].y - inside,
                    right: corners[1].x + padding,
                    bottom: corners[1].y + inside,
                };
                let shape = Box {
                    left: 0.5,
                    top: 0.5,
                    right: (area.right - area.left) as f32 - 0.5,
                    bottom: (area.bottom - area.top) as f32 - 0.5,
                    radius: 8.0 * padding as f32 / 12.0,
                    fill: Some(SEAT),
                    border: Some(EDGE),
                };
                draw_boxes(dc, &area, Some(HOUSE), &[shape]);
            }
            control = GetWindow(control, GW_HWNDNEXT).unwrap_or_default();
        }
    }
}

/// Lights the button up while the mouse is on it.
unsafe extern "system" fn watch_mouse(
    button: HWND,
    message: u32,
    wparam: WPARAM,
    lparam: LPARAM,
    _: usize,
    _: usize,
) -> LRESULT {
    unsafe {
        if message == WM_MOUSEMOVE && GetPropW(button, HOVER).is_invalid() {
            let _ = SetPropW(button, HOVER, Some(windows::Win32::Foundation::HANDLE(1 as _)));
            let _ = TrackMouseEvent(&mut TRACKMOUSEEVENT {
                cbSize: size_of::<TRACKMOUSEEVENT>() as u32,
                dwFlags: TME_LEAVE,
                hwndTrack: button,
                dwHoverTime: 0,
            });
            let _ = InvalidateRect(Some(button), None, false);
        }
        if message == WM_MOUSELEAVE || message == WM_DESTROY {
            let _ = RemovePropW(button, HOVER);
            let _ = InvalidateRect(Some(button), None, false);
        }
        DefSubclassProc(button, message, wparam, lparam)
    }
}

/// Takes the slider to where the person clicked. By itself, it would only move a step in that direction.
unsafe extern "system" fn jump_to_click(
    slider: HWND,
    message: u32,
    wparam: WPARAM,
    lparam: LPARAM,
    _: usize,
    _: usize,
) -> LRESULT {
    if message == WM_LBUTTONDOWN {
        let (mut channel, mut thumb) = (RECT::default(), RECT::default());
        send(slider, TBM_GETCHANNELRECT, 0, (&raw mut channel) as isize);
        send(slider, TBM_GETTHUMBRECT, 0, (&raw mut thumb) as isize);
        let half = (thumb.right - thumb.left) / 2;
        let (left, right) = (channel.left + half, channel.right - half);
        let x = (lparam.0 & 0xffff) as i16 as i32;
        let part = (x - left) as f64 / (right - left).max(1) as f64;
        let max = send(slider, TBM_GETRANGEMAX, 0, 0) as f64;
        send(slider, TBM_SETPOS, 1, (part.clamp(0.0, 1.0) * max) as isize);
    }
    unsafe { DefSubclassProc(slider, message, wparam, lparam) }
}
