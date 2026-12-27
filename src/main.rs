#![windows_subsystem = "windows"]

mod gif_loader;
mod render;

use gif_loader::{load_gif, Gif};
use render::Renderer;
use serde::{Deserialize, Serialize};
use std::ffi::c_void;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Mutex, MutexGuard, OnceLock};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
use windows::core::PCWSTR;
use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, POINT, RECT, WPARAM};
use windows::Win32::Graphics::Gdi::{
    CreateCompatibleDC, CreateDIBSection, CreateFontW, DeleteDC, DeleteObject, DrawTextW, GetDC,
    GetMonitorInfoW, MonitorFromRect, ReleaseDC, SelectObject, SetBkMode, SetTextColor,
    UpdateWindow, AC_SRC_ALPHA, AC_SRC_OVER, BI_RGB, BITMAPINFO, BITMAPINFOHEADER, BLENDFUNCTION,
    CLEARTYPE_QUALITY, DEFAULT_CHARSET, DIB_RGB_COLORS, DT_CALCRECT, DT_CENTER, DT_NOPREFIX,
    DT_WORDBREAK, MONITOR_DEFAULTTONEAREST, MONITORINFO, TRANSPARENT,
};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::SystemInformation::GetTickCount;
use windows::Win32::UI::Input::KeyboardAndMouse::{GetLastInputInfo, LASTINPUTINFO, ReleaseCapture, SetCapture};
use windows::Win32::UI::Shell::{
    Shell_NotifyIconW, NIF_ICON, NIF_MESSAGE, NIF_TIP, NIM_ADD, NIM_DELETE, NOTIFYICONDATAW,
};
use winreg::enums::{HKEY_CURRENT_USER, KEY_READ, KEY_SET_VALUE};
use winreg::RegKey;
use windows::Win32::UI::WindowsAndMessaging::{
    AppendMenuW, CreatePopupMenu, CreateWindowExW, DefWindowProcW, DestroyMenu,
    DispatchMessageW, GetCursorPos, GetMessageW, GetSystemMetrics, GetWindowLongPtrW, HMENU,
    LoadCursorW, LoadImageW, PostQuitMessage, RegisterClassW, SendMessageW, SetForegroundWindow,
    SetTimer, SetWindowLongPtrW, SetWindowPos, ShowWindow, SystemParametersInfoW, TrackPopupMenu,
    TranslateMessage, UpdateLayeredWindow, CS_HREDRAW, CS_VREDRAW, GWL_EXSTYLE,
    HWND_NOTOPMOST, HWND_TOPMOST, ICON_BIG, ICON_SMALL, IDC_ARROW, IMAGE_ICON, LR_LOADFROMFILE,
    MENU_ITEM_FLAGS, MF_CHECKED, MF_POPUP, MF_SEPARATOR, MF_STRING, MSG, SM_CXSCREEN,
    SM_CYSCREEN, SPI_GETWORKAREA, SW_HIDE, SW_SHOWNOACTIVATE, SWP_FRAMECHANGED, SWP_NOACTIVATE,
    SWP_NOMOVE, SWP_NOSIZE, TPM_RETURNCMD, TPM_RIGHTBUTTON, ULW_ALPHA, WINDOW_EX_STYLE,
    WINDOW_STYLE, WM_APP, WM_CONTEXTMENU, WM_DESTROY, WM_ERASEBKGND, WM_LBUTTONDOWN, WM_LBUTTONUP,
    WM_MOUSEMOVE, WM_PAINT, WM_RBUTTONUP, WM_SETICON, WM_TIMER, WNDCLASSW, WS_EX_LAYERED,
    WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW, WS_EX_TOPMOST, WS_EX_TRANSPARENT, WS_POPUP,
};

const MEME_DIR_NAME: &str = "meme-picked";
const CHARACTERS: [&str; 4] = ["all", "一二", "布布", "一二布布"];
const SIZE_PRESETS: [i32; 4] = [90, 130, 180, 240];
const MOVABLE_KEYWORDS: [&str; 12] = ["走", "跑", "跳", "出行", "大步", "骑", "滑板", "电驴", "舞", "木马", "拳击", "游玩"];
const NO_MIRROR_BASES: [&str; 22] = [
    "布布_中国队加油",
    "一二_中国队加油",
    "一二_惊讶",
    "一二_看戏",
    "一二布布_摸摸头",
    "布布_摆摊",
    "一二_喝可乐",
    "一二_喝奶茶",
    "一二_干杯",
    "一二_开车",
    "一二_戴黄帽",
    "一二_拜年",
    "一二_摆摊",
    "一二_过年拨浪鼓",
    "一二_追剧",
    "一二_理直气壮",
    "一二布布_水枪没水",
    "布布_加油",
    "布布_喝可乐",
    "布布_喝汤",
    "布布_拿包包2",
    "布布_吃面",
];
const TRANSITION_BASE: &str = "一二布布_合作";

const GRAVITY: f32 = 3200.0;
const RESTITUTION: f32 = 0.55;
const MIN_BOUNCE: f32 = 140.0;
const GROUND_FRICTION: f32 = 1500.0;
const MAX_THROW: f32 = 3600.0;

const IDLE_MIN_MS: u64 = 10_000;
const IDLE_MAX_MS: u64 = 15_000;
const TYPING_THRESHOLD_MS: i64 = 15_000;
const TYPING_GAP_MS: i64 = 4500;
const TYPING_END_MS: i64 = 8000;
const SLEEP_IDLE_SEC: u32 = 180;
const STRETCH_MS: i64 = 45 * 60 * 1000;
const SHAKE_WINDOW_MS: i64 = 1200;
const SHAKE_STEP_PX: i32 = 8;
const SHAKE_PATH_PX: f32 = 300.0;
const SHAKE_PATH_PX_FAST: f32 = 600.0;
const SHAKE_COOLDOWN_MS: i64 = 18_000;

const PHRASES: [&str; 12] = [
    "贴贴～", "嘿嘿", "一二来啦", "布布在想你", "摸摸头", "今天也要开心呀", "抱抱！", "啾咪～",
    "我在这儿呢", "记得劳逸结合哦", "嗷呜～", "最喜欢你啦",
];
const TYPING_BUBBLES: [&str; 4] = ["键盘要冒烟啦～", "喝口水再继续吧", "认真打字的样子最帅啦", "加油加油，我在陪着你"];
const TYPING_DONE_BUBBLES: [&str; 3] = ["打完啦？休息一下眼睛吧", "辛苦啦～", "搞定！摸摸头"];
const SHAKE_BUBBLES: [&str; 3] = ["在找什么呀？", "鼠标要被我甩晕啦～", "别晃啦别晃啦"];
const WELCOME_BUBBLES: [&str; 3] = ["你回来啦～", "想你了！", "欢迎回来～"];
const STRETCH_BUBBLES: [&str; 3] = ["坐太久啦，起来活动一下、喝口水吧～", "起来伸个懒腰吧！", "休息一下眼睛吧～"];

const SLEEP_KEYWORDS: [&str; 3] = ["睡觉", "躺卧", "靠肩睡"];
const SLEEP_FALLBACK: [&str; 3] = ["躺平", "打哈欠", "摆烂"];
const WAKE_KEYWORDS: [&str; 4] = ["睡醒", "醒来", "起床", "伸懒腰"];
const STRETCH_KEYWORDS: [&str; 6] = ["伸懒腰", "苍天", "打哈欠", "鼓掌", "拳击", "跳舞"];
const TYPING_KEYWORDS: [&str; 2] = ["用电脑", "上班"];

const TIMER_ID: usize = 1;
const TRAY_CB: u32 = WM_APP + 1;

const CMD_ACTION: u32 = 100;
const CMD_CHAR_BASE: u32 = 200;
const CMD_SIZE_BASE: u32 = 300;
const CMD_ROAM: u32 = 401;
const CMD_INTERACT: u32 = 402;
const CMD_TOPMOST: u32 = 403;
const CMD_HIDE: u32 = 501;
const CMD_SHOW: u32 = 502;
const CMD_QUIT: u32 = 503;
const CMD_OPACITY_BASE: u32 = 600;
const CMD_PLAY_BASE: u32 = 1000;
const CMD_RESET: u32 = 701;
const CMD_CLICK_THROUGH: u32 = 702;
const CMD_AUTOSTART: u32 = 703;

const OPACITY_PRESETS: [(f32, &str); 7] = [
    (1.0, "100%（不透明）"),
    (0.9, "90%"),
    (0.8, "80%"),
    (0.7, "70%"),
    (0.6, "60%"),
    (0.5, "50%"),
    (0.4, "40%"),
];

const PLAY_CATEGORY_ORDER: [&str; 9] = [
    "吃点啥",
    "喝点啥",
    "双人互动",
    "出去玩",
    "运动 / 健身",
    "日常 / 生活",
    "上班 / 学习",
    "摸鱼 / 放松",
    "卖萌 / 才艺",
];
const AUTOSTART_NAME: &str = "YiErBuBuDesktopPet";

static APP: OnceLock<Mutex<App>> = OnceLock::new();
static RNG_STATE: AtomicU64 = AtomicU64::new(0);

fn rand_u64() -> u64 {
    let mut s = RNG_STATE.load(Ordering::Relaxed);
    if s == 0 {
        s = SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_nanos() as u64).unwrap_or(0x9E3779B97F4A7C15) | 1;
    }
    s ^= s << 13;
    s ^= s >> 7;
    s ^= s << 17;
    RNG_STATE.store(s, Ordering::Relaxed);
    s
}
fn rand_f32() -> f32 { (rand_u64() >> 11) as f32 / ((1u64 << 53) as f32) }
fn rand_range(lo: f32, hi: f32) -> f32 { lo + rand_f32() * (hi - lo) }
fn rand_i32(n: usize) -> usize { if n == 0 { 0 } else { (rand_u64() % n as u64) as usize } }
fn pick_one<'a, T>(arr: &'a [T]) -> &'a T { &arr[rand_i32(arr.len())] }
fn idle_delay_ms() -> u64 { IDLE_MIN_MS + (rand_f32() * (IDLE_MAX_MS - IDLE_MIN_MS) as f32) as u64 }

fn wide(s: &str) -> Vec<u16> { s.encode_utf16().chain(Some(0)).collect() }
fn app_lock() -> MutexGuard<'static, App> { APP.get().expect("app init").lock().unwrap() }

#[derive(Clone, Serialize, Deserialize)]
struct Config {
    size: i32,
    x: Option<i32>,
    y: Option<i32>,
    roam: bool,
    interact: bool,
    always_on_top: bool,
    character: String,
    #[serde(default = "default_opacity")]
    opacity: f32,
    #[serde(default)]
    click_through: bool,
}
fn default_opacity() -> f32 { 1.0 }
impl Default for Config {
    fn default() -> Self {
        Config {
            size: 130, x: None, y: None, roam: true, interact: true, always_on_top: true,
            character: "all".into(), opacity: 1.0, click_through: false,
        }
    }
}

fn config_dir() -> PathBuf {
    if let Ok(appdata) = std::env::var("APPDATA") {
        PathBuf::from(appdata).join("一二布布桌宠")
    } else {
        PathBuf::from(".")
    }
}
fn config_path() -> PathBuf { config_dir().join("rust-config.json") }

fn load_config() -> Config {
    let mut cfg = Config::default();
    if let Ok(raw) = std::fs::read_to_string(config_path()) {
        if let Ok(c) = serde_json::from_str::<Config>(&raw) {
            cfg = c;
        }
    }
    cfg.size = match cfg.size {
        140 | 160 | 120 | 90 => 90,
        200 | 220 | 130 => 130,
        260 | 280 | 180 => 180,
        340 | 360 | 320 | 240 => 240,
        v if SIZE_PRESETS.contains(&v) => v,
        _ => 130,
    };
    if !CHARACTERS.contains(&cfg.character.as_str()) { cfg.character = "all".into(); }
    if !cfg.opacity.is_finite() { cfg.opacity = 1.0; }
    cfg.opacity = cfg.opacity.clamp(0.4, 1.0);
    cfg
}
fn save_config(cfg: &Config) {
    let dir = config_dir();
    let _ = std::fs::create_dir_all(&dir);
    if let Ok(s) = serde_json::to_string_pretty(cfg) {
        let _ = std::fs::write(config_path(), s);
    }
}

#[derive(Clone)]
struct Asset {
    base: String,
    character: String,
    action: String,
    path: PathBuf,
    movable: bool,
    has_text: bool,
    is_transition: bool,
}

fn find_meme_dir() -> Option<PathBuf> {
    let mut picked = Vec::new();
    if let Ok(p) = std::env::var("YIERBUBU_MEME_DIR") { picked.push(PathBuf::from(p)); }
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            picked.push(dir.join("asset").join(MEME_DIR_NAME));
            picked.push(dir.join("..").join("asset").join(MEME_DIR_NAME));
            picked.push(dir.join("..").join("..").join("asset").join(MEME_DIR_NAME));
            picked.push(dir.join("..").join("..").join("..").join("asset").join(MEME_DIR_NAME));
        }
    }
    if let Ok(cwd) = std::env::current_dir() {
        picked.push(cwd.join("asset").join(MEME_DIR_NAME));
        picked.push(cwd.join("..").join("asset").join(MEME_DIR_NAME));
    }
    if let Some(p) = picked.iter().find(|p| p.is_dir()) {
        return Some(p.clone());
    }
    // 回退：只放了全量包 asset/meme/ 时也能运行
    let full_roots: Vec<PathBuf> = picked.iter().filter_map(|p| {
        if p.ends_with(MEME_DIR_NAME) { p.parent().map(|parent| parent.join("meme")) } else { None }
    }).collect();
    full_roots.into_iter().find(|p| p.is_dir())
}

fn scan_assets() -> Vec<Asset> {
    let dir = match find_meme_dir() {
        Some(d) => d,
        None => return Vec::new(),
    };
    let mut list = Vec::new();
    let rd = match std::fs::read_dir(&dir) { Ok(r) => r, Err(_) => return list };
    for e in rd.flatten() {
        let path = e.path();
        let ext = path.extension().and_then(|s| s.to_str()).unwrap_or("").to_ascii_lowercase();
        if !["gif", "jpg", "jpeg", "png", "webp"].contains(&ext.as_str()) { continue; }
        let base = path.file_stem().and_then(|s| s.to_str()).unwrap_or("").to_string();
        let idx = match base.find('_') { Some(i) => i, None => continue };
        let prefix = &base[..idx];
        if !CHARACTERS.contains(&prefix) || prefix == "all" { continue; }
        let action = base[idx + 1..].to_string();
        let movable = MOVABLE_KEYWORDS.iter().any(|k| action.contains(k));
        let has_text = NO_MIRROR_BASES.contains(&base.as_str());
        list.push(Asset {
            base: base.clone(),
            character: prefix.to_string(),
            action,
            path,
            movable,
            has_text,
            is_transition: base == TRANSITION_BASE,
        });
    }
    list.sort_by(|a, b| a.base.cmp(&b.base));
    list
}

#[derive(Clone, Copy, PartialEq)]
enum Mode { Idle, Roam, Action, Transition, Sleep }

struct Physics { vx: f32, vy: f32, last: Instant }
#[derive(Clone)]
struct Walk { start_x: f32, target_x: f32, start: Instant, dur_ms: f32, y: i32 }
struct Bubble { text: String, until: Instant }

struct Activity {
    prev_input_tick: u32,
    last_pos: (i32, i32),
    last_key_time: Option<Instant>,
    typing_ms: i64,
    typing_notified: bool,
    last_typing_end: Option<Instant>,
    last_dx: i32,
    reversals: Vec<Instant>,
    shake_samples: Vec<(Instant, f32)>,
    last_shake: Option<Instant>,
    active_ms: i64,
    last_stretch: Option<Instant>,
    sleeping: bool,
    last_tick_time: Instant,
}

impl Activity {
    fn new(now: Instant) -> Self {
        let (_, last_input) = get_idle_info();
        let pos = cursor_pos();
        Activity {
            prev_input_tick: last_input,
            last_pos: pos,
            last_key_time: None,
            typing_ms: 0,
            typing_notified: false,
            last_typing_end: None,
            last_dx: 0,
            reversals: Vec::new(),
            shake_samples: Vec::new(),
            last_shake: None,
            active_ms: 0,
            last_stretch: None,
            sleeping: false,
            last_tick_time: now,
        }
    }
}

struct App {
    hwnd: usize,
    renderer: Renderer,
    cfg: Config,
    assets: Vec<Asset>,
    pool: Vec<usize>,
    transition: Option<usize>,
    character: String,
    roam: bool,
    interact: bool,
    always_on_top: bool,
    opacity: f32,
    click_through: bool,
    size: i32,
    x: i32,
    y: i32,
    visible: bool,
    hidden: bool,

    current: Option<usize>,
    current_gif: Option<Gif>,
    current_mirror: bool,
    mode: Mode,
    switch_at: Option<Instant>,
    gif_start: Instant,
    last_frame_idx: usize,
    dirty: bool,
    bubble: Option<Bubble>,
    anim_start: Option<Instant>,
    anim_impact: bool,

    pressing: bool,
    dragging: bool,
    press_pos: (i32, i32),
    drag_offset: (i32, i32),
    drag_trail: Vec<(Instant, i32, i32)>,
    physics: Option<Physics>,
    walk: Option<Walk>,

    activity: Activity,
    tray_added: bool,
    quitting: bool,
}

impl App {
    fn new(hwnd: usize, cfg: Config, assets: Vec<Asset>) -> Self {
        let (wx, wy, ww, wh) = primary_work_area();
        let size = cfg.size;
        let default_x = wx + ww - size - 40;
        let default_y = wy + wh - size - 80;
        let x = cfg.x.unwrap_or(default_x);
        let y = cfg.y.unwrap_or(default_y);
        let character = cfg.character.clone();
        let opacity = cfg.opacity;
        let click_through = cfg.click_through;
        let now = Instant::now();
        let mut app = App {
            hwnd,
            renderer: Renderer::new(),
            roam: cfg.roam,
            interact: cfg.interact,
            always_on_top: cfg.always_on_top,
            opacity,
            click_through,
            size,
            x,
            y,
            visible: true,
            hidden: false,
            cfg,
            assets,
            pool: Vec::new(),
            transition: None,
            character,
            current: None,
            current_gif: None,
            current_mirror: false,
            mode: Mode::Idle,
            switch_at: None,
            gif_start: now,
            last_frame_idx: usize::MAX,
            dirty: true,
            bubble: None,
            anim_start: None,
            anim_impact: false,
            pressing: false,
            dragging: false,
            press_pos: (0, 0),
            drag_offset: (0, 0),
            drag_trail: Vec::new(),
            physics: None,
            walk: None,
            activity: Activity::new(now),
            tray_added: false,
            quitting: false,
        };
        app.rebuild_pool();
        app.clamp_into_work_area();
        app.start_idle();
        app
    }

    fn hwnd(&self) -> HWND { HWND(self.hwnd as *mut c_void) }

    fn bounds(&self) -> RECT {
        RECT { left: self.x, top: self.y, right: self.x + self.size, bottom: self.y + self.size }
    }

    fn work_area(&self) -> (i32, i32, i32, i32) {
        monitor_work_area(self.bounds()).unwrap_or_else(primary_work_area)
    }

    fn floor_y(&self) -> i32 {
        let (_, wy, _, wh) = self.work_area();
        wy + wh - self.size + (self.size as f32 * 0.04).round() as i32
    }

    fn clamp_into_work_area(&mut self) {
        let (wx, wy, ww, wh) = self.work_area();
        if ww <= 0 || wh <= 0 { return; }
        self.x = self.x.clamp(wx, wx + ww - self.size);
        self.y = self.y.clamp(wy, wy + wh - self.size);
    }

    fn rebuild_pool(&mut self) {
        self.pool.clear();
        self.transition = None;
        for (i, a) in self.assets.iter().enumerate() {
            if a.is_transition {
                self.transition = Some(i);
                continue;
            }
            if self.character == "all" || a.character == self.character {
                self.pool.push(i);
            }
        }
    }

    fn pick_from<F>(&self, filter: F, exclude: Option<usize>) -> Option<usize>
    where F: Fn(&Asset) -> bool {
        let cands: Vec<usize> = self.pool.iter().copied().filter(|&i| filter(&self.assets[i])).collect();
        if cands.is_empty() { return None; }
        for _ in 0..8 {
            let c = cands[rand_i32(cands.len())];
            if Some(c) != exclude { return Some(c); }
        }
        Some(cands[rand_i32(cands.len())])
    }

    fn pick_keywords(&self, keywords: &[&str], exclude: Option<usize>) -> Option<usize> {
        self.pick_from(|a| keywords.iter().any(|k| a.action.contains(k)), exclude)
    }

    fn pick_random(&self, exclude: Option<usize>) -> Option<usize> {
        self.pick_from(|_| true, exclude)
    }

    fn load_asset(&mut self, idx: usize, mode: Mode, delay_ms: u64) {
        self.walk = None;
        let path = self.assets.get(idx).map(|a| a.path.clone());
        self.current = Some(idx);
        self.current_gif = path.as_deref().and_then(load_gif);
        let has_text = self.assets.get(idx).map(|a| a.has_text).unwrap_or(true);
        self.current_mirror = !has_text && rand_f32() < 0.5;
        self.mode = mode;
        let now = Instant::now();
        self.gif_start = now;
        self.last_frame_idx = usize::MAX;
        let switch_ms = if mode == Mode::Sleep {
            None
        } else if mode == Mode::Transition {
            let d = self.current_gif.as_ref().map(|g| g.duration_ms()).unwrap_or(1000);
            Some(now + Duration::from_millis(d.clamp(600, 2500)))
        } else {
            Some(now + Duration::from_millis(delay_ms))
        };
        self.switch_at = switch_ms;
        self.dirty = true;
        if mode == Mode::Roam {
            self.start_walk(delay_ms);
        }
    }

    fn switch_to(&mut self, idx: usize, mode: Mode) {
        let delay = if mode == Mode::Transition { 0 } else { idle_delay_ms() };
        self.load_asset(idx, mode, delay);
    }

    fn start_idle(&mut self) {
        if let Some(a) = self.pick_random(self.current) {
            if self.assets[a].movable && self.roam {
                self.switch_to(a, Mode::Roam);
            } else {
                self.switch_to(a, Mode::Idle);
            }
        }
    }

    fn play_action(&mut self) {
        if let Some(a) = self.pick_random(self.current) {
            self.switch_to(a, Mode::Action);
        }
    }

    fn play_action_idx(&mut self, idx: usize) {
        self.switch_to(idx, Mode::Action);
    }

    fn play_transition(&mut self) {
        if let Some(t) = self.transition {
            self.switch_to(t, Mode::Transition);
        } else {
            self.start_idle();
        }
    }

    fn set_character(&mut self, ch: &str) {
        if !CHARACTERS.contains(&ch) { return; }
        self.character = ch.to_string();
        self.cfg.character = self.character.clone();
        self.rebuild_pool();
        save_config(&self.cfg);
        self.play_transition();
    }

    fn set_size(&mut self, size: i32) {
        if self.size == size || !SIZE_PRESETS.contains(&size) { return; }
        let old = self.size;
        let cx = self.x + old / 2;
        let bottom = self.y + old;
        self.size = size;
        self.x = cx - size / 2;
        self.y = bottom - size;
        self.clamp_into_work_area();
        self.cfg.size = size;
        save_config(&self.cfg);
        unsafe {
            let _ = SetWindowPos(self.hwnd(), HWND_TOPMOST, self.x, self.y, size, size, SWP_NOACTIVATE);
        }
        self.dirty = true;
        self.render_now();
    }

    fn set_always_on_top(&mut self, v: bool) {
        self.always_on_top = v;
        self.cfg.always_on_top = v;
        save_config(&self.cfg);
        let after = if v { HWND_TOPMOST } else { HWND_NOTOPMOST };
        unsafe { let _ = SetWindowPos(self.hwnd(), after, 0, 0, 0, 0, SWP_NOSIZE | SWP_NOACTIVATE); }
    }

    fn set_opacity(&mut self, v: f32) {
        let v = v.clamp(0.4, 1.0);
        if (self.opacity - v).abs() < 0.001 { return; }
        self.opacity = v;
        self.cfg.opacity = v;
        save_config(&self.cfg);
        self.dirty = true;
        self.render_now();
    }

    fn set_click_through(&mut self, v: bool) {
        self.click_through = v;
        self.cfg.click_through = v;
        save_config(&self.cfg);
        unsafe {
            let hwnd = self.hwnd();
            let cur = GetWindowLongPtrW(hwnd, GWL_EXSTYLE);
            let flag = WS_EX_TRANSPARENT.0 as isize;
            let next = if v { cur | flag } else { cur & !flag };
            if next != cur {
                SetWindowLongPtrW(hwnd, GWL_EXSTYLE, next);
                let _ = SetWindowPos(hwnd, HWND_TOPMOST, 0, 0, 0, 0,
                    SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_FRAMECHANGED);
            }
        }
        if v {
            self.pressing = false;
            self.dragging = false;
            self.stop_walk();
            unsafe { let _ = ReleaseCapture(); }
            // 穿透时无法再右键窗口，托盘菜单里可关闭
        }
        self.show_bubble(if v { "鼠标穿透：已开启，托盘右键可关闭" } else { "鼠标穿透：已关闭" });
    }

    fn reset_position(&mut self) {
        let (wx, wy, ww, wh) = primary_work_area();
        self.stop_walk();
        self.physics = None;
        self.pressing = false;
        self.dragging = false;
        self.x = wx + ww - self.size - 40;
        self.y = wy + wh - self.size - 56;
        self.clamp_into_work_area();
        let after = if self.always_on_top { HWND_TOPMOST } else { HWND_NOTOPMOST };
        unsafe {
            let _ = SetWindowPos(self.hwnd(), after, self.x, self.y, self.size, self.size, SWP_NOACTIVATE);
        }
        self.cfg.x = Some(self.x);
        self.cfg.y = Some(self.y);
        save_config(&self.cfg);
        self.dirty = true;
        self.show_bubble("已回到右下角");
        self.render_now();
    }

    fn toggle_autostart(&mut self) {
        let want = !autostart_enabled();
        match set_autostart(want) {
            Ok(()) => self.show_bubble(if want { "已开启开机自启" } else { "已关闭开机自启" }),
            Err(_) => self.show_bubble("开机自启设置失败"),
        }
    }

    fn category_of(a: &Asset) -> &'static str {
        if !a.is_transition && a.character == "一二布布" { return "双人互动"; }
        if contains_any(&a.action, &["吃", "汉堡", "薯条", "西瓜", "泡面", "再来一点", "火锅", "野餐"]) { return "吃点啥"; }
        if contains_any(&a.action, &["喝", "奶茶", "饮料", "咖啡", "果汁", "汤", "干杯", "可乐"]) { return "喝点啥"; }
        if contains_any(&a.action, &["上班", "用电脑", "思考", "拖地", "白大褂", "看书", "学习", "收信封"]) { return "上班 / 学习"; }
        if contains_any(&a.action, &["躺平", "躺卧", "摆烂", "打哈欠", "看戏", "吹风扇", "睡觉", "戳泡泡", "钻纸袋", "摸头", "转身背对", "呼叫", "惊讶", "看手机", "追剧", "打游戏", "发呆"]) { return "摸鱼 / 放松"; }
        if contains_any(&a.action, &["健身", "拳击", "跑步", "奔跑", "运动", "游泳", "锻炼"]) { return "运动 / 健身"; }
        if contains_any(&a.action, &["刷牙", "拍照", "打电话", "泡澡", "洗澡", "点蜡烛"]) { return "日常 / 生活"; }
        if contains_any(&a.action, &["舞", "唱跳", "弹吉他", "比心", "拿仙女棒", "卖萌"]) { return "卖萌 / 才艺"; }
        if a.movable || contains_any(&a.action, &["开车", "钓鱼", "荡秋千", "放风筝", "坐热气球"]) { return "出去玩"; }
        "卖萌 / 才艺"
    }

    fn build_play_menu(&self) -> Option<HMENU> {
        let menu = unsafe { CreatePopupMenu().ok()? };
        let mut groups: Vec<(&'static str, Vec<usize>)> = PLAY_CATEGORY_ORDER
            .iter().map(|&c| (c, Vec::new())).collect();
        for &idx in &self.pool {
            let a = &self.assets[idx];
            let cat = Self::category_of(a);
            if let Some(g) = groups.iter_mut().find(|(c, _)| *c == cat) {
                g.1.push(idx);
            }
        }
        let mut count = 0usize;
        for (cat, items) in &groups {
            if items.is_empty() { continue; }
            // 去掉动作名尾部序号（“摸头5”→“摸头”），同角色同名动作只保留一条（如抱抱2/4/5/9）。
            let mut entries: Vec<(usize, String, String)> = Vec::new();
            for &idx in items {
                let a = &self.assets[idx];
                let action = strip_trailing_digits(&a.action);
                if entries.iter().any(|(_, ch, name)| ch == &a.character && name == &action) { continue; }
                entries.push((idx, a.character.clone(), action));
            }
            let cat_menu = match unsafe { CreatePopupMenu() } { Ok(m) => m, Err(_) => continue };
            for (idx, ch, action) in &entries {
                let duplicate_across_chars = entries.iter().filter(|(_, _, name)| name == action).count() > 1;
                let label = if duplicate_across_chars { format!("{}（{}）", action, ch) } else { action.clone() };
                let w = wide(&label);
                unsafe {
                    let _ = AppendMenuW(cat_menu, MF_STRING, CMD_PLAY_BASE as usize + *idx, PCWSTR(w.as_ptr()));
                }
            }
            let cw = wide(*cat);
            unsafe {
                if AppendMenuW(menu, MF_POPUP, cat_menu.0 as usize, PCWSTR(cw.as_ptr())).is_ok() {
                    count += 1;
                } else {
                    let _ = DestroyMenu(cat_menu);
                }
            }
        }
        if count == 0 {
            unsafe { let _ = DestroyMenu(menu); }
            return None;
        }
        Some(menu)
    }

    fn start_walk(&mut self, duration_ms: u64) {
        if !self.roam || self.activity.sleeping || self.dragging || self.hidden || self.physics.is_some() {
            self.walk = None;
            return;
        }
        let (wx, _, ww, _) = self.work_area();
        let left = wx as f32;
        let right = (wx + ww - self.size) as f32;
        if right <= left { self.walk = None; return; }
        let y = self.floor_y();
        self.y = y;
        let dur = duration_ms.max(1000) as f32;
        let speed = rand_range(34.0, 52.0);
        let mut dir = if rand_f32() < 0.5 { -1.0 } else { 1.0 };
        let mut target = (self.x as f32 + dir * speed * dur / 1000.0).clamp(left, right);
        if (target - self.x as f32).abs() < 60.0 {
            dir = -dir;
            target = (self.x as f32 + dir * speed * dur / 1000.0).clamp(left, right);
        }
        if (target - self.x as f32).abs() < 2.0 { self.walk = None; return; }
        self.walk = Some(Walk {
            start_x: self.x as f32,
            target_x: target,
            start: Instant::now(),
            dur_ms: dur,
            y,
        });
    }

    fn stop_walk(&mut self) { self.walk = None; }

    fn show_bubble(&mut self, text: impl Into<String>) {
        self.bubble = Some(Bubble { text: text.into(), until: Instant::now() + Duration::from_millis(1600) });
        self.dirty = true;
    }

    fn squash(&mut self) {
        self.anim_start = Some(Instant::now());
        self.anim_impact = false;
        self.dirty = true;
    }

    fn impact(&mut self, strength: f32) {
        if strength > 0.15 {
            self.anim_start = Some(Instant::now());
            self.anim_impact = true;
            self.dirty = true;
        }
    }

    fn start_drag(&mut self) {
        if self.activity.sleeping { self.wake_activity(); }
        self.walk = None;
        self.physics = None;
        self.dragging = true;
        self.pressing = true;
        let c = cursor_pos();
        self.drag_offset = (c.0 - self.x, c.1 - self.y);
        self.drag_trail.clear();
        self.drag_trail.push((Instant::now(), self.x, self.y));
        unsafe { SetCapture(self.hwnd()); }
    }

    fn drag_move(&mut self) {
        if !self.dragging { return; }
        let c = cursor_pos();
        self.x = c.0 - self.drag_offset.0;
        self.y = c.1 - self.drag_offset.1;
        unsafe {
            let _ = SetWindowPos(self.hwnd(), HWND_TOPMOST, self.x, self.y, 0, 0, SWP_NOSIZE | SWP_NOACTIVATE);
        }
        let now = Instant::now();
        self.drag_trail.push((now, self.x, self.y));
        self.drag_trail.retain(|t| now.duration_since(t.0) <= Duration::from_millis(140));
        if self.drag_trail.len() > 40 { let drop = self.drag_trail.len() - 40; self.drag_trail.drain(0..drop); }
    }

    fn end_drag(&mut self) {
        if !self.dragging { return; }
        self.dragging = false;
        self.pressing = false;
        unsafe { let _ = ReleaseCapture(); }
        let mut vx = 0.0f32;
        let mut vy = 0.0f32;
        if self.drag_trail.len() >= 2 {
            let last = *self.drag_trail.last().unwrap();
            let mut first = self.drag_trail[0];
            for i in (0..self.drag_trail.len() - 1).rev() {
                if last.0.duration_since(self.drag_trail[i].0) >= Duration::from_millis(40) {
                    first = self.drag_trail[i];
                    break;
                }
            }
            let dt = (last.0.duration_since(first.0).as_secs_f32()).max(0.016);
            vx = (last.1 - first.1) as f32 / dt;
            vy = (last.2 - first.2) as f32 / dt;
        }
        let speed = (vx * vx + vy * vy).sqrt();
        if speed > MAX_THROW { vx = vx / speed * MAX_THROW; vy = vy / speed * MAX_THROW; }
        if vx.abs() < 60.0 { vx = 0.0; }
        if vy.abs() < 60.0 { vy = 0.0; }
        self.physics = Some(Physics { vx, vy, last: Instant::now() });
        self.drag_trail.clear();
        self.cfg.x = Some(self.x);
        self.cfg.y = Some(self.y);
        save_config(&self.cfg);
    }

    fn tick(&mut self) {
        let now = Instant::now();

        // 物理
        if let Some(mut p) = self.physics.take() {
            let dt = (now.duration_since(p.last).as_secs_f32()).clamp(0.0, 0.05);
            p.last = now;
            let (wx, wy, ww, wh) = self.work_area();
            let left = wx as f32;
            let right = (wx + ww - self.size) as f32;
            let top = wy as f32;
            let floor = (wy + wh - self.size) as f32 + (self.size as f32 * 0.04).round();
            p.vy += GRAVITY * dt;
            let mut nx = self.x as f32 + p.vx * dt;
            let mut ny = self.y as f32 + p.vy * dt;
            let mut hit = 0.0f32;
            if nx <= left { nx = left; if p.vx < 0.0 { hit = hit.max(p.vx.abs()); p.vx = -p.vx * RESTITUTION; } }
            if nx >= right { nx = right; if p.vx > 0.0 { hit = hit.max(p.vx.abs()); p.vx = -p.vx * RESTITUTION; } }
            if ny <= top { ny = top; if p.vy < 0.0 { hit = hit.max(p.vy.abs()); p.vy = -p.vy * RESTITUTION; } }
            let mut grounded = false;
            if ny >= floor {
                ny = floor;
                if p.vy.abs() > MIN_BOUNCE {
                    hit = hit.max(p.vy.abs());
                    p.vy = -p.vy * RESTITUTION;
                } else {
                    p.vy = 0.0;
                    grounded = true;
                }
            }
            if grounded {
                let decel = GROUND_FRICTION * dt;
                if p.vx.abs() <= decel { p.vx = 0.0; } else { p.vx -= p.vx.signum() * decel; }
            }
            self.x = nx.round() as i32;
            self.y = ny.round() as i32;
            unsafe { let _ = SetWindowPos(self.hwnd(), HWND_TOPMOST, self.x, self.y, 0, 0, SWP_NOSIZE | SWP_NOACTIVATE); }
            if hit > 60.0 { self.impact((hit / 1800.0).min(1.0)); }
            if !(grounded && p.vx == 0.0) {
                self.physics = Some(p);
            } else {
                self.cfg.x = Some(self.x);
                self.cfg.y = Some(self.y);
                save_config(&self.cfg);
            }
        }

        // 走动
        if let Some(w) = self.walk.clone() {
            let p = (now.duration_since(w.start).as_secs_f32() * 1000.0 / w.dur_ms).min(1.0);
            let eased = if p < 0.15 { p * p / 0.15 } else if p > 0.85 { 1.0 - (1.0 - p).powi(2) / 0.15 } else { p };
            let nx = w.start_x + (w.target_x - w.start_x) * eased.clamp(0.0, 1.0);
            self.x = nx.round() as i32;
            self.y = w.y;
            unsafe { let _ = SetWindowPos(self.hwnd(), HWND_TOPMOST, self.x, self.y, 0, 0, SWP_NOSIZE | SWP_NOACTIVATE); }
            if p >= 1.0 {
                self.walk = None;
            }
        }

        // 气泡到期
        if let Some(b) = &self.bubble {
            if now >= b.until {
                self.bubble = None;
                self.dirty = true;
            }
        }
        // Q 弹动画
        if let Some(t0) = self.anim_start {
            if now.duration_since(t0) >= Duration::from_millis(260) {
                self.anim_start = None;
                self.dirty = true;
            } else {
                self.dirty = true;
            }
        }

        // 自动切换
        if let Some(deadline) = self.switch_at {
            if now >= deadline {
                self.start_idle();
            }
        }

        // 主动互动
        if self.interact && now.duration_since(self.activity.last_tick_time) >= Duration::from_millis(120) {
            self.activity_tick(now);
        }

        // 动画帧推进
        if let Some(gif) = &self.current_gif {
            let elapsed = now.duration_since(self.gif_start).as_millis() as u64;
            let idx = gif.frame_at(elapsed);
            if idx != self.last_frame_idx || self.dirty {
                self.last_frame_idx = idx;
                self.dirty = false;
                self.render_now();
            }
        } else if self.dirty {
            self.dirty = false;
            self.render_now();
        }
    }

    fn render_now(&mut self) {
        if self.hidden || !self.visible { return; }
        let size = self.size;
        let (sx, sy) = if let Some(t0) = self.anim_start {
            let p = (Instant::now().duration_since(t0).as_secs_f32() / 0.260).clamp(0.0, 1.0);
            let s = (std::f32::consts::PI * p).sin();
            if self.anim_impact { (1.0 + 0.12 * s, 1.0 - 0.12 * s) } else { (1.0 + 0.10 * s, 1.0 - 0.12 * s) }
        } else {
            (1.0, 1.0)
        };
        let bubble_text = self.bubble.as_ref().map(|b| b.text.clone());
        let pixels = self.renderer.compose(
            size,
            self.current_gif.as_ref(),
            self.last_frame_idx,
            self.current_mirror,
            sx,
            sy,
        );
        unsafe { update_layered(self.hwnd(), size, self.x, self.y, &pixels, bubble_text.as_deref(), self.opacity); }
    }

    fn activity_tick(&mut self, now: Instant) {
        let dt = now.duration_since(self.activity.last_tick_time).as_millis() as i64;
        self.activity.last_tick_time = now;
        let cur = cursor_pos();
        let (idle_ms, last_input) = get_idle_info();
        let input_changed = last_input != self.activity.prev_input_tick;
        self.activity.prev_input_tick = last_input;
        let dx = cur.0 - self.activity.last_pos.0;
        let dy = cur.1 - self.activity.last_pos.1;
        let dist = ((dx * dx + dy * dy) as f32).sqrt();
        let moved = dist > 2.0;

        if self.interact {
            if !self.activity.sleeping && idle_ms >= SLEEP_IDLE_SEC * 1000 {
                self.sleep_activity();
            } else if self.activity.sleeping && idle_ms <= 1500 {
                self.wake_activity();
            }
        }
        if self.activity.sleeping {
            self.activity.active_ms = 0;
            self.activity.last_key_time = None;
            self.activity.typing_ms = 0;
            self.activity.typing_notified = false;
            self.activity.last_pos = cur;
            self.activity.last_dx = 0;
            self.activity.reversals.clear();
            self.activity.shake_samples.clear();
            return;
        }

        // 鼠标晃动检测（只冒气泡 + Q 弹）
        if moved {
            if dx.abs() >= SHAKE_STEP_PX {
                let sign = dx.signum();
                if self.activity.last_dx != 0 && sign != self.activity.last_dx {
                    self.activity.reversals.push(now);
                }
                self.activity.last_dx = sign;
                self.activity.shake_samples.push((now, dx.abs() as f32));
            }
            self.activity.last_pos = cur;
            let win = Duration::from_millis(SHAKE_WINDOW_MS as u64);
            self.activity.reversals.retain(|t| now.duration_since(*t) <= win);
            self.activity.shake_samples.retain(|s| now.duration_since(s.0) <= win);
            let path_len: f32 = self.activity.shake_samples.iter().map(|s| s.1).sum();
            let shaking = (self.activity.reversals.len() >= 3 && path_len >= SHAKE_PATH_PX)
                || (self.activity.reversals.len() >= 2 && path_len >= SHAKE_PATH_PX_FAST);
            let cooldown_ok = self.activity.last_shake.map(|t| now.duration_since(t).as_millis() as i64 > SHAKE_COOLDOWN_MS).unwrap_or(true);
            if self.interact && shaking && cooldown_ok {
                self.activity.last_shake = Some(now);
                self.activity.reversals.clear();
                self.activity.shake_samples.clear();
                self.activity.last_dx = 0;
                let text = pick_one(&SHAKE_BUBBLES).to_string();
                self.show_bubble(text);
                self.squash();
            }
        } else {
            let win = Duration::from_millis(SHAKE_WINDOW_MS as u64);
            self.activity.reversals.retain(|t| now.duration_since(*t) <= win);
            self.activity.shake_samples.retain(|s| now.duration_since(s.0) <= win);
            if self.activity.reversals.is_empty() { self.activity.last_dx = 0; }
            self.activity.last_pos = cur;
        }

        // 打字
        let key_input = input_changed && !moved && idle_ms < 1000;
        if key_input {
            let gap = self.activity.last_key_time.map(|t| now.duration_since(t).as_millis() as i64).unwrap_or(i64::MAX);
            if self.activity.last_key_time.is_some() && gap <= TYPING_GAP_MS {
                self.activity.typing_ms += gap;
            } else {
                self.activity.typing_ms = 0;
            }
            self.activity.last_key_time = Some(now);
            if self.interact && self.activity.typing_ms >= TYPING_THRESHOLD_MS && !self.activity.typing_notified {
                self.activity.typing_notified = true;
                let text = pick_one(&TYPING_BUBBLES).to_string();
                self.show_bubble(text);
                if let Some(idx) = self.pick_keywords(&TYPING_KEYWORDS, self.current) {
                    self.play_action_idx(idx);
                }
            }
        } else if let Some(t) = self.activity.last_key_time {
            if now.duration_since(t).as_millis() as i64 > TYPING_END_MS {
                let can_done = self.activity.typing_notified
                    && self.interact
                    && self.activity.last_typing_end
                        .map(|e| now.duration_since(e).as_millis() as i64 > 60000)
                        .unwrap_or(true);
                if can_done {
                    self.activity.last_typing_end = Some(now);
                    let text = pick_one(&TYPING_DONE_BUBBLES).to_string();
                    self.show_bubble(text);
                }
                self.activity.last_key_time = None;
                self.activity.typing_ms = 0;
                self.activity.typing_notified = false;
            }
        }

        // 久坐
        if self.interact {
            self.activity.active_ms += dt;
            if self.activity.active_ms >= STRETCH_MS {
                self.activity.active_ms = 0;
                self.activity.last_stretch = Some(now);
                let text = pick_one(&STRETCH_BUBBLES).to_string();
                self.show_bubble(text);
                if let Some(idx) = self.pick_keywords(&STRETCH_KEYWORDS, self.current) {
                    self.play_action_idx(idx);
                }
            }
        }
    }

    fn sleep_activity(&mut self) {
        if self.activity.sleeping { return; }
        self.activity.sleeping = true;
        self.stop_walk();
        let idx = self.pick_keywords(&SLEEP_KEYWORDS, self.current)
            .or_else(|| self.pick_keywords(&SLEEP_FALLBACK, self.current));
        if let Some(i) = idx {
            self.load_asset(i, Mode::Sleep, 0);
        }
    }

    fn wake_activity(&mut self) {
        if !self.activity.sleeping { return; }
        self.activity.sleeping = false;
        let text = pick_one(&WELCOME_BUBBLES).to_string();
        self.show_bubble(text);
        if let Some(i) = self.pick_keywords(&WAKE_KEYWORDS, self.current) {
            self.switch_to(i, Mode::Action);
        } else {
            self.start_idle();
        }
    }

    fn build_tray_menu(&mut self) -> Option<HMENU> {
        unsafe {
            let menu = CreatePopupMenu().ok()?;
            let show_label = wide("显示桌宠");
            let _ = AppendMenuW(menu, MF_STRING, CMD_SHOW as usize, PCWSTR(show_label.as_ptr()));
            let _ = AppendMenuW(menu, MF_SEPARATOR, 0, PCWSTR::null());
            let reset_label = wide("重置位置（回到右下角）");
            let _ = AppendMenuW(menu, MF_STRING, CMD_RESET as usize, PCWSTR(reset_label.as_ptr()));
            let through_label = wide("鼠标穿透（点击不拦截）");
            let _ = AppendMenuW(menu, MF_STRING | if self.click_through { MF_CHECKED } else { MENU_ITEM_FLAGS(0) }, CMD_CLICK_THROUGH as usize, PCWSTR(through_label.as_ptr()));
            let auto_label = wide("开机自启");
            let _ = AppendMenuW(menu, MF_STRING | if autostart_enabled() { MF_CHECKED } else { MENU_ITEM_FLAGS(0) }, CMD_AUTOSTART as usize, PCWSTR(auto_label.as_ptr()));
            let _ = AppendMenuW(menu, MF_SEPARATOR, 0, PCWSTR::null());
            let quit_label = wide("退出");
            let _ = AppendMenuW(menu, MF_STRING, CMD_QUIT as usize, PCWSTR(quit_label.as_ptr()));
            Some(menu)
        }
    }

    fn build_context_menu(&mut self) -> Option<HMENU> {
        let play_menu = self.build_play_menu();
        unsafe {
            let menu = CreatePopupMenu().ok()?;
            if let Some(pm) = play_menu {
                let play_label = wide("点播动作");
                let _ = AppendMenuW(menu, MF_POPUP, pm.0 as usize, PCWSTR(play_label.as_ptr()));
            }
            let action_label = wide("换一个动作");
            let _ = AppendMenuW(menu, MF_STRING, CMD_ACTION as usize, PCWSTR(action_label.as_ptr()));

            // 角色
            let char_menu = CreatePopupMenu().ok()?;
            for (i, ch) in CHARACTERS.iter().enumerate() {
                let label = if *ch == "all" { "全部（随机）" } else if *ch == "一二布布" { "一二布布（双人）" } else { ch };
                let w = wide(label);
                let flags = MF_STRING | if self.character == *ch { MF_CHECKED } else { MENU_ITEM_FLAGS(0) };
                let _ = AppendMenuW(char_menu, flags, (CMD_CHAR_BASE + i as u32) as usize, PCWSTR(w.as_ptr()));
            }
            let char_label = wide("角色");
            let _ = AppendMenuW(menu, MF_POPUP, char_menu.0 as usize, PCWSTR(char_label.as_ptr()));

            // 大小
            let size_menu = CreatePopupMenu().ok()?;
            let names = ["小 90px", "中 130px", "大 180px", "超大 240px"];
            for (i, sz) in SIZE_PRESETS.iter().enumerate() {
                let w = wide(names[i]);
                let flags = MF_STRING | if self.size == *sz { MF_CHECKED } else { MENU_ITEM_FLAGS(0) };
                let _ = AppendMenuW(size_menu, flags, (CMD_SIZE_BASE + i as u32) as usize, PCWSTR(w.as_ptr()));
            }
            let size_label = wide("大小");
            let _ = AppendMenuW(menu, MF_POPUP, size_menu.0 as usize, PCWSTR(size_label.as_ptr()));

            // 透明度
            let op_menu = CreatePopupMenu().ok()?;
            for (i, (val, name)) in OPACITY_PRESETS.iter().enumerate() {
                let w = wide(name);
                let cur = (self.opacity - *val).abs() < 0.005;
                let flags = MF_STRING | if cur { MF_CHECKED } else { MENU_ITEM_FLAGS(0) };
                let _ = AppendMenuW(op_menu, flags, (CMD_OPACITY_BASE + i as u32) as usize, PCWSTR(w.as_ptr()));
            }
            let op_label = wide("透明度");
            let _ = AppendMenuW(menu, MF_POPUP, op_menu.0 as usize, PCWSTR(op_label.as_ptr()));

            let _ = AppendMenuW(menu, MF_SEPARATOR, 0, PCWSTR::null());
            let roam_label = wide("随意走动");
            let _ = AppendMenuW(menu, MF_STRING | if self.roam { MF_CHECKED } else { MENU_ITEM_FLAGS(0) }, CMD_ROAM as usize, PCWSTR(roam_label.as_ptr()));
            let inter_label = wide("主动互动（打字/鼠标/离开/久坐）");
            let _ = AppendMenuW(menu, MF_STRING | if self.interact { MF_CHECKED } else { MENU_ITEM_FLAGS(0) }, CMD_INTERACT as usize, PCWSTR(inter_label.as_ptr()));
            let top_label = wide("窗口置顶");
            let _ = AppendMenuW(menu, MF_STRING | if self.always_on_top { MF_CHECKED } else { MENU_ITEM_FLAGS(0) }, CMD_TOPMOST as usize, PCWSTR(top_label.as_ptr()));
            let through_label = wide("鼠标穿透（点击不拦截）");
            let _ = AppendMenuW(menu, MF_STRING | if self.click_through { MF_CHECKED } else { MENU_ITEM_FLAGS(0) }, CMD_CLICK_THROUGH as usize, PCWSTR(through_label.as_ptr()));
            let auto_label = wide("开机自启");
            let _ = AppendMenuW(menu, MF_STRING | if autostart_enabled() { MF_CHECKED } else { MENU_ITEM_FLAGS(0) }, CMD_AUTOSTART as usize, PCWSTR(auto_label.as_ptr()));
            let _ = AppendMenuW(menu, MF_SEPARATOR, 0, PCWSTR::null());
            let reset_label = wide("重置位置（回到右下角）");
            let _ = AppendMenuW(menu, MF_STRING, CMD_RESET as usize, PCWSTR(reset_label.as_ptr()));
            let hide_label = wide("藏到托盘");
            let _ = AppendMenuW(menu, MF_STRING, CMD_HIDE as usize, PCWSTR(hide_label.as_ptr()));
            let quit_label = wide("退出");
            let _ = AppendMenuW(menu, MF_STRING, CMD_QUIT as usize, PCWSTR(quit_label.as_ptr()));
            Some(menu)
        }
    }

    fn handle_command(&mut self, cmd: u32) {
        match cmd {
            CMD_ACTION => self.play_action(),
            c if (CMD_CHAR_BASE..CMD_CHAR_BASE + 4).contains(&c) => {
                let idx = (c - CMD_CHAR_BASE) as usize;
                if let Some(ch) = CHARACTERS.get(idx) {
                    self.set_character(ch);
                }
            }
            c if (CMD_SIZE_BASE..CMD_SIZE_BASE + 4).contains(&c) => {
                let idx = (c - CMD_SIZE_BASE) as usize;
                if let Some(sz) = SIZE_PRESETS.get(idx) { self.set_size(*sz); }
            }
            c if (CMD_OPACITY_BASE..CMD_OPACITY_BASE + OPACITY_PRESETS.len() as u32).contains(&c) => {
                let idx = (c - CMD_OPACITY_BASE) as usize;
                if let Some((v, _)) = OPACITY_PRESETS.get(idx) { self.set_opacity(*v); }
            }
            c if c >= CMD_PLAY_BASE => {
                let idx = (c - CMD_PLAY_BASE) as usize;
                if idx < self.assets.len() && self.pool.contains(&idx) {
                    if self.activity.sleeping { self.wake_activity(); }
                    self.play_action_idx(idx);
                }
            }
            CMD_ROAM => {
                self.roam = !self.roam;
                self.cfg.roam = self.roam;
                if !self.roam { self.stop_walk(); }
                save_config(&self.cfg);
            }
            CMD_INTERACT => {
                self.interact = !self.interact;
                self.cfg.interact = self.interact;
                if !self.interact && self.activity.sleeping { self.wake_activity(); }
                save_config(&self.cfg);
            }
            CMD_TOPMOST => {
                let v = !self.always_on_top;
                self.set_always_on_top(v);
            }
            CMD_CLICK_THROUGH => {
                let v = !self.click_through;
                self.set_click_through(v);
            }
            CMD_AUTOSTART => self.toggle_autostart(),
            CMD_RESET => self.reset_position(),
            CMD_HIDE => self.hide(),
            CMD_SHOW => self.show(),
            CMD_QUIT => self.quit(),
            _ => {}
        }
    }

    fn hide(&mut self) {
        self.hidden = true;
        self.stop_walk();
        unsafe { let _ = ShowWindow(self.hwnd(), SW_HIDE); }
    }

    fn show(&mut self) {
        self.hidden = false;
        self.visible = true;
        unsafe { let _ = ShowWindow(self.hwnd(), SW_SHOWNOACTIVATE); }
        self.dirty = true;
        self.render_now();
    }

    fn quit(&mut self) {
        self.quitting = true;
        self.cfg.x = Some(self.x);
        self.cfg.y = Some(self.y);
        save_config(&self.cfg);
        remove_tray(self);
        unsafe { PostQuitMessage(0); }
    }
}

fn contains_any(s: &str, keys: &[&str]) -> bool {
    keys.iter().any(|k| s.contains(k))
}

fn strip_trailing_digits(s: &str) -> String {
    let trimmed = s.trim_end_matches(|c: char| c.is_ascii_digit());
    if trimmed.is_empty() { s.to_string() } else { trimmed.to_string() }
}

fn autostart_enabled() -> bool {
    RegKey::predef(HKEY_CURRENT_USER)
        .open_subkey_with_flags("Software\\Microsoft\\Windows\\CurrentVersion\\Run", KEY_READ)
        .ok()
        .and_then(|k| k.get_value::<String, _>(AUTOSTART_NAME).ok())
        .is_some()
}

fn set_autostart(enable: bool) -> Result<(), ()> {
    let hkcu = RegKey::predef(HKEY_CURRENT_USER);
    let path = "Software\\Microsoft\\Windows\\CurrentVersion\\Run";
    if enable {
        let exe = std::env::current_exe().map_err(|_| ())?;
        let cmd = format!("\"{}\"", exe.display());
        let key = hkcu.open_subkey_with_flags(path, KEY_SET_VALUE).map_err(|_| ())?;
        key.set_value(AUTOSTART_NAME, &cmd).map_err(|_| ())?;
    } else {
        match hkcu.open_subkey_with_flags(path, KEY_SET_VALUE) {
            Ok(key) => {
                if key.delete_value(AUTOSTART_NAME).is_err() && autostart_enabled() {
                    return Err(());
                }
            }
            Err(_) => {}
        }
    }
    Ok(())
}

fn cursor_pos() -> (i32, i32) {
    let mut p = POINT::default();
    unsafe { let _ = GetCursorPos(&mut p); }
    (p.x, p.y)
}
fn screen_size() -> (i32, i32) {
    unsafe { (GetSystemMetrics(SM_CXSCREEN), GetSystemMetrics(SM_CYSCREEN)) }
}
fn primary_work_area() -> (i32, i32, i32, i32) {
    let mut rc = RECT::default();
    let ok = unsafe {
        SystemParametersInfoW(SPI_GETWORKAREA, 0, Some(&mut rc as *mut RECT as *mut c_void), Default::default()).is_ok()
    };
    if ok && rc.right > rc.left && rc.bottom > rc.top {
        (rc.left, rc.top, rc.right - rc.left, rc.bottom - rc.top)
    } else {
        let (sw, sh) = screen_size();
        (0, 0, sw, sh)
    }
}
/// 返回包含该矩形（或距其最近）的显示器工作区，排除任务栏。
fn monitor_work_area(rc: RECT) -> Option<(i32, i32, i32, i32)> {
    unsafe {
        let mon = MonitorFromRect(&rc, MONITOR_DEFAULTTONEAREST);
        if mon.0.is_null() { return None; }
        let mut info = MONITORINFO { cbSize: std::mem::size_of::<MONITORINFO>() as u32, ..Default::default() };
        if !GetMonitorInfoW(mon, &mut info).as_bool() { return None; }
        let w = info.rcWork;
        if w.right <= w.left || w.bottom <= w.top { return None; }
        Some((w.left, w.top, w.right - w.left, w.bottom - w.top))
    }
}
/// 返回 (距离上次输入的毫秒数, 上次输入的系统 tick)
fn get_idle_info() -> (u32, u32) {
    let mut info = LASTINPUTINFO { cbSize: std::mem::size_of::<LASTINPUTINFO>() as u32, dwTime: 0 };
    unsafe {
        if GetLastInputInfo(&mut info).as_bool() {
            let now = GetTickCount();
            let idle = now.wrapping_sub(info.dwTime);
            (idle, info.dwTime)
        } else {
            (0, 0)
        }
    }
}

unsafe fn draw_bubble_gdi(mem_dc: windows::Win32::Graphics::Gdi::HDC, bits: *mut c_void, size: i32, text: &str) {
    if text.is_empty() || bits.is_null() { return; }
    let px = if size <= 90 { 9 } else if size <= 130 { 11 } else { 12 };
    let face = wide("Microsoft YaHei");
    let font = CreateFontW(
        -px, 0, 0, 0, 600, 0, 0, 0,
        DEFAULT_CHARSET.0 as u32, 0, 0, CLEARTYPE_QUALITY.0 as u32, 0,
        PCWSTR(face.as_ptr()),
    );
    if font.0.is_null() { return; }
    let old_font = SelectObject(mem_dc, font);
    let _ = SetBkMode(mem_dc, TRANSPARENT);
    let _ = SetTextColor(mem_dc, windows::Win32::Foundation::COLORREF(0x0036_465B)); // RGB(91,70,54)

    let mut wtext: Vec<u16> = text.encode_utf16().collect();
    let max_w = (size - 20).max(24);
    let mut rc = RECT { left: 0, top: 0, right: max_w, bottom: 0 };
    DrawTextW(mem_dc, &mut wtext, &mut rc, DT_CALCRECT | DT_WORDBREAK | DT_NOPREFIX);
    let tw = rc.right.clamp(1, max_w);
    let th = rc.bottom.clamp(1, size);
    let bw = (tw + 12).min(size - 4);
    let bh = th + 8;
    let bx = (size - bw) / 2;
    let by = ((size as f32 * 0.04).round() as i32).max(2).min(size - bh - 2);
    if bw <= 4 || bh <= 4 || by < 0 { let _ = SelectObject(mem_dc, old_font); let _ = DeleteObject(font); return; }
    let radius = (bh as f32 * 0.42).min(11.0);

    // 在预乘 BGRA 缓冲上画不透明圆角气泡（白色填充 + 深色描边）
    let pixels = std::slice::from_raw_parts_mut(bits as *mut u32, (size * size) as usize);
    let mut mask = vec![false; (size * size) as usize];
    let x0 = bx.max(0);
    let y0 = by.max(0);
    let x1 = (bx + bw).min(size);
    let y1 = (by + bh).min(size);
    for y in y0..y1 {
        for x in x0..x1 {
            let cx = x as f32 + 0.5 - bx as f32;
            let cy = y as f32 + 0.5 - by as f32;
            let qx = (cx - bw as f32 * 0.5).abs() - (bw as f32 * 0.5 - radius);
            let qy = (cy - bh as f32 * 0.5).abs() - (bh as f32 * 0.5 - radius);
            let dx = qx.max(0.0);
            let dy = qy.max(0.0);
            let dist = (dx * dx + dy * dy).sqrt() - radius;
            if dist <= 0.0 {
                let pixel = if dist > -1.3 { 0xFF78_563C } else { 0xFFFF_FFFF };
                let idx = (y as usize) * size as usize + x as usize;
                pixels[idx] = pixel;
                mask[idx] = true;
            }
        }
    }

    // GDI 绘制中文（GDI 不改 alpha，绘制后统一补齐气泡内 alpha）
    let mut trc = RECT {
        left: bx + 6,
        top: by + 4 + ((bh - 8 - th) / 2),
        right: bx + 6 + tw,
        bottom: by + 4 + ((bh - 8 - th) / 2) + th,
    };
    DrawTextW(mem_dc, &mut wtext, &mut trc, DT_CENTER | DT_WORDBREAK | DT_NOPREFIX);
    let _ = windows::Win32::Graphics::Gdi::GdiFlush();
    // 补齐气泡区域的 alpha（气泡为不透明底，RGB 已是混合后的最终色）
    for idx in 0..mask.len() {
        if mask[idx] {
            pixels[idx] = (pixels[idx] & 0x00FF_FFFF) | 0xFF00_0000;
        }
    }
    let _ = SelectObject(mem_dc, old_font);
    let _ = DeleteObject(font);
}

unsafe fn update_layered(hwnd: HWND, size: i32, x: i32, y: i32, pixels: &[u32], bubble: Option<&str>, opacity: f32) {
    let screen_dc = GetDC(None);
    if screen_dc.0.is_null() { return; }
    let mem_dc = CreateCompatibleDC(screen_dc);
    if mem_dc.0.is_null() { ReleaseDC(None, screen_dc); return; }
    let bmi = BITMAPINFO {
        bmiHeader: BITMAPINFOHEADER {
            biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
            biWidth: size,
            biHeight: -size,
            biPlanes: 1,
            biBitCount: 32,
            biCompression: BI_RGB.0 as u32,
            ..Default::default()
        },
        ..Default::default()
    };
    let mut bits: *mut c_void = std::ptr::null_mut();
    let bmp = match CreateDIBSection(mem_dc, &bmi, DIB_RGB_COLORS, &mut bits, None, 0) {
        Ok(b) => b,
        Err(_) => { let _ = DeleteDC(mem_dc); ReleaseDC(None, screen_dc); return; }
    };
    let old = SelectObject(mem_dc, bmp);
    if !bits.is_null() {
        std::ptr::copy_nonoverlapping(pixels.as_ptr() as *const u8, bits as *mut u8, pixels.len() * 4);
        if let Some(text) = bubble {
            draw_bubble_gdi(mem_dc, bits, size, text);
        }
        let op = opacity.clamp(0.0, 1.0);
        if op < 0.999 && !bits.is_null() {
            let k = op;
            let buf = std::slice::from_raw_parts_mut(bits as *mut u32, (size * size) as usize);
            for p in buf.iter_mut() {
                let a = (((*p >> 24) & 0xFF) as f32 * k + 0.5) as u32;
                let r = (((*p >> 16) & 0xFF) as f32 * k + 0.5) as u32;
                let g = (((*p >> 8) & 0xFF) as f32 * k + 0.5) as u32;
                let b = ((*p & 0xFF) as f32 * k + 0.5) as u32;
                *p = (b.min(255)) | (g.min(255) << 8) | (r.min(255) << 16) | (a.min(255) << 24);
            }
        }
    }
    let blend = BLENDFUNCTION {
        BlendOp: AC_SRC_OVER as u8,
        BlendFlags: 0,
        SourceConstantAlpha: 255,
        AlphaFormat: AC_SRC_ALPHA as u8,
    };
    let dst = POINT { x, y };
    let src = POINT { x: 0, y: 0 };
    let sz = windows::Win32::Foundation::SIZE { cx: size, cy: size };
    let _ = UpdateLayeredWindow(hwnd, screen_dc, Some(&dst), Some(&sz), mem_dc, Some(&src), windows::Win32::Foundation::COLORREF(0), Some(&blend), ULW_ALPHA);
    let _ = SelectObject(mem_dc, old);
    let _ = DeleteObject(bmp);
    let _ = DeleteDC(mem_dc);
    ReleaseDC(None, screen_dc);
}

fn load_icon_sized(cx: i32, cy: i32) -> windows::Win32::UI::WindowsAndMessaging::HICON {
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            for cand in [
                dir.join("build").join("icon.ico"),
                dir.join("..").join("build").join("icon.ico"),
                dir.join("..").join("..").join("build").join("icon.ico"),
                dir.join("..").join("..").join("..").join("build").join("icon.ico"),
            ] {
                if cand.is_file() {
                    if let Ok(wpath) = wide_path(&cand) {
                        unsafe {
                            if let Ok(h) = LoadImageW(None, PCWSTR(wpath.as_ptr()), IMAGE_ICON, cx, cy, LR_LOADFROMFILE) {
                                if !h.0.is_null() {
                                    return windows::Win32::UI::WindowsAndMessaging::HICON(h.0);
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    windows::Win32::UI::WindowsAndMessaging::HICON::default()
}
fn load_tray_icon() -> windows::Win32::UI::WindowsAndMessaging::HICON {
    let h = load_icon_sized(32, 32);
    if !h.0.is_null() { return h; }
    unsafe { windows::Win32::UI::WindowsAndMessaging::LoadIconW(None, windows::Win32::UI::WindowsAndMessaging::IDI_APPLICATION).unwrap_or_default() }
}
fn wide_path(p: &Path) -> Result<Vec<u16>, ()> {
    let s = p.to_str().ok_or(())?;
    Ok(wide(s))
}

fn add_tray(app: &mut App) {
    unsafe {
        let mut nid = NOTIFYICONDATAW::default();
        nid.cbSize = std::mem::size_of::<NOTIFYICONDATAW>() as u32;
        nid.hWnd = app.hwnd();
        nid.uID = 1;
        nid.uFlags = NIF_MESSAGE | NIF_ICON | NIF_TIP;
        nid.uCallbackMessage = TRAY_CB;
        nid.hIcon = load_tray_icon();
        let tip: Vec<u16> = "一二布布桌宠".encode_utf16().collect();
        for (i, c) in tip.iter().take(127).enumerate() { nid.szTip[i] = *c; }
        if Shell_NotifyIconW(NIM_ADD, &nid).as_bool() {
            app.tray_added = true;
        }
    }
}
fn remove_tray(app: &App) {
    if !app.tray_added { return; }
    unsafe {
        let mut nid = NOTIFYICONDATAW::default();
        nid.cbSize = std::mem::size_of::<NOTIFYICONDATAW>() as u32;
        nid.hWnd = app.hwnd();
        nid.uID = 1;
        let _ = Shell_NotifyIconW(NIM_DELETE, &nid);
    }
}

fn popup_and_dispatch(hwnd: HWND, menu: HMENU) {
    let cmd = unsafe {
        let _ = SetForegroundWindow(hwnd);
        let mut pt = POINT::default();
        let _ = GetCursorPos(&mut pt);
        let cmd = TrackPopupMenu(menu, TPM_RETURNCMD | TPM_RIGHTBUTTON, pt.x, pt.y, 0, hwnd, None).0 as u32;
        let _ = DestroyMenu(menu);
        cmd
    };
    if cmd != 0 {
        if let Some(m) = APP.get() {
            if let Ok(mut app) = m.lock() {
                app.handle_command(cmd);
            }
        }
    }
}

extern "system" fn wndproc(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    match msg {
        WM_TIMER => {
            if wparam.0 == TIMER_ID {
                if let Some(m) = APP.get() {
                    if let Ok(mut app) = m.lock() {
                        app.tick();
                    }
                }
            }
            LRESULT(0)
        }
        WM_LBUTTONDOWN => {
            if let Some(m) = APP.get() {
                if let Ok(mut app) = m.lock() {
                    let c = cursor_pos();
                    app.press_pos = c;
                    app.pressing = true;
                    app.dragging = false;
                    app.drag_trail.clear();
                    let (ax, ay) = (app.x, app.y);
                    app.drag_trail.push((Instant::now(), ax, ay));
                }
            }
            LRESULT(0)
        }
        WM_MOUSEMOVE => {
            if let Some(m) = APP.get() {
                if let Ok(mut app) = m.lock() {
                    if app.pressing {
                        if !app.dragging {
                            let c = cursor_pos();
                            if ((c.0 - app.press_pos.0).pow(2) + (c.1 - app.press_pos.1).pow(2)) as f32 > 16.0 {
                                app.start_drag();
                            }
                        }
                        if app.dragging { app.drag_move(); }
                    }
                }
            }
            LRESULT(0)
        }
        WM_LBUTTONUP => {
            if let Some(m) = APP.get() {
                if let Ok(mut app) = m.lock() {
                    if app.dragging {
                        app.end_drag();
                    } else if app.pressing {
                        app.pressing = false;
                        app.squash();
                        let phrase = pick_one(&PHRASES).to_string();
                        app.show_bubble(phrase);
                        app.play_action();
                    }
                }
            }
            LRESULT(0)
        }
        WM_RBUTTONUP | WM_CONTEXTMENU => {
            let built = APP.get().and_then(|m| {
                m.lock().ok().and_then(|mut app| {
                    let menu = app.build_context_menu();
                    let h = app.hwnd();
                    menu.map(|mm| (h, mm))
                })
            });
            if let Some((h, menu)) = built {
                popup_and_dispatch(h, menu);
            }
            LRESULT(0)
        }
        TRAY_CB => {
            let lp = lparam.0 as u32 & 0xFFFF;
            if lp == WM_RBUTTONUP || lp == WM_CONTEXTMENU {
                let built = APP.get().and_then(|m| {
                    m.lock().ok().and_then(|mut app| {
                        let menu = app.build_tray_menu();
                        let h = app.hwnd();
                        menu.map(|mm| (h, mm))
                    })
                });
                if let Some((h, menu)) = built {
                    popup_and_dispatch(h, menu);
                }
            } else if lp == WM_LBUTTONUP {
                if let Some(m) = APP.get() {
                    if let Ok(mut app) = m.lock() {
                        app.show();
                    }
                }
            }
            LRESULT(0)
        }
        WM_ERASEBKGND => LRESULT(1),
        WM_PAINT => LRESULT(0),
        WM_DESTROY => {
            unsafe { PostQuitMessage(0); }
            LRESULT(0)
        }
        _ => unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) },
    }
}

fn main() {
    unsafe {
        let hinstance = GetModuleHandleW(None).unwrap_or_default();
        let class_name = wide("YiErBuBuDesktopPet");
        let mut class_icon = load_icon_sized(32, 32);
        if class_icon.0.is_null() {
            class_icon = windows::Win32::UI::WindowsAndMessaging::LoadIconW(None, windows::Win32::UI::WindowsAndMessaging::IDI_APPLICATION).unwrap_or_default();
        }
        let wc = WNDCLASSW {
            style: CS_HREDRAW | CS_VREDRAW,
            lpfnWndProc: Some(wndproc),
            cbClsExtra: 0,
            cbWndExtra: 0,
            hInstance: windows::Win32::Foundation::HINSTANCE(hinstance.0),
            hIcon: class_icon,
            hCursor: LoadCursorW(None, IDC_ARROW).unwrap_or_default(),
            hbrBackground: windows::Win32::Graphics::Gdi::HBRUSH::default(),
            lpszMenuName: PCWSTR::null(),
            lpszClassName: PCWSTR(class_name.as_ptr()),
        };
        RegisterClassW(&wc);

        let cfg = load_config();
        let assets = scan_assets();
        let size = cfg.size;
        let (wx, wy, ww, wh) = primary_work_area();
        let x = cfg.x.unwrap_or(wx + ww - size - 40);
        let y = cfg.y.unwrap_or(wy + wh - size - 80);

        let mut ex = WS_EX_LAYERED | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE;
        if cfg.always_on_top { ex |= WS_EX_TOPMOST; }
        if cfg.click_through { ex |= WS_EX_TRANSPARENT; }
        let title = wide("一二布布");
        let hwnd = CreateWindowExW(
            WINDOW_EX_STYLE(ex.0),
            PCWSTR(class_name.as_ptr()),
            PCWSTR(title.as_ptr()),
            WINDOW_STYLE(WS_POPUP.0),
            x, y, size, size,
            None,
            None,
            hinstance,
            None,
        );
        let hwnd = match hwnd {
            Ok(h) => h,
            Err(_) => return,
        };
        let big = load_icon_sized(256, 256);
        if !big.0.is_null() {
            SendMessageW(hwnd, WM_SETICON, WPARAM(ICON_BIG as usize), LPARAM(big.0 as isize));
        }
        let small = load_icon_sized(32, 32);
        if !small.0.is_null() {
            SendMessageW(hwnd, WM_SETICON, WPARAM(ICON_SMALL as usize), LPARAM(small.0 as isize));
        }

        let app = App::new(hwnd.0 as usize, cfg, assets);
        let _ = APP.set(Mutex::new(app));
        {
            let mut a = app_lock();
            add_tray(&mut a);
            a.render_now();
        }
        let _ = ShowWindow(hwnd, SW_SHOWNOACTIVATE);
        let _ = UpdateWindow(hwnd);
        SetTimer(hwnd, TIMER_ID, 16, None);

        let mut msg = MSG::default();
        while GetMessageW(&mut msg, None, 0, 0).as_bool() {
            let _ = TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }

        if let Some(m) = APP.get() {
            if let Ok(mut a) = m.lock() {
                if a.tray_added { remove_tray(&a); }
                a.cfg.x = Some(a.x);
                a.cfg.y = Some(a.y);
                save_config(&a.cfg);
            }
        }
    }
}