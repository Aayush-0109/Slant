use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::time::{Duration, Instant};

use windows::core::{w, PCWSTR};
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Direct3D::D3D11_PRIMITIVE_TOPOLOGY_TRIANGLESTRIP;
use windows::Win32::Graphics::Direct3D11::*;
use windows::Win32::Graphics::DirectComposition::*;
use windows::Win32::Graphics::Dxgi::Common::*;
use windows::Win32::Graphics::Dxgi::*;
use windows::Win32::Graphics::Gdi::{
    GetMonitorInfoW, MonitorFromPoint, MONITORINFO, MONITOR_DEFAULTTONEAREST,
};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::Threading::CreateMutexW;
use windows::Win32::UI::HiDpi::{GetDpiForMonitor, MDT_EFFECTIVE_DPI};
use windows::Win32::UI::Input::KeyboardAndMouse::*;
use windows::Win32::UI::WindowsAndMessaging::*;

use crate::config::{log_err, log_info, Config};
use crate::d3d;
use crate::fx;
use crate::hotkey::{DAEMON_CLASS, HOTKEY_ID, WM_TOGGLE_PICKER};
use crate::media;
use crate::text::TextLayer;

pub const CAROUSEL_CLASS: PCWSTR = w!("SlantCarouselWnd");

const CAROUSEL_VS: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/carousel_vs.cso"));
const CAROUSEL_PS: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/carousel_ps.cso"));

#[repr(C)]
#[derive(Clone, Copy)]
struct CardUniforms {
    rect: [f32; 4],   // x, y, w, h (px)
    screen: [f32; 4], // screen_w, screen_h, corner_radius, shadow_pad
    style: [f32; 4],  // focus (0..1), alpha, hover, mode
    image: [f32; 4],  // drawn image w, h, horizontal offset (px), slope
}

const MODE_CARD: f32 = 0.0;
const MODE_PREVIEW: f32 = 1.0;
const MODE_SHADE: f32 = 2.0;

const SLOPE: f32 = 0.17;
const SLICE: f32 = 0.24;
const SIDE_HEIGHT: f32 = 0.86;
const STRIP_Y: f32 = 0.70;
const SPRING: f32 = 15.0;

const OPEN_S: f32 = 0.240;
const CLOSE_S: f32 = 0.170;
const INTRO_S: f32 = 0.420;
const INTRO_STAGGER_S: f32 = 0.030;
const CARDS_LEAVE_S: f32 = 0.200;
const REVEAL_S: f32 = 0.320;
const CROSSFADE_S: f32 = 0.300;
/// Explorer fades the desktop after the call returns; revealing earlier would show the old one.
const EXPLORER_SETTLE_S: f32 = 0.450;
const APPLY_TIMEOUT_S: f32 = 5.0;

const HOLD_DELAY: Duration = Duration::from_millis(180);
const HOLD_STEP: Duration = Duration::from_millis(85);

const MAX_LAYERS: usize = 4;
const PRELOAD_REACH: usize = 2;

#[derive(Clone)]
struct Texture {
    srv: ID3D11ShaderResourceView,
    w: f32,
    h: f32,
}

impl Texture {
    fn cover(&self, w: f32, h: f32) -> (f32, f32) {
        let s = (w / self.w).max(h / self.h);
        (self.w * s, self.h * s)
    }
}

struct Layer {
    item: usize,
    sharp: bool,
    texture: Texture,
    progress: f32,
    zoom: f32,
}

type Preview = (usize, u32, u32, Vec<u8>);

/// Decodes previews off the UI thread; a newer request replaces the pending one.
fn start_preview_loader(
    base_dir: PathBuf,
    size: (u32, u32),
    hwnd: HWND,
) -> (Sender<Vec<(usize, PathBuf)>>, Receiver<Preview>) {
    let (requests, inbox) = channel::<Vec<(usize, PathBuf)>>();
    let (outbox, previews) = channel();
    let hwnd = hwnd.0 as isize;
    std::thread::spawn(move || {
        while let Ok(mut wanted) = inbox.recv() {
            loop {
                while let Ok(newer) = inbox.try_recv() {
                    wanted = newer;
                }
                if wanted.is_empty() {
                    break;
                }
                let (item, path) = wanted.remove(0);
                match media::load_preview(&base_dir, &path, size.0, size.1) {
                    Ok((w, h, rgba)) => {
                        if outbox.send((item, w, h, rgba)).is_err() {
                            return;
                        }
                        unsafe {
                            let _ = PostMessageW(HWND(hwnd as _), WM_NULL, WPARAM(0), LPARAM(0));
                        }
                    }
                    Err(e) => log_err(&format!("preview skip {}: {e}", path.display())),
                }
            }
        }
    });
    (requests, previews)
}

struct CardItem {
    path: PathBuf,
    name_lower: String,
    texture: Texture,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Phase {
    Opening,
    Open,
    Closing,
}

struct PickerState {
    items: Vec<CardItem>,
    filtered: Vec<usize>,
    search: String,
    selected: usize,
    scroll_pos: f32,
    scroll_vel: f32,
    wheel: i32,
    held: Option<(isize, Instant)>,
    hovered_slot: Option<usize>,
    phase: Phase,
    phase_start: Instant,
    chosen: Option<PathBuf>,
    win_w: f32,
    win_h: f32,
    card_w: f32,
    card_h: f32,
    card_gap: f32,
    should_exit: bool,
    dirty: bool,
}

impl PickerState {
    fn rebuild_filter(&mut self, prefer_path: Option<&Path>) {
        let q = self.search.to_ascii_lowercase();
        self.filtered.clear();
        for (i, item) in self.items.iter().enumerate() {
            if q.is_empty() || item.name_lower.contains(&q) {
                self.filtered.push(i);
            }
        }
        self.dirty = true;
        if let Some(pref) = prefer_path {
            if let Some(pos) = self
                .filtered
                .iter()
                .position(|&idx| self.items[idx].path == pref)
            {
                self.selected = pos;
                self.scroll_pos = pos as f32;
                self.scroll_vel = 0.0;
                return;
            }
        }
        self.selected = 0;
        self.scroll_pos = 0.0;
        self.scroll_vel = 0.0;
    }

    fn press_arrow(&mut self, step: isize, auto_repeat: bool) {
        if !auto_repeat {
            self.move_sel(step);
            self.held = Some((step, Instant::now() + HOLD_DELAY));
        }
    }

    fn release_arrow(&mut self, step: isize) {
        if self.held.is_some_and(|(held, _)| held == step) {
            self.held = None;
        }
    }

    fn glide_while_held(&mut self, now: Instant) {
        if let Some((step, next)) = self.held {
            if now >= next {
                self.move_sel(step);
                self.held = Some((step, now + HOLD_STEP));
            }
        }
    }

    fn turn_wheel(&mut self, delta: i32) {
        self.wheel += delta;
        let steps = self.wheel / WHEEL_DELTA as i32;
        self.wheel -= steps * WHEEL_DELTA as i32;
        self.move_sel(-steps as isize);
    }

    fn move_sel(&mut self, delta: isize) {
        if self.filtered.is_empty() {
            return;
        }
        let max = (self.filtered.len() - 1) as isize;
        let next = (self.selected as isize + delta).clamp(0, max) as usize;
        if next != self.selected {
            self.selected = next;
            self.dirty = true;
        }
    }

    fn begin_close(&mut self, chosen: Option<PathBuf>) {
        if self.phase != Phase::Closing {
            self.chosen = chosen;
            self.held = None;
            self.phase = Phase::Closing;
            self.phase_start = Instant::now();
            self.dirty = true;
        }
    }

    fn reopen_from_closing(&mut self) {
        if self.phase == Phase::Closing && self.chosen.is_none() {
            let p_close = (Instant::now() - self.phase_start).as_secs_f32() / CLOSE_S;
            let cur_fade = (1.0 - ease_in_cubic(p_close)).clamp(0.0, 1.0);
            self.phase = Phase::Opening;
            self.phase_start = Instant::now() - Duration::from_secs_f32(cur_fade * OPEN_S);
            self.dirty = true;
        }
    }

    fn card_rect(&self, slot: usize) -> (f32, f32, f32, f32, f32) {
        let d = slot as f32 - self.scroll_pos;
        let ad = d.abs();
        let focus = (1.0 - ad).clamp(0.0, 1.0);
        let slice = self.card_w * SLICE;
        let w = slice + (self.card_w - slice) * focus;
        let h = self.card_h * (SIDE_HEIGHT + (1.0 - SIDE_HEIGHT) * focus);
        let from_centre = ad.min(1.0) * ((self.card_w + slice) * 0.5 + self.card_gap)
            + (ad - 1.0).max(0.0) * (slice + self.card_gap);
        let cx = self.win_w * 0.5 + from_centre.copysign(d);
        let cy = self.win_h * STRIP_Y;
        (cx - w * 0.5, cy - h * 0.5, w, h, focus)
    }

    /// Zero-allocation front-most card hit test.
    fn hit_test(&self, mx: f32, my: f32) -> Option<usize> {
        let mut best: Option<(usize, f32)> = None;
        for slot in 0..self.filtered.len() {
            let (x, y, w, h, _) = self.card_rect(slot);
            let mx = mx - SLOPE * (y + h * 0.5 - my);
            if mx >= x && mx <= x + w && my >= y && my <= y + h {
                let dist = (slot as f32 - self.scroll_pos).abs();
                if best.map(|(_, bd)| dist < bd).unwrap_or(true) {
                    best = Some((slot, dist));
                }
            }
        }
        best.map(|(s, _)| s)
    }
}

unsafe extern "system" fn carousel_wnd_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    let ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut PickerState;
    if ptr.is_null() {
        return DefWindowProcW(hwnd, msg, wparam, lparam);
    }
    let st = &mut *ptr;

    match msg {
        WM_ERASEBKGND => return LRESULT(1),
        WM_CLOSE | WM_DISPLAYCHANGE => {
            st.begin_close(None);
            return LRESULT(0);
        }
        WM_ACTIVATE => {
            let active = (wparam.0 & 0xFFFF) as u32;
            if active == WA_INACTIVE
                && (st.phase == Phase::Open || st.phase_start.elapsed().as_millis() > 150)
            {
                st.begin_close(None);
            }
            return LRESULT(0);
        }
        WM_KEYDOWN => {
            let vk = VIRTUAL_KEY(wparam.0 as u16);
            let auto_repeat = lparam.0 & (1 << 30) != 0;
            match vk {
                VK_LEFT | VK_UP => st.press_arrow(-1, auto_repeat),
                VK_RIGHT | VK_DOWN => st.press_arrow(1, auto_repeat),
                VK_HOME => {
                    if st.selected != 0 {
                        st.selected = 0;
                        st.dirty = true;
                    }
                }
                VK_END => {
                    if !st.filtered.is_empty() {
                        let last = st.filtered.len() - 1;
                        if st.selected != last {
                            st.selected = last;
                            st.dirty = true;
                        }
                    }
                }
                VK_RETURN => {
                    if let Some(&idx) = st.filtered.get(st.selected) {
                        let p = st.items[idx].path.clone();
                        st.begin_close(Some(p));
                    }
                }
                VK_ESCAPE => {
                    if !st.search.is_empty() {
                        let cur_path = st
                            .filtered
                            .get(st.selected)
                            .map(|&i| st.items[i].path.clone());
                        st.search.clear();
                        st.rebuild_filter(cur_path.as_deref());
                    } else {
                        st.begin_close(None);
                    }
                }
                VK_BACK => {
                    if !st.search.is_empty() {
                        let cur_path = st
                            .filtered
                            .get(st.selected)
                            .map(|&i| st.items[i].path.clone());
                        st.search.pop();
                        if st.search.is_empty() {
                            st.rebuild_filter(cur_path.as_deref());
                        } else {
                            st.rebuild_filter(None);
                        }
                    }
                }
                _ => {}
            }
            return LRESULT(0);
        }
        WM_KEYUP => {
            match VIRTUAL_KEY(wparam.0 as u16) {
                VK_LEFT | VK_UP => st.release_arrow(-1),
                VK_RIGHT | VK_DOWN => st.release_arrow(1),
                _ => {}
            }
            return LRESULT(0);
        }
        WM_CHAR => {
            if let Some(ch) = char::from_u32(wparam.0 as u32) {
                if !ch.is_control() {
                    let mut candidate = st.search.to_ascii_lowercase();
                    candidate.push(ch.to_ascii_lowercase());
                    if st.items.iter().any(|it| it.name_lower.contains(&candidate)) {
                        st.search.push(ch);
                        st.rebuild_filter(None);
                    }
                }
            }
            return LRESULT(0);
        }
        WM_MOUSEWHEEL => {
            st.turn_wheel(i32::from((wparam.0 >> 16) as u16 as i16));
            return LRESULT(0);
        }
        WM_MOUSEHWHEEL => {
            st.turn_wheel(-i32::from((wparam.0 >> 16) as u16 as i16));
            return LRESULT(0);
        }
        WM_MOUSEMOVE => {
            let mx = (lparam.0 & 0xFFFF) as u16 as i16 as f32;
            let my = ((lparam.0 >> 16) & 0xFFFF) as u16 as i16 as f32;
            let hit = st.hit_test(mx, my);
            if hit != st.hovered_slot {
                st.hovered_slot = hit;
                st.dirty = true;
            }
            return LRESULT(0);
        }
        WM_LBUTTONDOWN => {
            let mx = (lparam.0 & 0xFFFF) as u16 as i16 as f32;
            let my = ((lparam.0 >> 16) & 0xFFFF) as u16 as i16 as f32;
            match st.hit_test(mx, my) {
                Some(slot) => {
                    if slot == st.selected && (st.scroll_pos - slot as f32).abs() < 0.35 {
                        if let Some(&idx) = st.filtered.get(slot) {
                            let p = st.items[idx].path.clone();
                            st.begin_close(Some(p));
                        }
                    } else {
                        st.selected = slot;
                        st.dirty = true;
                    }
                }
                None => st.begin_close(None),
            }
            return LRESULT(0);
        }
        WM_RBUTTONDOWN => {
            st.begin_close(None);
            return LRESULT(0);
        }
        _ => {}
    }

    DefWindowProcW(hwnd, msg, wparam, lparam)
}

fn ease_out_cubic(x: f32) -> f32 {
    let x = x.clamp(0.0, 1.0);
    1.0 - (1.0 - x).powi(3)
}

fn ease_in_cubic(x: f32) -> f32 {
    let x = x.clamp(0.0, 1.0);
    x * x * x
}

pub fn run_picker(base_dir: &Path, cfg: &Config) -> Result<(), String> {
    let open_t0 = Instant::now();

    unsafe {
        let _picker_mutex = CreateMutexW(None, false, w!("Local\\slant_picker_v1"))
            .map_err(|e| format!("CreateMutexW(picker): {e}"))?;
        if GetLastError() == ERROR_ALREADY_EXISTS {
            if let Ok(existing) = FindWindowW(CAROUSEL_CLASS, PCWSTR::null()) {
                if !existing.0.is_null() {
                    let _ = PostMessageW(existing, WM_TOGGLE_PICKER, WPARAM(0), LPARAM(0));
                }
            }
            return Ok(());
        }

        // Decode cached thumbnails in parallel while D3D11 + DirectComposition initialize
        let current = media::current_wallpaper_path(base_dir);
        let (files, current_at) = media::list_with_current(&cfg.wallpaper_dir, current.as_deref());
        let current = files.get(current_at).cloned();
        let thumb_base = base_dir.to_path_buf();
        let thumb_handle =
            std::thread::spawn(move || media::load_thumbs_for_picker(&thumb_base, &files));

        let mut pt = POINT::default();
        let _ = GetCursorPos(&mut pt);
        let hmon = MonitorFromPoint(pt, MONITOR_DEFAULTTONEAREST);
        let mut mi = MONITORINFO {
            cbSize: std::mem::size_of::<MONITORINFO>() as u32,
            ..Default::default()
        };
        if !GetMonitorInfoW(hmon, &mut mi).as_bool() {
            return Err("GetMonitorInfoW failed".into());
        }

        let mut dpi_x: u32 = 96;
        let mut dpi_y: u32 = 96;
        let _ = GetDpiForMonitor(hmon, MDT_EFFECTIVE_DPI, &mut dpi_x, &mut dpi_y);
        let dpi_scale = (dpi_x as f32 / 96.0).clamp(0.75, 3.0);

        let screen_w = (mi.rcMonitor.right - mi.rcMonitor.left).max(320);
        let screen_h = (mi.rcMonitor.bottom - mi.rcMonitor.top).max(240);

        let preview_handle = current.clone().map(|path| {
            let base = base_dir.to_path_buf();
            std::thread::spawn(move || {
                media::load_preview(&base, &path, screen_w as u32, screen_h as u32)
            })
        });

        let mut card_w = (cfg.card_width as f32) * dpi_scale;
        let mut card_h = (cfg.card_height as f32) * dpi_scale;
        let max_card_w = (screen_w as f32) * 0.38;
        let max_card_h = (screen_h as f32) * 0.32;
        let fit_ratio = (max_card_w / card_w).min(max_card_h / card_h).min(1.0);
        card_w *= fit_ratio;
        card_h *= fit_ratio;
        let ui_scale = dpi_scale * fit_ratio;
        let card_gap = (cfg.card_gap as f32) * ui_scale;
        let corner_radius = (14.0 * ui_scale).clamp(6.0, 28.0);
        let shadow_pad = (40.0 * ui_scale).clamp(20.0, 80.0);

        let hinst = GetModuleHandleW(None).map_err(|e| format!("GetModuleHandleW: {e}"))?;
        let wc = WNDCLASSEXW {
            cbSize: std::mem::size_of::<WNDCLASSEXW>() as u32,
            lpfnWndProc: Some(carousel_wnd_proc),
            hInstance: HINSTANCE(hinst.0),
            hCursor: LoadCursorW(None, IDC_ARROW).unwrap_or_default(),
            lpszClassName: CAROUSEL_CLASS,
            ..Default::default()
        };
        let _ = RegisterClassExW(&wc);

        let hwnd = CreateWindowExW(
            WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOREDIRECTIONBITMAP,
            CAROUSEL_CLASS,
            w!("slant"),
            WS_POPUP,
            mi.rcMonitor.left,
            mi.rcMonitor.top,
            screen_w,
            screen_h,
            None,
            None,
            HINSTANCE(hinst.0),
            None,
        )
        .map_err(|e| format!("CreateWindowExW(carousel): {e}"))?;

        struct CarouselHwndGuard(HWND);
        impl Drop for CarouselHwndGuard {
            fn drop(&mut self) {
                unsafe {
                    SetWindowLongPtrW(self.0, GWLP_USERDATA, 0);
                    let _ = DestroyWindow(self.0);
                }
            }
        }
        let _hwnd_guard = CarouselHwndGuard(hwnd);

        let core = d3d::create_device()?;

        let sc_desc = DXGI_SWAP_CHAIN_DESC1 {
            Width: screen_w as u32,
            Height: screen_h as u32,
            Format: DXGI_FORMAT_B8G8R8A8_UNORM,
            Stereo: BOOL(0),
            SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
            BufferUsage: DXGI_USAGE_RENDER_TARGET_OUTPUT,
            BufferCount: 2,
            Scaling: DXGI_SCALING_STRETCH,
            SwapEffect: DXGI_SWAP_EFFECT_FLIP_SEQUENTIAL,
            AlphaMode: DXGI_ALPHA_MODE_PREMULTIPLIED,
            Flags: 0,
        };
        let swap_chain = core
            .factory
            .CreateSwapChainForComposition(&core.device, &sc_desc, None)
            .map_err(|e| format!("CreateSwapChainForComposition: {e}"))?;

        let dcomp: IDCompositionDevice = DCompositionCreateDevice(&core.dxgi_dev)
            .map_err(|e| format!("DCompositionCreateDevice: {e}"))?;
        let target = dcomp
            .CreateTargetForHwnd(hwnd, true)
            .map_err(|e| format!("CreateTargetForHwnd: {e}"))?;
        let visual = dcomp
            .CreateVisual()
            .map_err(|e| format!("CreateVisual: {e}"))?;
        let effect = dcomp
            .CreateEffectGroup()
            .map_err(|e| format!("CreateEffectGroup: {e}"))?;
        effect
            .SetOpacity2(0.0)
            .map_err(|e| format!("SetOpacity2: {e}"))?;
        visual
            .SetEffect(&effect)
            .map_err(|e| format!("SetEffect: {e}"))?;
        visual
            .SetContent(&swap_chain)
            .map_err(|e| format!("SetContent: {e}"))?;
        target
            .SetRoot(&visual)
            .map_err(|e| format!("SetRoot: {e}"))?;
        dcomp.Commit().map_err(|e| format!("Commit: {e}"))?;

        let backbuf: ID3D11Texture2D = swap_chain
            .GetBuffer(0)
            .map_err(|e| format!("GetBuffer: {e}"))?;
        let mut rtv: Option<ID3D11RenderTargetView> = None;
        core.device
            .CreateRenderTargetView(&backbuf, None, Some(&mut rtv))
            .map_err(|e| format!("CreateRenderTargetView: {e}"))?;
        let rtv = rtv.unwrap();

        let mut vs: Option<ID3D11VertexShader> = None;
        let mut ps: Option<ID3D11PixelShader> = None;
        core.device
            .CreateVertexShader(CAROUSEL_VS, None, Some(&mut vs))
            .map_err(|e| format!("CreateVS: {e}"))?;
        core.device
            .CreatePixelShader(CAROUSEL_PS, None, Some(&mut ps))
            .map_err(|e| format!("CreatePS: {e}"))?;
        let vs = vs.unwrap();
        let ps = ps.unwrap();

        let cb = d3d::create_constant_buffer::<CardUniforms>(&core.device)?;
        let rs = d3d::create_cull_none_rasterizer(&core.device, false)?;
        let bs = d3d::create_premultiplied_blend(&core.device)?;
        let samp = d3d::create_sampler(&core.device, D3D11_FILTER_MIN_MAG_MIP_LINEAR)?;

        let text = TextLayer::new(&core.dxgi_dev, &backbuf, ui_scale)?;

        let thumbs = thumb_handle
            .join()
            .map_err(|_| "thumbnail loader thread panicked".to_string())?;
        if thumbs.is_empty() {
            let msg = format!("no decodable wallpapers in {}", cfg.wallpaper_dir.display());
            log_err(&msg);
            return Err(msg);
        }

        // Consume thumbs by value so CPU RGBA buffers are freed as soon as uploaded to GPU
        let mut items = Vec::with_capacity(thumbs.len());
        for th in thumbs {
            match d3d::create_texture_srv(&core.device, th.width, th.height, &th.rgba) {
                Ok(srv) => items.push(CardItem {
                    path: th.path,
                    name_lower: th.name_lower,
                    texture: Texture {
                        srv,
                        w: th.width as f32,
                        h: th.height as f32,
                    },
                }),
                Err(e) => log_err(&format!("carousel tex skip {}: {e}", th.path.display())),
            }
        }
        if items.is_empty() {
            return Err("no GPU textures created".into());
        }

        let mut state = Box::new(PickerState {
            items,
            filtered: Vec::new(),
            search: String::new(),
            selected: 0,
            scroll_pos: 0.0,
            scroll_vel: 0.0,
            wheel: 0,
            held: None,
            hovered_slot: None,
            phase: Phase::Opening,
            phase_start: Instant::now(),
            chosen: None,
            win_w: screen_w as f32,
            win_h: screen_h as f32,
            card_w,
            card_h,
            card_gap,
            should_exit: false,
            dirty: true,
        });
        state.rebuild_filter(current.as_deref());
        let first = state.filtered[state.selected];
        let mut previews: HashMap<usize, Texture> = HashMap::new();
        if let Some(Ok(Ok((w, h, rgba)))) = preview_handle.map(|thread| thread.join()) {
            if current.as_ref() == Some(&state.items[first].path) {
                if let Ok(srv) = d3d::create_texture_srv(&core.device, w, h, &rgba) {
                    let (w, h) = (w as f32, h as f32);
                    previews.insert(first, Texture { srv, w, h });
                }
            }
        }
        let (preview_requests, previews_ready) = start_preview_loader(
            base_dir.to_path_buf(),
            (screen_w as u32, screen_h as u32),
            hwnd,
        );

        SetWindowLongPtrW(
            hwnd,
            GWLP_USERDATA,
            (&mut *state as *mut PickerState) as isize,
        );
        let _ = ShowWindow(hwnd, SW_SHOW);
        let _ = BringWindowToTop(hwnd);
        let _ = SetForegroundWindow(hwnd);
        let _ = SetFocus(hwnd);

        log_info(&format!(
            "carousel opened in {} ms ({} items, dpi={}x)",
            open_t0.elapsed().as_millis(),
            state.items.len(),
            dpi_scale
        ));

        let vp = D3D11_VIEWPORT {
            TopLeftX: 0.0,
            TopLeftY: 0.0,
            Width: screen_w as f32,
            Height: screen_h as f32,
            MinDepth: 0.0,
            MaxDepth: 1.0,
        };

        let bind_pipeline = || {
            core.ctx.RSSetViewports(Some(&[vp]));
            core.ctx.RSSetState(&rs);
            core.ctx.OMSetBlendState(&bs, None, 0xFFFF_FFFF);
            core.ctx.VSSetShader(&vs, None);
            core.ctx.PSSetShader(&ps, None);
            core.ctx.PSSetSamplers(0, Some(&[Some(samp.clone())]));
            core.ctx
                .IASetPrimitiveTopology(D3D11_PRIMITIVE_TOPOLOGY_TRIANGLESTRIP);
            core.ctx.VSSetConstantBuffers(0, Some(&[Some(cb.clone())]));
            core.ctx.PSSetConstantBuffers(0, Some(&[Some(cb.clone())]));
        };
        let draw = |uniforms: &CardUniforms, texture: Option<&Texture>| {
            let mut mapped = D3D11_MAPPED_SUBRESOURCE::default();
            if core
                .ctx
                .Map(&cb, 0, D3D11_MAP_WRITE_DISCARD, 0, Some(&mut mapped))
                .is_ok()
            {
                std::ptr::copy_nonoverlapping(uniforms, mapped.pData as *mut CardUniforms, 1);
                core.ctx.Unmap(&cb, 0);
            }
            core.ctx
                .PSSetShaderResources(0, Some(&[texture.map(|t| t.srv.clone())]));
            core.ctx.Draw(4, 0);
        };

        let opened = Instant::now();
        let mut last_tick = opened;
        let mut last_opacity = -1.0f32;
        let mut applying: Option<std::thread::JoinHandle<()>> = None;
        let mut applied_at: Option<Instant> = None;
        let mut preloaded_around: Option<usize> = None;
        let mut layers: Vec<Layer> = Vec::with_capacity(MAX_LAYERS);
        let cull_pad = shadow_pad + SLOPE * card_h;
        let mut draw_order: Vec<(usize, f32, f32, f32, f32, f32)> = Vec::with_capacity(32);

        loop {
            let mut msg = MSG::default();
            while PeekMessageW(&mut msg, None, 0, 0, PM_REMOVE).as_bool() {
                if (msg.message == WM_HOTKEY && msg.wParam.0 as i32 == HOTKEY_ID)
                    || msg.message == WM_TOGGLE_PICKER
                {
                    if state.phase == Phase::Closing {
                        state.reopen_from_closing();
                        let _ = SetForegroundWindow(hwnd);
                        let _ = SetFocus(hwnd);
                    } else {
                        state.begin_close(None);
                    }
                    continue;
                }
                let _ = TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }

            let now = Instant::now();
            let dt = (now - last_tick).as_secs_f32().min(0.05);
            last_tick = now;

            while let Ok((item, w, h, rgba)) = previews_ready.try_recv() {
                match d3d::create_texture_srv(&core.device, w, h, &rgba) {
                    Ok(srv) => {
                        let (w, h) = (w as f32, h as f32);
                        previews.insert(item, Texture { srv, w, h });
                    }
                    Err(e) => log_err(&format!("preview texture: {e}")),
                }
            }

            state.glide_while_held(now);
            let shown = state.filtered[state.selected];
            if preloaded_around != Some(shown) {
                preloaded_around = Some(shown);
                let near: Vec<usize> = (0..=PRELOAD_REACH)
                    .flat_map(|reach| {
                        [
                            state.selected.checked_add(reach),
                            state.selected.checked_sub(reach),
                        ]
                    })
                    .flatten()
                    .filter_map(|slot| state.filtered.get(slot).copied())
                    .collect();
                previews.retain(|item, _| near.contains(item));
                let mut wanted: Vec<(usize, PathBuf)> = Vec::new();
                for item in near {
                    if !previews.contains_key(&item) && !wanted.iter().any(|(w, _)| *w == item) {
                        wanted.push((item, state.items[item].path.clone()));
                    }
                }
                let _ = preview_requests.send(wanted);
            }

            let target_pos = state.selected as f32;
            let offset = state.scroll_pos - target_pos;
            let scrolling = offset.abs() >= 0.0005 || state.scroll_vel.abs() >= 0.005;
            if scrolling {
                let decay = (-SPRING * dt).exp();
                let push = (state.scroll_vel + SPRING * offset) * dt;
                state.scroll_pos = target_pos + (offset + push) * decay;
                state.scroll_vel = (state.scroll_vel - SPRING * push) * decay;
            } else {
                state.scroll_pos = target_pos;
                state.scroll_vel = 0.0;
            }

            let sharp = previews.get(&shown);
            let stale = layers
                .last()
                .map_or(true, |top| top.item != shown || (!top.sharp && sharp.is_some()));
            if stale && layers.len() < MAX_LAYERS {
                let zoom = match layers.last() {
                    None => 1.0,
                    Some(top) if top.item == shown => top.zoom,
                    Some(_) => 1.05,
                };
                layers.push(Layer {
                    item: shown,
                    sharp: sharp.is_some(),
                    texture: sharp.unwrap_or(&state.items[shown].texture).clone(),
                    progress: if layers.is_empty() { 1.0 } else { 0.0 },
                    zoom,
                });
            }
            let mut blending = layers.len() > 1;
            for layer in &mut layers {
                layer.progress = (layer.progress + dt / CROSSFADE_S).min(1.0);
                layer.zoom = 1.0 + (layer.zoom - 1.0) * (-7.0 * dt).exp();
                if layer.zoom < 1.0003 {
                    layer.zoom = 1.0;
                } else {
                    blending = true;
                }
            }
            if let Some(opaque) = layers.iter().rposition(|layer| layer.progress >= 1.0) {
                layers.drain(..opaque);
            }

            if state.phase == Phase::Closing && applying.is_none() && applied_at.is_none() {
                if let Some(chosen) = state.chosen.clone() {
                    let (base, cfg) = (base_dir.to_path_buf(), cfg.clone());
                    applying = Some(std::thread::spawn(move || {
                        match fx::apply_behind_preview(&base, &cfg, &chosen) {
                            Ok(()) => log_info(&format!("applied {}", chosen.display())),
                            Err(e) => log_err(&format!("apply {}: {e}", chosen.display())),
                        }
                    }));
                }
            }
            if applying.as_ref().is_some_and(|thread| thread.is_finished()) {
                applying = None;
                applied_at = Some(now);
            }

            let in_phase = (now - state.phase_start).as_secs_f32();
            let (fade, leave) = match state.phase {
                Phase::Opening => {
                    if in_phase >= OPEN_S {
                        state.phase = Phase::Open;
                    }
                    (ease_out_cubic(in_phase / OPEN_S), 0.0)
                }
                Phase::Open => (1.0, 0.0),
                Phase::Closing if state.chosen.is_some() => {
                    let leave = ease_in_cubic(in_phase / CARDS_LEAVE_S);
                    let since_applied = applied_at.map_or(0.0, |at| (now - at).as_secs_f32());
                    let revealing = if in_phase >= APPLY_TIMEOUT_S {
                        in_phase - APPLY_TIMEOUT_S
                    } else {
                        since_applied - EXPLORER_SETTLE_S
                    };
                    if revealing >= REVEAL_S {
                        state.should_exit = true;
                    }
                    (1.0 - ease_in_cubic(revealing / REVEAL_S), leave)
                }
                Phase::Closing => {
                    let p = in_phase / CLOSE_S;
                    if p >= 1.0 {
                        state.should_exit = true;
                    }
                    (1.0 - ease_in_cubic(p), ease_in_cubic(p) * 0.5)
                }
            };

            if (fade - last_opacity).abs() > 1e-4 {
                let _ = effect.SetOpacity2(fade);
                let _ = dcomp.Commit();
                last_opacity = fade;
            }

            if state.should_exit {
                break;
            }

            let since_open = (now - opened).as_secs_f32();
            let animating = scrolling
                || blending
                || stale
                || state.held.is_some()
                || state.phase != Phase::Open
                || since_open < INTRO_S + INTRO_STAGGER_S * 12.0;

            if state.dirty || animating {
                state.dirty = false;

                bind_pipeline();
                core.ctx.OMSetRenderTargets(Some(&[Some(rtv.clone())]), None);
                core.ctx.ClearRenderTargetView(&rtv, &[0.0, 0.0, 0.0, 0.0]);

                let full = [0.0, 0.0, state.win_w, state.win_h];
                let screen = [state.win_w, state.win_h, corner_radius, 0.0];
                for layer in &layers {
                    let (w, h) = layer.texture.cover(state.win_w, state.win_h);
                    let p = layer.progress;
                    draw(
                        &CardUniforms {
                            rect: full,
                            screen,
                            style: [1.0, p * p * (3.0 - 2.0 * p), 0.0, MODE_PREVIEW],
                            image: [w * layer.zoom, h * layer.zoom, 0.0, 0.0],
                        },
                        Some(&layer.texture),
                    );
                }
                draw(
                    &CardUniforms {
                        rect: full,
                        screen,
                        style: [1.0, 1.0 - leave, 0.0, MODE_SHADE],
                        image: [1.0, 1.0, 0.0, 0.0],
                    },
                    None,
                );

                draw_order.clear();
                for slot in 0..state.filtered.len() {
                    let (x, y, w, h, focus) = state.card_rect(slot);
                    if x + w + cull_pad >= 0.0 && x - cull_pad <= state.win_w {
                        draw_order.push((slot, x, y, w, h, focus));
                    }
                }
                let sp = state.scroll_pos;
                draw_order.sort_by(|a, b| {
                    let da = (a.0 as f32 - sp).abs();
                    let db = (b.0 as f32 - sp).abs();
                    db.partial_cmp(&da).unwrap_or(std::cmp::Ordering::Equal)
                });

                let travel = 90.0 * ui_scale;
                for &(slot, x, y, w, h, focus) in &draw_order {
                    let texture = &state.items[state.filtered[slot]].texture;
                    let d = slot as f32 - sp;
                    let enter =
                        ease_out_cubic((since_open - d.abs() * INTRO_STAGGER_S) / INTRO_S);
                    let hover = if state.hovered_slot == Some(slot) { 1.0 } else { 0.0 };
                    let (image_w, image_h) =
                        texture.cover(state.card_w + SLOPE * state.card_h, state.card_h);
                    draw(
                        &CardUniforms {
                            rect: [x, y + travel * (1.0 - enter + leave), w, h],
                            screen: [state.win_w, state.win_h, corner_radius, shadow_pad],
                            style: [focus, enter * (1.0 - leave), hover, MODE_CARD],
                            image: [
                                image_w,
                                image_h,
                                d.clamp(-4.0, 4.0) * state.card_w * 0.04,
                                SLOPE,
                            ],
                        },
                        Some(texture),
                    );
                }

                let nearest = (sp.round().max(0.0) as usize).min(state.filtered.len() - 1);
                let detail = if state.search.is_empty() {
                    format!("{} / {}", nearest + 1, state.filtered.len())
                } else {
                    format!(
                        "\u{201c}{}\u{201d}   {} / {}",
                        state.search,
                        nearest + 1,
                        state.filtered.len()
                    )
                };
                let below = state.win_h * STRIP_Y + state.card_h * 0.5 + 24.0 * ui_scale;
                let visible = ease_out_cubic(since_open / INTRO_S) * (1.0 - leave);
                if let Err(e) = text.draw(state.win_w, below, &detail, visible) {
                    log_err(&format!("text: {e}"));
                }

                let hr = swap_chain.Present(1, DXGI_PRESENT(0));
                if d3d::is_device_lost(hr) {
                    log_err(&format!("carousel GPU device lost/reset: {hr:?}"));
                    break;
                }
                if d3d::is_occluded(hr) {
                    std::thread::sleep(Duration::from_millis(16));
                }
            } else {
                let _ = WaitMessage();
                last_tick = Instant::now();
            }
        }

        if let Some(thread) = applying {
            let _ = thread.join();
        }

        SetWindowLongPtrW(hwnd, GWLP_USERDATA, 0);

        let _ = visual.SetContent(None::<&windows::core::IUnknown>);
        let _ = target.SetRoot(
            None::<&windows::Win32::Graphics::DirectComposition::IDCompositionVisual>,
        );
        let _ = dcomp.Commit();
        let _ = dcomp.WaitForCommitCompletion();
        core.ctx.ClearState();
        core.ctx.Flush();
    }

    Ok(())
}

/// Standalone `slant.exe` invocation: delegates to resident daemon if running, otherwise opens directly.
pub fn run_picker_standalone(base_dir: &Path, cfg: &Config) -> Result<(), String> {
    unsafe {
        if let Ok(daemon) = FindWindowExW(HWND_MESSAGE, HWND::default(), DAEMON_CLASS, PCWSTR::null())
        {
            if !daemon.0.is_null() {
                let _ = PostMessageW(daemon, WM_TOGGLE_PICKER, WPARAM(0), LPARAM(0));
                return Ok(());
            }
        }
        if let Ok(existing) = FindWindowW(CAROUSEL_CLASS, PCWSTR::null()) {
            if !existing.0.is_null() {
                let _ = PostMessageW(existing, WM_TOGGLE_PICKER, WPARAM(0), LPARAM(0));
                return Ok(());
            }
        }
    }

    run_picker(base_dir, cfg)
}