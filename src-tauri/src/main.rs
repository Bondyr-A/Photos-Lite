#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
use image::{codecs::jpeg::JpegEncoder, metadata::Orientation, DynamicImage, ImageDecoder, ImageReader};
use notify::{RecommendedWatcher, RecursiveMode, Watcher as _};
use serde::Serialize;
use std::{collections::hash_map::DefaultHasher, hash::{Hash, Hasher}, path::{Path, PathBuf}, sync::Mutex, time::UNIX_EPOCH};
use tauri::{ipc::Response, AppHandle, Emitter, Manager, State};

struct Watch(Mutex<Option<RecommendedWatcher>>);
#[derive(Serialize)]
struct Item { path: String, name: String, t: u64, size: u64, v: bool }

const VIDEO: &[&str] = &["mp4","mov","m4v","webm","mkv","avi","flv","ts","mts","m2ts","wmv","3gp","mpg","mpeg","ogv","rm","rmvb","vob","asf","f4v","divx","m2v","blv"];
const IMAGE: &[&str] = &["jpg","jpeg","png","webp","gif","bmp","svg"];

fn walk(d: &Path, dep: u8, out: &mut Vec<Item>, skip: &mut std::collections::BTreeMap<String, u32>) {
    let Ok(rd) = std::fs::read_dir(d) else { return };
    for e in rd.flatten() {
        let p = e.path();
        let n = e.file_name().to_string_lossy().to_string();
        let m = match e.file_type() { Ok(k) if k.is_symlink() => std::fs::metadata(&p), _ => e.metadata() };
        let Ok(m) = m else { continue };
        if m.is_dir() {
            if dep < 32 && !n.starts_with('.') && !n.starts_with('$') && n != "node_modules" { walk(&p, dep + 1, out, skip) }
        } else if let Some(x) = p.extension().and_then(|x| x.to_str()) {
            let xl = x.to_lowercase();
            let vid = VIDEO.contains(&xl.as_str()) && (xl != "ts" || m.len() > 1_000_000);
            if vid || IMAGE.contains(&xl.as_str()) {
                let t = m.modified().ok().and_then(|t| t.duration_since(UNIX_EPOCH).ok()).map(|d| d.as_millis() as u64).unwrap_or(0);
                out.push(Item { path: p.to_string_lossy().to_string(), name: n, t, size: m.len(), v: vid });
            } else {
                *skip.entry(xl).or_insert(0) += 1;
            }
        }
    }
}

fn make_thumb(p: &str, cache: PathBuf) -> Result<Vec<u8>, Box<dyn std::error::Error>> {
    if let Ok(b) = std::fs::read(&cache) { return Ok(b) }
    let mut d = ImageReader::open(p)?.with_guessed_format()?.into_decoder()?;
    let o = d.orientation().unwrap_or(Orientation::NoTransforms);
    let mut img = DynamicImage::from_decoder(d)?;
    img.apply_orientation(o);
    let img = img.thumbnail(360, 360).to_rgb8();
    let mut out = Vec::new();
    JpegEncoder::new_with_quality(&mut out, 80).encode_image(&img)?;
    let _ = std::fs::write(&cache, &out);
    Ok(out)
}

#[tauri::command]
async fn scan(root: String) -> Result<Vec<Item>, String> {
    tauri::async_runtime::spawn_blocking(move || { let mut v = vec![]; walk(Path::new(&root), 0, &mut v, &mut Default::default()); v })
        .await.map_err(|e| e.to_string())
}

#[tauri::command]
async fn thumb(app: AppHandle, path: String, t: u64) -> Result<Response, String> {
    let dir = app.path().app_cache_dir().map_err(|e| e.to_string())?.join("thumbs");
    let _ = std::fs::create_dir_all(&dir);
    let mut h = DefaultHasher::new();
    (&path, t).hash(&mut h);
    let cache = dir.join(format!("{:x}.jpg", h.finish()));
    tauri::async_runtime::spawn_blocking(move || make_thumb(&path, cache).map(Response::new).map_err(|e| e.to_string()))
        .await.map_err(|e| e.to_string())?
}

#[tauri::command]
async fn read(path: String) -> Result<Response, String> {
    std::fs::read(path).map(Response::new).map_err(|e| e.to_string())
}

#[tauri::command]
fn save(req: tauri::ipc::Request<'_>) -> Result<(), String> {
    let tauri::ipc::InvokeBody::Raw(b) = req.body() else { return Err("bad body".into()) };
    let h = req.headers().get("x-path").and_then(|v| v.to_str().ok()).ok_or("no path")?;
    let p = percent_encoding::percent_decode_str(h).decode_utf8().map_err(|e| e.to_string())?.to_string();
    if let Some(d) = Path::new(&p).parent() { ensure_dir(d)?; }
    std::fs::write(p, b).map_err(|e| e.to_string())
}

fn ensure_dir(d: &Path) -> Result<(), String> {
    let fresh = !d.exists();
    std::fs::create_dir_all(d).map_err(|e| e.to_string())?;
    #[cfg(windows)]
    if fresh && d.file_name().map_or(false, |n| n.to_string_lossy().starts_with(".PhotosLite")) {
        use std::os::windows::process::CommandExt;
        let _ = std::process::Command::new("attrib").arg("+h").arg(d).creation_flags(0x08000000).status();
    }
    let _ = fresh;
    Ok(())
}

fn ffcmd(ff: &Option<String>) -> std::process::Command {
    let mut p = PathBuf::from("ffmpeg");
    if let Some(s) = ff.as_ref().map(|s| s.trim()).filter(|s| !s.is_empty()) {
        p = PathBuf::from(s);
        if p.is_dir() { p = p.join("ffmpeg.exe"); }
    } else if let Some(d) = std::env::current_exe().ok().and_then(|e| e.parent().map(|d| d.to_path_buf())) {
        for n in ["ffmpeg.exe", "ffmpeg"] { if d.join(n).exists() { p = d.join(n); break; } }
    }
    #[allow(unused_mut)]
    let mut c = std::process::Command::new(p);
    #[cfg(windows)]
    { use std::os::windows::process::CommandExt; c.creation_flags(0x08000000); }
    c
}

#[tauri::command]
async fn ffcheck(ff: Option<String>) -> Result<String, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let o = ffcmd(&ff).arg("-version").output().map_err(|e| format!("ffmpeg: {}", e))?;
        Ok(String::from_utf8_lossy(&o.stdout).lines().next().unwrap_or("ffmpeg").to_string())
    }).await.map_err(|e| e.to_string())?
}

#[tauri::command]
async fn vstrip(ff: Option<String>, path: String, n: u32, dur: f64) -> Result<Response, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let vf = format!("fps={}/{:.3},scale=-2:56,tile={}x1", n, dur, n);
        let o = ffcmd(&ff).args(["-v", "error", "-i", path.as_str(), "-an", "-vf", vf.as_str(), "-frames:v", "1", "-f", "mjpeg", "pipe:1"])
            .output().map_err(|e| e.to_string())?;
        if o.stdout.is_empty() { return Err(String::from_utf8_lossy(&o.stderr).to_string()) }
        Ok(Response::new(o.stdout))
    }).await.map_err(|e| e.to_string())?
}

#[tauri::command]
async fn vthumb(app: AppHandle, ff: Option<String>, path: String, t: u64) -> Result<Response, String> {
    let dir = app.path().app_cache_dir().map_err(|e| e.to_string())?.join("thumbs");
    let _ = std::fs::create_dir_all(&dir);
    let mut h = DefaultHasher::new();
    (&path, t, "v").hash(&mut h);
    let cache = dir.join(format!("{:x}.jpg", h.finish()));
    tauri::async_runtime::spawn_blocking(move || {
        if let Ok(b) = std::fs::read(&cache) { return Ok(Response::new(b)) }
        for ss in ["1", "0"] {
            let o = ffcmd(&ff).args(["-v", "error", "-ss", ss, "-i", path.as_str(), "-frames:v", "1", "-vf", "scale=360:-2", "-f", "mjpeg", "pipe:1"])
                .output().map_err(|e| e.to_string())?;
            if !o.stdout.is_empty() { let _ = std::fs::write(&cache, &o.stdout); return Ok(Response::new(o.stdout)) }
        }
        Err("no frame".to_string())
    }).await.map_err(|e| e.to_string())?
}

#[tauri::command]
async fn vexport(ff: Option<String>, input: String, output: String, segs: Vec<(f64, f64)>, vf: String, mute: bool) -> Result<(), String> {
    tauri::async_runtime::spawn_blocking(move || {
        if let Some(d) = Path::new(&output).parent() { ensure_dir(d)?; }
        let run = |audio: bool| -> Result<std::process::Output, String> {
            let n = segs.len();
            let mut g = String::new();
            for (i, (s, e)) in segs.iter().enumerate() {
                g += &format!("[0:v]trim=start={:.3}:end={:.3},setpts=PTS-STARTPTS[v{}];", s, e, i);
                if audio { g += &format!("[0:a]atrim=start={:.3}:end={:.3},asetpts=PTS-STARTPTS[a{}];", s, e, i); }
            }
            for i in 0..n { g += &format!("[v{}]", i); if audio { g += &format!("[a{}]", i); } }
            g += &format!("concat=n={}:v=1:a={}[cv]{};", n, if audio { 1 } else { 0 }, if audio { "[ca]" } else { "" });
            g += &format!("[cv]{}[ov]", if vf.is_empty() { "null" } else { vf.as_str() });
            let mut c = ffcmd(&ff);
            c.args(["-y", "-v", "error", "-i", input.as_str(), "-filter_complex", g.as_str(), "-map", "[ov]"]);
            if audio { c.args(["-map", "[ca]", "-c:a", "aac", "-b:a", "192k"]); } else { c.arg("-an"); }
            c.args(["-c:v", "libx264", "-preset", "veryfast", "-crf", "18", "-pix_fmt", "yuv420p", "-movflags", "+faststart", output.as_str()]);
            c.output().map_err(|e| format!("ffmpeg: {}", e))
        };
        let mut o = run(!mute)?;
        if !o.status.success() && !mute {
            let err = String::from_utf8_lossy(&o.stderr).to_string();
            if err.contains("matches no streams") || err.contains("Stream specifier") { o = run(false)?; }
        }
        if !o.status.success() {
            return Err(String::from_utf8_lossy(&o.stderr).lines().last().unwrap_or("ffmpeg failed").to_string());
        }
        Ok(())
    }).await.map_err(|e| e.to_string())?
}

#[tauri::command]
async fn scanstat(root: String) -> Result<Vec<(String, u32)>, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let (mut v, mut s) = (vec![], std::collections::BTreeMap::new());
        walk(Path::new(&root), 0, &mut v, &mut s);
        let mut list: Vec<(String, u32)> = s.into_iter().collect();
        list.sort_by(|a, b| b.1.cmp(&a.1));
        list
    }).await.map_err(|e| e.to_string())
}

#[tauri::command]
async fn vplayable(app: AppHandle, ff: Option<String>, path: String, t: u64, enc: bool) -> Result<String, String> {
    let dir = app.path().app_cache_dir().map_err(|e| e.to_string())?.join("play");
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let mut h = DefaultHasher::new();
    (&path, t, enc).hash(&mut h);
    let out = dir.join(format!("{:x}.mp4", h.finish()));
    tauri::async_runtime::spawn_blocking(move || {
        if out.exists() { return Ok(out.to_string_lossy().to_string()) }
        let tmp = out.with_extension("part.mp4");
        let codec: &[&str] = if enc { &["-c:v","libx264","-preset","veryfast","-crf","22","-pix_fmt","yuv420p","-c:a","aac"] } else { &["-c","copy"] };
        let o = ffcmd(&ff).args(["-y","-v","error","-i",path.as_str()]).args(codec).args(["-movflags","+faststart"]).arg(&tmp).output().map_err(|e| e.to_string())?;
        if !o.status.success() { return Err(String::from_utf8_lossy(&o.stderr).to_string()) }
        std::fs::rename(&tmp, &out).map_err(|e| e.to_string())?;
        Ok(out.to_string_lossy().to_string())
    }).await.map_err(|e| e.to_string())?
}

#[derive(Serialize)]
struct Win { id: u32, x: i32, y: i32, w: u32, h: u32 }
#[derive(Serialize)]
struct Shot { path: String, x: i32, y: i32, w: u32, h: u32, cx: i32, cy: i32, windows: Vec<Win> }

#[tauri::command]
async fn capture(app: AppHandle) -> Result<Shot, String> {
    let c = app.cursor_position().map_err(|e| e.to_string())?;
    let (cx, cy) = (c.x as i32, c.y as i32);
    let dir = app.path().app_cache_dir().map_err(|e| e.to_string())?.join("shots");
    tauri::async_runtime::spawn_blocking(move || -> Result<Shot, String> {
        std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
        let window_list = xcap::Window::all().unwrap_or_default();
        let windows: Vec<Win> = window_list.iter().filter_map(|w| {
            if w.is_minimized().unwrap_or(true) { return None }
            #[cfg(windows)]
            if w.id().map(ghost).unwrap_or(true) { return None }
            let title = w.title().unwrap_or_default();
            if title.is_empty() || title == "Program Manager" { return None }
            #[allow(unused_mut)]
            let mut win = Win { id: w.id().ok()?, x: w.x().ok()?, y: w.y().ok()?, w: w.width().ok()?, h: w.height().ok()? };
            #[cfg(windows)]
            if let Some(f) = frame(win.id) { win.x = f.l; win.y = f.t; win.w = (f.r - f.l).max(1) as u32; win.h = (f.b - f.t).max(1) as u32; }
            Some(win)
        }).collect();
        let m = xcap::Monitor::from_point(cx, cy).map_err(|e| e.to_string())?;
        let img = m.capture_image().map_err(|e| e.to_string())?;
        let ms = std::time::SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_millis()).unwrap_or(0);
        let path = dir.join(format!("{}.png", ms));
        img.save(&path).map_err(|e| e.to_string())?;
        Ok(Shot { path: path.to_string_lossy().to_string(), x: m.x().map_err(|e| e.to_string())?, y: m.y().map_err(|e| e.to_string())?, w: img.width(), h: img.height(), cx, cy, windows })
    }).await.map_err(|e| e.to_string())?
}

#[repr(C)]
#[derive(Default)]
struct Rc { l: i32, t: i32, r: i32, b: i32 }
#[cfg(windows)]
#[link(name = "user32")]
extern "system" { fn GetWindowLongW(h: isize, i: i32) -> i32; fn GetClassNameW(h: isize, s: *mut u16, n: i32) -> i32; }
#[cfg(windows)]
#[link(name = "dwmapi")]
extern "system" { fn DwmGetWindowAttribute(h: isize, a: u32, p: *mut Rc, n: u32) -> i32; }

#[cfg(windows)]
fn frame(id: u32) -> Option<Rc> {
    let mut f = Rc::default();
    (unsafe { DwmGetWindowAttribute(id as i32 as isize, 9, &mut f, 16) } == 0).then_some(f)
}

#[cfg(windows)]
fn ghost(id: u32) -> bool {
    let h = id as i32 as isize;
    let (mut c, mut name) = (Rc::default(), [0u16; 64]);
    unsafe {
        let cloaked = DwmGetWindowAttribute(h, 14, &mut c, 4) == 0 && c.l != 0;
        let n = GetClassNameW(h, name.as_mut_ptr(), 64).max(0) as usize;
        let class = String::from_utf16_lossy(&name[..n]);
        cloaked || GetWindowLongW(h, -20) & 0xA0 != 0 || class == "Progman" || class == "WorkerW"
    }
}

static TRAY_GLASS: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
static TRAY_TEXT: std::sync::Mutex<Vec<String>> = std::sync::Mutex::new(Vec::new());

#[tauri::command]
fn set_tray_text(text: Vec<String>) {
    if let Ok(mut t) = TRAY_TEXT.lock() { *t = text }
}

static TRAY_ON: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
use std::sync::atomic::Ordering::SeqCst;

#[tauri::command]
fn set_tray(app: AppHandle, on: bool, glass: Option<bool>) -> Result<(), String> {
    if let Some(g) = glass { TRAY_GLASS.store(g, SeqCst) }
    TRAY_ON.store(on, SeqCst);
    #[cfg(windows)]
    tray::refresh();
    if !on && glass.is_none() { show_main(&app) }
    Ok(())
}

/// Own tray icon on its own thread and message loop, independent of the Tauri event loop.
#[cfg(windows)]
mod tray {
    use super::{show_main, SeqCst, TRAY_GLASS, TRAY_ON, TRAY_TEXT};
    use std::sync::{atomic::AtomicIsize, OnceLock};
    use tauri::{AppHandle, Emitter};
    use windows::core::{w, PCWSTR};
    use windows::Win32::Foundation::*;
    use windows::Win32::System::LibraryLoader::GetModuleHandleW;
    use windows::Win32::UI::Shell::*;
    use windows::Win32::UI::WindowsAndMessaging::*;

    static APP: OnceLock<AppHandle> = OnceLock::new();
    static WINDOW: AtomicIsize = AtomicIsize::new(0);
    const CLICK: u32 = WM_APP + 1;
    const REFRESH: u32 = WM_APP + 2;

    pub fn refresh() {
        let h = WINDOW.load(SeqCst);
        if h != 0 { unsafe { let _ = PostMessageW(HWND(h as *mut _), REFRESH, WPARAM(0), LPARAM(0)); } }
    }

    unsafe fn icon(h: HWND, add: bool) {
        let mut d = NOTIFYICONDATAW { cbSize: std::mem::size_of::<NOTIFYICONDATAW>() as u32, hWnd: h, uID: 1, ..Default::default() };
        let _ = Shell_NotifyIconW(NIM_DELETE, &d);
        if !add { return }
        d.uFlags = NIF_MESSAGE | NIF_ICON | NIF_TIP;
        d.uCallbackMessage = CLICK;
        let exe: Vec<u16> = std::env::current_exe().unwrap_or_default().to_string_lossy().encode_utf16().chain(Some(0)).collect();
        let module = GetModuleHandleW(None).unwrap_or_default();
        d.hIcon = ExtractIconW(HINSTANCE::from(module), PCWSTR(exe.as_ptr()), 0);
        for (i, c) in "Photos Lite".encode_utf16().enumerate() { d.szTip[i] = c; }
        let _ = Shell_NotifyIconW(NIM_ADD, &d);
    }

    unsafe fn menu(h: HWND, app: &AppHandle) {
        if TRAY_GLASS.load(SeqCst) {
            let mut p = POINT::default();
            let _ = GetCursorPos(&mut p);
            let _ = SetForegroundWindow(h);
            let _ = app.emit("tray-menu", (p.x, p.y));
            return;
        }
        let Ok(m) = CreatePopupMenu() else { return };
        let text = TRAY_TEXT.lock().map(|t| t.clone()).unwrap_or_default();
        for (i, fallback) in ["開啟 Photos Lite", "截圖", "OCR 截圖", "結束"].iter().enumerate() {
            let label: Vec<u16> = text.get(i).map(String::as_str).unwrap_or(fallback).encode_utf16().chain(Some(0)).collect();
            let _ = AppendMenuW(m, MF_STRING, i + 1, PCWSTR(label.as_ptr()));
        }
        let mut p = POINT::default();
        let _ = GetCursorPos(&mut p);
        let _ = SetForegroundWindow(h);
        let chosen = TrackPopupMenu(m, TPM_RETURNCMD | TPM_RIGHTBUTTON, p.x, p.y, 0, h, None).0;
        let _ = DestroyMenu(m);
        match chosen {
            1 => show_main(app),
            2 => { let _ = app.emit("tray-cmd", "shot"); }
            3 => { let _ = app.emit("tray-cmd", "ocr"); }
            4 => app.exit(0),
            _ => {}
        }
    }

    unsafe extern "system" fn proc(h: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
        if msg == REFRESH { icon(h, TRAY_ON.load(SeqCst)); return LRESULT(0) }
        if msg == CLICK {
            if let Some(app) = APP.get() {
                match lp.0 as u32 & 0xFFFF {
                    WM_LBUTTONUP | WM_LBUTTONDBLCLK => show_main(app),
                    WM_RBUTTONUP => menu(h, app),
                    _ => {}
                }
            }
            return LRESULT(0)
        }
        DefWindowProcW(h, msg, wp, lp)
    }

    pub fn start(app: AppHandle) {
        let _ = APP.set(app);
        std::thread::spawn(|| unsafe {
            let instance = HINSTANCE::from(GetModuleHandleW(None).unwrap_or_default());
            let class = w!("PhotosLiteTray");
            RegisterClassW(&WNDCLASSW { lpfnWndProc: Some(proc), hInstance: instance, lpszClassName: class, ..Default::default() });
            let Ok(h) = CreateWindowExW(WINDOW_EX_STYLE(0), class, w!(""), WS_OVERLAPPED, 0, 0, 0, 0, HWND::default(), HMENU::default(), instance, None) else { return };
            WINDOW.store(h.0 as isize, SeqCst);
            icon(h, TRAY_ON.load(SeqCst));
            let mut m = MSG::default();
            while GetMessageW(&mut m, HWND::default(), 0, 0).0 > 0 {
                let _ = TranslateMessage(&m);
                DispatchMessageW(&m);
            }
        });
    }
}

#[tauri::command]
fn open_main(app: AppHandle) { show_main(&app) }

#[tauri::command]
fn quit_app(app: AppHandle) { app.exit(0) }

fn show_main(app: &AppHandle) {
    if let Some(w) = app.get_webview_window("main") { let _ = w.show(); let _ = w.unminimize(); let _ = w.set_always_on_top(true); let _ = w.set_always_on_top(false); let _ = w.set_focus(); }
}

#[tauri::command]
fn set_autostart(on: bool, hidden: bool) -> Result<(), String> {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        let exe = std::env::current_exe().map_err(|e| e.to_string())?;
        let value = format!("\"{}\"{}", exe.display(), if hidden { " --hidden" } else { "" });
        let key = r"HKCU\Software\Microsoft\Windows\CurrentVersion\Run";
        let mut cmd = std::process::Command::new("reg");
        if on { cmd.args(["add", key, "/v", "PhotosLite", "/t", "REG_SZ", "/d", &value, "/f"]); }
        else { cmd.args(["delete", key, "/v", "PhotosLite", "/f"]); }
        let status = cmd.creation_flags(0x0800_0000).status().map_err(|e| e.to_string())?;
        if on && !status.success() { return Err("autostart failed".into()) }
    }
    Ok(())
}

#[tauri::command]
async fn capture_window(id: u32, path: String) -> Result<(), String> {
    tauri::async_runtime::spawn_blocking(move || -> Result<(), String> {
        let list = xcap::Window::all().map_err(|e| e.to_string())?;
        let w = list.iter().find(|w| w.id().ok() == Some(id)).ok_or("window gone")?;
        let mut img = w.capture_image().map_err(|e| e.to_string())?;
        if img.pixels().all(|p| p.0[0] == 0 && p.0[1] == 0 && p.0[2] == 0) { return Err("blank".into()) }
        let black = |x: u32, y: u32| { let p = img.get_pixel(x, y).0; p[0] == 0 && p[1] == 0 && p[2] == 0 };
        let (iw, ih) = img.dimensions();
        let (mut l, mut t, mut r, mut b) = (0, 0, iw, ih);
        while r > 1 && iw - r < 48 && (0..ih).all(|y| black(r - 1, y)) { r -= 1 }
        while b > 1 && ih - b < 48 && (0..iw).all(|x| black(x, b - 1)) { b -= 1 }
        while l + 1 < r && l < 48 && (0..ih).all(|y| black(l, y)) { l += 1 }
        while t + 1 < b && t < 48 && (0..iw).all(|x| black(x, t)) { t += 1 }
        #[allow(unused_mut)]
        let (mut cw, mut ch) = (r - l, b - t);
        #[cfg(windows)]
        if let Some(f) = frame(id) { cw = cw.min((f.r - f.l).max(1) as u32); ch = ch.min((f.b - f.t).max(1) as u32); }
        img = image::imageops::crop_imm(&img, l, t, cw, ch).to_image();
        img.save(&path).map_err(|e| e.to_string())
    }).await.map_err(|e| e.to_string())?
}

#[tauri::command]
async fn copy_image(path: String) -> Result<(), String> {
    let img = image::open(&path).map_err(|e| e.to_string())?.to_rgba8();
    let (w, h) = (img.width() as usize, img.height() as usize);
    let data = arboard::ImageData { width: w, height: h, bytes: img.into_raw().into() };
    arboard::Clipboard::new().and_then(|mut c| c.set_image(data)).map_err(|e| e.to_string())
}

#[tauri::command]
async fn name_audio() -> Result<(), String> {
    #[cfg(windows)]
    tauri::async_runtime::spawn_blocking(|| mixer::rename("Photos Lite").map_err(|e| e.to_string()))
        .await.map_err(|e| e.to_string())??;
    Ok(())
}

#[cfg(windows)]
mod mixer {
    use std::collections::HashMap;
    use windows::core::{Interface, Result, HSTRING};
    use windows::Win32::Foundation::CloseHandle;
    use windows::Win32::Media::Audio::*;
    use windows::Win32::System::Com::*;
    use windows::Win32::System::Diagnostics::ToolHelp::*;

    pub fn rename(name: &str) -> Result<()> {
        unsafe {
            let mut parents = HashMap::new();
            let snap = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0)?;
            let mut e = PROCESSENTRY32W { dwSize: std::mem::size_of::<PROCESSENTRY32W>() as u32, ..Default::default() };
            if Process32FirstW(snap, &mut e).is_ok() {
                loop {
                    parents.insert(e.th32ProcessID, e.th32ParentProcessID);
                    if Process32NextW(snap, &mut e).is_err() { break }
                }
            }
            let _ = CloseHandle(snap);
            let me = std::process::id();
            let ours = |mut p: u32| (0..8).any(|_| { if p == me { return true } p = *parents.get(&p).unwrap_or(&0); false });

            let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
            let devices: IMMDeviceEnumerator = CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)?;
            let manager: IAudioSessionManager2 = devices.GetDefaultAudioEndpoint(eRender, eConsole)?.Activate(CLSCTX_ALL, None)?;
            let list = manager.GetSessionEnumerator()?;
            let icon = std::env::current_exe().map(|p| format!("{},0", p.display())).unwrap_or_default();
            for i in 0..list.GetCount()? {
                let s: IAudioSessionControl2 = list.GetSession(i)?.cast()?;
                if s.GetProcessId().map(|p| p != 0 && ours(p)).unwrap_or(false) {
                    s.SetDisplayName(&HSTRING::from(name), std::ptr::null())?;
                    s.SetIconPath(&HSTRING::from(icon.as_str()), std::ptr::null())?;
                }
            }
        }
        Ok(())
    }
}

const OCR_PS: &str = r#"param([string]$p)
$ErrorActionPreference='Stop'
[Console]::OutputEncoding=[Text.Encoding]::UTF8
Add-Type -AssemblyName System.Runtime.WindowsRuntime
$null=[Windows.Media.Ocr.OcrEngine,Windows.Foundation,ContentType=WindowsRuntime]
$null=[Windows.Storage.StorageFile,Windows.Storage,ContentType=WindowsRuntime]
$null=[Windows.Graphics.Imaging.BitmapDecoder,Windows.Graphics,ContentType=WindowsRuntime]
$as=([System.WindowsRuntimeSystemExtensions].GetMethods()|?{$_.Name -eq 'AsTask' -and $_.GetParameters().Count -eq 1 -and $_.GetParameters()[0].ParameterType.Name -eq 'IAsyncOperation`1'})[0]
function W($o,$t){$k=$as.MakeGenericMethod($t).Invoke($null,@($o));$k.Wait(-1)|Out-Null;$k.Result}
$f=W ([Windows.Storage.StorageFile]::GetFileFromPathAsync($p)) ([Windows.Storage.StorageFile])
$s=W ($f.OpenAsync([Windows.Storage.FileAccessMode]::Read)) ([Windows.Storage.Streams.IRandomAccessStream])
$d=W ([Windows.Graphics.Imaging.BitmapDecoder]::CreateAsync($s)) ([Windows.Graphics.Imaging.BitmapDecoder])
$b=W ($d.GetSoftwareBitmapAsync()) ([Windows.Graphics.Imaging.SoftwareBitmap])
$e=[Windows.Media.Ocr.OcrEngine]::TryCreateFromUserProfileLanguages()
$r=W ($e.RecognizeAsync($b)) ([Windows.Media.Ocr.OcrResult])
$n=0;$r.Lines|%{$n++;$ln=$n;$_.Words|%{$b=$_.BoundingRect;[pscustomobject]@{text=$_.Text;line=$ln;x=$b.X;y=$b.Y;w=$b.Width;h=$b.Height}}}|ConvertTo-Json -Compress
"#;

#[tauri::command]
async fn ocr(app: AppHandle, path: String) -> Result<String, String> {
    let dir = app.path().app_cache_dir().map_err(|e| e.to_string())?;
    tauri::async_runtime::spawn_blocking(move || {
        std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
        let ps = dir.join("ocr.ps1");
        std::fs::write(&ps, OCR_PS).map_err(|e| e.to_string())?;
        #[allow(unused_mut)]
        let mut c = std::process::Command::new("powershell");
        c.args(["-NoProfile","-NonInteractive","-ExecutionPolicy","Bypass","-File"]).arg(&ps).args(["-p", path.as_str()]);
        #[cfg(windows)]
        { use std::os::windows::process::CommandExt; c.creation_flags(0x08000000); }
        let o = c.output().map_err(|e| e.to_string())?;
        if o.status.success() { Ok(String::from_utf8_lossy(&o.stdout).to_string()) } else { Err(String::from_utf8_lossy(&o.stderr).to_string()) }
    }).await.map_err(|e| e.to_string())?
}

#[tauri::command]
fn open_url(url: String) {
    if url.starts_with("http://") || url.starts_with("https://") {
        let _ = std::process::Command::new("explorer").arg(url).spawn();
    }
}

#[tauri::command]
async fn copyfiles(paths: Vec<String>) -> Result<(), String> {
    tauri::async_runtime::spawn_blocking(move || {
        let list = paths.iter().map(|p| format!("'{}'", p.replace('\'', "''"))).collect::<Vec<_>>().join(",");
        let cmd = format!("Set-Clipboard -LiteralPath {}", list);
        #[allow(unused_mut)]
        let mut c = std::process::Command::new("powershell");
        c.args(["-NoProfile", "-NonInteractive", "-Command", cmd.as_str()]);
        #[cfg(windows)]
        { use std::os::windows::process::CommandExt; c.creation_flags(0x08000000); }
        let o = c.output().map_err(|e| e.to_string())?;
        if o.status.success() { Ok(()) } else { Err(String::from_utf8_lossy(&o.stderr).to_string()) }
    }).await.map_err(|e| e.to_string())?
}

#[tauri::command]
fn mv(from: String, to: String) -> Result<(), String> {
    let t = Path::new(&to);
    if t.exists() { return Err("exists".into()) }
    if let Some(d) = t.parent() { ensure_dir(d)?; }
    std::fs::rename(&from, t).map_err(|e| e.to_string())
}

#[tauri::command]
fn purge(paths: Vec<String>) -> Result<(), String> {
    for p in paths { std::fs::remove_file(p).map_err(|e| e.to_string())?; }
    Ok(())
}

#[tauri::command]
fn reveal(path: String) {
    let _ = std::process::Command::new("explorer").arg(format!("/select,{}", path)).spawn();
}

#[tauri::command]
fn watch(app: AppHandle, st: State<Watch>, roots: Vec<String>) -> Result<(), String> {
    let mut w = notify::recommended_watcher(move |_: notify::Result<notify::Event>| { let _ = app.emit("fs-change", ()); })
        .map_err(|e| e.to_string())?;
    for root in roots { let _ = w.watch(Path::new(&root), RecursiveMode::Recursive); }
    *st.0.lock().unwrap() = Some(w);
    Ok(())
}

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| show_main(app)))
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_drag::init())
        .plugin(tauri_plugin_global_shortcut::Builder::new().build())
        .manage(Watch(Mutex::new(None)))
        .invoke_handler(tauri::generate_handler![scan, thumb, read, save, watch, mv, purge, reveal, ffcheck, vstrip, vthumb, vexport, copyfiles, scanstat, vplayable, capture, capture_window, copy_image, name_audio, set_tray, set_tray_text, set_autostart, open_main, quit_app, ocr, open_url])
        .setup(|app| {
            #[cfg(windows)]
            tray::start(app.handle().clone());
            if std::env::args().any(|a| a == "--hidden") && set_tray(app.handle().clone(), true, None).is_ok() {
                if let Some(w) = app.get_webview_window("main") { let _ = w.hide(); }
            }
            Ok(())
        })
        .on_window_event(|w, e| if let tauri::WindowEvent::CloseRequested { api, .. } = e {
            if w.label() == "main" && TRAY_ON.load(SeqCst) { api.prevent_close(); let _ = w.hide(); }
        })
        .run(tauri::generate_context!())
        .expect("error while running Photos Lite");
}
