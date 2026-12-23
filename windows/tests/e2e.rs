//! The real VnIme.exe on a real desktop: keys go in through SendInput, text is read back from a
//! Win32 edit box and from pages in Edge. One test, because there is one keyboard and one focus.
#![cfg(windows)]
use std::process::{Child, Command};
use std::time::{Duration, Instant};
use windows::Win32::Foundation::*;
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::Input::KeyboardAndMouse::*;
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::{BOOL, HSTRING, w};

struct Kill(Child);
impl Drop for Kill {
    fn drop(&mut self) {
        let _ = Command::new("taskkill").args(["/T", "/F", "/PID", &self.0.id().to_string()]).output();
    }
}

fn pump(ms: u64) {
    let end = Instant::now() + Duration::from_millis(ms);
    while Instant::now() < end {
        unsafe {
            let mut m = MSG::default();
            while PeekMessageW(&mut m, None, 0, 0, PM_REMOVE).as_bool() {
                let _ = TranslateMessage(&m);
                DispatchMessageW(&m);
            }
        }
        std::thread::sleep(Duration::from_millis(1));
    }
}

fn send(vk: VIRTUAL_KEY, up: bool) {
    let flags = if up { KEYEVENTF_KEYUP } else { KEYBD_EVENT_FLAGS(0) };
    let i = INPUT { r#type: INPUT_KEYBOARD, Anonymous: INPUT_0 { ki: KEYBDINPUT { wVk: vk, dwFlags: flags, ..Default::default() } } };
    assert_eq!(unsafe { SendInput(&[i], size_of::<INPUT>() as i32) }, 1, "SendInput blocked");
}

fn tap(vk: VIRTUAL_KEY) {
    send(vk, false);
    send(vk, true);
    pump(12);
}

/// `<` is backspace.
fn keys(s: &str) {
    for c in s.chars() {
        if c == '<' { tap(VK_BACK); continue }
        let k = unsafe { VkKeyScanW(c as u16) };
        let shift = k & 0x100 != 0;
        if shift { send(VK_LSHIFT, false) }
        tap(VIRTUAL_KEY((k & 0xFF) as u16));
        if shift { send(VK_LSHIFT, true) }
    }
    pump(150);
}

fn toggle() {
    send(VK_LCONTROL, false);
    send(VK_LSHIFT, false);
    send(VK_LSHIFT, true);
    send(VK_LCONTROL, true);
    pump(100);
}

fn text(h: HWND) -> String {
    let mut b = [0u16; 1024];
    let n = unsafe { SendMessageW(h, WM_GETTEXT, Some(WPARAM(b.len())), Some(LPARAM(b.as_mut_ptr() as isize))) }.0 as usize;
    String::from_utf16_lossy(&b[..n])
}

fn to_front(h: HWND) {
    for _ in 0..50 {
        unsafe {
            if GetForegroundWindow() == h { return }
            // Windows lets the process that got the last input take the foreground.
            tap(VK_F15);
            let _ = SetForegroundWindow(h);
        }
        pump(100);
    }
    panic!("could not bring the test window to the front");
}

/// Top-level window whose title contains `part`.
fn titled(part: &str) -> Option<(HWND, String)> {
    unsafe extern "system" fn each(h: HWND, l: LPARAM) -> BOOL {
        let found = unsafe { &mut *(l.0 as *mut Vec<(HWND, String)>) };
        let mut b = [0u16; 1024];
        let n = unsafe { GetWindowTextW(h, &mut b) } as usize;
        if n > 0 && unsafe { IsWindowVisible(h) }.as_bool() { found.push((h, String::from_utf16_lossy(&b[..n]))) }
        true.into()
    }
    let mut all: Vec<(HWND, String)> = vec![];
    let _ = unsafe { EnumWindows(Some(each), LPARAM(&mut all as *mut _ as isize)) };
    all.into_iter().find(|(_, t)| t.contains(part))
}

fn wait<T>(what: &str, secs: u64, mut f: impl FnMut() -> Option<T>) -> T {
    let end = Instant::now() + Duration::from_secs(secs);
    loop {
        if let Some(v) = f() { return v }
        assert!(Instant::now() < end, "timed out: {what}");
        pump(100);
    }
}

fn check(fails: &mut Vec<String>, place: &str, typed: &str, got: &str, want: &str) {
    println!("{} {place}: {typed:?} -> {got:?}", if got == want { "ok  " } else { "FAIL" });
    if got != want { fails.push(format!("{place}: {typed:?} gave {got:?}, wanted {want:?}")) }
}

const EDGE: &str = r"C:\Program Files (x86)\Microsoft\Edge\Application\msedge.exe";

/// The page keeps its title at `VN[<text of the box>]`.
fn page(name: &str, body: &str) -> (Kill, HWND) {
    let dir = std::env::temp_dir().join(format!("vnime-e2e-{}-{name}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let file = dir.join("page.html");
    std::fs::write(&file, format!("<!doctype html><meta charset=utf-8><title>loading</title>{body}")).unwrap();
    let url = format!("file:///{}", file.display().to_string().replace('\\', "/"));
    let edge = Command::new(EDGE)
        .args([format!("--app={url}"), format!("--user-data-dir={}", dir.join("profile").display())])
        .args(["--no-first-run", "--no-default-browser-check", "--disable-sync"]).spawn().unwrap();
    let edge = Kill(edge);
    let (h, _) = wait(&format!("Edge page {name}"), 60, || titled("VN["));
    to_front(h);
    pump(1000);
    (edge, h)
}

#[test]
fn typing() {
    unsafe {
        let module: HINSTANCE = GetModuleHandleW(None).unwrap().into();
        let make = |class: &HSTRING, style: WINDOW_STYLE, y, h, parent| {
            CreateWindowExW(WINDOW_EX_STYLE(0), class, w!("vnime e2e"), style, 0, y, 500, h, parent, None, Some(module), None).unwrap()
        };
        let top = make(&HSTRING::from("STATIC"), WS_OVERLAPPEDWINDOW | WS_VISIBLE, 0, 300, None);
        let child = WS_CHILD | WS_VISIBLE | WS_BORDER;
        let edit = make(&HSTRING::from("EDIT"), child, 0, 40, Some(top));
        let secret = make(&HSTRING::from("EDIT"), child | WINDOW_STYLE(ES_PASSWORD as u32), 60, 40, Some(top));
        let clear = |h| { SetWindowTextW(h, w!("")).unwrap(); let _ = SetFocus(Some(h)); pump(50) };

        let ime = Kill(Command::new(env!("CARGO_BIN_EXE_VnIme")).spawn().unwrap());
        wait("VnIme window", 15, || FindWindowW(w!("VnIme"), w!("VnIme")).ok());
        pump(500);
        to_front(top);
        let mut fails = vec![];

        for (typed, want) in [
            ("Tooi ddang gox tieengs Vieetj ", "Tôi đang gõ tiếng Việt "),
            ("#vieetj @nguoiwf ", "#việt @người "),
            ("dduwocj, nguwoif.", "được, người."),
            ("tieengs< ", "tiêng "),
            ("tieengs<<<<<<<xong ", "xong "),
            ("github user class ", "github user class "),
            ("session error ", "session error "),
            ("ressearch ", "research "),
            ("TIEENGS ", "TIẾNG "),
        ] {
            clear(edit);
            keys(typed);
            check(&mut fails, "edit", typed, &text(edit), want);
        }

        clear(edit);
        tap(VK_CAPITAL);
        keys("tieengs ");
        tap(VK_CAPITAL);
        check(&mut fails, "caps lock", "tieengs ", &text(edit), "TIẾNG ");

        clear(edit);
        toggle();
        keys("tieengs ");
        toggle();
        keys("tieengs ");
        check(&mut fails, "ctrl+shift", "tieengs ", &text(edit), "tieengs tiếng ");

        clear(secret);
        keys("tieengs");
        check(&mut fails, "password", "tieengs", &text(secret), "tieengs");

        // Moving the caret ends the word: the s must not reach back into it.
        clear(edit);
        keys("tieeng");
        tap(VK_HOME);
        keys("s");
        check(&mut fails, "caret moved", "tieeng, Home, s", &text(edit), "stiêng");

        let sentence = ("tieengs #vieetj nguoiwf< ddepj ", "tiếng #việt ngươi đẹp ");
        for (name, body) in [
            ("textarea", "<textarea id=x autofocus></textarea><script>const f=()=>document.title='VN['+x.value+']';x.oninput=f;f()</script>"),
            ("contenteditable", "<div id=x contenteditable>&#8203;</div><script>const f=()=>document.title='VN['+x.textContent.replace(/\\u200b/g,'').replace(/\\u00a0/g,' ')+']';x.oninput=f;x.focus();getSelection().selectAllChildren(x);getSelection().collapseToEnd();f()</script>"),
            // TikTok's editor. The decorator over everything makes Draft.js insert text itself, as TikTok's does.
            ("draft.js", concat!(
                "<div id=r></div>",
                "<script src=https://unpkg.com/react@16.14.0/umd/react.production.min.js></script>",
                "<script src=https://unpkg.com/react-dom@16.14.0/umd/react-dom.production.min.js></script>",
                "<script src=https://unpkg.com/immutable@3.8.2/dist/immutable.min.js></script>",
                "<script src=https://unpkg.com/draft-js@0.11.7/dist/Draft.min.js></script>",
                "<script>const D=Draft,e=React.createElement,d=new D.CompositeDecorator([{strategy:(b,cb)=>b.getLength()&&cb(0,b.getLength()),component:p=>e('b',null,p.children)}]);",
                "class A extends React.Component{constructor(p){super(p);this.state={s:D.EditorState.createEmpty(d)};this.x=React.createRef()}",
                "componentDidMount(){this.x.current.focus();this.t()}componentDidUpdate(){this.t()}t(){document.title='VN['+this.state.s.getCurrentContent().getPlainText()+']'}",
                "render(){return e(D.Editor,{ref:this.x,editorState:this.state.s,onChange:s=>this.setState({s})})}}",
                "ReactDOM.render(e(A),r)</script>")),
        ] {
            let (_edge, _) = page(name, body);
            keys(sentence.0);
            pump(500);
            let title = titled("VN[").map(|t| t.1).unwrap_or_default();
            let got = title.split_once("VN[").and_then(|t| t.1.rsplit_once(']')).map(|t| t.0.to_string()).unwrap_or(title.clone());
            // Window titles lose trailing spaces.
            check(&mut fails, name, sentence.0, got.trim_end(), sentence.1.trim_end());
        }

        drop(ime);
        assert!(fails.is_empty(), "\n{}", fails.join("\n"));
    }
}
