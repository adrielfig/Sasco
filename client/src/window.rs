//! The window: its controls, where each one goes and what the person does in them.
//! What happens in the room is in room.rs.

use std::cell::RefCell;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc;
use std::time::Instant;

use anyhow::Result;
use windows::Win32::Foundation::{COLORREF, HWND, LPARAM, LRESULT, POINT, RECT, WPARAM};
use windows::Win32::Graphics::Dwm::{DWMWA_USE_IMMERSIVE_DARK_MODE, DwmSetWindowAttribute};
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::System::Com::{CLSCTX_INPROC_SERVER, CoCreateInstance, CoTaskMemFree};
use windows::Win32::System::LibraryLoader::{GetModuleHandleW, LoadLibraryW};
use windows::Win32::UI::Controls::*;
use windows::Win32::UI::HiDpi::{GetDpiForWindow, GetSystemMetricsForDpi};
use windows::Win32::UI::Input::KeyboardAndMouse::{
    GetFocus, SetFocus, VIRTUAL_KEY, VK_F11, VK_J, VK_K, VK_LEFT, VK_RIGHT, VK_SPACE,
};
use windows::Win32::UI::Shell::Common::COMDLG_FILTERSPEC;
use windows::Win32::UI::Shell::{FileOpenDialog, IFileOpenDialog, SIGDN_FILESYSPATH};
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::{HSTRING, PCWSTR, w};

use crate::controls::*;
use crate::room::App;
use crate::settings::{self, BUILT_IN_SERVER};
use crate::texts::{self, t, t_with};
use crate::{Events, WM_EVENT, big_play, update};

// Ids of the controls
const LANGUAGE: u16 = 100;
const CODE: u16 = 101;
const ENTER: u16 = 102;
const ROOM_NAME: u16 = 103;
const CREATE: u16 = 104;
const COPY_CODE: u16 = 110;
const CHANGE_VIDEO: u16 = 111;
const LEAVE: u16 = 112;
const YOUTUBE_URL: u16 = 120;
const USE_LINK: u16 = 121;
const CHOOSE_FILE: u16 = 122;
const SHARE_SCREEN: u16 = 123;
const BACK_TO_VIDEO: u16 = 124;
const CHOOSE_ANOTHER: u16 = 125;
const STOP_SHARING: u16 = 126;
const PLAY: u16 = 130;
const SEEK: u16 = 131;
const VOLUME: u16 = 132;
const FULL_SCREEN: u16 = 133;
const BACK_10: u16 = 135;
const FORWARD_10: u16 = 136;
const SHOW_CHAT: u16 = 134;
const MICROPHONE: u16 = 140;
const CAMERA: u16 = 143;
const DEVICES: u16 = 144;
pub const OUTPUT: u16 = 145;
pub const INPUT: u16 = 146;
pub const CAMERA_DEVICE: u16 = 147;
const CHAT_TEXT: u16 = 141;
const SEND: u16 = 142;
const UPDATE: u16 = 150;
const MINIMIZE: u16 = 151;
const MAXIMIZE: u16 = 152;
const CLOSE: u16 = 153;

/// At 96 dots per inch, as every other size here before `s` changes it.
const TITLE_BAR: i32 = 48;

const TIMER_MILLISECONDS: u32 = 200;

static HIDE_CURSOR: AtomicBool = AtomicBool::new(false);

thread_local! {
    static APP: RefCell<Option<App>> = const { RefCell::new(None) };
}

/// Windows calls `window_proc` again while a control is being changed. Those calls find the app
/// busy and are ignored, because they only tell about the change itself.
fn with_app(act: impl FnOnce(&mut App)) {
    APP.with(|app| {
        if let Ok(mut app) = app.try_borrow_mut()
            && let Some(app) = app.as_mut()
        {
            act(app);
        }
    });
}

pub struct Ui {
    // Title bar
    brand: HWND,
    update: HWND,
    minimize: HWND,
    maximize: HWND,
    close: HWND,
    // Entry
    title: HWND,
    language: HWND,
    entry_text: HWND,
    name_label: HWND,
    pub name: HWND,
    code_label: HWND,
    pub code: HWND,
    enter: HWND,
    room_name_label: HWND,
    pub room_name: HWND,
    create: HWND,
    server_label: HWND,
    pub server: HWND,
    pub entry_error: HWND,
    // In the title bar, only in the room
    pub video_title: HWND,
    pub room_code: HWND,
    pub copy_code: HWND,
    change_video: HWND,
    leave: HWND,
    // Where the video goes
    pub big_play: HWND,
    pub video_stage: HWND,
    pub youtube_stage: HWND,
    pub screen_stage: HWND,
    pub note: HWND,
    question: HWND,
    pub picker_error: HWND,
    pub youtube_url: HWND,
    use_link: HWND,
    choose_file: HWND,
    share_screen: HWND,
    back_to_video: HWND,
    pub step: HWND,
    pub progress: HWND,
    choose_another: HWND,
    sharing: HWND,
    stop_sharing: HWND,
    // Under the video
    bar: HWND,
    back_10: HWND,
    pub play: HWND,
    forward_10: HWND,
    pub time: HWND,
    pub seek: HWND,
    pub volume: HWND,
    show_chat: HWND,
    full_screen: HWND,
    // Side
    pub microphone: HWND,
    pub camera: HWND,
    devices: HWND,
    /// Of the microphone or the camera.
    pub device_error: HWND,
    output_label: HWND,
    pub output: HWND,
    input_label: HWND,
    pub input: HWND,
    camera_label: HWND,
    pub camera_device: HWND,
    pub chat: HWND,
    pub chat_text: HWND,
    send: HWND,
}

impl Ui {
    fn new(window: HWND) -> Ui {
        let bar = create_bar(window);
        let ui = Ui {
            brand: label(window, TEXT),
            update: button(window, UPDATE, Look::Primary),
            minimize: title_bar_button(window, MINIMIZE, Look::Minimize),
            maximize: title_bar_button(window, MAXIMIZE, Look::Maximize),
            close: title_bar_button(window, CLOSE, Look::Close),

            title: label(window, TEXT),
            language: combo_box(window, LANGUAGE),
            entry_text: label(window, QUIET),
            name_label: label(window, TEXT),
            name: edit(window, 0, 30, 0),
            code_label: label(window, TEXT),
            code: edit(window, CODE, 20, ES_UPPERCASE),
            enter: button(window, ENTER, Look::Primary),
            room_name_label: label(window, TEXT),
            room_name: edit(window, ROOM_NAME, 60, 0),
            create: button(window, CREATE, Look::Normal),
            server_label: label(window, QUIET),
            server: edit(window, 0, 200, 0),
            entry_error: label(window, LAMP),

            video_title: label(window, QUIET),
            room_code: label(window, LAMP),
            copy_code: button(window, COPY_CODE, Look::Normal),
            change_video: button(window, CHANGE_VIDEO, Look::Normal),
            leave: button(window, LEAVE, Look::Plain),

            big_play: create_big_play(window),
            video_stage: create_stage(window),
            youtube_stage: create_stage(window),
            screen_stage: create_stage(window),
            note: label(window, QUIET),
            question: label(window, TEXT),
            picker_error: label(window, LAMP),
            youtube_url: edit(window, YOUTUBE_URL, 300, 0),
            use_link: button(window, USE_LINK, Look::Primary),
            choose_file: button(window, CHOOSE_FILE, Look::Normal),
            share_screen: button(window, SHARE_SCREEN, Look::Normal),
            back_to_video: button(window, BACK_TO_VIDEO, Look::Plain),
            step: label(window, TEXT),
            progress: progress_bar(window),
            choose_another: button(window, CHOOSE_ANOTHER, Look::Plain),
            sharing: label(window, TEXT),
            stop_sharing: button(window, STOP_SHARING, Look::Primary),

            bar,
            back_10: button(bar, BACK_10, Look::Back10),
            play: button(bar, PLAY, Look::Play),
            forward_10: button(bar, FORWARD_10, Look::Forward10),
            time: label(bar, QUIET),
            seek: slider(bar, SEEK),
            volume: volume_slider(bar, VOLUME),
            show_chat: button(bar, SHOW_CHAT, Look::Normal),
            full_screen: button(bar, FULL_SCREEN, Look::FullScreen),

            microphone: button(window, MICROPHONE, Look::Normal),
            camera: button(window, CAMERA, Look::Normal),
            devices: button(window, DEVICES, Look::Settings),
            device_error: label(window, LAMP),
            output_label: label(window, QUIET),
            output: combo_box(window, OUTPUT),
            input_label: label(window, QUIET),
            input: combo_box(window, INPUT),
            camera_label: label(window, QUIET),
            camera_device: combo_box(window, CAMERA_DEVICE),
            chat: chat(window),
            chat_text: edit(window, CHAT_TEXT, 1000, 0),
            send: button(window, SEND, Look::Normal),
        };
        for name in texts::language_names() {
            send(ui.language, CB_ADDSTRING, 0, HSTRING::from(name).as_ptr() as isize);
        }
        send(ui.language, CB_SETCURSEL, texts::chosen_index(), 0);
        for control in
            [bar, ui.back_10, ui.play, ui.forward_10, ui.time, ui.seek, ui.volume, ui.full_screen]
        {
            show(control, control != bar);
        }
        ui
    }

    fn write_texts(&self) {
        for (control, key) in [
            (self.entry_text, "entry_text"),
            (self.name_label, "your_name"),
            (self.code_label, "room_code"),
            (self.enter, "enter_room"),
            (self.room_name_label, "room_name"),
            (self.create, "create_room"),
            (self.server_label, "server"),
            (self.copy_code, "copy_code"),
            (self.change_video, "change_video"),
            (self.leave, "leave"),
            (self.question, "what_to_watch"),
            (self.use_link, "use_link"),
            (self.choose_file, "choose_file"),
            (self.share_screen, "share_screen"),
            (self.back_to_video, "back_to_video"),
            (self.choose_another, "choose_another"),
            (self.sharing, "you_are_sharing"),
            (self.stop_sharing, "stop_sharing"),
            (self.full_screen, "full_screen"),
            (self.seek, "video_progress"),
            (self.back_10, "back_10"),
            (self.forward_10, "forward_10"),
            (self.volume, "video_volume"),
            (self.microphone, "turn_mic_on"),
            (self.camera, "turn_camera_on"),
            (self.devices, "devices"),
            (self.output_label, "sound_output"),
            (self.input_label, "microphone"),
            (self.camera_label, "camera"),
            (self.send, "send"),
            (self.minimize, "minimize"),
            (self.maximize, "maximize"),
            (self.close, "close"),
        ] {
            set_text(control, t(key));
        }
        set_text(self.title, "Sasco");
        set_text(self.brand, "Sasco");
        set_hint(self.code, "XXXXX-XXXXX");
        set_hint(self.server, "https://…");
        set_hint(self.youtube_url, t("youtube_link"));
        set_hint(self.chat_text, t("message"));
    }

    fn set_fonts(&self, window: HWND) {
        let dpi = unsafe { GetDpiForWindow(window) };
        let normal = create_font(11, FW_NORMAL, dpi);
        let bold = create_font(11, FW_SEMIBOLD, dpi);
        unsafe {
            let _ = EnumChildWindows(Some(window), Some(set_font_of), LPARAM(normal.0 as isize));
        }
        for control in
            [self.enter, self.use_link, self.stop_sharing, self.room_code, self.update, self.brand]
        {
            set_font(control, bold);
        }
        set_font(self.question, create_font(15, FW_SEMIBOLD, dpi));
        set_font(self.title, create_font(38, FW_BOLD, dpi));
    }
}

unsafe extern "system" fn set_font_of(control: HWND, font: LPARAM) -> windows::core::BOOL {
    send(control, WM_SETFONT, font.0 as usize, 1);
    true.into()
}

pub fn run() -> Result<()> {
    unsafe {
        LoadLibraryW(w!("Msftedit.dll"))?;
        InitCommonControlsEx(&INITCOMMONCONTROLSEX {
            dwSize: size_of::<INITCOMMONCONTROLSEX>() as u32,
            dwICC: ICC_BAR_CLASSES | ICC_PROGRESS_CLASS,
        })
        .ok()?;
        let instance = GetModuleHandleW(None)?;
        let class = |name, proc, brush| WNDCLASSW {
            lpszClassName: name,
            lpfnWndProc: Some(proc),
            hInstance: instance.into(),
            hbrBackground: brush,
            hCursor: LoadCursorW(None, IDC_ARROW).unwrap_or_default(),
            hIcon: LoadIconW(Some(instance.into()), PCWSTR(1 as _)).unwrap_or_default(),
            ..Default::default()
        };
        let house = BACKGROUND.with(|brush| *brush);
        let black = HBRUSH(GetStockObject(BLACK_BRUSH).0);
        RegisterClassW(&class(w!("Sasco"), window_proc, HBRUSH::default()));
        RegisterClassW(&class(w!("SascoBar"), bar_proc, house));
        RegisterClassW(&class(w!("SascoStage"), stage_proc, black));
        RegisterClassW(&class(w!("SascoCamera"), camera_proc, black));
        RegisterClassW(&class(w!("SascoBigPlay"), big_play_proc, HBRUSH::default()));

        let settings = settings::load();
        texts::choose(&settings.language);

        let window = CreateWindowExW(
            WINDOW_EX_STYLE(0),
            w!("Sasco"),
            w!("Sasco"),
            WS_OVERLAPPEDWINDOW | WS_CLIPCHILDREN,
            CW_USEDEFAULT,
            CW_USEDEFAULT,
            0,
            0,
            None,
            None,
            Some(instance.into()),
            None,
        )?;
        let dark = windows::core::BOOL::from(true);
        let _ = DwmSetWindowAttribute(
            window,
            DWMWA_USE_IMMERSIVE_DARK_MODE,
            (&raw const dark).cast(),
            size_of_val(&dark) as u32,
        );
        let (width, height) = (scale(window, 1100), scale(window, 720));
        SetWindowPos(window, None, 0, 0, width, height, SWP_NOMOVE | SWP_NOZORDER)?;

        let (sender, queue) = mpsc::channel();
        let events = Events { sender, window: window.0 as isize };
        let ui = Ui::new(window);
        ui.write_texts();
        ui.set_fonts(window);
        update::check(events.clone());
        APP.set(Some(App::new(window, ui, settings, events, queue)));
        with_app(|app| app.arrange());
        SetTimer(Some(window), 1, TIMER_MILLISECONDS, None);
        let _ = ShowWindow(window, SW_SHOWDEFAULT);
        with_app(|app| app.focus_first_field());

        let mut message = MSG::default();
        while GetMessageW(&mut message, None, 0, 0).as_bool() {
            if message.message == WM_KEYDOWN && message.wParam.0 == VK_F11.0 as usize {
                with_app(|app| app.toggle_full_screen());
            } else if message.message == WM_KEYDOWN && press_key(&message) {
                // It was for the video.
            } else if !IsDialogMessageW(window, &message).as_bool() {
                let _ = TranslateMessage(&message);
                DispatchMessageW(&message);
            }
        }
    }
    Ok(())
}

extern "system" fn window_proc(
    window: HWND,
    message: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    match message {
        WM_EVENT => with_app(|app| app.take_events()),
        WM_TIMER => with_app(|app| app.tick()),
        WM_COMMAND => {
            let (id, notice) = (wparam.0 as u16, (wparam.0 >> 16) as u32);
            match id {
                // Outside of `with_app`, because the window of Windows keeps the messages running.
                CHOOSE_FILE => {
                    if let Some(file) = ask_for_file(window) {
                        with_app(|app| app.upload(file));
                    }
                }
                LANGUAGE if notice == CBN_SELCHANGE => with_app(|app| app.change_language()),
                OUTPUT | INPUT | CAMERA_DEVICE if notice == CBN_SELCHANGE => {
                    with_app(|app| app.choose_device(id));
                }
                _ if id == IDOK.0 as u16 => press_enter(window),
                _ if id == IDCANCEL.0 as u16 => with_app(|app| app.press_escape()),
                _ if notice == BN_CLICKED => with_app(|app| app.click(id)),
                _ => {}
            }
        }
        WM_HSCROLL => {
            let released = wparam.0 as u32 & 0xffff == TB_ENDTRACK;
            with_app(|app| app.slide(HWND(lparam.0 as _), released));
        }
        WM_SIZE | WM_DISPLAYCHANGE => with_app(|app| app.arrange()),
        WM_DPICHANGED => {
            let area = unsafe { &*(lparam.0 as *const RECT) };
            let (width, height) = (area.right - area.left, area.bottom - area.top);
            place(window, area.left, area.top, width, height);
            with_app(|app| {
                app.ui.set_fonts(window);
                app.arrange();
            });
        }
        WM_GETMINMAXINFO => {
            let limits = unsafe { &mut *(lparam.0 as *mut MINMAXINFO) };
            limits.ptMinTrackSize = POINT { x: scale(window, 800), y: scale(window, 600) };
        }
        // The title bar is drawn here, so its place becomes part of the inside of the window.
        WM_NCCALCSIZE if wparam.0 != 0 && has_title_bar(window) => unsafe {
            let area = &raw mut (*(lparam.0 as *mut NCCALCSIZE_PARAMS)).rgrc[0];
            let top = (*area).top;
            DefWindowProcW(window, message, wparam, lparam);
            // A maximized window goes over the edges of the monitor.
            (*area).top = top + if IsZoomed(window).as_bool() { border(window) } else { 0 };
        },
        WM_NCHITTEST if has_title_bar(window) => {
            let place = unsafe { DefWindowProcW(window, message, wparam, lparam) };
            if place.0 != HTCLIENT as isize {
                return place;
            }
            let mut mouse = POINT { x: lparam.0 as i16 as i32, y: (lparam.0 >> 16) as i16 as i32 };
            let _ = unsafe { ScreenToClient(window, &mut mouse) };
            let maximized = unsafe { IsZoomed(window) }.as_bool();
            return LRESULT(match mouse.y {
                y if y < border(window) && !maximized => HTTOP,
                y if y < scale(window, TITLE_BAR) => HTCAPTION,
                _ => HTCLIENT,
            } as isize);
        }
        WM_ERASEBKGND => return LRESULT(1),
        WM_PAINT => unsafe {
            let mut paint = PAINTSTRUCT::default();
            let dc = BeginPaint(window, &mut paint);
            FillRect(dc, &paint.rcPaint, BACKGROUND.with(|brush| *brush));
            draw_title_bar(window, dc);
            frame_edits(window, dc);
            let _ = EndPaint(window, &paint);
        },
        WM_CTLCOLORSTATIC | WM_CTLCOLOREDIT | WM_CTLCOLORLISTBOX | WM_CTLCOLORBTN => unsafe {
            let (dc, control) = (HDC(wparam.0 as _), HWND(lparam.0 as _));
            // A combo box also sends this message, but only labels have no id.
            let is_label = message == WM_CTLCOLORSTATIC && GetDlgCtrlID(control) == 0;
            let color = GetWindowLongPtrW(control, GWLP_USERDATA) as u32;
            SetTextColor(dc, if is_label { COLORREF(color) } else { TEXT });
            SetBkColor(dc, if is_label { HOUSE } else { SEAT });
            let brush = if is_label { &BACKGROUND } else { &FIELD };
            return LRESULT(brush.with(|brush| brush.0 as isize));
        },
        WM_DRAWITEM => draw_button(unsafe { &*(lparam.0 as *const DRAWITEMSTRUCT) }),
        WM_NOTIFY => {
            let notice = unsafe { &*(lparam.0 as *const NMHDR) };
            if notice.code == NM_CUSTOMDRAW {
                let draw = unsafe { &*(lparam.0 as *const NMCUSTOMDRAW) };
                return LRESULT(draw_slider(draw) as isize);
            }
        }
        WM_DESTROY => {
            let app = APP.take();
            drop(app);
            unsafe { PostQuitMessage(0) };
        }
        _ => return unsafe { DefWindowProcW(window, message, wparam, lparam) },
    }
    LRESULT(0)
}

fn scale(window: HWND, size: i32) -> i32 {
    size * unsafe { GetDpiForWindow(window) } as i32 / 96
}

/// In full screen there is none.
fn has_title_bar(window: HWND) -> bool {
    unsafe { GetWindowLongW(window, GWL_STYLE) as u32 & WS_CAPTION.0 == WS_CAPTION.0 }
}

/// The part around the window that the mouse takes to change its size.
fn border(window: HWND) -> i32 {
    unsafe {
        let dpi = GetDpiForWindow(window);
        GetSystemMetricsForDpi(SM_CYSIZEFRAME, dpi) + GetSystemMetricsForDpi(SM_CXPADDEDBORDER, dpi)
    }
}

/// The icon, and a light under the bar that fades to the right.
fn draw_title_bar(window: HWND, dc: HDC) {
    let s = |size| scale(window, size);
    unsafe {
        let mut area = RECT::default();
        let _ = GetClientRect(window, &mut area);
        let point = |x: i32, y: i32, color: COLORREF| {
            let part = |shift: u32| (color.0 >> shift & 0xff) as u16 * 0x101;
            TRIVERTEX { x, y, Red: part(0), Green: part(8), Blue: part(16), Alpha: 0 }
        };
        let (top, bottom) = (s(TITLE_BAR) - s(2), s(TITLE_BAR));
        let light = [point(0, top, RED), point(area.right, bottom, HOUSE)];
        let ends = GRADIENT_RECT { UpperLeft: 0, LowerRight: 1 };
        let _ = GradientFill(dc, &light, (&raw const ends).cast(), 1, GRADIENT_FILL_RECT_H);

        let instance = GetModuleHandleW(None).unwrap_or_default();
        let (size, id) = (s(22), PCWSTR(1 as _));
        if let Ok(icon) = LoadImageW(Some(instance.into()), id, IMAGE_ICON, size, size, LR_SHARED) {
            let y = (top - size) / 2;
            let _ = DrawIconEx(dc, s(14), y, HICON(icon.0), size, size, 0, None, DI_NORMAL);
        }
    }
}

/// Enter does what the button beside the field does, or clicks the button that has the focus.
fn press_enter(window: HWND) {
    let focus = unsafe { GetFocus() };
    let id = unsafe { GetDlgCtrlID(focus) } as u16;
    let button = match id {
        CODE => ENTER,
        ROOM_NAME => CREATE,
        YOUTUBE_URL => USE_LINK,
        CHAT_TEXT => SEND,
        0 | LANGUAGE | OUTPUT | INPUT | CAMERA_DEVICE => return,
        button => button,
    };
    send(window, WM_COMMAND, button as usize, 0);
}

/// The controls of the video have a window of their own, to go on top of it in full screen.
fn create_bar(window: HWND) -> HWND {
    create_area(window, w!("SascoBar"), WS_EX_CONTROLPARENT, WS_CLIPCHILDREN)
}

/// A black area for a player to draw in.
fn create_stage(window: HWND) -> HWND {
    create_area(window, w!("SascoStage"), WINDOW_EX_STYLE(0), WS_CLIPCHILDREN)
}

fn create_big_play(window: HWND) -> HWND {
    create_area(window, w!("SascoBigPlay"), WS_EX_LAYERED, WINDOW_STYLE(0))
}

extern "system" fn big_play_proc(
    button: HWND,
    message: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    match message {
        WM_LBUTTONUP => with_app(|app| app.click_video()),
        WM_TIMER => big_play::fade(button),
        WM_SIZE => big_play::draw(button),
        _ => return unsafe { DefWindowProcW(button, message, wparam, lparam) },
    }
    LRESULT(0)
}

/// The keys of the video. Returns false when the key is not one, or when the person is writing.
fn press_key(message: &MSG) -> bool {
    let class = class_name(message.hwnd);
    let writing = class == "Edit" || class == "ComboBox";
    let repeated = message.lParam.0 >> 30 & 1 == 1;
    let id = match VIRTUAL_KEY(message.wParam.0 as u16) {
        VK_SPACE => PLAY,
        VK_J | VK_LEFT => BACK_10,
        VK_K | VK_RIGHT => FORWARD_10,
        _ => return false,
    };
    let mut in_room = false;
    with_app(|app| {
        in_room = app.in_room();
        if in_room && !writing && !repeated {
            app.click(id);
        }
    });
    in_room && !writing
}

/// A black area for the camera of a person.
pub fn create_camera_area(window: HWND) -> HWND {
    create_area(window, w!("SascoCamera"), WINDOW_EX_STYLE(0), WINDOW_STYLE(0))
}

extern "system" fn camera_proc(
    area: HWND,
    message: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    unsafe { DefWindowProcW(area, message, wparam, lparam) }
}

fn create_area(window: HWND, class: PCWSTR, ex: WINDOW_EX_STYLE, style: WINDOW_STYLE) -> HWND {
    let style = style | WS_CHILD | WS_CLIPSIBLINGS;
    unsafe {
        CreateWindowExW(ex, class, None, style, 0, 0, 0, 0, Some(window), None, None, None).unwrap()
    }
}

extern "system" fn bar_proc(bar: HWND, message: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    match message {
        WM_COMMAND | WM_HSCROLL | WM_DRAWITEM | WM_NOTIFY | WM_CTLCOLORSTATIC => unsafe {
            let window = GetParent(bar).unwrap_or_default();
            SendMessageW(window, message, Some(wparam), Some(lparam))
        },
        _ => unsafe { DefWindowProcW(bar, message, wparam, lparam) },
    }
}

extern "system" fn stage_proc(
    stage: HWND,
    message: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    match message {
        WM_LBUTTONUP => with_app(|app| app.click_video()),
        WM_SETCURSOR if HIDE_CURSOR.load(Ordering::Relaxed) => unsafe {
            SetCursor(None);
            return LRESULT(1);
        },
        _ => return unsafe { DefWindowProcW(stage, message, wparam, lparam) },
    }
    LRESULT(0)
}

fn bring_to_top(control: HWND) {
    let flags = SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE;
    let _ = unsafe { SetWindowPos(control, Some(HWND_TOP), 0, 0, 0, 0, flags) };
}

fn ask_for_file(window: HWND) -> Option<PathBuf> {
    unsafe {
        let dialog: IFileOpenDialog =
            CoCreateInstance(&FileOpenDialog, None, CLSCTX_INPROC_SERVER).ok()?;
        let name = HSTRING::from(t("videos"));
        let kinds = COMDLG_FILTERSPEC {
            pszName: PCWSTR(name.as_ptr()),
            pszSpec: w!("*.mp4;*.mkv;*.avi;*.mov;*.webm;*.m4v;*.ts;*.flv;*.wmv;*.mpg;*.mpeg;*.ogv"),
        };
        dialog.SetFileTypes(&[kinds]).ok()?;
        dialog.Show(Some(window)).ok()?;
        let path = dialog.GetResult().ok()?.GetDisplayName(SIGDN_FILESYSPATH).ok()?;
        let file = path.to_string().ok().map(PathBuf::from);
        CoTaskMemFree(Some(path.0.cast()));
        file
    }
}

impl App {
    fn click(&mut self, id: u16) {
        match id {
            ENTER => self.enter(false),
            CREATE => self.enter(true),
            COPY_CODE => self.copy_code(),
            CHANGE_VIDEO | CHOOSE_ANOTHER => self.set_picking(true),
            BACK_TO_VIDEO => self.set_picking(false),
            LEAVE => self.leave(),
            USE_LINK => self.use_link(),
            SHARE_SCREEN => self.choose_screen(),
            STOP_SHARING => self.stop_sharing(),
            PLAY => self.toggle_play(),
            BACK_10 => self.skip(-10.0),
            FORWARD_10 => self.skip(10.0),
            FULL_SCREEN => self.toggle_full_screen(),
            SHOW_CHAT => {
                self.chat_open = !self.chat_open;
                self.unread = 0;
                self.arrange();
            }
            MICROPHONE => self.toggle_microphone(),
            CAMERA => self.toggle_camera(),
            DEVICES => self.toggle_devices(),
            SEND => self.send_chat(),
            UPDATE => self.install_update(),
            MINIMIZE => self.order_window(SC_MINIMIZE),
            MAXIMIZE => {
                let maximized = unsafe { IsZoomed(self.window) }.as_bool();
                self.order_window(if maximized { SC_RESTORE } else { SC_MAXIMIZE });
            }
            CLOSE => self.order_window(SC_CLOSE),
            _ => {}
        }
    }

    /// Posted, because the window tells about its changes, and the app is busy with the click now.
    pub fn order_window(&self, order: u32) {
        let order = WPARAM(order as usize);
        let _ = unsafe { PostMessageW(Some(self.window), WM_SYSCOMMAND, order, LPARAM(0)) };
    }

    fn change_language(&mut self) {
        texts::choose_index(send(self.ui.language, CB_GETCURSEL, 0, 0) as usize);
        self.settings.language = texts::chosen_code().into();
        settings::save(&self.settings);
        self.ui.write_texts();
        self.ui.set_fonts(self.window);
        self.arrange();
    }

    fn click_video(&mut self) {
        let _ = unsafe { SetFocus(Some(self.window)) }; // the keys stop going to the chat
        self.toggle_play();
    }

    fn focus_first_field(&self) {
        let known = !self.settings.name.is_empty();
        let _ = unsafe { SetFocus(Some(if known { self.ui.code } else { self.ui.name })) };
    }

    fn press_escape(&mut self) {
        if self.full.is_some() {
            self.toggle_full_screen();
        }
    }

    pub fn toggle_full_screen(&mut self) {
        unsafe {
            if let Some(before) = self.full.take() {
                SetWindowLongW(
                    self.window,
                    GWL_STYLE,
                    (WS_OVERLAPPEDWINDOW | WS_CLIPCHILDREN | WS_VISIBLE).0 as i32,
                );
                let _ = SetWindowPlacement(self.window, &before);
                let flags = SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER | SWP_FRAMECHANGED;
                let _ = SetWindowPos(self.window, None, 0, 0, 0, 0, flags);
            } else if self.in_room() {
                let mut before = WINDOWPLACEMENT {
                    length: size_of::<WINDOWPLACEMENT>() as u32,
                    ..Default::default()
                };
                let _ = GetWindowPlacement(self.window, &mut before);
                self.full = Some(before);
                let mut monitor =
                    MONITORINFO { cbSize: size_of::<MONITORINFO>() as u32, ..Default::default() };
                let at = MonitorFromWindow(self.window, MONITOR_DEFAULTTONEAREST);
                let _ = GetMonitorInfoW(at, &mut monitor);
                let area = monitor.rcMonitor;
                SetWindowLongW(
                    self.window,
                    GWL_STYLE,
                    (WS_POPUP | WS_CLIPCHILDREN | WS_VISIBLE).0 as i32,
                );
                let (width, height) = (area.right - area.left, area.bottom - area.top);
                let flags = SWP_FRAMECHANGED;
                let _ = SetWindowPos(
                    self.window,
                    Some(HWND_TOP),
                    area.left,
                    area.top,
                    width,
                    height,
                    flags,
                );
            }
        }
        self.mouse_moved = Instant::now();
        self.arrange();
    }

    /// In full screen, hides the controls and the arrow while the mouse is still.
    pub fn watch_mouse(&mut self) {
        let mut mouse = POINT::default();
        let _ = unsafe { GetCursorPos(&mut mouse) };
        if mouse != self.mouse {
            self.mouse = mouse;
            self.mouse_moved = Instant::now();
        }
        let idle = self.full.is_some() && self.mouse_moved.elapsed().as_millis() > 2500;
        if HIDE_CURSOR.swap(idle, Ordering::Relaxed) != idle {
            self.arrange();
        }
    }

    /// Shows the controls that make sense now and puts each one in its place.
    pub fn arrange(&mut self) {
        let mut area = RECT::default();
        let _ = unsafe { GetClientRect(self.window, &mut area) };
        let window = self.window;
        let s = |size| scale(window, size);
        self.arrange_title_bar(area.right, s);
        self.arrange_entry(area.right, area.bottom, s);
        self.arrange_room(area.right, area.bottom, s);
        self.resize_media();
        let _ = unsafe { InvalidateRect(Some(self.window), None, false) };
    }

    fn arrange_title_bar(&self, width: i32, s: impl Fn(i32) -> i32) {
        let ui = &self.ui;
        let visible = self.full.is_none();
        for control in [ui.brand, ui.minimize, ui.maximize, ui.close] {
            show(control, visible);
        }
        let height = s(TITLE_BAR) - s(2);
        let (brand, line) = measure(ui.brand, "Sasco");
        place(ui.brand, s(44), (height - line) / 2, brand, line);
        for (index, button) in [ui.close, ui.maximize, ui.minimize].into_iter().enumerate() {
            place(button, width - s(46) * (index as i32 + 1), 0, s(46), height);
        }
        let maximized = unsafe { IsZoomed(self.window) }.as_bool();
        set_look(ui.maximize, if maximized { Look::Restore } else { Look::Maximize });

        let update = self.update.as_ref().filter(|_| !self.in_room());
        show(ui.update, update.is_some());
        if let Some(update) = update {
            set_text(ui.update, &t_with("update_to", &[("version", &update.version)]));
            let size = measure(ui.update, &text(ui.update)).0 + s(28);
            place(ui.update, width - s(46) * 3 - s(12) - size, s(6), size, s(34));
        }
    }

    fn arrange_entry(&self, width: i32, height: i32, s: impl Fn(i32) -> i32) {
        let ui = &self.ui;
        let visible = !self.in_room();
        let all = [
            ui.title,
            ui.language,
            ui.entry_text,
            ui.name_label,
            ui.name,
            ui.code_label,
            ui.code,
            ui.enter,
            ui.room_name_label,
            ui.room_name,
            ui.create,
            ui.entry_error,
        ];
        for control in all {
            show(control, visible);
        }
        let asks_server = BUILT_IN_SERVER.is_none();
        for control in [ui.server_label, ui.server] {
            show(control, visible && asks_server);
        }
        if !visible {
            return;
        }
        place(ui.language, width - s(196), s(TITLE_BAR + 16), s(180), s(300));

        let column = s(400);
        let x = (width - column) / 2;
        let error = text_height(ui.entry_error, column);
        let intro = text_height(ui.entry_text, column);
        let mut y = ((height - s(if asks_server { 470 } else { 394 }) - error - intro) / 2)
            .max(s(TITLE_BAR));
        place(ui.title, x - s(3), y, column, s(66));
        y += s(70);
        place(ui.entry_text, x, y, column, intro);
        y += intro + s(18);

        let field = |label, edit, button: Option<HWND>, y: i32| {
            place(label, x, y, column, s(20));
            let beside = button.map_or(0, |button| {
                let width =
                    measure(button, &text(button)).0.max(measure(ui.enter, &text(ui.enter)).0)
                        + s(32);
                place(button, x + column - width, y + s(24), width, s(40));
                width + s(8)
            });
            place_edit(edit, x, y + s(24), column - beside, s(40));
            y + s(76)
        };
        y = field(ui.name_label, ui.name, None, y);
        y = field(ui.code_label, ui.code, Some(ui.enter), y);
        y = field(ui.room_name_label, ui.room_name, Some(ui.create), y);
        if asks_server {
            y = field(ui.server_label, ui.server, None, y);
        }
        place(ui.entry_error, x, y, column, error);
        for button in [ui.enter, ui.create] {
            let _ = unsafe {
                windows::Win32::UI::Input::KeyboardAndMouse::EnableWindow(
                    button,
                    !self.connecting(),
                )
            };
        }
    }

    fn arrange_room(&mut self, width: i32, height: i32, s: impl Fn(i32) -> i32) {
        let ui = &self.ui;
        let in_room = self.in_room();
        let full = self.full.is_some();
        let view = self.view();

        let header = if full { 0 } else { s(TITLE_BAR) };
        for control in [ui.video_title, ui.room_code, ui.copy_code, ui.leave] {
            show(control, in_room && !full);
        }
        show(ui.change_video, in_room && !full && view.can_change);
        if in_room && !full {
            let mut right = width - s(46) * 3 - s(8);
            for button in [ui.leave, ui.change_video, ui.copy_code] {
                if is_visible(button) {
                    let size = measure(button, &text(button)).0 + s(28);
                    right -= size;
                    place(button, right, s(6), size, s(34));
                    right -= s(8);
                }
            }
            let (code, line) = measure(ui.room_code, &text(ui.room_code));
            right -= code + s(6);
            place(ui.room_code, right, (header - line) / 2, code + s(4), line);
            let left = s(60) + measure(ui.brand, "Sasco").0;
            place(ui.video_title, left, (header - line) / 2, right - s(16) - left, line);
        }

        // Side
        let side_visible = in_room && (!full || self.chat_open);
        let side = if side_visible { s(330) } else { 0 };
        let x = width - side + s(12);
        let inside = side - s(24);
        let mut y = if full { s(12) } else { header + s(8) };
        let cameras = self.rows.iter().filter(|row| row.camera.is_some()).count() as i32;
        let others = self.rows.len() as i32 - cameras;
        let room_for_cameras = height * 6 / 10 - y - others * s(34);
        let camera_size = (room_for_cameras / cameras.max(1) - s(8)).clamp(s(56), s(110));
        for row in &self.rows {
            let tall = if row.camera.is_some() { camera_size + s(8) } else { s(34) };
            let visible = side_visible && y + tall <= height * 6 / 10;
            show(row.label, visible);
            if let Some(volume) = row.volume {
                show(volume, visible);
            }
            if let Some(camera) = row.camera.as_ref().filter(|_| side_visible) {
                show(camera.area, visible);
                place(camera.area, x, y, camera_size, camera_size);
            }
            if !visible {
                continue;
            }
            if row.camera.is_some() {
                let beside = camera_size + s(10);
                let slider = if row.volume.is_some() { s(30) } else { 0 };
                place(row.label, x + beside, y, inside - beside, camera_size - slider);
                if let Some(volume) = row.volume {
                    let bottom = y + camera_size - s(26);
                    place(volume, x + beside, bottom, inside - beside, s(26));
                }
            } else {
                let slider = if row.volume.is_some() { s(110) } else { 0 };
                place(row.label, x, y + s(7), inside - slider - s(6), s(22));
                if let Some(volume) = row.volume {
                    place(volume, x + inside - slider, y + s(4), slider, s(26));
                }
            }
            y += tall;
        }
        for control in [ui.microphone, ui.devices, ui.chat, ui.chat_text, ui.send] {
            show(control, side_visible);
        }
        show(ui.camera, side_visible && self.cameras_allowed);
        let has_error = !text(ui.device_error).is_empty();
        show(ui.device_error, side_visible && has_error);
        let choices = [
            (ui.output_label, ui.output),
            (ui.input_label, ui.input),
            (ui.camera_label, ui.camera_device),
        ];
        for (label, choice) in choices {
            show(label, side_visible && self.devices_open);
            show(choice, side_visible && self.devices_open);
        }
        if side_visible {
            place(ui.microphone, x, y + s(4), inside - s(48), s(40));
            place(ui.devices, x + inside - s(40), y + s(4), s(40), s(40));
            y += s(52);
            if self.cameras_allowed {
                place(ui.camera, x, y, inside, s(40));
                y += s(48);
            }
            if has_error {
                let error = text_height(ui.device_error, inside);
                place(ui.device_error, x, y, inside, error);
                y += error + s(10);
            }
            if self.devices_open {
                for (label, choice) in choices {
                    place(label, x, y, inside, s(20));
                    place(choice, x, y + s(22), inside, s(300));
                    y += s(60);
                }
            }
            let bottom = height - s(54);
            place(ui.chat, x, y, inside, bottom - s(8) - y);
            let button = measure(ui.send, &text(ui.send)).0 + s(28);
            place(ui.send, x + inside - button, bottom, button, s(40));
            place_edit(ui.chat_text, x, bottom, inside - button - s(8), s(40));
        }

        // Under the video
        let bar = s(56);
        let idle = full && HIDE_CURSOR.load(Ordering::Relaxed);
        let bar_visible = in_room && !idle && (view.controls || full);
        let across = width - side;
        let stage_height = height - header - if full { 0 } else { bar };
        let live = view.live || !view.controls;
        place(ui.bar, 0, height - bar, across, bar);
        for control in [ui.back_10, ui.play, ui.forward_10, ui.seek] {
            show(control, !live);
        }
        show(ui.volume, view.controls);
        show(ui.show_chat, full);
        if in_room {
            let mut right = across - s(8) - s(44);
            place(ui.full_screen, right, s(8), s(44), s(40));
            if full {
                let chat = if self.chat_open {
                    t("close_chat").to_string()
                } else if self.unread > 0 {
                    format!("{} ({})", t("chat"), self.unread)
                } else {
                    t("chat").to_string()
                };
                set_text(ui.show_chat, &chat);
                let size = measure(ui.show_chat, &chat).0 + s(28);
                right -= size + s(8);
                place(ui.show_chat, right, s(8), size, s(40));
            }
            right -= s(120);
            place(ui.volume, right, s(15), s(112), s(26));
            for (index, button) in [ui.back_10, ui.play, ui.forward_10].into_iter().enumerate() {
                place(button, s(8) + s(46) * index as i32, s(8), s(44), s(40));
            }
            let (time, line) = measure(ui.time, "0:00:00 / 0:00:00");
            let after = s(154);
            place(ui.time, after, (bar - line) / 2, time, line);
            // In a narrow window, the slider is more useful than the time.
            let narrow = right - after - time < s(170);
            show(ui.time, !live && !narrow);
            let seek = if narrow { after } else { after + time + s(6) };
            place(ui.seek, seek, s(15), right - seek - s(16), s(26));
        }

        // The video, or what is there instead of it
        for (stage, visible) in [
            (ui.video_stage, view.video),
            (ui.youtube_stage, view.youtube),
            (ui.screen_stage, view.screen),
        ] {
            place(stage, 0, header, across, stage_height);
            show(stage, visible);
        }
        let size = s(140);
        place(ui.big_play, (across - size) / 2, header + (stage_height - size) / 2, size, size);
        show(ui.big_play, view.controls && !live);
        bring_to_top(ui.big_play);
        show(ui.bar, bar_visible);
        bring_to_top(ui.bar);

        // In full screen, with the chat closed, the cameras stay in a corner of the film.
        if in_room && !side_visible {
            let mut y = s(16);
            for camera in self.rows.iter().filter_map(|row| row.camera.as_ref()) {
                place(camera.area, s(16), y, s(140), s(140));
                show(camera.area, true);
                bring_to_top(camera.area);
                y += s(148);
            }
        }

        for control in [ui.question, ui.youtube_url, ui.use_link, ui.choose_file, ui.share_screen] {
            show(control, view.picker);
        }
        show(ui.back_to_video, view.picker && view.can_go_back);
        let has_error = !text(ui.picker_error).is_empty();
        show(ui.picker_error, view.picker && has_error);
        for control in [ui.step, ui.progress, ui.choose_another] {
            show(control, view.progress);
        }
        show(ui.sharing, view.sharing);
        show(ui.stop_sharing, view.sharing);
        show(ui.note, view.note);

        let column = s(440).min(across - s(32));
        let x = (across - column) / 2;
        let middle = header + stage_height / 2;
        let line = s(24);
        if view.picker {
            let mut y = middle - s(130);
            place(ui.question, x, y, column, s(34));
            y += s(44);
            if has_error {
                let error = text_height(ui.picker_error, column);
                place(ui.picker_error, x, y, column, error);
                y += error + s(12);
            }
            let button = measure(ui.use_link, &text(ui.use_link)).0 + s(32);
            place_edit(ui.youtube_url, x, y, column - button - s(8), s(42));
            place(ui.use_link, x + column - button, y, button, s(42));
            y += s(52);
            for button in [ui.choose_file, ui.share_screen, ui.back_to_video] {
                place(button, x, y, column, s(42));
                y += s(50);
            }
        } else if view.progress {
            place(ui.step, x, middle - s(50), column, line);
            place(ui.progress, x, middle - s(14), column, s(8));
            place(ui.choose_another, x, middle + s(10), column, s(40));
        } else if view.sharing {
            place(ui.sharing, x, middle - s(40), column, line);
            place(ui.stop_sharing, x, middle, column, s(42));
        } else if view.note {
            place(ui.note, x, middle - line, column, line * 2);
        }
    }
}
