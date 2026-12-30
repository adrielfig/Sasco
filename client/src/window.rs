//! The window: its controls, where each one goes and what the person does in them.
//! What happens in the room is in room.rs.

use std::cell::RefCell;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc;
use std::time::Instant;

use anyhow::Result;
use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, POINT, RECT, WPARAM};
use windows::Win32::Graphics::Dwm::{DWMWA_USE_IMMERSIVE_DARK_MODE, DwmSetWindowAttribute};
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::System::Com::{CLSCTX_INPROC_SERVER, CoCreateInstance, CoTaskMemFree};
use windows::Win32::System::LibraryLoader::{GetModuleHandleW, LoadLibraryW};
use windows::Win32::UI::Controls::*;
use windows::Win32::UI::HiDpi::GetDpiForWindow;
use windows::Win32::UI::Input::KeyboardAndMouse::{GetFocus, SetFocus, VK_F11};
use windows::Win32::UI::Shell::Common::COMDLG_FILTERSPEC;
use windows::Win32::UI::Shell::{FileOpenDialog, IFileOpenDialog, SIGDN_FILESYSPATH};
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::{HSTRING, PCWSTR, w};

use crate::controls::*;
use crate::room::App;
use crate::settings::{self, BUILT_IN_SERVER};
use crate::texts::{self, t};
use crate::{Events, WM_EVENT};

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
const SHOW_CHAT: u16 = 134;
const MICROPHONE: u16 = 140;
const CHAT_TEXT: u16 = 141;
const SEND: u16 = 142;

pub const VOLUME_STEPS: f64 = 100.0;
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
    // Top of the room
    pub video_title: HWND,
    pub room_code: HWND,
    pub copy_code: HWND,
    change_video: HWND,
    leave: HWND,
    // Where the video goes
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
    pub play: HWND,
    pub time: HWND,
    pub seek: HWND,
    pub volume: HWND,
    show_chat: HWND,
    full_screen: HWND,
    // Side
    pub microphone: HWND,
    pub microphone_error: HWND,
    pub chat: HWND,
    pub chat_text: HWND,
    send: HWND,
}

impl Ui {
    fn new(window: HWND) -> Ui {
        let bar = create_bar(window);
        let ui = Ui {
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
            play: button(bar, PLAY, Look::Play),
            time: label(bar, QUIET),
            seek: slider(bar, SEEK),
            volume: slider(bar, VOLUME),
            show_chat: button(bar, SHOW_CHAT, Look::Normal),
            full_screen: button(bar, FULL_SCREEN, Look::FullScreen),

            microphone: button(window, MICROPHONE, Look::Normal),
            microphone_error: label(window, LAMP),
            chat: chat(window),
            chat_text: edit(window, CHAT_TEXT, 1000, 0),
            send: button(window, SEND, Look::Normal),
        };
        for name in texts::language_names() {
            send(ui.language, CB_ADDSTRING, 0, HSTRING::from(name).as_ptr() as isize);
        }
        send(ui.language, CB_SETCURSEL, texts::chosen_index(), 0);
        send(ui.volume, TBM_SETRANGEMAX, 1, VOLUME_STEPS as isize);
        for control in [bar, ui.play, ui.time, ui.seek, ui.volume, ui.full_screen] {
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
            (self.volume, "video_volume"),
            (self.microphone, "turn_mic_on"),
            (self.send, "send"),
        ] {
            set_text(control, t(key));
        }
        set_text(self.title, "Sasco");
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
        for control in [self.enter, self.use_link, self.stop_sharing, self.room_code] {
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
        let scale = |size: i32| size * GetDpiForWindow(window) as i32 / 96;
        SetWindowPos(window, None, 0, 0, scale(1100), scale(720), SWP_NOMOVE | SWP_NOZORDER)?;

        let (sender, queue) = mpsc::channel();
        let events = Events { sender, window: window.0 as isize };
        let ui = Ui::new(window);
        ui.write_texts();
        ui.set_fonts(window);
        APP.set(Some(App::new(window, ui, settings, events, queue)));
        with_app(|app| app.arrange());
        SetTimer(Some(window), 1, TIMER_MILLISECONDS, None);
        let _ = ShowWindow(window, SW_SHOWDEFAULT);
        with_app(|app| app.focus_first_field());

        let mut message = MSG::default();
        while GetMessageW(&mut message, None, 0, 0).as_bool() {
            if message.message == WM_KEYDOWN && message.wParam.0 == VK_F11.0 as usize {
                with_app(|app| app.toggle_full_screen());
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
                LANGUAGE => {}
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
            let scale = |size: i32| size * unsafe { GetDpiForWindow(window) } as i32 / 96;
            let limits = unsafe { &mut *(lparam.0 as *mut MINMAXINFO) };
            limits.ptMinTrackSize = POINT { x: scale(800), y: scale(600) };
        }
        WM_ERASEBKGND => return LRESULT(1),
        WM_PAINT => unsafe {
            let mut paint = PAINTSTRUCT::default();
            let dc = BeginPaint(window, &mut paint);
            FillRect(dc, &paint.rcPaint, BACKGROUND.with(|brush| *brush));
            frame_edits(window, dc);
            let _ = EndPaint(window, &paint);
        },
        WM_CTLCOLORSTATIC | WM_CTLCOLOREDIT | WM_CTLCOLORLISTBOX | WM_CTLCOLORBTN => unsafe {
            let (dc, control) = (HDC(wparam.0 as _), HWND(lparam.0 as _));
            let is_label = message == WM_CTLCOLORSTATIC && GetDlgCtrlID(control) as u16 != LANGUAGE;
            let color = GetWindowLongPtrW(control, GWLP_USERDATA) as u32;
            SetTextColor(
                dc,
                if is_label { windows::Win32::Foundation::COLORREF(color) } else { TEXT },
            );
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

/// Enter does what the button beside the field does, or clicks the button that has the focus.
fn press_enter(window: HWND) {
    let focus = unsafe { GetFocus() };
    let id = unsafe { GetDlgCtrlID(focus) } as u16;
    let button = match id {
        CODE => ENTER,
        ROOM_NAME => CREATE,
        YOUTUBE_URL => USE_LINK,
        CHAT_TEXT => SEND,
        0 | LANGUAGE => return,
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
        WM_LBUTTONUP => with_app(|app| app.click(PLAY)),
        WM_SETCURSOR if HIDE_CURSOR.load(Ordering::Relaxed) => unsafe {
            SetCursor(None);
            return LRESULT(1);
        },
        _ => return unsafe { DefWindowProcW(stage, message, wparam, lparam) },
    }
    LRESULT(0)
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
            FULL_SCREEN => self.toggle_full_screen(),
            SHOW_CHAT => {
                self.chat_open = !self.chat_open;
                self.unread = 0;
                self.arrange();
            }
            MICROPHONE => self.toggle_microphone(),
            SEND => self.send_chat(),
            _ => {}
        }
    }

    fn change_language(&mut self) {
        texts::choose_index(send(self.ui.language, CB_GETCURSEL, 0, 0) as usize);
        self.settings.language = texts::chosen_code().into();
        settings::save(&self.settings);
        self.ui.write_texts();
        self.ui.set_fonts(self.window);
        self.arrange();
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
        let dpi = unsafe { GetDpiForWindow(self.window) } as i32;
        let s = |size: i32| size * dpi / 96;
        self.arrange_entry(area.right, area.bottom, s);
        self.arrange_room(area.right, area.bottom, s);
        self.resize_media();
        let _ = unsafe { InvalidateRect(Some(self.window), None, false) };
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
        place(ui.language, width - s(196), s(16), s(180), s(300));

        let column = s(400);
        let x = (width - column) / 2;
        let error = text_height(ui.entry_error, column);
        let intro = text_height(ui.entry_text, column);
        let mut y =
            ((height - s(if asks_server { 470 } else { 394 }) - error - intro) / 2).max(s(8));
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

        let header = if full { 0 } else { s(60) };
        for control in [ui.video_title, ui.room_code, ui.copy_code, ui.leave] {
            show(control, in_room && !full);
        }
        show(ui.change_video, in_room && !full && view.can_change);
        if in_room && !full {
            let mut right = width - s(12);
            for button in [ui.leave, ui.change_video, ui.copy_code] {
                if is_visible(button) {
                    let size = measure(button, &text(button)).0 + s(28);
                    right -= size;
                    place(button, right, s(11), size, s(38));
                    right -= s(8);
                }
            }
            let (code, line) = measure(ui.room_code, &text(ui.room_code));
            right -= code + s(6);
            place(ui.room_code, right, (header - line) / 2, code + s(4), line);
            place(ui.video_title, s(16), (header - line) / 2, right - s(32), line);
        }

        // Side
        let side_visible = in_room && (!full || self.chat_open);
        let side = if side_visible { s(330) } else { 0 };
        let x = width - side + s(12);
        let inside = side - s(24);
        let mut y = if full { s(12) } else { header };
        let rows_fit = ((height / 2 - y) / s(34)).max(1) as usize;
        for (index, row) in self.rows.iter().enumerate() {
            let visible = side_visible && index < rows_fit;
            show(row.label, visible);
            if let Some(volume) = row.volume {
                show(volume, visible);
            }
            if visible {
                let slider = if row.volume.is_some() { s(110) } else { 0 };
                place(row.label, x, y + s(7), inside - slider - s(6), s(22));
                if let Some(volume) = row.volume {
                    place(volume, x + inside - slider, y + s(4), slider, s(26));
                }
                y += s(34);
            }
        }
        for control in [ui.microphone, ui.chat, ui.chat_text, ui.send] {
            show(control, side_visible);
        }
        let has_error = !text(ui.microphone_error).is_empty();
        show(ui.microphone_error, side_visible && has_error);
        if side_visible {
            place(ui.microphone, x, y + s(4), inside, s(40));
            y += s(56);
            if has_error {
                let error = text_height(ui.microphone_error, inside);
                place(ui.microphone_error, x, y, inside, error);
                y += error + s(10);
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
        for control in [ui.play, ui.time, ui.seek] {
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
            place(ui.play, s(8), s(8), s(44), s(40));
            let (time, line) = measure(ui.time, "0:00:00 / 0:00:00");
            place(ui.time, s(62), (bar - line) / 2, time, line);
            let seek = s(62) + time + s(6);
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
        show(ui.bar, bar_visible);
        unsafe {
            let flags = SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE;
            let _ = SetWindowPos(ui.bar, Some(HWND_TOP), 0, 0, 0, 0, flags);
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
