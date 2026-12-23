//! Keyboard hook, tray icon and message loop, all on one thread. Like UniKey, a key that changes
//! letters already on screen is swallowed and replaced by backspaces plus the new letters. Windows
//! running as administrator are out of reach unless VnIme does too.
use crate::speller::Speller;
use crate::typist::{Edit, Typist};
use std::cell::RefCell;
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::Registry::*;
use windows::Win32::System::Threading::*;
use windows::Win32::UI::HiDpi::{DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2, SetProcessDpiAwarenessContext};
use windows::Win32::UI::Input::KeyboardAndMouse::*;
use windows::Win32::UI::Shell::*;
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::{HSTRING, PCWSTR, PWSTR, Result, w};

/// Marks our own SendInput events so the hook lets them through.
const OURS: usize = 0x564E_494D;
const WM_TRAY: u32 = WM_APP + 1;
const WM_MODE: u32 = WM_APP + 2;
const REHOOK: usize = 1;
const TOGGLE: usize = 1;
const AUTOSTART: usize = 2;
const QUIT: usize = 3;
const RUN_KEY: PCWSTR = w!(r"Software\Microsoft\Windows\CurrentVersion\Run");

struct App {
    window: HWND,
    typist: Typist,
    speller: Speller,
    vietnamese: bool,
    /// Ctrl and Shift are down and nothing else was pressed: letting go toggles.
    toggle_armed: bool,
    /// The focused control and what it needs; a change of focus drops the word.
    focus: (isize, isize),
    field: Field,
}

#[derive(Clone, Copy, Default)]
struct Field {
    /// Password box, or another input method (Japanese, Chinese, Korean) is on: hands off.
    skip: bool,
    /// May hold a selected suggestion right after the caret (address bar, Excel cell).
    suggests: bool,
}

thread_local! {
    static APP: RefCell<Option<App>> = const { RefCell::new(None) };
}

pub fn run() -> Result<()> {
    unsafe {
        // A second copy would handle every key twice.
        let _one = CreateMutexW(None, true, w!("Local\\VnIme.single"))?;
        if GetLastError() == ERROR_ALREADY_EXISTS { return Ok(()) }
        let _ = SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);

        let module: HINSTANCE = GetModuleHandleW(None)?.into();
        let class = WNDCLASSW { lpfnWndProc: Some(on_message), hInstance: module, lpszClassName: w!("VnIme"), ..Default::default() };
        RegisterClassW(&class);
        // A real (never shown) window: message-only ones do not hear TaskbarCreated.
        let window = CreateWindowExW(WINDOW_EX_STYLE(0), w!("VnIme"), w!("VnIme"), WS_OVERLAPPED, 0, 0, 0, 0, None, None, Some(module), None)?;
        APP.set(Some(App {
            window, typist: Typist::default(), speller: Speller::start(), vietnamese: true,
            toggle_armed: false, focus: (0, 0), field: Field::default(),
        }));
        let mut hooks = (SetWindowsHookExW(WH_KEYBOARD_LL, Some(on_key), Some(module), 0)?, SetWindowsHookExW(WH_MOUSE_LL, Some(on_mouse), Some(module), 0)?);
        tray(window, NIM_ADD, true);
        SetTimer(Some(window), REHOOK, 60_000, None);

        let mut m = MSG::default();
        while GetMessageW(&mut m, None, 0, 0).as_bool() {
            // Windows drops a hook that once answered too late (sleep, heavy load) and says nothing.
            if m.message == WM_TIMER && m.wParam.0 == REHOOK {
                if let Ok(k) = SetWindowsHookExW(WH_KEYBOARD_LL, Some(on_key), Some(module), 0) {
                    let _ = UnhookWindowsHookEx(std::mem::replace(&mut hooks.0, k));
                }
                if let Ok(k) = SetWindowsHookExW(WH_MOUSE_LL, Some(on_mouse), Some(module), 0) {
                    let _ = UnhookWindowsHookEx(std::mem::replace(&mut hooks.1, k));
                }
            }
            DispatchMessageW(&m);
        }
        tray(window, NIM_DELETE, true);
        Ok(())
    }
}

unsafe extern "system" fn on_key(code: i32, w: WPARAM, l: LPARAM) -> LRESULT {
    if code == HC_ACTION as i32 {
        let k = unsafe { *(l.0 as *const KBDLLHOOKSTRUCT) };
        // SendInput calls this hook again before it returns, so the borrow must be over by then.
        if k.dwExtraInfo != OURS {
            let send = APP.with_borrow_mut(|a| a.as_mut().and_then(|a| a.key(&k, matches!(w.0 as u32, WM_KEYDOWN | WM_SYSKEYDOWN))));
            if let Some(send) = send {
                unsafe { SendInput(&send, size_of::<INPUT>() as i32) };
                return LRESULT(1);
            }
        }
    }
    unsafe { CallNextHookEx(None, code, w, l) }
}

/// A click moves the caret, so the word being typed is no longer in front of it.
unsafe extern "system" fn on_mouse(code: i32, w: WPARAM, l: LPARAM) -> LRESULT {
    if code == HC_ACTION as i32 && matches!(w.0 as u32, WM_LBUTTONDOWN | WM_RBUTTONDOWN | WM_MBUTTONDOWN | WM_XBUTTONDOWN) {
        APP.with_borrow_mut(|a| if let Some(a) = a { a.typist.forget(); a.toggle_armed = false });
    }
    unsafe { CallNextHookEx(None, code, w, l) }
}

impl App {
    /// Some = swallow the key and send these instead.
    fn key(&mut self, k: &KBDLLHOOKSTRUCT, down: bool) -> Option<Vec<INPUT>> {
        let vk = VIRTUAL_KEY(k.vkCode as u16);
        let ctrl = matches!(vk, VK_CONTROL | VK_LCONTROL | VK_RCONTROL);
        let shift = matches!(vk, VK_SHIFT | VK_LSHIFT | VK_RSHIFT);
        if !down {
            if (ctrl || shift) && std::mem::take(&mut self.toggle_armed) { self.toggle() }
            return None;
        }
        self.toggle_armed = (ctrl && held(VK_SHIFT) || shift && held(VK_CONTROL)) && !held(VK_MENU) && !held(VK_LWIN) && !held(VK_RWIN);
        if !self.vietnamese { return None }
        self.look_at_focus();
        if self.field.skip { return None }
        if shift || matches!(vk, VK_CAPITAL | VK_NUMLOCK | VK_SCROLL) { return None }
        if held(VK_CONTROL) || held(VK_MENU) || held(VK_LWIN) || held(VK_RWIN) {
            self.typist.forget(); // a shortcut may change the text or the caret; the word ended when the modifier went down
            return None;
        }
        let edit = match vk.0 as u8 {
            _ if vk == VK_BACK => self.typist.backspace(),
            c @ b'A'..=b'Z' if vk.0 < 256 => {
                let upper = held(VK_SHIFT) != (unsafe { GetKeyState(VK_CAPITAL.0 as i32) } & 1 != 0);
                let e = self.typist.letter(if upper { c } else { c.to_ascii_lowercase() } as char);
                if let Some(pair) = self.typist.doubt() { self.speller.prepare(pair) }
                e
            }
            _ => {
                // The word is over. Its last fix must land before this key, so both go out together.
                let e = self.typist.commit(|raw, word| self.speller.keep_raw(raw, word))?;
                let mut out = self.inputs(&e);
                out.push(key(vk, k.scanCode as u16, if k.flags.contains(LLKHF_EXTENDED) { KEYEVENTF_EXTENDEDKEY } else { KEYBD_EVENT_FLAGS(0) }));
                return Some(out);
            }
        };
        edit.map(|e| self.inputs(&e))
    }

    fn inputs(&self, e: &Edit) -> Vec<INPUT> {
        let mut out = Vec::new();
        let mut back = e.back;
        if back > 0 && self.field.suggests {
            // The first backspace would only remove the selected suggestion. An invisible letter
            // replaces it, then goes away with one more backspace.
            unicode(&mut out, 0x202F);
            back += 1;
        }
        for _ in 0..back {
            out.push(key(VK_BACK, 0x0E, KEYBD_EVENT_FLAGS(0)));
            out.push(key(VK_BACK, 0x0E, KEYEVENTF_KEYUP));
        }
        e.text.encode_utf16().for_each(|u| unicode(&mut out, u));
        out
    }

    fn look_at_focus(&mut self) {
        unsafe {
            let top = GetForegroundWindow();
            let mut pid = 0;
            let thread = GetWindowThreadProcessId(top, Some(&mut pid));
            let mut g = GUITHREADINFO { cbSize: size_of::<GUITHREADINFO>() as u32, ..Default::default() };
            let _ = GetGUIThreadInfo(thread, &mut g);
            // LANG_CHINESE, LANG_JAPANESE, LANG_KOREAN; asked every time, it changes without a focus change.
            let other_ime = matches!(GetKeyboardLayout(thread).0 as usize & 0x3FF, 0x04 | 0x11 | 0x12);
            let now = (top.0 as isize, g.hwndFocus.0 as isize);
            if now != self.focus {
                self.focus = now;
                self.typist.forget();
                self.field = Field { skip: password(g.hwndFocus), suggests: suggests(pid) };
            }
            if other_ime { self.typist.forget() }
            self.field.skip = other_ime || password(g.hwndFocus);
        }
    }

    fn toggle(&mut self) {
        self.vietnamese = !self.vietnamese;
        self.typist.forget();
        // Drawing the icon talks to Explorer: not from inside the hook.
        unsafe { let _ = PostMessageW(Some(self.window), WM_MODE, WPARAM(self.vietnamese as usize), LPARAM(0)); }
    }
}

fn held(vk: VIRTUAL_KEY) -> bool {
    unsafe { GetAsyncKeyState(vk.0 as i32) < 0 }
}

fn key(vk: VIRTUAL_KEY, scan: u16, flags: KEYBD_EVENT_FLAGS) -> INPUT {
    INPUT { r#type: INPUT_KEYBOARD, Anonymous: INPUT_0 { ki: KEYBDINPUT { wVk: vk, wScan: scan, dwFlags: flags, time: 0, dwExtraInfo: OURS } } }
}

fn unicode(out: &mut Vec<INPUT>, unit: u16) {
    out.push(key(VIRTUAL_KEY(0), unit, KEYEVENTF_UNICODE));
    out.push(key(VIRTUAL_KEY(0), unit, KEYEVENTF_UNICODE | KEYEVENTF_KEYUP));
}

/// Standard password boxes only: a browser's looks like any other page to us.
fn password(focus: HWND) -> bool {
    let mut name = [0u16; 64];
    let n = unsafe { GetClassNameW(focus, &mut name) } as usize;
    String::from_utf16_lossy(&name[..n]).to_ascii_lowercase().contains("edit")
        && unsafe { GetWindowLongW(focus, GWL_STYLE) } & ES_PASSWORD != 0
}

fn suggests(pid: u32) -> bool {
    let mut path = [0u16; 512];
    let mut n = path.len() as u32;
    unsafe {
        let Ok(p) = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid) else { return false };
        let ok = QueryFullProcessImageNameW(p, PROCESS_NAME_WIN32, PWSTR(path.as_mut_ptr()), &mut n);
        let _ = CloseHandle(p);
        if ok.is_err() { return false }
    }
    let path = String::from_utf16_lossy(&path[..n as usize]).to_ascii_lowercase();
    ["chrome.exe", "msedge.exe", "brave.exe", "vivaldi.exe", "opera.exe", "firefox.exe", "excel.exe"]
        .contains(&path.rsplit('\\').next().unwrap_or(""))
}

unsafe extern "system" fn on_message(window: HWND, m: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    let toggle = || APP.with_borrow_mut(|a| if let Some(a) = a { a.toggle() });
    match m {
        WM_MODE => tray(window, NIM_MODIFY, w.0 != 0),
        WM_TRAY if l.0 as u32 == WM_LBUTTONUP => toggle(),
        WM_TRAY if l.0 as u32 == WM_RBUTTONUP => match unsafe { menu(window) } {
            TOGGLE => toggle(),
            AUTOSTART => set_autostart(!autostart()),
            QUIT => unsafe { PostQuitMessage(0) },
            _ => {}
        },
        // Restart Manager, logoff, `taskkill` without /F.
        WM_CLOSE | WM_ENDSESSION => unsafe { PostQuitMessage(0) },
        // Explorer restarted: its tray is empty again.
        _ if m == unsafe { RegisterWindowMessageW(w!("TaskbarCreated")) } => tray(window, NIM_ADD, vietnamese()),
        _ => return unsafe { DefWindowProcW(window, m, w, l) },
    }
    LRESULT(0)
}

fn vietnamese() -> bool {
    APP.with_borrow(|a| a.as_ref().is_none_or(|a| a.vietnamese))
}

unsafe fn menu(window: HWND) -> usize {
    unsafe {
        let Ok(menu) = CreatePopupMenu() else { return 0 };
        let label = if vietnamese() { w!("Chuyển sang tiếng Anh (E)\tCtrl+Shift") } else { w!("Chuyển sang tiếng Việt (V)\tCtrl+Shift") };
        let _ = AppendMenuW(menu, MF_STRING, TOGGLE, label);
        let _ = AppendMenuW(menu, if autostart() { MF_STRING | MF_CHECKED } else { MF_STRING }, AUTOSTART, w!("Mở cùng Windows"));
        let _ = AppendMenuW(menu, MF_SEPARATOR, 0, None);
        let _ = AppendMenuW(menu, MF_STRING, QUIT, w!("Thoát VnIme"));
        let mut p = POINT::default();
        let _ = GetCursorPos(&mut p);
        let _ = SetForegroundWindow(window); // or the menu stays open after a click elsewhere
        let picked = TrackPopupMenu(menu, TPM_RETURNCMD | TPM_NONOTIFY | TPM_RIGHTBUTTON, p.x, p.y, None, window, None);
        let _ = DestroyMenu(menu);
        picked.0 as usize
    }
}

fn tray(window: HWND, what: NOTIFY_ICON_MESSAGE, vietnamese: bool) {
    let mut n = NOTIFYICONDATAW {
        cbSize: size_of::<NOTIFYICONDATAW>() as u32, hWnd: window, uID: 1, uFlags: NIF_ICON | NIF_MESSAGE | NIF_TIP, uCallbackMessage: WM_TRAY,
        ..Default::default()
    };
    let tip = if vietnamese { "VnIme: tiếng Việt" } else { "VnIme: tiếng Anh" };
    tip.encode_utf16().zip(n.szTip.iter_mut()).for_each(|(c, t)| *t = c);
    unsafe {
        n.hIcon = icon(vietnamese).unwrap_or_default();
        let _ = Shell_NotifyIconW(what, &n); // copies the icon
        let _ = DestroyIcon(n.hIcon);
    }
}

/// A white V on red or E on grey, drawn at the tray's own size.
unsafe fn icon(vietnamese: bool) -> Result<HICON> {
    unsafe {
        let size = GetSystemMetrics(SM_CXSMICON).max(16);
        let dc = CreateCompatibleDC(None);
        let info = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: size_of::<BITMAPINFOHEADER>() as u32, biWidth: size, biHeight: -size, biPlanes: 1, biBitCount: 32, ..Default::default()
            },
            ..Default::default()
        };
        let mut bits = std::ptr::null_mut();
        let color = CreateDIBSection(Some(dc), &info, DIB_RGB_COLORS, &mut bits, None, 0)?;
        let old = SelectObject(dc, color.into());
        let brush = CreateSolidBrush(COLORREF(if vietnamese { 0x00_26_26_DC } else { 0x00_6B_6B_6B })); // 0x00BBGGRR
        let mut r = RECT { left: 0, top: 0, right: size, bottom: size };
        FillRect(dc, &r, brush);
        let font = CreateFontW(-size * 13 / 16, 0, 0, 0, FW_BOLD.0 as i32, 0, 0, 0, DEFAULT_CHARSET, OUT_DEFAULT_PRECIS, CLIP_DEFAULT_PRECIS, ANTIALIASED_QUALITY, 0, w!("Segoe UI"));
        let old_font = SelectObject(dc, font.into());
        SetBkMode(dc, TRANSPARENT);
        SetTextColor(dc, COLORREF(0x00FF_FFFF));
        DrawTextW(dc, &mut [if vietnamese { b'V' } else { b'E' } as u16], &mut r, DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_NOCLIP);
        let _ = GdiFlush();
        // GDI leaves alpha at 0, which would make the icon invisible.
        std::slice::from_raw_parts_mut(bits as *mut u32, (size * size) as usize).iter_mut().for_each(|p| *p |= 0xFF00_0000);
        let mask = CreateBitmap(size, size, 1, 1, None);
        let icon = CreateIconIndirect(&ICONINFO { fIcon: true.into(), xHotspot: 0, yHotspot: 0, hbmMask: mask, hbmColor: color });
        SelectObject(dc, old_font);
        SelectObject(dc, old);
        for o in [font.into(), brush.into(), color.into(), mask.into()] { let _ = DeleteObject(o); }
        let _ = DeleteDC(dc);
        icon
    }
}

fn autostart() -> bool {
    unsafe { RegGetValueW(HKEY_CURRENT_USER, RUN_KEY, w!("VnIme"), RRF_RT_REG_SZ, None, None, None) }.is_ok()
}

fn set_autostart(on: bool) {
    unsafe {
        if !on {
            let _ = RegDeleteKeyValueW(HKEY_CURRENT_USER, RUN_KEY, w!("VnIme"));
        } else if let Ok(exe) = std::env::current_exe() {
            let cmd = HSTRING::from(format!("\"{}\"", exe.display()));
            let _ = RegSetKeyValueW(HKEY_CURRENT_USER, RUN_KEY, w!("VnIme"), REG_SZ.0, Some(cmd.as_ptr() as *const _), (cmd.len() as u32 + 1) * 2);
        }
    }
}
