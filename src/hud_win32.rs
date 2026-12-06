//! Native Windows Win32 + GDI+ (UpdateLayeredWindow) Dynamic Island & 2-Column Bento HUD.
//! Zero GPU/OpenGL driver dependencies (~8-15 MB total memory, per-pixel antialiased drop shadows).

use crate::engine::ContextEngine;
use crate::i18n::UiStrings;
use crate::models::{truncate_chars, EnrichedSession, SnapshotPayload, Status};
use crate::server::{open_local_folder, open_url_in_browser};
use crate::source_icons::{source_brand, IconGeometry};
use crate::store::{HudPatch, SettingsPatch};
use std::cell::RefCell;
use std::ffi::c_void;
use std::path::Path;
use std::ptr::{null, null_mut};
use std::sync::Arc;

use windows_sys::Win32::Foundation::{COLORREF, HGLOBAL, HWND, LPARAM, LRESULT, POINT, RECT, SIZE, WPARAM};
use windows_sys::Win32::Graphics::Gdi::{
    CreateCompatibleDC, CreateDIBSection, CreateFontW, CreateSolidBrush, DeleteDC, DeleteObject,
    GetDC, ReleaseDC, SelectObject, BITMAPINFO, BITMAPINFOHEADER, BI_RGB, BLENDFUNCTION,
    CLIP_DEFAULT_PRECIS, DEFAULT_CHARSET, DEFAULT_QUALITY, DIB_RGB_COLORS, FF_SWISS,
    FW_NORMAL, HBITMAP, HBRUSH, HDC, HFONT, OUT_DEFAULT_PRECIS,
};
use windows_sys::Win32::Graphics::GdiPlus::{
    GdipAddPathArc, GdipAddPathBeziers, GdipAddPathPolygon, GdipClosePathFigure, GdipCreateFont,
    GdipCreateFontFamilyFromName, GdipCreateFromHDC, GdipCreateLineBrush, GdipCreatePath,
    GdipCreatePen1, GdipCreateSolidFill, GdipCreateStringFormat, GdipDeleteBrush, GdipDeleteFont,
    GdipDeleteFontFamily, GdipDeleteGraphics, GdipDeletePath, GdipDeletePen,
    GdipDeleteStringFormat, GdipDrawLine, GdipDrawPath, GdipDrawString, GdipFillEllipse,
    GdipFillPath, GdipFillRectangle, GdipGraphicsClear, GdipMeasureString, GdipResetClip,
    GdipSetClipRect, GdipSetLinePresetBlend, GdipSetSmoothingMode, GdipSetStringFormatAlign,
    GdipSetStringFormatLineAlign, GdipSetStringFormatTrimming, GdipSetTextRenderingHint,
    GdipStartPathFigure, GdiplusShutdown, GdiplusStartup, GdiplusStartupInput, GpBrush, GpFont,
    GpFontFamily, GpGraphics, GpLineGradient, GpPath, GpPen, GpSolidFill, GpStringFormat, PointF,
    RectF,
};
use windows_sys::Win32::System::DataExchange::{
    CloseClipboard, EmptyClipboard, OpenClipboard, SetClipboardData,
};
use windows_sys::Win32::System::Memory::{GlobalAlloc, GlobalLock, GlobalUnlock, GMEM_MOVEABLE};
use windows_sys::Win32::UI::HiDpi::{
    GetDpiForWindow, SetProcessDpiAwarenessContext, DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2,
};
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
    ReleaseCapture, SetCapture, SetFocus, TrackMouseEvent, TME_LEAVE, TRACKMOUSEEVENT,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    AppendMenuW, CallWindowProcW, CreatePopupMenu, CreateWindowExW, DefWindowProcW,
    DestroyMenu, DestroyWindow, DispatchMessageW, GetCursorPos, GetMessageW, GetWindowLongPtrW,
    GetWindowTextLengthW, GetWindowTextW, KillTimer, LoadCursorW, PostMessageW, PostQuitMessage,
    RegisterClassExW, SendMessageW, SetCursor, SetTimer, SetWindowLongPtrW, SetWindowPos,
    ShowWindow, SystemParametersInfoW, TrackPopupMenu, TranslateMessage, UpdateLayeredWindow,
    CS_DBLCLKS, GWLP_USERDATA, GWLP_WNDPROC, HMENU, HWND_NOTOPMOST, HWND_TOPMOST, IDC_HAND,
    MF_SEPARATOR, MF_STRING, MSG, SPI_GETWORKAREA, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE,
    SWP_NOZORDER, SWP_SHOWWINDOW, SW_HIDE, SW_SHOWNOACTIVATE, TPM_LEFTALIGN, TPM_RETURNCMD,
    TPM_TOPALIGN, ULW_ALPHA, WM_APP, WM_CAPTURECHANGED, WM_CHAR, WM_CTLCOLOREDIT, WM_DESTROY,
    WM_DPICHANGED, WM_KEYDOWN, WM_KILLFOCUS, WM_LBUTTONDBLCLK, WM_LBUTTONDOWN, WM_LBUTTONUP,
    WM_MOUSEMOVE, WM_MOUSEWHEEL, WM_NCHITTEST, WM_RBUTTONUP, WM_SETFONT, WM_TIMER, WNDCLASSEXW,
    WS_EX_LAYERED, WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW, WS_EX_TOPMOST, WS_EX_TRANSPARENT, WS_POPUP,
};

const AC_SRC_OVER: u8 = 0;
const AC_SRC_ALPHA: u8 = 1;
const VK_RETURN: u16 = 0x0D;
const VK_ESCAPE: u16 = 0x1B;

// GDI+ Flat enum constants
const SMOOTHING_ANTI_ALIAS: i32 = 4;
const TEXT_HINT_ANTI_ALIAS_GRID_FIT: i32 = 3;
const UNIT_PIXEL: i32 = 2;
const FILL_MODE_ALTERNATE: i32 = 0;
const COMBINE_MODE_REPLACE: i32 = 0;
const FONT_REGULAR: i32 = 0;
const FONT_BOLD: i32 = 1;
const ALIGN_NEAR: i32 = 0;
const ALIGN_CENTER: i32 = 1;
const ALIGN_FAR: i32 = 2;
const TRIM_ELLIPSIS_CHAR: i32 = 3;
const STR_FLAG_NO_WRAP: i32 = 0x0000_1000;
const STR_FLAG_LINE_LIMIT: i32 = 0x0000_2000;
const HTCLIENT: isize = 1;
const WM_MOUSELEAVE: u32 = 0x02A3;
const ES_AUTOHSCROLL: u32 = 0x0080;
const ES_CENTER: u32 = 0x0001;
const CF_UNICODETEXT_ID: u32 = 13;
const EM_SETSEL: u32 = 0x00B1;

const WM_APP_REFRESH: u32 = WM_APP + 1;
const WM_APP_WAKE: u32 = WM_APP + 2;
const TIMER_AGE_TICK: usize = 1;
const TIMER_BANNER_CLEAR: usize = 2;

const SHADOW_PAD_X: f32 = 20.0;
const SHADOW_PAD_TOP: f32 = 10.0;
const SHADOW_PAD_BOTTOM: f32 = 22.0;

const ISLAND_HEIGHT: f32 = 40.0;
const PANEL_WIDTH: f32 = 812.0;
const PANEL_HEIGHT: f32 = 478.0;
const PREFS_EXTRA_H: f32 = 88.0;
const MAX_CARDS_DEFAULT: usize = 20;

const CMD_TOGGLE_EXPAND: u32 = 1001;
const CMD_ACK_ALL: u32 = 1002;
const CMD_TOGGLE_THEME: u32 = 1003;
const CMD_TOGGLE_SOUND: u32 = 1004;
const CMD_TOGGLE_TOPMOST: u32 = 1005;
const CMD_OPEN_WEB: u32 = 1006;
const CMD_QUIT: u32 = 1007;

#[inline]
const fn argb(a: u8, r: u8, g: u8, b: u8) -> u32 {
    ((a as u32) << 24) | ((r as u32) << 16) | ((g as u32) << 8) | (b as u32)
}

#[inline]
const fn rgb(r: u8, g: u8, b: u8) -> u32 {
    argb(255, r, g, b)
}

#[inline]
const fn colorref_rgb(c: u32) -> COLORREF {
    let r = (c >> 16) & 0xFF;
    let g = (c >> 8) & 0xFF;
    let b = c & 0xFF;
    (b << 16) | (g << 8) | r
}

#[derive(Clone, Copy)]
struct WinPalette {
    surface: u32,
    panel: u32,
    card: u32,
    card_border: u32,
    card_border_hover: u32,
    win_border: u32,
    divider: u32,
    control: u32,
    control_border: u32,
    control_hover: u32,
    segment_bg: u32,
    segment_active: u32,
    input_bg: u32,
    text: u32,
    text_sec: u32,
    muted: u32,
    dim: u32,
    run: u32,
    run_halo: u32,
    run_fg: u32,
    wait: u32,
    wait_halo: u32,
    wait_fg: u32,
    wait_bg: u32,
    wait_bg_hover: u32,
    wait_border: u32,
    err: u32,
    err_halo: u32,
    err_fg: u32,
    overdue_bg: u32,
    overdue_fg: u32,
    pin_bg: u32,
    pin_fg: u32,
    note_bg: u32,
    note_border: u32,
    note_badge_bg: u32,
    note_badge_fg: u32,
    card_shadow: u32,
    card_specular: u32,
    idle_dot: u32,
    shadow_base: (u8, u8, u8),
    shadow_alphas: [u8; 4],
}

#[inline]
fn scale_alpha(color: u32, factor: f32) -> u32 {
    let a = ((color >> 24) & 0xFF) as f32;
    let na = (a * factor).round().clamp(0.0, 255.0) as u32;
    (na << 24) | (color & 0x00FF_FFFF)
}

impl WinPalette {
    fn with_opacity(mut self, opacity_pct: u8) -> Self {
        let pct = opacity_pct.clamp(45, 100);
        if pct >= 100 {
            return self;
        }
        let t = (pct as f32) / 100.0;
        let card_f = (t + 0.16 * (1.0 - t)).clamp(t, 1.0);
        let sub_f = (t + 0.24 * (1.0 - t)).clamp(t, 1.0);
        self.surface = scale_alpha(self.surface, t);
        self.panel = scale_alpha(self.panel, t);
        self.card = scale_alpha(self.card, card_f);
        self.control = scale_alpha(self.control, sub_f);
        self.control_hover = scale_alpha(self.control_hover, sub_f);
        self.segment_bg = scale_alpha(self.segment_bg, sub_f);
        self.segment_active = scale_alpha(self.segment_active, card_f);
        self.input_bg = scale_alpha(self.input_bg, sub_f);
        self.note_bg = scale_alpha(self.note_bg, card_f);
        self.wait_bg = scale_alpha(self.wait_bg, sub_f);
        self.wait_bg_hover = scale_alpha(self.wait_bg_hover, sub_f);
        self.overdue_bg = scale_alpha(self.overdue_bg, sub_f);
        self.pin_bg = scale_alpha(self.pin_bg, sub_f);
        self.card_shadow = scale_alpha(self.card_shadow, t);
        self.card_specular = scale_alpha(self.card_specular, t);
        for a in &mut self.shadow_alphas {
            *a = ((*a as f32) * t).round().clamp(0.0, 255.0) as u8;
        }
        self
    }

    const fn light() -> Self {
        Self {
            surface: rgb(255, 255, 255),
            panel: rgb(238, 241, 246),
            card: rgb(255, 255, 255),
            card_border: rgb(221, 226, 236),
            card_border_hover: rgb(184, 196, 218),
            win_border: rgb(209, 215, 226),
            divider: rgb(226, 230, 238),
            control: rgb(247, 249, 252),
            control_border: rgb(214, 220, 231),
            control_hover: rgb(233, 237, 245),
            segment_bg: rgb(224, 228, 236),
            segment_active: rgb(255, 255, 255),
            input_bg: rgb(241, 244, 249),
            text: rgb(24, 26, 31),
            text_sec: rgb(74, 79, 90),
            muted: rgb(106, 112, 124),
            dim: rgb(138, 144, 156),
            run: rgb(52, 199, 89),
            run_halo: rgb(204, 245, 216),
            run_fg: rgb(21, 128, 61),
            wait: rgb(0, 122, 255),
            wait_halo: rgb(207, 228, 255),
            wait_fg: rgb(0, 94, 203),
            wait_bg: rgb(231, 242, 255),
            wait_bg_hover: rgb(210, 231, 255),
            wait_border: rgb(184, 216, 255),
            err: rgb(255, 59, 48),
            err_halo: rgb(250, 212, 210),
            err_fg: rgb(215, 0, 21),
            overdue_bg: rgb(255, 236, 235),
            overdue_fg: rgb(215, 0, 21),
            pin_bg: rgb(236, 238, 250),
            pin_fg: rgb(67, 56, 202),
            note_bg: rgb(236, 243, 254),
            note_border: rgb(203, 221, 248),
            note_badge_bg: rgb(30, 64, 175),
            note_badge_fg: rgb(255, 255, 255),
            card_shadow: argb(14, 15, 23, 42),
            card_specular: argb(210, 255, 255, 255),
            idle_dot: rgb(174, 179, 188),
            shadow_base: (15, 23, 42),
            shadow_alphas: [5, 10, 16, 24],
        }
    }

    const fn dark() -> Self {
        Self {
            surface: rgb(21, 23, 28),
            panel: rgb(27, 30, 37),
            card: rgb(36, 40, 50),
            card_border: rgb(51, 56, 69),
            card_border_hover: rgb(82, 90, 110),
            win_border: rgb(56, 61, 75),
            divider: rgb(42, 46, 56),
            control: rgb(42, 46, 56),
            control_border: rgb(60, 66, 80),
            control_hover: rgb(55, 60, 74),
            segment_bg: rgb(33, 36, 45),
            segment_active: rgb(54, 59, 73),
            input_bg: rgb(19, 21, 26),
            text: rgb(245, 246, 250),
            text_sec: rgb(180, 185, 198),
            muted: rgb(142, 148, 162),
            dim: rgb(108, 114, 128),
            run: rgb(48, 209, 88),
            run_halo: rgb(21, 58, 34),
            run_fg: rgb(91, 227, 125),
            wait: rgb(10, 132, 255),
            wait_halo: rgb(19, 46, 77),
            wait_fg: rgb(100, 181, 255),
            wait_bg: rgb(23, 46, 74),
            wait_bg_hover: rgb(30, 59, 94),
            wait_border: rgb(37, 74, 117),
            err: rgb(255, 69, 58),
            err_halo: rgb(62, 24, 24),
            err_fg: rgb(255, 133, 125),
            overdue_bg: rgb(59, 28, 31),
            overdue_fg: rgb(255, 133, 125),
            pin_bg: rgb(38, 43, 68),
            pin_fg: rgb(165, 180, 252),
            note_bg: rgb(27, 38, 56),
            note_border: rgb(43, 60, 86),
            note_badge_bg: rgb(37, 99, 235),
            note_badge_fg: rgb(255, 255, 255),
            card_shadow: argb(64, 0, 0, 0),
            card_specular: argb(18, 255, 255, 255),
            idle_dot: rgb(92, 96, 107),
            shadow_base: (0, 0, 0),
            shadow_alphas: [18, 32, 48, 68],
        }
    }
}

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum StatusFilter {
    All,
    Waiting,
    Running,
    Pinned,
}

#[derive(Clone)]
enum HitAction {
    ToggleExpand(bool),
    SetFilter(StatusFilter),
    AckAll,
    PickRepo,
    TogglePrefs,
    SaveStaleRect(f32, f32, f32, f32, i64),
    StepOpacity(i8),
    OpacityTrack,
    SetLanguage(&'static str),
    ToggleSound,
    ToggleToast,
    ToggleSubagents,
    ToggleShowHidden,
    RemoveRepo(String),
    AckOne(String, f64),
    TogglePin(String),
    EditNote(String, f32, f32, f32, f32, String),
    CopyHandoff(String, String),
    OpenFolder(String),
    ToggleHide(String),
    ShowAllCards,
    CycleSource,
    ToggleTheme,
    OpenWeb,
    Quit,
    CardHoverOnly,
}

#[derive(Clone)]
struct HitRegion {
    id: u32,
    rect: (f32, f32, f32, f32),
    action: HitAction,
    cursor_hand: bool,
}

#[derive(Clone)]
struct DotHit {
    title: String,
    source: String,
    status: Status,
    cx: f32,
    cy: f32,
    pill_bottom: f32,
}

struct GdiFontSet {
    family: *mut GpFontFamily,
    title: *mut GpFont,
    ui_bold: *mut GpFont,
    ui: *mut GpFont,
    small_bold: *mut GpFont,
    small: *mut GpFont,
    micro_bold: *mut GpFont,
    micro: *mut GpFont,
    fmt_left_mid: *mut GpStringFormat,
    fmt_left_top_wrap: *mut GpStringFormat,
    fmt_center: *mut GpStringFormat,
    fmt_right_mid: *mut GpStringFormat,
}

impl GdiFontSet {
    unsafe fn create(scale: f32) -> Self {
        unsafe {
            let mut family: *mut GpFontFamily = null_mut();
            for fname in ["Microsoft YaHei UI", "Microsoft YaHei", "Segoe UI"] {
                let w = wide(fname);
                let mut f: *mut GpFontFamily = null_mut();
                if GdipCreateFontFamilyFromName(w.as_ptr(), null_mut(), &mut f) == 0 && !f.is_null() {
                    family = f;
                    break;
                }
            }

            let mk_font = |pt: f32, style: i32| -> *mut GpFont {
                let mut f: *mut GpFont = null_mut();
                let _ = GdipCreateFont(family, pt * scale, style, UNIT_PIXEL, &mut f);
                f
            };

            let mut fmt_left_mid: *mut GpStringFormat = null_mut();
            let _ = GdipCreateStringFormat(STR_FLAG_NO_WRAP, 0, &mut fmt_left_mid);
            let _ = GdipSetStringFormatAlign(fmt_left_mid, ALIGN_NEAR);
            let _ = GdipSetStringFormatLineAlign(fmt_left_mid, ALIGN_CENTER);
            let _ = GdipSetStringFormatTrimming(fmt_left_mid, TRIM_ELLIPSIS_CHAR);

            let mut fmt_left_top_wrap: *mut GpStringFormat = null_mut();
            let _ = GdipCreateStringFormat(STR_FLAG_LINE_LIMIT, 0, &mut fmt_left_top_wrap);
            let _ = GdipSetStringFormatAlign(fmt_left_top_wrap, ALIGN_NEAR);
            let _ = GdipSetStringFormatLineAlign(fmt_left_top_wrap, ALIGN_NEAR);
            let _ = GdipSetStringFormatTrimming(fmt_left_top_wrap, TRIM_ELLIPSIS_CHAR);

            let mut fmt_center: *mut GpStringFormat = null_mut();
            let _ = GdipCreateStringFormat(STR_FLAG_NO_WRAP, 0, &mut fmt_center);
            let _ = GdipSetStringFormatAlign(fmt_center, ALIGN_CENTER);
            let _ = GdipSetStringFormatLineAlign(fmt_center, ALIGN_CENTER);

            let mut fmt_right_mid: *mut GpStringFormat = null_mut();
            let _ = GdipCreateStringFormat(STR_FLAG_NO_WRAP, 0, &mut fmt_right_mid);
            let _ = GdipSetStringFormatAlign(fmt_right_mid, ALIGN_FAR);
            let _ = GdipSetStringFormatLineAlign(fmt_right_mid, ALIGN_CENTER);

            Self {
                family,
                title: mk_font(12.6, FONT_BOLD),
                ui_bold: mk_font(12.0, FONT_BOLD),
                ui: mk_font(12.0, FONT_REGULAR),
                small_bold: mk_font(11.1, FONT_BOLD),
                small: mk_font(11.1, FONT_REGULAR),
                micro_bold: mk_font(10.0, FONT_BOLD),
                micro: mk_font(10.0, FONT_REGULAR),
                fmt_left_mid,
                fmt_left_top_wrap,
                fmt_center,
                fmt_right_mid,
            }
        }
    }

    unsafe fn destroy(&mut self) {
        unsafe {
            for f in [
                self.title,
                self.ui_bold,
                self.ui,
                self.small_bold,
                self.small,
                self.micro_bold,
                self.micro,
            ] {
                if !f.is_null() {
                    let _ = GdipDeleteFont(f);
                }
            }
            for fmt in [
                self.fmt_left_mid,
                self.fmt_left_top_wrap,
                self.fmt_center,
                self.fmt_right_mid,
            ] {
                if !fmt.is_null() {
                    let _ = GdipDeleteStringFormat(fmt);
                }
            }
            if !self.family.is_null() {
                let _ = GdipDeleteFontFamily(self.family);
            }
        }
    }
}

struct SurfaceBuffer {
    hdc: HDC,
    bmp: HBITMAP,
    old_obj: *mut c_void,
    bits: *mut u8,
    phys_w: i32,
    phys_h: i32,
}

impl SurfaceBuffer {
    unsafe fn create(phys_w: i32, phys_h: i32) -> Option<Self> {
        unsafe {
            let screen_dc = GetDC(null_mut());
            let mem_dc = CreateCompatibleDC(screen_dc);
            let _ = ReleaseDC(null_mut(), screen_dc);
            if mem_dc.is_null() {
                return None;
            }
            let mut bmi: BITMAPINFO = std::mem::zeroed();
            bmi.bmiHeader = BITMAPINFOHEADER {
                biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: phys_w,
                biHeight: -phys_h,
                biPlanes: 1,
                biBitCount: 32,
                biCompression: BI_RGB,
                biSizeImage: 0,
                biXPelsPerMeter: 0,
                biYPelsPerMeter: 0,
                biClrUsed: 0,
                biClrImportant: 0,
            };
            let mut bits_ptr: *mut c_void = null_mut();
            let bmp = CreateDIBSection(mem_dc, &bmi, DIB_RGB_COLORS, &mut bits_ptr, null_mut(), 0);
            if bmp.is_null() || bits_ptr.is_null() {
                let _ = DeleteDC(mem_dc);
                return None;
            }
            let old_obj = SelectObject(mem_dc, bmp);
            Some(Self {
                hdc: mem_dc,
                bmp,
                old_obj,
                bits: bits_ptr as *mut u8,
                phys_w,
                phys_h,
            })
        }
    }

    unsafe fn destroy(&mut self) {
        unsafe {
            if !self.hdc.is_null() {
                if !self.old_obj.is_null() {
                    let _ = SelectObject(self.hdc, self.old_obj);
                }
                if !self.bmp.is_null() {
                    let _ = DeleteObject(self.bmp);
                }
                let _ = DeleteDC(self.hdc);
            }
            self.hdc = null_mut();
            self.bmp = null_mut();
        }
    }

    unsafe fn copy_bgra(&self) -> Vec<u8> {
        let len = (self.phys_w * self.phys_h * 4) as usize;
        let mut out = vec![0u8; len];
        unsafe {
            std::ptr::copy_nonoverlapping(self.bits, out.as_mut_ptr(), len);
        }
        out
    }
}

impl Drop for SurfaceBuffer {
    fn drop(&mut self) {
        unsafe { self.destroy() };
    }
}

unsafe fn make_rounded_path(
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    nw: f32,
    ne: f32,
    se: f32,
    sw: f32,
) -> *mut GpPath {
    unsafe {
        let mut path: *mut GpPath = null_mut();
        if GdipCreatePath(FILL_MODE_ALTERNATE, &mut path) != 0 || path.is_null() {
            return null_mut();
        }
        let max_r = (w * 0.5).min(h * 0.5);
        let r_nw = nw.clamp(0.5, max_r);
        let r_ne = ne.clamp(0.5, max_r);
        let r_se = se.clamp(0.5, max_r);
        let r_sw = sw.clamp(0.5, max_r);

        let _ = GdipAddPathArc(path, x, y, r_nw * 2.0, r_nw * 2.0, 180.0, 90.0);
        let _ = GdipAddPathArc(path, x + w - r_ne * 2.0, y, r_ne * 2.0, r_ne * 2.0, 270.0, 90.0);
        let _ = GdipAddPathArc(
            path,
            x + w - r_se * 2.0,
            y + h - r_se * 2.0,
            r_se * 2.0,
            r_se * 2.0,
            0.0,
            90.0,
        );
        let _ = GdipAddPathArc(path, x, y + h - r_sw * 2.0, r_sw * 2.0, r_sw * 2.0, 90.0, 90.0);
        let _ = GdipClosePathFigure(path);
        path
    }
}

unsafe fn fill_round_rect(gfx: *mut GpGraphics, x: f32, y: f32, w: f32, h: f32, r: f32, color: u32) {
    unsafe {
        let path = make_rounded_path(x, y, w, h, r, r, r, r);
        if path.is_null() {
            return;
        }
        let mut brush: *mut GpSolidFill = null_mut();
        if GdipCreateSolidFill(color, &mut brush) == 0 && !brush.is_null() {
            let _ = GdipFillPath(gfx, brush as *mut GpBrush, path);
            let _ = GdipDeleteBrush(brush as *mut GpBrush);
        }
        let _ = GdipDeletePath(path);
    }
}

unsafe fn fill_round_rect_corners(
    gfx: *mut GpGraphics,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    nw: f32,
    ne: f32,
    se: f32,
    sw: f32,
    color: u32,
) {
    unsafe {
        let path = make_rounded_path(x, y, w, h, nw, ne, se, sw);
        if path.is_null() {
            return;
        }
        let mut brush: *mut GpSolidFill = null_mut();
        if GdipCreateSolidFill(color, &mut brush) == 0 && !brush.is_null() {
            let _ = GdipFillPath(gfx, brush as *mut GpBrush, path);
            let _ = GdipDeleteBrush(brush as *mut GpBrush);
        }
        let _ = GdipDeletePath(path);
    }
}

unsafe fn stroke_round_rect(
    gfx: *mut GpGraphics,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    r: f32,
    color: u32,
    width: f32,
) {
    unsafe {
        let path = make_rounded_path(x, y, w, h, r, r, r, r);
        if path.is_null() {
            return;
        }
        let mut pen: *mut GpPen = null_mut();
        if GdipCreatePen1(color, width, UNIT_PIXEL, &mut pen) == 0 && !pen.is_null() {
            let _ = GdipDrawPath(gfx, pen, path);
            let _ = GdipDeletePen(pen);
        }
        let _ = GdipDeletePath(path);
    }
}

unsafe fn draw_soft_shadow(
    gfx: *mut GpGraphics,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    r: f32,
    scale: f32,
    base: (u8, u8, u8),
    alphas: [u8; 4],
) {
    unsafe {
        let spreads = [12.0, 8.0, 5.0, 2.5];
        let y_offs = [6.0, 4.5, 3.0, 1.5];
        for i in 0..4 {
            let sp = spreads[i] * scale;
            let yo = y_offs[i] * scale;
            let c = argb(alphas[i], base.0, base.1, base.2);
            fill_round_rect(
                gfx,
                x - sp * 0.5,
                y - sp * 0.3 + yo,
                w + sp,
                h + sp * 0.85,
                r + sp * 0.35,
                c,
            );
        }
    }
}

unsafe fn fill_circle(gfx: *mut GpGraphics, cx: f32, cy: f32, radius: f32, color: u32) {
    unsafe {
        let mut brush: *mut GpSolidFill = null_mut();
        if GdipCreateSolidFill(color, &mut brush) == 0 && !brush.is_null() {
            let _ = GdipFillEllipse(gfx, brush as *mut GpBrush, cx - radius, cy - radius, radius * 2.0, radius * 2.0);
            let _ = GdipDeleteBrush(brush as *mut GpBrush);
        }
    }
}

unsafe fn paint_source_icon(
    gfx: *mut GpGraphics,
    source: &str,
    x: f32,
    y: f32,
    size: f32,
    dark: bool,
) {
    let spec = source_brand(source);
    unsafe {
        let mut path: *mut GpPath = null_mut();
        if GdipCreatePath(FILL_MODE_ALTERNATE, &mut path) != 0 || path.is_null() {
            return;
        }
        match spec.geometry {
            IconGeometry::Beziers(subpaths) => {
                for sp in subpaths {
                    let pts: Vec<PointF> = sp
                        .iter()
                        .map(|&(nx, ny)| PointF {
                            X: x + nx * size,
                            Y: y + ny * size,
                        })
                        .collect();
                    let _ = GdipStartPathFigure(path);
                    let _ = GdipAddPathBeziers(path, pts.as_ptr(), pts.len() as i32);
                    let _ = GdipClosePathFigure(path);
                }
            }
            IconGeometry::Polygon(verts) => {
                let pts: Vec<PointF> = verts
                    .iter()
                    .map(|&(nx, ny)| PointF {
                        X: x + nx * size,
                        Y: y + ny * size,
                    })
                    .collect();
                let _ = GdipStartPathFigure(path);
                let _ = GdipAddPathPolygon(path, pts.as_ptr(), pts.len() as i32);
                let _ = GdipClosePathFigure(path);
            }
        }

        if spec.uses_antigravity_gradient {
            let p1 = PointF { X: x, Y: y + size };
            let p2 = PointF { X: x + size, Y: y };
            let mut lg: *mut GpLineGradient = null_mut();
            if GdipCreateLineBrush(&p1, &p2, rgb(49, 134, 255), rgb(0, 185, 92), 3, &mut lg) == 0
                && !lg.is_null()
            {
                let cols = [rgb(49, 134, 255), rgb(6, 182, 212), rgb(0, 185, 92)];
                let pos = [0.0f32, 0.48, 1.0];
                let _ = GdipSetLinePresetBlend(lg, cols.as_ptr(), pos.as_ptr(), 3);
                let _ = GdipFillPath(gfx, lg as *mut GpBrush, path);
                let _ = GdipDeleteBrush(lg as *mut GpBrush);
            }
        } else {
            let col = if dark { spec.dark_icon } else { spec.light_icon };
            let mut brush: *mut GpSolidFill = null_mut();
            if GdipCreateSolidFill(col, &mut brush) == 0 && !brush.is_null() {
                let _ = GdipFillPath(gfx, brush as *mut GpBrush, path);
                let _ = GdipDeleteBrush(brush as *mut GpBrush);
            }
        }
        let _ = GdipDeletePath(path);
    }
}

unsafe fn fill_rect(gfx: *mut GpGraphics, x: f32, y: f32, w: f32, h: f32, color: u32) {
    unsafe {
        let mut brush: *mut GpSolidFill = null_mut();
        if GdipCreateSolidFill(color, &mut brush) == 0 && !brush.is_null() {
            let _ = GdipFillRectangle(gfx, brush as *mut GpBrush, x, y, w, h);
            let _ = GdipDeleteBrush(brush as *mut GpBrush);
        }
    }
}

unsafe fn draw_line_seg(gfx: *mut GpGraphics, x1: f32, y1: f32, x2: f32, y2: f32, color: u32, width: f32) {
    unsafe {
        let mut pen: *mut GpPen = null_mut();
        if GdipCreatePen1(color, width, UNIT_PIXEL, &mut pen) == 0 && !pen.is_null() {
            let _ = GdipDrawLine(gfx, pen, x1, y1, x2, y2);
            let _ = GdipDeletePen(pen);
        }
    }
}

unsafe fn draw_chevron(gfx: *mut GpGraphics, cx: f32, cy: f32, up: bool, color: u32, scale: f32) {
    unsafe {
        let dx = 3.8 * scale;
        let dy = (if up { -2.0 } else { 2.0 }) * scale;
        draw_line_seg(gfx, cx - dx, cy - dy * 0.5, cx, cy + dy, color, 1.6 * scale);
        draw_line_seg(gfx, cx, cy + dy, cx + dx, cy - dy * 0.5, color, 1.6 * scale);
    }
}

unsafe fn measure_text(
    gfx: *mut GpGraphics,
    text: &str,
    font: *mut GpFont,
    max_w: f32,
    fmt: *mut GpStringFormat,
) -> (f32, f32) {
    unsafe {
        let w = wide(text);
        let len = (w.len().saturating_sub(1)) as i32;
        let layout = RectF {
            X: 0.0,
            Y: 0.0,
            Width: max_w,
            Height: 2000.0,
        };
        let mut bbox: RectF = std::mem::zeroed();
        let _ = GdipMeasureString(
            gfx,
            w.as_ptr(),
            len,
            font,
            &layout,
            fmt,
            &mut bbox,
            null_mut(),
            null_mut(),
        );
        (bbox.Width, bbox.Height)
    }
}

unsafe fn measure_text_bounded(
    gfx: *mut GpGraphics,
    text: &str,
    font: *mut GpFont,
    max_w: f32,
    max_h: f32,
    fmt: *mut GpStringFormat,
) -> (f32, f32, i32, i32) {
    unsafe {
        let w = wide(text);
        let len = (w.len().saturating_sub(1)) as i32;
        let layout = RectF {
            X: 0.0,
            Y: 0.0,
            Width: max_w,
            Height: max_h,
        };
        let mut bbox: RectF = std::mem::zeroed();
        let mut fitted: i32 = 0;
        let mut lines: i32 = 0;
        let _ = GdipMeasureString(
            gfx,
            w.as_ptr(),
            len,
            font,
            &layout,
            fmt,
            &mut bbox,
            &mut fitted,
            &mut lines,
        );
        (bbox.Width, bbox.Height, fitted, lines)
    }
}

/// Fit multi-line text strictly within `max_h` (`fmt` using `STR_FLAG_LINE_LIMIT`),
/// appending clean `...` when truncated so partial bottom lines never slice characters.
unsafe fn fit_wrapped_summary(
    gfx: *mut GpGraphics,
    text: &str,
    font: *mut GpFont,
    max_w: f32,
    one_line_h: f32,
    two_line_h: f32,
    fmt: *mut GpStringFormat,
) -> (String, f32) {
    let box_h = two_line_h + 1.0;
    let total_u16: usize = text.chars().map(char::len_utf16).sum();
    let (_, measured_h, fitted, _) =
        unsafe { measure_text_bounded(gfx, text, font, max_w, box_h, fmt) };
    if (fitted as usize) >= total_u16 {
        return (text.to_string(), measured_h.clamp(one_line_h, two_line_h));
    }

    // Back off from fitted UTF-16 budget so `"..."` stays completely on line 2.
    let target_u16 = (fitted as usize).saturating_sub(3);
    let mut prefix = String::with_capacity(text.len());
    let mut used_u16 = 0usize;
    for ch in text.chars() {
        let cu = ch.len_utf16();
        if used_u16 + cu > target_u16 {
            break;
        }
        prefix.push(ch);
        used_u16 += cu;
    }

    while !prefix.is_empty() {
        let candidate = format!("{}...", prefix.trim_end());
        let cand_u16: usize = candidate.chars().map(char::len_utf16).sum();
        let (_, cand_h, cand_fit, _) =
            unsafe { measure_text_bounded(gfx, &candidate, font, max_w, box_h, fmt) };
        if (cand_fit as usize) >= cand_u16 {
            return (candidate, cand_h.clamp(one_line_h, two_line_h));
        }
        prefix.pop();
    }

    ("...".to_string(), one_line_h)
}

unsafe fn draw_text(
    gfx: *mut GpGraphics,
    text: &str,
    font: *mut GpFont,
    rect: RectF,
    fmt: *mut GpStringFormat,
    color: u32,
) {
    unsafe {
        let w = wide(text);
        let len = (w.len().saturating_sub(1)) as i32;
        let mut brush: *mut GpSolidFill = null_mut();
        if GdipCreateSolidFill(color, &mut brush) == 0 && !brush.is_null() {
            let _ = GdipDrawString(gfx, w.as_ptr(), len, font, &rect, fmt, brush as *const GpBrush);
            let _ = GdipDeleteBrush(brush as *mut GpBrush);
        }
    }
}

enum EditTarget {
    Note(String),
    StaleMinutes,
}

struct HudRuntime {
    hwnd: HWND,
    tip_hwnd: HWND,
    edit_hwnd: HWND,
    edit_brush: HBRUSH,
    edit_font: HFONT,
    edit_fg: u32,
    edit_bg: u32,
    orig_edit_proc: isize,
    edit_target: Option<EditTarget>,

    engine: ContextEngine,
    url: String,
    theme: String,
    expanded: bool,
    always_on_top: bool,
    status_filter: StatusFilter,
    source_filter: String,
    show_hidden: bool,
    show_prefs: bool,
    show_all_cards: bool,
    scroll_y: f32,
    max_scroll_y: f32,

    scale: f32,
    win_x: i32,
    win_y: i32,
    win_w: i32,
    win_h: i32,
    fonts: GdiFontSet,
    surface: Option<SurfaceBuffer>,
    tip_surface: Option<SurfaceBuffer>,

    hit_regions: Vec<HitRegion>,
    dot_hits: Vec<DotHit>,
    hover_id: u32,
    hover_dot_idx: Option<usize>,
    tracking_mouse: bool,

    pressing: bool,
    dragging: bool,
    dragging_opacity: bool,
    preview_opacity: Option<u8>,
    opacity_slider_rect: Option<(f32, f32, f32, f32)>,
    opacity_track: Option<(f32, f32)>,
    press_screen_x: i32,
    press_screen_y: i32,
    drag_orig_x: i32,
    drag_orig_y: i32,
    press_client_x: f32,
    press_client_y: f32,

    banner_msg: Option<String>,
    last_snapshot_ver: u64,
}

thread_local! {
    static ACTIVE_RUNTIME: RefCell<Option<*mut HudRuntime>> = const { RefCell::new(None) };
}

impl HudRuntime {
    fn active_opacity(&self, snap: &SnapshotPayload) -> u8 {
        self.preview_opacity.unwrap_or(snap.settings.opacity).clamp(45, 100)
    }

    fn pal(&self, opacity_pct: u8) -> WinPalette {
        let base = if self.theme == "dark" {
            WinPalette::dark()
        } else {
            WinPalette::light()
        };
        base.with_opacity(opacity_pct)
    }

    fn window_blend_alpha(opacity_pct: u8) -> u8 {
        let t = (opacity_pct.clamp(45, 100) as f32) / 100.0;
        (218.0 + 37.0 * t).round().clamp(218.0, 255.0) as u8
    }

    fn set_opacity_from_x(&mut self, mx: f32) {
        let Some((track_x, track_w)) = self.opacity_track else {
            return;
        };
        if track_w <= 1.0 {
            return;
        }
        let ratio = ((mx - track_x) / track_w).clamp(0.0, 1.0);
        let pct = (45.0 + ratio * 55.0).round().clamp(45.0, 100.0) as u8;
        if self.preview_opacity != Some(pct) {
            self.preview_opacity = Some(pct);
            unsafe { self.paint_and_present(false) };
        }
    }

    fn logical_island_size(&self, snap: &SnapshotPayload) -> (f32, f32) {
        let tr = UiStrings::for_lang(&snap.settings.language);
        let active_n = snap
            .sessions
            .iter()
            .filter(|s| !s.hidden && matches!(s.status, Status::Running | Status::Waiting | Status::Error))
            .count()
            .min(7);
        let txt = island_summary_text(snap, &tr);
        let dots_w = if active_n == 0 {
            22.0
        } else {
            (active_n as f32) * 19.0 + 10.0
        };
        let cjk_w: f32 = txt
            .chars()
            .map(|c| if c.is_ascii() { 6.9 } else { 12.4 })
            .sum();
        let txt_w = cjk_w + 20.0;
        let pill_w = (16.0 + dots_w + txt_w + 38.0).clamp(290.0, 420.0);
        (
            pill_w + SHADOW_PAD_X * 2.0,
            ISLAND_HEIGHT + SHADOW_PAD_TOP + SHADOW_PAD_BOTTOM,
        )
    }

    fn logical_size(&self, snap: &SnapshotPayload) -> (f32, f32) {
        if self.expanded {
            let extra = if self.show_prefs { PREFS_EXTRA_H } else { 0.0 };
            (
                PANEL_WIDTH + SHADOW_PAD_X * 2.0,
                PANEL_HEIGHT + extra + SHADOW_PAD_TOP + SHADOW_PAD_BOTTOM,
            )
        } else {
            self.logical_island_size(snap)
        }
    }

    fn filtered_sessions<'a>(&self, sessions: &'a [EnrichedSession]) -> Vec<&'a EnrichedSession> {
        sessions
            .iter()
            .filter(|s| {
                if !self.show_hidden && s.hidden {
                    return false;
                }
                if self.source_filter != "all" && s.source != self.source_filter {
                    return false;
                }
                match self.status_filter {
                    StatusFilter::All => true,
                    StatusFilter::Waiting => matches!(s.status, Status::Waiting | Status::Error),
                    StatusFilter::Running => s.status == Status::Running,
                    StatusFilter::Pinned => s.pinned,
                }
            })
            .collect()
    }

    unsafe fn ensure_surface(&mut self, phys_w: i32, phys_h: i32) {
        let recreate = self
            .surface
            .as_ref()
            .is_none_or(|s| s.phys_w != phys_w || s.phys_h != phys_h);
        if recreate {
            self.surface = unsafe { SurfaceBuffer::create(phys_w, phys_h) };
        }
    }

    unsafe fn sync_window_bounds(&mut self, snap: &SnapshotPayload, preserve_center: bool) {
        let (lw, lh) = self.logical_size(snap);
        let new_w = (lw * self.scale).round() as i32;
        let new_h = (lh * self.scale).round() as i32;

        if new_w != self.win_w || new_h != self.win_h {
            if preserve_center && self.win_w > 0 {
                let cx = self.win_x + self.win_w / 2;
                self.win_x = cx - new_w / 2;
            }
            let (wx, wy) = clamp_to_work_area(self.win_x, self.win_y, new_w, new_h);
            self.win_x = wx;
            self.win_y = wy;
            self.win_w = new_w;
            self.win_h = new_h;
            unsafe {
                if !self.hwnd.is_null() {
                    let _ = SetWindowPos(
                        self.hwnd,
                        if self.always_on_top { HWND_TOPMOST } else { HWND_NOTOPMOST },
                        self.win_x,
                        self.win_y,
                        self.win_w,
                        self.win_h,
                        SWP_NOACTIVATE,
                    );
                }
            }
        }
        unsafe { self.ensure_surface(self.win_w, self.win_h) };
    }

    unsafe fn paint_and_present(&mut self, preserve_center: bool) {
        let snap = self.engine.get_snapshot();
        self.last_snapshot_ver = self.engine.get_snapshot_version();
        unsafe { self.sync_window_bounds(&snap, preserve_center) };

        let Some(surf) = self.surface.as_ref() else {
            return;
        };
        let hdc = surf.hdc;
        let pw = surf.phys_w;
        let ph = surf.phys_h;

        self.hit_regions.clear();
        self.dot_hits.clear();
        self.opacity_slider_rect = None;
        self.opacity_track = None;

        unsafe {
            let mut gfx: *mut GpGraphics = null_mut();
            if GdipCreateFromHDC(hdc, &mut gfx) != 0 || gfx.is_null() {
                return;
            }
            let _ = GdipSetSmoothingMode(gfx, SMOOTHING_ANTI_ALIAS);
            let _ = GdipSetTextRenderingHint(gfx, TEXT_HINT_ANTI_ALIAS_GRID_FIT);
            let _ = GdipGraphicsClear(gfx, 0);

            if self.expanded {
                self.paint_expanded(gfx, &snap);
            } else {
                self.paint_collapsed(gfx, &snap);
            }
            let _ = GdipDeleteGraphics(gfx);

            if !self.hwnd.is_null() {
                let pt_dst = POINT {
                    x: self.win_x,
                    y: self.win_y,
                };
                let sz = SIZE { cx: pw, cy: ph };
                let pt_src = POINT { x: 0, y: 0 };
                let opacity = self.active_opacity(&snap);
                let blend = BLENDFUNCTION {
                    BlendOp: AC_SRC_OVER as u8,
                    BlendFlags: 0,
                    SourceConstantAlpha: Self::window_blend_alpha(opacity),
                    AlphaFormat: AC_SRC_ALPHA as u8,
                };
                let _ = UpdateLayeredWindow(
                    self.hwnd,
                    null_mut(),
                    &pt_dst,
                    &sz,
                    hdc,
                    &pt_src,
                    0,
                    &blend,
                    ULW_ALPHA,
                );
            }
        }

        if !self.hwnd.is_null() {
            if self.expanded {
                unsafe { self.hide_tooltip() };
            } else {
                unsafe { self.sync_tooltip() };
            }
        }
    }

    unsafe fn paint_collapsed(&mut self, gfx: *mut GpGraphics, snap: &SnapshotPayload) {
        let opacity = self.active_opacity(snap);
        let pal = self.pal(opacity);
        let tr = UiStrings::for_lang(&snap.settings.language);
        let sc = self.scale;
        let (lw, _) = self.logical_island_size(snap);
        let pill_w = (lw - SHADOW_PAD_X * 2.0) * sc;
        let pill_h = ISLAND_HEIGHT * sc;
        let px = SHADOW_PAD_X * sc;
        let py = SHADOW_PAD_TOP * sc;
        let radius = pill_h * 0.5;

        unsafe {
            draw_soft_shadow(
                gfx,
                px,
                py,
                pill_w,
                pill_h,
                radius,
                sc,
                pal.shadow_base,
                pal.shadow_alphas,
            );
            fill_round_rect(gfx, px, py, pill_w, pill_h, radius, pal.surface);
            draw_line_seg(gfx, px + radius, py + 1.0 * sc, px + pill_w - radius, py + 1.0 * sc, pal.card_specular, 1.0 * sc);
            stroke_round_rect(gfx, px, py, pill_w, pill_h, radius, pal.win_border, 1.0 * sc);
        }

        let mut active: Vec<&EnrichedSession> = snap
            .sessions
            .iter()
            .filter(|s| !s.hidden && matches!(s.status, Status::Running | Status::Waiting | Status::Error))
            .collect();
        active.sort_by(|a, b| {
            let prio = |st: Status| match st {
                Status::Running => 0,
                Status::Waiting => 1,
                Status::Error => 2,
                Status::Idle => 3,
            };
            prio(a.status)
                .cmp(&prio(b.status))
                .then_with(|| b.updated_at.total_cmp(&a.updated_at))
        });

        let cy = py + pill_h * 0.5;
        let mut dx = px + 16.0 * sc;
        unsafe {
            if active.is_empty() {
                fill_circle(gfx, dx + 5.0 * sc, cy, 4.8 * sc, pal.idle_dot);
                dx += 18.0 * sc;
            } else {
                let max_dots = 7;
                let overflow = active.len().saturating_sub(max_dots);
                for s in active.iter().take(max_dots) {
                    let (core, halo) = match s.status {
                        Status::Running => (pal.run, pal.run_halo),
                        Status::Waiting => (pal.wait, pal.wait_halo),
                        Status::Error => (pal.err, pal.err_halo),
                        Status::Idle => (pal.idle_dot, 0),
                    };
                    let dot_cx = dx + 7.0 * sc;
                    if halo != 0 {
                        fill_circle(gfx, dot_cx, cy, 7.6 * sc, halo);
                    }
                    fill_circle(gfx, dot_cx, cy, 4.7 * sc, core);
                    self.dot_hits.push(DotHit {
                        title: s.title.clone(),
                        source: s.source.clone(),
                        status: s.status,
                        cx: dot_cx,
                        cy,
                        pill_bottom: py + pill_h,
                    });
                    dx += 19.0 * sc;
                }
                if overflow > 0 {
                    draw_text(
                        gfx,
                        &format!("+{overflow}"),
                        self.fonts.small_bold,
                        RectF {
                            X: dx,
                            Y: py,
                            Width: 26.0 * sc,
                            Height: pill_h,
                        },
                        self.fonts.fmt_left_mid,
                        pal.muted,
                    );
                    dx += 22.0 * sc;
                }
            }

            let summary = island_summary_text(snap, &tr);
            let txt_col = if active.is_empty() { pal.muted } else { pal.text };
            draw_text(
                gfx,
                &summary,
                self.fonts.ui_bold,
                RectF {
                    X: dx + 4.0 * sc,
                    Y: py,
                    Width: px + pill_w - 38.0 * sc - dx,
                    Height: pill_h,
                },
                self.fonts.fmt_left_mid,
                txt_col,
            );

            // Right expand chevron circle
            let chev_cx = px + pill_w - 20.0 * sc;
            let chev_hovered = self.hover_id == 1;
            fill_circle(
                gfx,
                chev_cx,
                cy,
                11.0 * sc,
                if chev_hovered { pal.control_hover } else { pal.control },
            );
            draw_chevron(gfx, chev_cx, cy, false, pal.muted, sc);
        }

        self.hit_regions.push(HitRegion {
            id: 1,
            rect: (px, py, px + pill_w, py + pill_h),
            action: HitAction::ToggleExpand(true),
            cursor_hand: true,
        });
    }

    unsafe fn paint_expanded(&mut self, gfx: *mut GpGraphics, snap: &SnapshotPayload) {
        let opacity = self.active_opacity(snap);
        let pal = self.pal(opacity);
        let tr = UiStrings::for_lang(&snap.settings.language);
        let sc = self.scale;
        let extra_h = if self.show_prefs { PREFS_EXTRA_H } else { 0.0 };
        let pw = PANEL_WIDTH * sc;
        let ph = (PANEL_HEIGHT + extra_h) * sc;
        let px = SHADOW_PAD_X * sc;
        let py = SHADOW_PAD_TOP * sc;
        let win_r = 16.0 * sc;

        unsafe {
            draw_soft_shadow(
                gfx,
                px,
                py,
                pw,
                ph,
                win_r,
                sc,
                pal.shadow_base,
                pal.shadow_alphas,
            );
            let hdr_h = 42.0 * sc;
            let ftr_h = 30.0 * sc;
            let ftr_y = py + ph - ftr_h;
            fill_round_rect_corners(gfx, px, py, pw, hdr_h, win_r, win_r, 0.0, 0.0, pal.surface);
            fill_rect(gfx, px, py + hdr_h, pw, (ftr_y - (py + hdr_h)).max(1.0), pal.panel);
            fill_round_rect_corners(gfx, px, ftr_y, pw, ftr_h, 0.0, 0.0, win_r, win_r, pal.surface);

            draw_line_seg(gfx, px, py + hdr_h, px + pw, py + hdr_h, pal.divider, 1.0 * sc);
            draw_line_seg(gfx, px, ftr_y, px + pw, ftr_y, pal.divider, 1.0 * sc);
        }

        let mut next_id: u32 = 10;
        fn push_hit(
            hit_regions: &mut Vec<HitRegion>,
            next_id: &mut u32,
            rect: (f32, f32, f32, f32),
            action: HitAction,
            cursor_hand: bool,
        ) -> u32 {
            *next_id += 1;
            let id = *next_id;
            hit_regions.push(HitRegion {
                id,
                rect,
                action,
                cursor_hand,
            });
            id
        }

        // Header status counters & collapse chevron
        let hy = py + 21.0 * sc;
        let mut hx = px + 16.0 * sc;
        unsafe {
            fill_circle(
                gfx,
                hx + 4.0 * sc,
                hy,
                4.5 * sc,
                if snap.counts.running > 0 { pal.run } else { pal.idle_dot },
            );
            hx += 13.0 * sc;
            let run_txt = format!("{} {}", tr.run_prefix, snap.counts.running);
            let (rw, _) = measure_text(gfx, &run_txt, self.fonts.ui_bold, 120.0 * sc, self.fonts.fmt_left_mid);
            draw_text(
                gfx,
                &run_txt,
                self.fonts.ui_bold,
                RectF { X: hx, Y: py, Width: rw + 6.0 * sc, Height: 42.0 * sc },
                self.fonts.fmt_left_mid,
                if snap.counts.running > 0 { pal.run_fg } else { pal.dim },
            );
            hx += rw + 14.0 * sc;

            fill_circle(
                gfx,
                hx + 4.0 * sc,
                hy,
                4.5 * sc,
                if snap.counts.waiting > 0 { pal.wait } else { pal.idle_dot },
            );
            hx += 13.0 * sc;
            let wait_txt = format!("{} {}", tr.wait_prefix, snap.counts.waiting);
            let (ww, _) = measure_text(gfx, &wait_txt, self.fonts.ui_bold, 120.0 * sc, self.fonts.fmt_left_mid);
            draw_text(
                gfx,
                &wait_txt,
                self.fonts.ui_bold,
                RectF { X: hx, Y: py, Width: ww + 6.0 * sc, Height: 42.0 * sc },
                self.fonts.fmt_left_mid,
                if snap.counts.waiting > 0 { pal.wait_fg } else { pal.dim },
            );
            hx += ww + 12.0 * sc;

            if snap.counts.error > 0 {
                fill_circle(gfx, hx + 4.0 * sc, hy, 4.5 * sc, pal.err);
                hx += 13.0 * sc;
                let err_txt = format!("{} {}", tr.err_prefix, snap.counts.error);
                let (ew, _) = measure_text(gfx, &err_txt, self.fonts.ui_bold, 120.0 * sc, self.fonts.fmt_left_mid);
                draw_text(
                    gfx,
                    &err_txt,
                    self.fonts.ui_bold,
                    RectF { X: hx, Y: py, Width: ew + 6.0 * sc, Height: 42.0 * sc },
                    self.fonts.fmt_left_mid,
                    pal.err_fg,
                );
                hx += ew + 12.0 * sc;
            }

            let focus_title = snap
                .sessions
                .iter()
                .find(|s| !s.hidden && matches!(s.status, Status::Error | Status::Waiting | Status::Running))
                .map(|s| truncate_chars(&s.title, 34))
                .unwrap_or_else(|| tr.all_clear.to_string());
            draw_text(
                gfx,
                &format!("·   {focus_title}"),
                self.fonts.ui,
                RectF {
                    X: hx,
                    Y: py,
                    Width: px + pw - 48.0 * sc - hx,
                    Height: 42.0 * sc,
                },
                self.fonts.fmt_left_mid,
                pal.text,
            );

            let col_cx = px + pw - 22.0 * sc;
            let col_rect = (col_cx - 14.0 * sc, hy - 14.0 * sc, col_cx + 14.0 * sc, hy + 14.0 * sc);
            let col_id = push_hit(&mut self.hit_regions, &mut next_id, col_rect, HitAction::ToggleExpand(false), true);
            fill_circle(
                gfx,
                col_cx,
                hy,
                11.0 * sc,
                if self.hover_id == col_id { pal.control_hover } else { pal.control },
            );
            draw_chevron(gfx, col_cx, hy, true, pal.muted, sc);
        }

        // Toolbar row
        let tb_y = py + 50.0 * sc;
        let tb_h = 28.0 * sc;
        let body_l = px + 14.0 * sc;
        let body_r = px + pw - 14.0 * sc;

        unsafe {
            let tab_defs = [
                (StatusFilter::All, tr.tab_all),
                (StatusFilter::Waiting, tr.tab_wait),
                (StatusFilter::Running, tr.tab_run),
                (StatusFilter::Pinned, tr.tab_pin),
            ];
            let tabs: Vec<(StatusFilter, &str, f32)> = tab_defs
                .iter()
                .map(|&(tab, lbl)| {
                    let mw = measure_text(gfx, lbl, self.fonts.small_bold, 90.0 * sc, self.fonts.fmt_left_mid).0;
                    (tab, lbl, (mw + 18.0 * sc).max(40.0 * sc))
                })
                .collect();
            let seg_w = tabs.iter().map(|t| t.2).sum::<f32>() + 6.0 * sc;
            fill_round_rect(gfx, body_l, tb_y, seg_w, tb_h, 14.0 * sc, pal.segment_bg);

            let mut tx = body_l + 3.0 * sc;
            for (tab, lbl, tw) in tabs {
                let active = self.status_filter == tab;
                let tab_rect = (tx, tb_y + 2.0 * sc, tx + tw, tb_y + tb_h - 2.0 * sc);
                let tid = push_hit(&mut self.hit_regions, &mut next_id, tab_rect, HitAction::SetFilter(tab), true);
                if active {
                    fill_round_rect(gfx, tx, tb_y + 3.0 * sc, tw, tb_h - 6.0 * sc, 11.0 * sc, pal.segment_active);
                    stroke_round_rect(gfx, tx, tb_y + 3.0 * sc, tw, tb_h - 6.0 * sc, 11.0 * sc, pal.divider, 0.8 * sc);
                } else if self.hover_id == tid {
                    fill_round_rect(gfx, tx, tb_y + 3.0 * sc, tw, tb_h - 6.0 * sc, 11.0 * sc, pal.control_hover);
                }
                draw_text(
                    gfx,
                    lbl,
                    if active { self.fonts.small_bold } else { self.fonts.small },
                    RectF { X: tx, Y: tb_y, Width: tw, Height: tb_h },
                    self.fonts.fmt_center,
                    if active { pal.text } else { pal.muted },
                );
                tx += tw;
            }

            // Right utility pill buttons: Prefs, +Repo, Ack All
            let mut rx = body_r;
            let ack_active = snap.counts.waiting > 0;
            let btn_w = |lbl: &str, min_w: f32| -> f32 {
                (measure_text(gfx, lbl, self.fonts.small_bold, 120.0 * sc, self.fonts.fmt_left_mid).0 + 20.0 * sc)
                    .max(min_w * sc)
            };
            let right_btns = [
                (tr.prefs, btn_w(tr.prefs, 50.0), HitAction::TogglePrefs, self.show_prefs, false),
                (tr.add_repo, btn_w(tr.add_repo, 54.0), HitAction::PickRepo, false, false),
                (tr.ack_all, btn_w(tr.ack_all, 62.0), HitAction::AckAll, false, ack_active),
            ];
            for (lbl, bw, act, is_on, is_wait_tint) in right_btns {
                let bx = rx - bw;
                let brect = (bx, tb_y, rx, tb_y + tb_h);
                let bid = push_hit(&mut self.hit_regions, &mut next_id, brect, act, true);
                let hovered = self.hover_id == bid;
                let (bg, brd, fg) = if is_on || is_wait_tint {
                    (
                        if hovered { pal.wait_bg_hover } else { pal.wait_bg },
                        pal.wait_border,
                        pal.wait_fg,
                    )
                } else {
                    (
                        if hovered { pal.control_hover } else { pal.control },
                        pal.control_border,
                        pal.text_sec,
                    )
                };
                fill_round_rect(gfx, bx, tb_y, bw, tb_h, 14.0 * sc, bg);
                stroke_round_rect(gfx, bx, tb_y, bw, tb_h, 14.0 * sc, brd, 1.0 * sc);
                draw_text(
                    gfx,
                    lbl,
                    self.fonts.small_bold,
                    RectF { X: bx, Y: tb_y, Width: bw, Height: tb_h },
                    self.fonts.fmt_center,
                    fg,
                );
                rx = bx - 7.0 * sc;
            }
        }

        // Collapsible Prefs drawer
        let mut cards_top = tb_y + tb_h + 10.0 * sc;
        if self.show_prefs {
            let p_h = (PREFS_EXTRA_H - 8.0) * sc;
            let p_w = body_r - body_l;
            unsafe {
                fill_round_rect(gfx, body_l, cards_top, p_w, p_h, 10.0 * sc, pal.card);
                stroke_round_rect(gfx, body_l, cards_top, p_w, p_h, 10.0 * sc, pal.card_border, 1.0 * sc);

                let row1_y = cards_top + 6.0 * sc;
                let stale_lbl_w = measure_text(gfx, tr.stale_label, self.fonts.small, 110.0 * sc, self.fonts.fmt_left_mid).0 + 4.0 * sc;
                draw_text(
                    gfx,
                    tr.stale_label,
                    self.fonts.small,
                    RectF { X: body_l + 10.0 * sc, Y: row1_y, Width: stale_lbl_w, Height: 20.0 * sc },
                    self.fonts.fmt_left_mid,
                    pal.text_sec,
                );
                let sx = body_l + 10.0 * sc + stale_lbl_w + 4.0 * sc;
                let sw = 36.0 * sc;
                let sh = 20.0 * sc;
                let stale_rect = (sx, row1_y, sx + sw, row1_y + sh);
                push_hit(
                    &mut self.hit_regions,
                    &mut next_id,
                    stale_rect,
                    HitAction::SaveStaleRect(sx, row1_y, sw, sh, snap.settings.stale_minutes),
                    true,
                );
                fill_round_rect(gfx, sx, row1_y, sw, sh, 6.0 * sc, pal.input_bg);
                stroke_round_rect(gfx, sx, row1_y, sw, sh, 6.0 * sc, pal.card_border, 1.0 * sc);
                draw_text(
                    gfx,
                    &snap.settings.stale_minutes.to_string(),
                    self.fonts.small_bold,
                    RectF { X: sx, Y: row1_y, Width: sw, Height: sh },
                    self.fonts.fmt_center,
                    pal.text,
                );

                let toggles = [
                    (tr.sound_label, snap.settings.sound, HitAction::ToggleSound),
                    (tr.alerts_label, snap.settings.toast, HitAction::ToggleToast),
                    (tr.subagents_label, snap.settings.show_subagents, HitAction::ToggleSubagents),
                    (tr.hidden_label, self.show_hidden, HitAction::ToggleShowHidden),
                ];
                let mut cx = sx + sw + 16.0 * sc;
                for (lbl, on, act) in toggles {
                    let lbl_w = measure_text(gfx, lbl, self.fonts.small, 110.0 * sc, self.fonts.fmt_left_mid).0;
                    let cw = 22.0 * sc + lbl_w + 6.0 * sc;
                    push_hit(&mut self.hit_regions, &mut next_id, (cx, row1_y, cx + cw, row1_y + 20.0 * sc), act, true);
                    let bx = cx;
                    let by = row1_y + 3.0 * sc;
                    fill_round_rect(
                        gfx,
                        bx,
                        by,
                        14.0 * sc,
                        14.0 * sc,
                        4.0 * sc,
                        if on { pal.wait } else { pal.input_bg },
                    );
                    stroke_round_rect(
                        gfx,
                        bx,
                        by,
                        14.0 * sc,
                        14.0 * sc,
                        4.0 * sc,
                        if on { pal.wait } else { pal.control_border },
                        1.0 * sc,
                    );
                    if on {
                        draw_line_seg(gfx, bx + 3.5 * sc, by + 7.2 * sc, bx + 6.0 * sc, by + 9.8 * sc, rgb(255, 255, 255), 1.6 * sc);
                        draw_line_seg(gfx, bx + 6.0 * sc, by + 9.8 * sc, bx + 10.6 * sc, by + 4.4 * sc, rgb(255, 255, 255), 1.6 * sc);
                    }
                    draw_text(
                        gfx,
                        lbl,
                        self.fonts.small,
                        RectF { X: bx + 18.0 * sc, Y: row1_y, Width: cw - 18.0 * sc, Height: 20.0 * sc },
                        self.fonts.fmt_left_mid,
                        pal.text_sec,
                    );
                    cx += cw + 10.0 * sc;
                }

                // Row 2: Custom Glass Opacity Slider + Language Toggle (EN | 简中)
                let row2_y = cards_top + 31.0 * sc;
                let op_lbl_w = measure_text(gfx, tr.opacity_label, self.fonts.small, 100.0 * sc, self.fonts.fmt_left_mid).0 + 4.0 * sc;
                let ox = body_l + 10.0 * sc;
                draw_text(
                    gfx,
                    tr.opacity_label,
                    self.fonts.small,
                    RectF { X: ox, Y: row2_y, Width: op_lbl_w, Height: 22.0 * sc },
                    self.fonts.fmt_left_mid,
                    pal.text_sec,
                );
                let minus_x = ox + op_lbl_w + 4.0 * sc;
                let btn_sz = 20.0 * sc;
                let minus_id = push_hit(&mut self.hit_regions, &mut next_id, (minus_x, row2_y + 1.0 * sc, minus_x + btn_sz, row2_y + 21.0 * sc), HitAction::StepOpacity(-5), true);
                fill_round_rect(gfx, minus_x, row2_y + 1.0 * sc, btn_sz, btn_sz, 6.0 * sc, if self.hover_id == minus_id { pal.control_hover } else { pal.control });
                stroke_round_rect(gfx, minus_x, row2_y + 1.0 * sc, btn_sz, btn_sz, 6.0 * sc, pal.control_border, 0.8 * sc);
                draw_text(gfx, "-", self.fonts.small_bold, RectF { X: minus_x, Y: row2_y + 1.0 * sc, Width: btn_sz, Height: btn_sz }, self.fonts.fmt_center, pal.text_sec);

                let track_x = minus_x + btn_sz + 8.0 * sc;
                let track_w = 136.0 * sc;
                let track_y = row2_y + 8.0 * sc;
                let track_h = 6.0 * sc;
                let ratio = ((opacity as f32 - 45.0) / 55.0).clamp(0.0, 1.0);
                let fill_w = (track_w * ratio).max(track_h);
                self.opacity_slider_rect = Some((track_x - 6.0 * sc, row2_y, track_x + track_w + 6.0 * sc, row2_y + 22.0 * sc));
                self.opacity_track = Some((track_x, track_w));
                push_hit(&mut self.hit_regions, &mut next_id, (track_x - 4.0 * sc, row2_y, track_x + track_w + 4.0 * sc, row2_y + 22.0 * sc), HitAction::OpacityTrack, true);
                fill_round_rect(gfx, track_x, track_y, track_w, track_h, 3.0 * sc, pal.segment_bg);
                fill_round_rect(gfx, track_x, track_y, fill_w, track_h, 3.0 * sc, pal.wait);
                let knob_cx = track_x + track_w * ratio;
                fill_circle(gfx, knob_cx, row2_y + 11.0 * sc, 6.2 * sc, pal.wait);
                fill_circle(gfx, knob_cx, row2_y + 11.0 * sc, 3.2 * sc, rgb(255, 255, 255));

                let plus_x = track_x + track_w + 8.0 * sc;
                let plus_id = push_hit(&mut self.hit_regions, &mut next_id, (plus_x, row2_y + 1.0 * sc, plus_x + btn_sz, row2_y + 21.0 * sc), HitAction::StepOpacity(5), true);
                fill_round_rect(gfx, plus_x, row2_y + 1.0 * sc, btn_sz, btn_sz, 6.0 * sc, if self.hover_id == plus_id { pal.control_hover } else { pal.control });
                stroke_round_rect(gfx, plus_x, row2_y + 1.0 * sc, btn_sz, btn_sz, 6.0 * sc, pal.control_border, 0.8 * sc);
                draw_text(gfx, "+", self.fonts.small_bold, RectF { X: plus_x, Y: row2_y + 1.0 * sc, Width: btn_sz, Height: btn_sz }, self.fonts.fmt_center, pal.text_sec);

                let op_pct_txt = format!("{opacity}%");
                draw_text(gfx, &op_pct_txt, self.fonts.small_bold, RectF { X: plus_x + btn_sz + 6.0 * sc, Y: row2_y, Width: 40.0 * sc, Height: 22.0 * sc }, self.fonts.fmt_left_mid, pal.text);

                // Right half of Row 2: Language Switcher (EN | 简体中文)
                let lang_seg_w = 114.0 * sc;
                let lang_seg_x = body_r - 10.0 * sc - lang_seg_w;
                let lang_lbl_w = measure_text(gfx, tr.language_label, self.fonts.small, 90.0 * sc, self.fonts.fmt_left_mid).0 + 6.0 * sc;
                draw_text(
                    gfx,
                    tr.language_label,
                    self.fonts.small,
                    RectF { X: lang_seg_x - lang_lbl_w - 4.0 * sc, Y: row2_y, Width: lang_lbl_w, Height: 22.0 * sc },
                    self.fonts.fmt_right_mid,
                    pal.text_sec,
                );
                fill_round_rect(gfx, lang_seg_x, row2_y + 1.0 * sc, lang_seg_w, 20.0 * sc, 10.0 * sc, pal.segment_bg);
                let langs = [("en", "EN", 46.0 * sc), ("zh-CN", "简体中文", 62.0 * sc)];
                let mut ltx = lang_seg_x + 3.0 * sc;
                for (code, lbl, lw) in langs {
                    let active = snap.settings.language == code;
                    let lid = push_hit(&mut self.hit_regions, &mut next_id, (ltx, row2_y + 2.0 * sc, ltx + lw, row2_y + 20.0 * sc), HitAction::SetLanguage(code), true);
                    if active {
                        fill_round_rect(gfx, ltx, row2_y + 3.0 * sc, lw, 16.0 * sc, 8.0 * sc, pal.wait_bg);
                        stroke_round_rect(gfx, ltx, row2_y + 3.0 * sc, lw, 16.0 * sc, 8.0 * sc, pal.wait_border, 0.8 * sc);
                    } else if self.hover_id == lid {
                        fill_round_rect(gfx, ltx, row2_y + 3.0 * sc, lw, 16.0 * sc, 8.0 * sc, pal.control_hover);
                    }
                    draw_text(
                        gfx,
                        lbl,
                        if active { self.fonts.micro_bold } else { self.fonts.micro },
                        RectF { X: ltx, Y: row2_y + 1.0 * sc, Width: lw, Height: 20.0 * sc },
                        self.fonts.fmt_center,
                        if active { pal.wait_fg } else { pal.muted },
                    );
                    ltx += lw;
                }

                // Row 3: Repo chips
                let row3_y = cards_top + 57.0 * sc;
                let mut rx = body_l + 10.0 * sc;
                if snap.watched_repos.is_empty() {
                    draw_text(
                        gfx,
                        tr.no_repos_hint,
                        self.fonts.micro,
                        RectF { X: rx, Y: row3_y, Width: p_w - 20.0 * sc, Height: 18.0 * sc },
                        self.fonts.fmt_left_mid,
                        pal.dim,
                    );
                } else {
                    let rep_lbl_w = measure_text(gfx, tr.repos_prefix, self.fonts.micro, 64.0 * sc, self.fonts.fmt_left_mid).0 + 4.0 * sc;
                    draw_text(
                        gfx,
                        tr.repos_prefix,
                        self.fonts.micro,
                        RectF { X: rx, Y: row3_y, Width: rep_lbl_w, Height: 18.0 * sc },
                        self.fonts.fmt_left_mid,
                        pal.dim,
                    );
                    rx += rep_lbl_w + 4.0 * sc;
                    for rp in &snap.watched_repos {
                        let name = Path::new(rp)
                            .file_name()
                            .and_then(|n| n.to_str())
                            .unwrap_or(rp);
                        let chip_txt = format!("{}  ×", truncate_chars(name, 16));
                        let (tw, _) = measure_text(gfx, &chip_txt, self.fonts.micro, 160.0 * sc, self.fonts.fmt_left_mid);
                        let cw = tw + 12.0 * sc;
                        if rx + cw > body_r - 8.0 * sc {
                            break;
                        }
                        push_hit(
                            &mut self.hit_regions,
                            &mut next_id,
                            (rx, row3_y, rx + cw, row3_y + 18.0 * sc),
                            HitAction::RemoveRepo(rp.clone()),
                            true,
                        );
                        fill_round_rect(gfx, rx, row3_y, cw, 18.0 * sc, 9.0 * sc, pal.control);
                        stroke_round_rect(gfx, rx, row3_y, cw, 18.0 * sc, 9.0 * sc, pal.control_border, 0.8 * sc);
                        draw_text(
                            gfx,
                            &chip_txt,
                            self.fonts.micro,
                            RectF { X: rx, Y: row3_y, Width: cw, Height: 18.0 * sc },
                            self.fonts.fmt_center,
                            pal.text_sec,
                        );
                        rx += cw + 5.0 * sc;
                    }
                }
            }
            cards_top += p_h + 8.0 * sc;
        }

        // Two-column clipped Cards viewport
        let ftr_y = py + ph - 30.0 * sc;
        let vp_x = body_l;
        let vp_y = cards_top;
        let vp_w = body_r - body_l;
        let vp_h = (ftr_y - 8.0 * sc - vp_y).max(40.0);

        let all_filtered: Vec<EnrichedSession> = self
            .filtered_sessions(&snap.sessions)
            .into_iter()
            .cloned()
            .collect();
        let cap = if self.show_all_cards {
            all_filtered.len()
        } else {
            MAX_CARDS_DEFAULT.min(all_filtered.len())
        };
        let overflow = all_filtered.len().saturating_sub(cap);
        let visible = &all_filtered[..cap];

        unsafe {
            let _ = GdipSetClipRect(gfx, vp_x, vp_y, vp_w, vp_h, COMBINE_MODE_REPLACE);
            if visible.is_empty() {
                self.max_scroll_y = 0.0;
                self.scroll_y = 0.0;
                draw_text(
                    gfx,
                    tr.empty_cards,
                    self.fonts.ui,
                    RectF { X: vp_x, Y: vp_y + 40.0 * sc, Width: vp_w, Height: 40.0 * sc },
                    self.fonts.fmt_center,
                    pal.muted,
                );
            } else {
                let col_gap = 14.0 * sc;
                let card_gap = 10.0 * sc;
                let col_w = ((vp_w - col_gap) * 0.5).floor();
                let sum_max_w = (col_w - 46.0 * sc).max(60.0 * sc);
                let one_line_h = measure_text(gfx, "A中", self.fonts.small, sum_max_w, self.fonts.fmt_left_top_wrap)
                    .1
                    .max(16.0 * sc);
                let two_line_h = measure_text(gfx, "A中\nA中", self.fonts.small, sum_max_w, self.fonts.fmt_left_top_wrap)
                    .1
                    .max(one_line_h * 1.9);
                let mut left_y: f32 = 0.0;
                let mut right_y: f32 = 0.0;

                struct CardPlacement<'a> {
                    session: &'a EnrichedSession,
                    x: f32,
                    y_offset: f32,
                    h: f32,
                    sum_h: f32,
                    summary: String,
                }
                let mut placements: Vec<CardPlacement<'_>> = Vec::with_capacity(visible.len());

                for s in visible {
                    let has_note = !s.note.is_empty() || matches!(&self.edit_target, Some(EditTarget::Note(id)) if id == &s.id);
                    let prog = if s.progress.is_empty() { "-" } else { &s.progress };
                    let (summary, sum_h) = fit_wrapped_summary(
                        gfx,
                        prog,
                        self.fonts.small,
                        sum_max_w,
                        one_line_h,
                        two_line_h,
                        self.fonts.fmt_left_top_wrap,
                    );
                    let note_h = if has_note { 30.0 * sc } else { 0.0 };
                    let card_h = 72.0 * sc + sum_h + note_h;

                    if left_y <= right_y {
                        placements.push(CardPlacement {
                            session: s,
                            x: vp_x,
                            y_offset: left_y,
                            h: card_h,
                            sum_h,
                            summary,
                        });
                        left_y += card_h + card_gap;
                    } else {
                        placements.push(CardPlacement {
                            session: s,
                            x: vp_x + col_w + col_gap,
                            y_offset: right_y,
                            h: card_h,
                            sum_h,
                            summary,
                        });
                        right_y += card_h + card_gap;
                    }
                }

                let max_col_y = left_y.max(right_y);
                let cards_bottom = if max_col_y > card_gap { max_col_y - card_gap } else { max_col_y };
                let mut total_h = cards_bottom.max(0.0);
                if overflow > 0 {
                    total_h += 38.0 * sc;
                }
                self.max_scroll_y = (total_h - vp_h).max(0.0);
                self.scroll_y = self.scroll_y.clamp(0.0, self.max_scroll_y);

                for cp in placements {
                    let cy = vp_y + cp.y_offset - self.scroll_y;
                    if cy + cp.h < vp_y - 4.0 || cy > vp_y + vp_h + 4.0 {
                        continue;
                    }
                    self.paint_card(
                        gfx,
                        cp.session,
                        &cp.summary,
                        cp.x,
                        cy,
                        col_w,
                        cp.h,
                        cp.sum_h,
                        snap.server_time,
                        snap.settings.stale_minutes,
                        opacity,
                        &tr,
                        vp_y,
                        vp_y + vp_h,
                        &mut next_id,
                    );
                }

                if overflow > 0 {
                    let more_txt = tr.format_show_more(overflow);
                    let bw = (measure_text(gfx, &more_txt, self.fonts.small_bold, 240.0 * sc, self.fonts.fmt_left_mid).0 + 26.0 * sc).max(148.0 * sc);
                    let bh = 26.0 * sc;
                    let bx = vp_x + (vp_w - bw) * 0.5;
                    let by = vp_y + cards_bottom + 8.0 * sc - self.scroll_y;
                    if by + bh >= vp_y && by <= vp_y + vp_h {
                        let bid = push_hit(&mut self.hit_regions, &mut next_id, (bx, by, bx + bw, by + bh), HitAction::ShowAllCards, true);
                        fill_round_rect(
                            gfx,
                            bx,
                            by,
                            bw,
                            bh,
                            13.0 * sc,
                            if self.hover_id == bid { pal.control_hover } else { pal.control },
                        );
                        stroke_round_rect(gfx, bx, by, bw, bh, 13.0 * sc, pal.control_border, 1.0 * sc);
                        draw_text(
                            gfx,
                            &more_txt,
                            self.fonts.small_bold,
                            RectF { X: bx, Y: by, Width: bw, Height: bh },
                            self.fonts.fmt_center,
                            pal.text_sec,
                        );
                    }
                }
            }
            let _ = GdipResetClip(gfx);

            // Sleek scrollbar indicator drawn in the right gutter outside card clipping
            if self.max_scroll_y > 1.0 {
                let total_h = vp_h + self.max_scroll_y;
                let ratio = (vp_h / total_h).clamp(0.16, 0.9);
                let thumb_h = vp_h * ratio;
                let thumb_y = vp_y + (self.scroll_y / self.max_scroll_y) * (vp_h - thumb_h);
                let track_x = vp_x + vp_w + 4.5 * sc;
                fill_round_rect(gfx, track_x, vp_y, 3.5 * sc, vp_h, 1.75 * sc, pal.control);
                fill_round_rect(gfx, track_x, thumb_y, 3.5 * sc, thumb_h, 1.75 * sc, pal.dim);
            }
        }

        // Footer bar (left side stays clean unless showing an active status banner)
        unsafe {
            if let Some(banner) = self.banner_msg.as_deref() {
                draw_text(
                    gfx,
                    banner,
                    self.fonts.small,
                    RectF { X: body_l, Y: ftr_y, Width: 260.0 * sc, Height: 30.0 * sc },
                    self.fonts.fmt_left_mid,
                    pal.wait_fg,
                );
            }

            let theme_lbl = if self.theme == "light" { tr.dark_lbl } else { tr.light_lbl };
            let src_lbl = if self.source_filter == "all" {
                format!("{} {}", tr.source_prefix, tr.source_all)
            } else {
                format!("{} {}", tr.source_prefix, source_brand(&self.source_filter).label)
            };
            let links = [
                (tr.quit_lbl, HitAction::Quit, false),
                (tr.web_lbl, HitAction::OpenWeb, false),
                (theme_lbl, HitAction::ToggleTheme, false),
                (&src_lbl, HitAction::CycleSource, true),
            ];
            let mut fx = body_r;
            for (lbl, act, is_bold) in links {
                let font = if is_bold { self.fonts.small_bold } else { self.fonts.small };
                let (tw, _) = measure_text(gfx, lbl, font, 160.0 * sc, self.fonts.fmt_left_mid);
                let lw = tw + 10.0 * sc;
                let lx = fx - lw;
                let lid = push_hit(&mut self.hit_regions, &mut next_id, (lx, ftr_y, fx, ftr_y + 30.0 * sc), act, true);
                let col = if self.hover_id == lid {
                    pal.text
                } else if is_bold {
                    pal.text_sec
                } else {
                    pal.muted
                };
                draw_text(
                    gfx,
                    lbl,
                    font,
                    RectF { X: lx, Y: ftr_y, Width: lw, Height: 30.0 * sc },
                    self.fonts.fmt_center,
                    col,
                );
                fx = lx - 4.0 * sc;
            }

            // Re-stroke outer crisp window border above clipped layers
            let border_col = if snap.counts.error > 0 { pal.err } else { pal.win_border };
            stroke_round_rect(gfx, px, py, pw, ph, win_r, border_col, 1.0 * sc);
        }
    }

    #[allow(clippy::too_many_arguments)]
    unsafe fn paint_card(
        &mut self,
        gfx: *mut GpGraphics,
        s: &EnrichedSession,
        summary_text: &str,
        x: f32,
        y: f32,
        w: f32,
        h: f32,
        sum_h: f32,
        server_time: f64,
        stale_min: i64,
        opacity: u8,
        tr: &UiStrings,
        clip_top: f32,
        clip_bot: f32,
        next_id: &mut u32,
    ) {
        let pal = self.pal(opacity);
        let sc = self.scale;
        let card_r = 12.0 * sc;

        *next_id += 1;
        let card_hid = *next_id;
        let clamped_top = y.max(clip_top);
        let clamped_bot = (y + h).min(clip_bot);
        let card_hovered = self.hover_id == card_hid;

        let border_col = if s.status == Status::Error {
            pal.err
        } else if card_hovered {
            pal.card_border_hover
        } else {
            pal.card_border
        };

        unsafe {
            fill_round_rect(gfx, x, y + 1.5 * sc, w, h, card_r, pal.card_shadow);
            fill_round_rect(gfx, x, y, w, h, card_r, pal.card);
            draw_line_seg(gfx, x + card_r, y + 1.0 * sc, x + w - card_r, y + 1.0 * sc, pal.card_specular, 1.0 * sc);
            stroke_round_rect(gfx, x, y, w, h, card_r, border_col, 1.0 * sc);

            // Row 1: Halo Dot + Title (+ Age inline for Waiting) + Right Ack button / Age
            let r1_cy = y + 20.0 * sc;
            let dot_cx = x + 19.0 * sc;
            let (core, halo) = match s.status {
                Status::Running => (pal.run, pal.run_halo),
                Status::Waiting => (pal.wait, pal.wait_halo),
                Status::Error => (pal.err, pal.err_halo),
                Status::Idle => (pal.idle_dot, 0),
            };
            if halo != 0 {
                fill_circle(gfx, dot_cx, r1_cy, 6.8 * sc, halo);
            }
            fill_circle(gfx, dot_cx, r1_cy, 4.1 * sc, core);

            let content_x = x + 32.0 * sc;
            let right_lim = x + w - 12.0 * sc;
            let age_txt = tr.format_age(s.updated_at, server_time);

            if s.status == Status::Waiting {
                let ack_w = (measure_text(gfx, tr.ack, self.fonts.small_bold, 80.0 * sc, self.fonts.fmt_left_mid).0 + 18.0 * sc)
                    .max(40.0 * sc);
                let ack_h = 22.0 * sc;
                let ack_x = right_lim - ack_w;
                let ack_y = y + 9.0 * sc;
                let ack_rect = (
                    ack_x,
                    ack_y.max(clip_top),
                    right_lim,
                    (ack_y + ack_h).min(clip_bot),
                );
                *next_id += 1;
                let ack_id = *next_id;
                let ack_hov = self.hover_id == ack_id;
                fill_round_rect(
                    gfx,
                    ack_x,
                    ack_y,
                    ack_w,
                    ack_h,
                    8.0 * sc,
                    if ack_hov { pal.wait_bg_hover } else { pal.wait_bg },
                );
                stroke_round_rect(gfx, ack_x, ack_y, ack_w, ack_h, 8.0 * sc, pal.wait_border, 1.0 * sc);
                draw_text(
                    gfx,
                    tr.ack,
                    self.fonts.small_bold,
                    RectF { X: ack_x, Y: ack_y, Width: ack_w, Height: ack_h },
                    self.fonts.fmt_center,
                    pal.wait_fg,
                );
                if ack_rect.3 > ack_rect.1 {
                    self.hit_regions.push(HitRegion {
                        id: ack_id,
                        rect: ack_rect,
                        action: HitAction::AckOne(s.id.clone(), s.updated_at),
                        cursor_hand: true,
                    });
                }

                let (age_w, _) = measure_text(gfx, &age_txt, self.fonts.small, 60.0 * sc, self.fonts.fmt_left_mid);
                let max_tw = (ack_x - content_x - age_w - 10.0 * sc).max(60.0 * sc);
                let title_disp = truncate_chars(&s.title, 72);
                let (tw, _) = measure_text(gfx, &title_disp, self.fonts.title, max_tw, self.fonts.fmt_left_mid);
                let draw_tw = tw.min(max_tw);
                draw_text(
                    gfx,
                    &title_disp,
                    self.fonts.title,
                    RectF { X: content_x, Y: y + 8.0 * sc, Width: draw_tw, Height: 24.0 * sc },
                    self.fonts.fmt_left_mid,
                    pal.text,
                );
                draw_text(
                    gfx,
                    &age_txt,
                    self.fonts.small,
                    RectF { X: content_x + draw_tw + 6.0 * sc, Y: y + 8.0 * sc, Width: age_w + 6.0 * sc, Height: 24.0 * sc },
                    self.fonts.fmt_left_mid,
                    pal.dim,
                );
            } else {
                let (age_w, _) = measure_text(gfx, &age_txt, self.fonts.small, 60.0 * sc, self.fonts.fmt_right_mid);
                let max_tw = (right_lim - content_x - age_w - 8.0 * sc).max(80.0 * sc);
                let title_font = if s.status == Status::Idle { self.fonts.ui_bold } else { self.fonts.title };
                let title_col = if s.status == Status::Idle { pal.text_sec } else { pal.text };
                draw_text(
                    gfx,
                    &truncate_chars(&s.title, 72),
                    title_font,
                    RectF { X: content_x, Y: y + 8.0 * sc, Width: max_tw, Height: 24.0 * sc },
                    self.fonts.fmt_left_mid,
                    title_col,
                );
                draw_text(
                    gfx,
                    &age_txt,
                    self.fonts.small,
                    RectF { X: right_lim - age_w - 6.0 * sc, Y: y + 8.0 * sc, Width: age_w + 6.0 * sc, Height: 24.0 * sc },
                    self.fonts.fmt_right_mid,
                    pal.dim,
                );
            }

            // Row 2: Clean 1-2 line summary strictly bounded via STR_FLAG_LINE_LIMIT
            let sum_y = y + 34.0 * sc;
            draw_text(
                gfx,
                summary_text,
                self.fonts.small,
                RectF { X: content_x, Y: sum_y, Width: right_lim - content_x - 2.0 * sc, Height: sum_h + 1.0 * sc },
                self.fonts.fmt_left_top_wrap,
                if s.status == Status::Idle { pal.muted } else { pal.text_sec },
            );

            // Row 3: Optional NEXT Note strip
            let is_editing = matches!(&self.edit_target, Some(EditTarget::Note(id)) if id == &s.id);
            let show_note = !s.note.is_empty() || is_editing;
            let mut meta_y = sum_y + sum_h + 9.0 * sc;

            if show_note {
                let ny = sum_y + sum_h + 6.0 * sc;
                let nh = 24.0 * sc;
                let nw = right_lim - content_x;
                fill_round_rect(gfx, content_x, ny, nw, nh, 7.0 * sc, pal.note_bg);
                stroke_round_rect(gfx, content_x, ny, nw, nh, 7.0 * sc, pal.note_border, 0.8 * sc);

                let badge_x = content_x + 5.0 * sc;
                let badge_y = ny + 4.0 * sc;
                let badge_w = 34.0 * sc;
                let badge_h = 16.0 * sc;
                fill_round_rect(gfx, badge_x, badge_y, badge_w, badge_h, 5.0 * sc, pal.note_badge_bg);
                draw_text(
                    gfx,
                    "NEXT",
                    self.fonts.micro_bold,
                    RectF { X: badge_x, Y: badge_y, Width: badge_w, Height: badge_h },
                    self.fonts.fmt_center,
                    pal.note_badge_fg,
                );

                let tx_start = badge_x + badge_w + 6.0 * sc;
                let tx_w = (content_x + nw - tx_start - 6.0 * sc).max(40.0 * sc);
                if !is_editing {
                    draw_text(
                        gfx,
                        &truncate_chars(&s.note, 64),
                        self.fonts.small,
                        RectF { X: tx_start, Y: ny, Width: tx_w, Height: nh },
                        self.fonts.fmt_left_mid,
                        pal.text,
                    );
                    *next_id += 1;
                    let nid = *next_id;
                    let nrect = (content_x, ny.max(clip_top), content_x + nw, (ny + nh).min(clip_bot));
                    if nrect.3 > nrect.1 {
                        self.hit_regions.push(HitRegion {
                            id: nid,
                            rect: nrect,
                            action: HitAction::EditNote(s.id.clone(), tx_start, ny + 3.0 * sc, tx_w, nh - 6.0 * sc, s.note.clone()),
                            cursor_hand: true,
                        });
                    }
                }
                meta_y = ny + nh + 8.0 * sc;
            }

            // Row 4: Measure right-aligned actions first so left badges never collide
            let row_h = 18.0 * sc;
            let note_ny = sum_y + sum_h + 6.0 * sc;
            let note_start = content_x + 45.0 * sc;
            let note_w = (right_lim - note_start - 6.0 * sc).max(40.0 * sc);
            let mut acts: Vec<(&str, HitAction)> = Vec::new();
            acts.push((if s.hidden { tr.show } else { tr.hide }, HitAction::ToggleHide(s.id.clone())));
            if let Some(wp) = &s.workspace_path {
                acts.push((tr.open, HitAction::OpenFolder(wp.clone())));
            }
            acts.push((tr.copy, HitAction::CopyHandoff(s.id.clone(), s.title.clone())));
            acts.push((
                tr.note,
                HitAction::EditNote(s.id.clone(), note_start, note_ny + 3.0 * sc, note_w, 18.0 * sc, s.note.clone()),
            ));
            acts.push((if s.pinned { tr.unpin } else { tr.pin }, HitAction::TogglePin(s.id.clone())));

            let mut measured_acts: Vec<(&str, f32, f32, f32, HitAction)> = Vec::with_capacity(acts.len());
            let mut ax = right_lim;
            for (albl, aact) in acts {
                let aw = measure_text(gfx, albl, self.fonts.small, 60.0 * sc, self.fonts.fmt_left_mid).0 + 6.0 * sc;
                let ax1 = ax - aw;
                measured_acts.push((albl, aw, ax1, ax, aact));
                ax = ax1 - 1.5 * sc;
            }
            let badge_max_x = ax - 6.0 * sc;

            let mut mx = content_x;
            let dark = self.theme != "light";
            let brand = source_brand(&s.source);
            let (pill_bg, pill_fg) = if dark {
                (brand.dark_pill_bg, brand.dark_pill_fg)
            } else {
                (brand.light_pill_bg, brand.light_pill_fg)
            };
            let icon_sz = 11.2 * sc;
            let src_txt_w = measure_text(gfx, brand.label, self.fonts.micro_bold, 110.0 * sc, self.fonts.fmt_left_mid).0;
            let src_w = 6.5 * sc + icon_sz + 4.5 * sc + src_txt_w + 7.5 * sc;
            if mx + src_w <= badge_max_x {
                fill_round_rect(gfx, mx, meta_y, src_w, row_h, 8.5 * sc, pill_bg);
                paint_source_icon(
                    gfx,
                    &s.source,
                    mx + 6.5 * sc,
                    meta_y + (row_h - icon_sz) * 0.5,
                    icon_sz,
                    dark,
                );
                draw_text(
                    gfx,
                    brand.label,
                    self.fonts.micro_bold,
                    RectF {
                        X: mx + 6.5 * sc + icon_sz + 4.5 * sc,
                        Y: meta_y,
                        Width: src_txt_w + 2.0 * sc,
                        Height: row_h,
                    },
                    self.fonts.fmt_left_mid,
                    pill_fg,
                );
                mx += src_w + 5.0 * sc;
            }

            if s.overdue {
                let ov_txt = tr.format_overdue(stale_min);
                let ov_w = measure_text(gfx, &ov_txt, self.fonts.micro_bold, 70.0 * sc, self.fonts.fmt_left_mid).0 + 11.0 * sc;
                if mx + ov_w <= badge_max_x {
                    fill_round_rect(gfx, mx, meta_y, ov_w, row_h, 8.5 * sc, pal.overdue_bg);
                    draw_text(gfx, &ov_txt, self.fonts.micro_bold, RectF { X: mx, Y: meta_y, Width: ov_w, Height: row_h }, self.fonts.fmt_center, pal.overdue_fg);
                    mx += ov_w + 5.0 * sc;
                }
            }

            if s.pinned {
                let pw = (measure_text(gfx, tr.pinned_tag, self.fonts.micro_bold, 80.0 * sc, self.fonts.fmt_left_mid).0 + 12.0 * sc)
                    .max(40.0 * sc);
                if mx + pw <= badge_max_x {
                    fill_round_rect(gfx, mx, meta_y, pw, row_h, 8.5 * sc, pal.pin_bg);
                    draw_text(gfx, tr.pinned_tag, self.fonts.micro_bold, RectF { X: mx, Y: meta_y, Width: pw, Height: row_h }, self.fonts.fmt_center, pal.pin_fg);
                    mx += pw + 5.0 * sc;
                }
            }

            if let Some(cost) = s.meta.get("cost_usd").and_then(|v| v.as_f64()) {
                let ctxt = format!("${cost:.2}");
                let cw = measure_text(gfx, &ctxt, self.fonts.micro, 60.0 * sc, self.fonts.fmt_left_mid).0 + 4.0 * sc;
                if mx + cw <= badge_max_x {
                    draw_text(gfx, &ctxt, self.fonts.micro, RectF { X: mx, Y: meta_y, Width: cw, Height: row_h }, self.fonts.fmt_left_mid, pal.muted);
                }
            }

            for (albl, aw, ax1, ax2, aact) in measured_acts {
                *next_id += 1;
                let aid = *next_id;
                let hovered = self.hover_id == aid;
                if hovered {
                    fill_round_rect(gfx, ax1, meta_y, aw, row_h, 6.0 * sc, pal.control_hover);
                }
                draw_text(
                    gfx,
                    albl,
                    self.fonts.small,
                    RectF { X: ax1, Y: meta_y, Width: aw, Height: row_h },
                    self.fonts.fmt_center,
                    if hovered { pal.text } else { pal.muted },
                );
                let arect = (ax1, meta_y.max(clip_top), ax2, (meta_y + row_h).min(clip_bot));
                if arect.3 > arect.1 {
                    self.hit_regions.push(HitRegion {
                        id: aid,
                        rect: arect,
                        action: aact,
                        cursor_hand: true,
                    });
                }
            }
        }

        // Card container hover hitbox appended after children so specific buttons always win!
        if clamped_bot > clamped_top {
            self.hit_regions.push(HitRegion {
                id: card_hid,
                rect: (x, clamped_top, x + w, clamped_bot),
                action: HitAction::CardHoverOnly,
                cursor_hand: false,
            });
        }
    }

    unsafe fn hide_tooltip(&mut self) {
        if !self.tip_hwnd.is_null() {
            unsafe { let _ = ShowWindow(self.tip_hwnd, SW_HIDE); }
        }
    }

    unsafe fn sync_tooltip(&mut self) {
        let Some(idx) = self.hover_dot_idx else {
            unsafe { self.hide_tooltip() };
            return;
        };
        let Some(dot) = self.dot_hits.get(idx).cloned() else {
            unsafe { self.hide_tooltip() };
            return;
        };
        if self.tip_hwnd.is_null() {
            return;
        }
        let sc = self.scale;
        let snap = self.engine.get_snapshot();
        let opacity = self.active_opacity(&snap);
        let pal = self.pal(opacity);
        let tr = UiStrings::for_lang(&snap.settings.language);
        let short = truncate_chars(&dot.title, 22);
        let st_lbl = match dot.status {
            Status::Running => tr.tip_run,
            Status::Waiting => tr.tip_wait,
            Status::Error => tr.tip_err,
            Status::Idle => tr.tip_idle,
        };
        let label = format!("{short}  ·  {st_lbl}");
        let dot_col = match dot.status {
            Status::Running => pal.run,
            Status::Waiting => pal.wait,
            Status::Error => pal.err,
            Status::Idle => pal.idle_dot,
        };

        let cjk_w: f32 = label
            .chars()
            .map(|c| if c.is_ascii() { 6.5 } else { 11.2 })
            .sum();
        let est_w = ((cjk_w + 52.0).clamp(124.0, 276.0)) * sc;
        let pill_h = 24.0 * sc;
        let pad_x = 8.0 * sc;
        let pad_top = 4.0 * sc;
        let pad_bot = 10.0 * sc;
        let phys_w = (est_w + pad_x * 2.0).round() as i32;
        let phys_h = (pill_h + pad_top + pad_bot).round() as i32;

        let recreate = self
            .tip_surface
            .as_ref()
            .is_none_or(|s| s.phys_w != phys_w || s.phys_h != phys_h);
        if recreate {
            self.tip_surface = unsafe { SurfaceBuffer::create(phys_w, phys_h) };
        }
        let Some(tsurf) = self.tip_surface.as_ref() else {
            return;
        };

        unsafe {
            let mut gfx: *mut GpGraphics = null_mut();
            if GdipCreateFromHDC(tsurf.hdc, &mut gfx) == 0 && !gfx.is_null() {
                let _ = GdipSetSmoothingMode(gfx, SMOOTHING_ANTI_ALIAS);
                let _ = GdipSetTextRenderingHint(gfx, TEXT_HINT_ANTI_ALIAS_GRID_FIT);
                let _ = GdipGraphicsClear(gfx, 0);

                draw_soft_shadow(
                    gfx,
                    pad_x,
                    pad_top,
                    est_w,
                    pill_h,
                    pill_h * 0.5,
                    sc,
                    pal.shadow_base,
                    pal.shadow_alphas,
                );
                fill_round_rect(gfx, pad_x, pad_top, est_w, pill_h, pill_h * 0.5, pal.surface);
                stroke_round_rect(gfx, pad_x, pad_top, est_w, pill_h, pill_h * 0.5, pal.win_border, 1.0 * sc);
                fill_circle(gfx, pad_x + 11.5 * sc, pad_top + pill_h * 0.5, 3.4 * sc, dot_col);
                let tip_icon_sz = 11.0 * sc;
                paint_source_icon(
                    gfx,
                    &dot.source,
                    pad_x + 19.0 * sc,
                    pad_top + (pill_h - tip_icon_sz) * 0.5,
                    tip_icon_sz,
                    self.theme != "light",
                );
                draw_text(
                    gfx,
                    &label,
                    self.fonts.small,
                    RectF {
                        X: pad_x + 34.5 * sc,
                        Y: pad_top,
                        Width: est_w - 41.0 * sc,
                        Height: pill_h,
                    },
                    self.fonts.fmt_left_mid,
                    pal.text,
                );
                let _ = GdipDeleteGraphics(gfx);

                let tip_x = self.win_x + dot.cx.round() as i32 - phys_w / 2;
                let tip_y = self.win_y + dot.pill_bottom.round() as i32 + (2.0 * sc).round() as i32;
                let _ = SetWindowPos(
                    self.tip_hwnd,
                    HWND_TOPMOST,
                    tip_x,
                    tip_y,
                    phys_w,
                    phys_h,
                    SWP_NOACTIVATE | SWP_SHOWWINDOW,
                );
                let pt_dst = POINT { x: tip_x, y: tip_y };
                let sz = SIZE { cx: phys_w, cy: phys_h };
                let pt_src = POINT { x: 0, y: 0 };
                let opacity = self.active_opacity(&snap);
                let blend = BLENDFUNCTION {
                    BlendOp: AC_SRC_OVER as u8,
                    BlendFlags: 0,
                    SourceConstantAlpha: Self::window_blend_alpha(opacity),
                    AlphaFormat: AC_SRC_ALPHA as u8,
                };
                let _ = UpdateLayeredWindow(
                    self.tip_hwnd,
                    null_mut(),
                    &pt_dst,
                    &sz,
                    tsurf.hdc,
                    &pt_src,
                    0,
                    &blend,
                    ULW_ALPHA,
                );
            }
        }
    }

    unsafe fn start_inline_edit(
        &mut self,
        target: EditTarget,
        rx: f32,
        ry: f32,
        rw: f32,
        rh: f32,
        initial: &str,
        centered: bool,
    ) {
        unsafe { self.cancel_inline_edit() };
        self.edit_target = Some(target);
        unsafe { self.paint_and_present(false) };

        let pal = self.pal(100);
        let (bg, fg) = match &self.edit_target {
            Some(EditTarget::Note(_)) => (pal.note_bg, pal.text),
            _ => (pal.input_bg, pal.text),
        };
        self.edit_bg = bg;
        self.edit_fg = fg;

        unsafe {
            self.edit_brush = CreateSolidBrush(colorref_rgb(bg));
            let font_h = -(12.0 * self.scale).round() as i32;
            let fname = wide("Microsoft YaHei UI");
            self.edit_font = CreateFontW(
                font_h,
                0,
                0,
                0,
                FW_NORMAL as i32,
                0,
                0,
                0,
                DEFAULT_CHARSET as u32,
                OUT_DEFAULT_PRECIS as u32,
                CLIP_DEFAULT_PRECIS as u32,
                DEFAULT_QUALITY as u32,
                FF_SWISS as u32,
                fname.as_ptr(),
            );

            let cls = wide("EDIT");
            let txt = wide(initial);
            let mut style = WS_POPUP | ES_AUTOHSCROLL;
            if centered {
                style |= ES_CENTER;
            }
            let sx = self.win_x + rx.round() as i32;
            let sy = self.win_y + ry.round() as i32;
            let sw = rw.round() as i32;
            let sh = rh.round() as i32;

            let edit = CreateWindowExW(
                WS_EX_TOPMOST | WS_EX_TOOLWINDOW,
                cls.as_ptr(),
                txt.as_ptr(),
                style,
                sx,
                sy,
                sw,
                sh,
                self.hwnd,
                null_mut(),
                null_mut(),
                null_mut(),
            );
            if !edit.is_null() {
                self.edit_hwnd = edit;
                let _ = SendMessageW(edit, WM_SETFONT, self.edit_font as WPARAM, 1);
                self.orig_edit_proc = SetWindowLongPtrW(edit, GWLP_WNDPROC, edit_subclass_proc as *const () as isize);
                let _ = ShowWindow(edit, SW_SHOWNOACTIVATE);
                let _ = SetFocus(edit);
                let _ = SendMessageW(edit, EM_SETSEL, 0, -1);
            }
        }
    }

    unsafe fn commit_inline_edit(&mut self) {
        if self.edit_hwnd.is_null() {
            return;
        }
        let target = self.edit_target.take();
        let text = unsafe {
            let len = GetWindowTextLengthW(self.edit_hwnd);
            let mut buf = vec![0u16; (len + 1) as usize];
            let read = GetWindowTextW(self.edit_hwnd, buf.as_mut_ptr(), len + 1);
            String::from_utf16_lossy(&buf[..read as usize])
        };
        unsafe { self.destroy_edit_controls() };

        let tr = UiStrings::for_lang(&self.engine.store.snapshot().settings.language);
        match target {
            Some(EditTarget::Note(sid)) => {
                let clean = text.trim().to_string();
                self.engine.store.set_note(&sid, &clean);
                self.engine.poll_once(None, false);
                if !clean.is_empty() {
                    self.set_banner(tr.banner_saved_note);
                }
            }
            Some(EditTarget::StaleMinutes) => {
                if let Ok(mins) = text.trim().parse::<i64>() {
                    self.engine.store.update_settings(&SettingsPatch {
                        stale_minutes: Some(mins),
                        ..Default::default()
                    });
                    self.engine.poll_once(None, false);
                    self.set_banner(tr.banner_saved_stale);
                }
            }
            None => {}
        }
        unsafe { self.paint_and_present(false) };
    }

    unsafe fn cancel_inline_edit(&mut self) {
        if self.edit_hwnd.is_null() && self.edit_target.is_none() {
            return;
        }
        self.edit_target = None;
        unsafe {
            self.destroy_edit_controls();
            self.paint_and_present(false);
        }
    }

    unsafe fn destroy_edit_controls(&mut self) {
        unsafe {
            if !self.edit_hwnd.is_null() {
                let h = self.edit_hwnd;
                self.edit_hwnd = null_mut();
                if self.orig_edit_proc != 0 {
                    let _ = SetWindowLongPtrW(h, GWLP_WNDPROC, self.orig_edit_proc);
                    self.orig_edit_proc = 0;
                }
                let _ = DestroyWindow(h);
            }
            if !self.edit_brush.is_null() {
                let _ = DeleteObject(self.edit_brush);
                self.edit_brush = null_mut();
            }
            if !self.edit_font.is_null() {
                let _ = DeleteObject(self.edit_font);
                self.edit_font = null_mut();
            }
        }
    }

    fn set_banner(&mut self, msg: impl Into<String>) {
        self.banner_msg = Some(msg.into());
        if !self.hwnd.is_null() {
            unsafe {
                let _ = KillTimer(self.hwnd, TIMER_BANNER_CLEAR);
                let _ = SetTimer(self.hwnd, TIMER_BANNER_CLEAR, 2600, None);
            }
        }
    }

    fn toggle_expanded(&mut self, force: Option<bool>) {
        let target = force.unwrap_or(!self.expanded);
        if target == self.expanded {
            return;
        }
        unsafe { self.cancel_inline_edit() };
        self.expanded = target;
        if !self.expanded {
            self.show_prefs = false;
            self.scroll_y = 0.0;
        }
        self.hover_id = 0;
        self.hover_dot_idx = None;
        self.engine.store.update_hud(HudPatch {
            expanded: Some(self.expanded),
            ..Default::default()
        });
        unsafe { self.paint_and_present(true) };
        self.engine.store.update_hud(HudPatch {
            x: Some(Some(self.win_x)),
            y: Some(Some(self.win_y)),
            ..Default::default()
        });
    }

    fn toggle_theme(&mut self) {
        self.theme = if self.theme == "light" {
            "dark".into()
        } else {
            "light".into()
        };
        self.engine.store.update_hud(HudPatch {
            theme: Some(self.theme.clone()),
            ..Default::default()
        });
        unsafe { self.paint_and_present(false) };
    }

    fn ack_all(&mut self) {
        let snap = self.engine.get_snapshot();
        let pairs: Vec<(String, f64)> = snap
            .sessions
            .iter()
            .filter(|s| s.status == Status::Waiting && !s.hidden)
            .map(|s| (s.id.clone(), s.updated_at))
            .collect();
        self.engine.store.ack_many(&pairs);
        self.engine.poll_once(None, false);
        unsafe { self.paint_and_present(false) };
    }

    fn handle_action(&mut self, action: HitAction) {
        match action {
            HitAction::CardHoverOnly => {}
            HitAction::ToggleExpand(val) => self.toggle_expanded(Some(val)),
            HitAction::SetFilter(tab) => {
                self.status_filter = tab;
                self.show_all_cards = false;
                self.scroll_y = 0.0;
                unsafe { self.paint_and_present(false) };
            }
            HitAction::AckAll => self.ack_all(),
            HitAction::PickRepo => {
                let tr = UiStrings::for_lang(&self.engine.store.snapshot().settings.language);
                if let Some(folder) = rfd::FileDialog::new()
                    .set_title(tr.pick_repo_title)
                    .pick_folder()
                {
                    let name = folder
                        .file_name()
                        .and_then(|n| n.to_str())
                        .unwrap_or("repo")
                        .to_string();
                    self.engine.store.add_repo(&folder.to_string_lossy());
                    self.engine.poll_once(None, false);
                    self.set_banner(format!("{}: {name}", tr.banner_watching));
                    unsafe { self.paint_and_present(false) };
                }
            }
            HitAction::TogglePrefs => {
                self.show_prefs = !self.show_prefs;
                unsafe { self.paint_and_present(false) };
            }
            HitAction::SaveStaleRect(rx, ry, rw, rh, cur) => {
                unsafe {
                    self.start_inline_edit(EditTarget::StaleMinutes, rx, ry, rw, rh, &cur.to_string(), true);
                }
            }
            HitAction::StepOpacity(delta) => {
                let cur = self.engine.store.snapshot().settings.opacity as i16;
                let next = (cur + delta as i16).clamp(45, 100) as u8;
                self.preview_opacity = None;
                self.engine.store.update_settings(&SettingsPatch {
                    opacity: Some(next),
                    ..Default::default()
                });
                self.engine.poll_once(None, false);
                unsafe { self.paint_and_present(false) };
            }
            HitAction::OpacityTrack => {}
            HitAction::SetLanguage(lang) => {
                self.engine.store.update_settings(&SettingsPatch {
                    language: Some(lang.to_string()),
                    ..Default::default()
                });
                self.engine.poll_once(None, false);
                unsafe { self.paint_and_present(false) };
            }
            HitAction::ToggleSound => {
                let cur = self.engine.store.snapshot().settings.sound;
                self.engine.store.update_settings(&SettingsPatch {
                    sound: Some(!cur),
                    ..Default::default()
                });
                self.engine.poll_once(None, false);
                unsafe { self.paint_and_present(false) };
            }
            HitAction::ToggleToast => {
                let cur = self.engine.store.snapshot().settings.toast;
                self.engine.store.update_settings(&SettingsPatch {
                    toast: Some(!cur),
                    ..Default::default()
                });
                self.engine.poll_once(None, false);
                unsafe { self.paint_and_present(false) };
            }
            HitAction::ToggleSubagents => {
                let cur = self.engine.store.snapshot().settings.show_subagents;
                self.engine.store.update_settings(&SettingsPatch {
                    show_subagents: Some(!cur),
                    ..Default::default()
                });
                self.engine.poll_once(None, false);
                unsafe { self.paint_and_present(false) };
            }
            HitAction::ToggleShowHidden => {
                self.show_hidden = !self.show_hidden;
                self.scroll_y = 0.0;
                unsafe { self.paint_and_present(false) };
            }
            HitAction::RemoveRepo(rp) => {
                self.engine.store.remove_repo(&rp);
                self.engine.poll_once(None, false);
                unsafe { self.paint_and_present(false) };
            }
            HitAction::AckOne(sid, ts) => {
                self.engine.store.ack(&sid, ts);
                self.engine.poll_once(None, false);
                unsafe { self.paint_and_present(false) };
            }
            HitAction::TogglePin(sid) => {
                self.engine.store.toggle_pin(&sid, None);
                self.engine.poll_once(None, false);
                unsafe { self.paint_and_present(false) };
            }
            HitAction::EditNote(sid, rx, ry, rw, rh, existing) => {
                unsafe {
                    self.start_inline_edit(EditTarget::Note(sid), rx, ry, rw, rh, &existing, false);
                }
            }
            HitAction::CopyHandoff(sid, title) => {
                let tr = UiStrings::for_lang(&self.engine.store.snapshot().settings.language);
                if let Some(txt) = self.engine.build_handoff_text(&sid) {
                    unsafe { copy_text_to_clipboard(self.hwnd, &txt) };
                    self.set_banner(format!("{}: {}", tr.banner_copied, truncate_chars(&title, 24)));
                    unsafe { self.paint_and_present(false) };
                }
            }
            HitAction::OpenFolder(wp) => {
                open_local_folder(&wp);
            }
            HitAction::ToggleHide(sid) => {
                self.engine.store.toggle_hide(&sid, None);
                self.engine.poll_once(None, false);
                unsafe { self.paint_and_present(false) };
            }
            HitAction::ShowAllCards => {
                self.show_all_cards = true;
                unsafe { self.paint_and_present(false) };
            }
            HitAction::CycleSource => {
                let order = ["all", "antigravity", "claude", "codex", "git", "webhook"];
                let idx = order
                    .iter()
                    .position(|&s| s == self.source_filter)
                    .map(|i| (i + 1) % order.len())
                    .unwrap_or(0);
                self.source_filter = order[idx].to_string();
                self.show_all_cards = false;
                self.scroll_y = 0.0;
                unsafe { self.paint_and_present(false) };
            }
            HitAction::ToggleTheme => self.toggle_theme(),
            HitAction::OpenWeb => {
                let sep = if self.url.contains('?') { '&' } else { '?' };
                open_url_in_browser(&format!("{}{}theme={}", self.url, sep, self.theme));
            }
            HitAction::Quit => unsafe {
                PostQuitMessage(0);
            },
        }
    }

    unsafe fn show_context_menu(&mut self) {
        unsafe {
            let menu: HMENU = CreatePopupMenu();
            if menu.is_null() {
                return;
            }
            let add_item = |id: u32, label: &str| {
                let w = wide(label);
                let _ = AppendMenuW(menu, MF_STRING, id as usize, w.as_ptr());
            };
            let tr = UiStrings::for_lang(&self.engine.store.snapshot().settings.language);
            add_item(
                CMD_TOGGLE_EXPAND,
                if self.expanded {
                    tr.menu_collapse
                } else {
                    tr.menu_expand
                },
            );
            add_item(CMD_ACK_ALL, tr.menu_ack_all);
            add_item(
                CMD_TOGGLE_THEME,
                if self.theme == "light" {
                    tr.menu_to_dark
                } else {
                    tr.menu_to_light
                },
            );
            add_item(CMD_TOGGLE_SOUND, tr.menu_sound);
            add_item(CMD_TOGGLE_TOPMOST, tr.menu_topmost);
            let _ = AppendMenuW(menu, MF_SEPARATOR, 0, null());
            add_item(CMD_OPEN_WEB, tr.menu_open_web);
            let _ = AppendMenuW(menu, MF_SEPARATOR, 0, null());
            add_item(CMD_QUIT, tr.quit_lbl);

            let mut pt: POINT = std::mem::zeroed();
            let _ = GetCursorPos(&mut pt);
            let cmd = TrackPopupMenu(
                menu,
                TPM_LEFTALIGN | TPM_TOPALIGN | TPM_RETURNCMD,
                pt.x,
                pt.y,
                0,
                self.hwnd,
                null(),
            ) as u32;
            let _ = DestroyMenu(menu);

            match cmd {
                CMD_TOGGLE_EXPAND => self.toggle_expanded(None),
                CMD_ACK_ALL => self.ack_all(),
                CMD_TOGGLE_THEME => self.toggle_theme(),
                CMD_TOGGLE_SOUND => self.handle_action(HitAction::ToggleSound),
                CMD_TOGGLE_TOPMOST => {
                    self.always_on_top = !self.always_on_top;
                    let _ = SetWindowPos(
                        self.hwnd,
                        if self.always_on_top { HWND_TOPMOST } else { HWND_NOTOPMOST },
                        0,
                        0,
                        0,
                        0,
                        SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE,
                    );
                }
                CMD_OPEN_WEB => self.handle_action(HitAction::OpenWeb),
                CMD_QUIT => PostQuitMessage(0),
                _ => {}
            }
        }
    }
}

unsafe fn copy_text_to_clipboard(hwnd: HWND, text: &str) {
    unsafe {
        if OpenClipboard(hwnd) == 0 {
            return;
        }
        let _ = EmptyClipboard();
        let utf16 = wide(text);
        let bytes = utf16.len() * 2;
        let hmem: HGLOBAL = GlobalAlloc(GMEM_MOVEABLE, bytes);
        if !hmem.is_null() {
            let ptr = GlobalLock(hmem) as *mut u16;
            if !ptr.is_null() {
                std::ptr::copy_nonoverlapping(utf16.as_ptr(), ptr, utf16.len());
                let _ = GlobalUnlock(hmem);
                let _ = SetClipboardData(CF_UNICODETEXT_ID, hmem);
            }
        }
        let _ = CloseClipboard();
    }
}

fn work_area_rect() -> RECT {
    let mut rc = RECT {
        left: 0,
        top: 0,
        right: 1920,
        bottom: 1040,
    };
    unsafe {
        let _ = SystemParametersInfoW(SPI_GETWORKAREA, 0, &mut rc as *mut RECT as *mut c_void, 0);
    }
    rc
}

fn clamp_to_work_area(x: i32, y: i32, w: i32, h: i32) -> (i32, i32) {
    let wa = work_area_rect();
    let max_x = (wa.right - w).max(wa.left);
    let max_y = (wa.bottom - h).max(wa.top);
    (x.clamp(wa.left, max_x), y.clamp(wa.top, max_y))
}

fn island_summary_text(snap: &SnapshotPayload, tr: &UiStrings) -> String {
    tr.format_island_summary(snap.counts.running, snap.counts.waiting, snap.counts.error)
}

unsafe extern "system" fn edit_subclass_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    unsafe {
        let orig = ACTIVE_RUNTIME.with(|cell| {
            cell.borrow()
                .and_then(|ptr| (!ptr.is_null()).then(|| (*ptr).orig_edit_proc))
                .unwrap_or(0)
        });
        match msg {
            WM_KEYDOWN => {
                let vk = wparam as u16;
                if vk == VK_RETURN {
                    ACTIVE_RUNTIME.with(|cell| {
                        if let Some(ptr) = *cell.borrow() {
                            (*ptr).commit_inline_edit();
                        }
                    });
                    return 0;
                } else if vk == VK_ESCAPE {
                    ACTIVE_RUNTIME.with(|cell| {
                        if let Some(ptr) = *cell.borrow() {
                            (*ptr).cancel_inline_edit();
                        }
                    });
                    return 0;
                }
            }
            WM_CHAR if wparam == '\r' as usize || wparam == '\n' as usize => return 0,
            WM_KILLFOCUS => {
                ACTIVE_RUNTIME.with(|cell| {
                    if let Some(ptr) = *cell.borrow() {
                        (*ptr).commit_inline_edit();
                    }
                });
                return 0;
            }
            _ => {}
        }
        if orig != 0 {
            let fn_ptr: unsafe extern "system" fn(HWND, u32, WPARAM, LPARAM) -> LRESULT =
                std::mem::transmute(orig);
            CallWindowProcW(Some(fn_ptr), hwnd, msg, wparam, lparam)
        } else {
            DefWindowProcW(hwnd, msg, wparam, lparam)
        }
    }
}

unsafe extern "system" fn hud_wnd_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    unsafe {
        let ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut HudRuntime;
        if ptr.is_null() {
            return DefWindowProcW(hwnd, msg, wparam, lparam);
        }
        let rt = &mut *ptr;

        match msg {
            WM_NCHITTEST => HTCLIENT,
            WM_CTLCOLOREDIT => {
                if !rt.edit_brush.is_null() {
                    return rt.edit_brush as isize;
                }
                DefWindowProcW(hwnd, msg, wparam, lparam)
            }
            WM_APP_REFRESH => {
                rt.paint_and_present(false);
                0
            }
            WM_APP_WAKE => {
                let _ = SetWindowPos(
                    hwnd,
                    HWND_TOPMOST,
                    0,
                    0,
                    0,
                    0,
                    SWP_NOMOVE | SWP_NOSIZE | SWP_SHOWWINDOW,
                );
                rt.toggle_expanded(Some(true));
                0
            }
            WM_TIMER => {
                if wparam == TIMER_AGE_TICK {
                    rt.paint_and_present(false);
                } else if wparam == TIMER_BANNER_CLEAR {
                    let _ = KillTimer(hwnd, TIMER_BANNER_CLEAR);
                    rt.banner_msg = None;
                    rt.paint_and_present(false);
                }
                0
            }
            WM_DPICHANGED => {
                let new_dpi = (wparam & 0xFFFF) as f32;
                let new_scale = (new_dpi / 96.0).max(1.0);
                if (new_scale - rt.scale).abs() > 0.01 {
                    rt.fonts.destroy();
                    rt.scale = new_scale;
                    rt.fonts = GdiFontSet::create(new_scale);
                    rt.paint_and_present(false);
                }
                0
            }
            WM_MOUSEMOVE => {
                if !rt.tracking_mouse {
                    let mut tme = TRACKMOUSEEVENT {
                        cbSize: std::mem::size_of::<TRACKMOUSEEVENT>() as u32,
                        dwFlags: TME_LEAVE,
                        hwndTrack: hwnd,
                        dwHoverTime: 0,
                    };
                    let _ = TrackMouseEvent(&mut tme);
                    rt.tracking_mouse = true;
                }

                let mx = (lparam & 0xFFFF) as i16 as f32;
                let my = ((lparam >> 16) & 0xFFFF) as i16 as f32;

                if rt.dragging_opacity {
                    rt.set_opacity_from_x(mx);
                    return 0;
                }

                if rt.pressing {
                    let mut pt: POINT = std::mem::zeroed();
                    let _ = GetCursorPos(&mut pt);
                    let dx = pt.x - rt.press_screen_x;
                    let dy = pt.y - rt.press_screen_y;
                    if !rt.dragging && (dx.abs() >= 4 || dy.abs() >= 4) {
                        rt.dragging = true;
                        rt.hide_tooltip();
                    }
                    if rt.dragging {
                        let (nx, ny) = clamp_to_work_area(
                            rt.drag_orig_x + dx,
                            rt.drag_orig_y + dy,
                            rt.win_w,
                            rt.win_h,
                        );
                        rt.win_x = nx;
                        rt.win_y = ny;
                        let _ = SetWindowPos(
                            hwnd,
                            null_mut(),
                            nx,
                            ny,
                            0,
                            0,
                            SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE,
                        );
                        return 0;
                    }
                }

                let mut new_hover = 0u32;
                let mut hand = false;
                for h in &rt.hit_regions {
                    if mx >= h.rect.0 && mx <= h.rect.2 && my >= h.rect.1 && my <= h.rect.3 {
                        new_hover = h.id;
                        hand = h.cursor_hand;
                        break;
                    }
                }
                if hand {
                    let _ = SetCursor(LoadCursorW(null_mut(), IDC_HAND));
                }

                let mut new_dot: Option<usize> = None;
                if !rt.expanded {
                    let hit_r = 9.5 * rt.scale;
                    for (i, d) in rt.dot_hits.iter().enumerate() {
                        if (mx - d.cx).abs() <= hit_r && (my - d.cy).abs() <= hit_r {
                            new_dot = Some(i);
                            break;
                        }
                    }
                }

                if new_hover != rt.hover_id {
                    rt.hover_id = new_hover;
                    rt.hover_dot_idx = new_dot;
                    rt.paint_and_present(false);
                } else if new_dot != rt.hover_dot_idx {
                    rt.hover_dot_idx = new_dot;
                    rt.sync_tooltip();
                }
                0
            }
            WM_MOUSELEAVE => {
                rt.tracking_mouse = false;
                let had_hover = rt.hover_id != 0;
                rt.hover_id = 0;
                rt.hover_dot_idx = None;
                rt.hide_tooltip();
                if had_hover {
                    rt.paint_and_present(false);
                }
                0
            }
            WM_LBUTTONDOWN => {
                rt.cancel_inline_edit();
                let mx = (lparam & 0xFFFF) as i16 as f32;
                let my = ((lparam >> 16) & 0xFFFF) as i16 as f32;
                if let Some((sx1, sy1, sx2, sy2)) = rt.opacity_slider_rect {
                    if mx >= sx1 && mx <= sx2 && my >= sy1 && my <= sy2 {
                        rt.dragging_opacity = true;
                        let _ = SetCapture(hwnd);
                        rt.set_opacity_from_x(mx);
                        return 0;
                    }
                }
                let mut pt: POINT = std::mem::zeroed();
                let _ = GetCursorPos(&mut pt);
                rt.pressing = true;
                rt.dragging = false;
                rt.press_screen_x = pt.x;
                rt.press_screen_y = pt.y;
                rt.drag_orig_x = rt.win_x;
                rt.drag_orig_y = rt.win_y;
                rt.press_client_x = mx;
                rt.press_client_y = my;
                let _ = SetCapture(hwnd);
                0
            }
            WM_LBUTTONUP => {
                if rt.dragging_opacity {
                    rt.dragging_opacity = false;
                    let _ = ReleaseCapture();
                    if let Some(pct) = rt.preview_opacity.take() {
                        rt.engine.store.update_settings(&SettingsPatch {
                            opacity: Some(pct),
                            ..Default::default()
                        });
                        rt.engine.poll_once(None, false);
                        rt.paint_and_present(false);
                    }
                    return 0;
                }
                let was_dragging = rt.dragging;
                let was_pressing = rt.pressing;
                rt.pressing = false;
                rt.dragging = false;
                let _ = ReleaseCapture();

                if was_dragging {
                    rt.engine.store.update_hud(HudPatch {
                        x: Some(Some(rt.win_x)),
                        y: Some(Some(rt.win_y)),
                        ..Default::default()
                    });
                    return 0;
                }
                if was_pressing {
                    let mx = (lparam & 0xFFFF) as i16 as f32;
                    let my = ((lparam >> 16) & 0xFFFF) as i16 as f32;
                    let found = rt
                        .hit_regions
                        .iter()
                        .find(|h| mx >= h.rect.0 && mx <= h.rect.2 && my >= h.rect.1 && my <= h.rect.3)
                        .map(|h| h.action.clone());
                    if let Some(act) = found {
                        rt.handle_action(act);
                    }
                }
                0
            }
            WM_LBUTTONDBLCLK => {
                let my = ((lparam >> 16) & 0xFFFF) as i16 as f32;
                if rt.expanded && my <= (SHADOW_PAD_TOP + 42.0) * rt.scale {
                    rt.toggle_expanded(Some(false));
                }
                0
            }
            WM_CAPTURECHANGED => {
                if rt.dragging_opacity {
                    rt.dragging_opacity = false;
                    if let Some(pct) = rt.preview_opacity.take() {
                        rt.engine.store.update_settings(&SettingsPatch {
                            opacity: Some(pct),
                            ..Default::default()
                        });
                        rt.engine.poll_once(None, false);
                        rt.paint_and_present(false);
                    }
                }
                rt.pressing = false;
                rt.dragging = false;
                0
            }
            WM_RBUTTONUP => {
                rt.show_context_menu();
                0
            }
            WM_MOUSEWHEEL => {
                if rt.expanded && rt.max_scroll_y > 0.0 {
                    let delta = ((wparam >> 16) & 0xFFFF) as i16 as f32;
                    let step = -(delta / 120.0) * 38.0 * rt.scale;
                    rt.scroll_y = (rt.scroll_y + step).clamp(0.0, rt.max_scroll_y);
                    rt.paint_and_present(false);
                }
                0
            }
            WM_DESTROY => {
                rt.destroy_edit_controls();
                let _ = KillTimer(hwnd, TIMER_AGE_TICK);
                let _ = KillTimer(hwnd, TIMER_BANNER_CLEAR);
                PostQuitMessage(0);
                0
            }
            _ => DefWindowProcW(hwnd, msg, wparam, lparam),
        }
    }
}

pub fn run_hud(engine: ContextEngine, url: String) -> Result<(), String> {
    unsafe {
        let _ = SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);

        let mut gdi_token: usize = 0;
        let startup_in = GdiplusStartupInput {
            GdiplusVersion: 1,
            DebugEventCallback: 0,
            SuppressBackgroundThread: 0,
            SuppressExternalCodecs: 0,
        };
        if GdiplusStartup(&mut gdi_token, &startup_in, null_mut()) != 0 {
            return Err("GdiplusStartup failed".into());
        }

        let main_cls = wide("ContextSwitchIslandWin");
        let tip_cls = wide("ContextSwitchTipWin");

        let wc_main = WNDCLASSEXW {
            cbSize: std::mem::size_of::<WNDCLASSEXW>() as u32,
            style: CS_DBLCLKS,
            lpfnWndProc: Some(hud_wnd_proc),
            cbClsExtra: 0,
            cbWndExtra: 0,
            hInstance: null_mut(),
            hIcon: null_mut(),
            hCursor: LoadCursorW(null_mut(), windows_sys::Win32::UI::WindowsAndMessaging::IDC_ARROW),
            hbrBackground: null_mut(),
            lpszMenuName: null(),
            lpszClassName: main_cls.as_ptr(),
            hIconSm: null_mut(),
        };
        let _ = RegisterClassExW(&wc_main);

        let wc_tip = WNDCLASSEXW {
            cbSize: std::mem::size_of::<WNDCLASSEXW>() as u32,
            style: 0,
            lpfnWndProc: Some(DefWindowProcW),
            cbClsExtra: 0,
            cbWndExtra: 0,
            hInstance: null_mut(),
            hIcon: null_mut(),
            hCursor: null_mut(),
            hbrBackground: null_mut(),
            lpszMenuName: null(),
            lpszClassName: tip_cls.as_ptr(),
            hIconSm: null_mut(),
        };
        let _ = RegisterClassExW(&wc_tip);

        let cfg = engine.store.snapshot();
        let snap = engine.get_snapshot();
        let theme = if cfg.hud.theme == "dark" {
            "dark".to_string()
        } else {
            "light".to_string()
        };

        let wa = work_area_rect();
        let mut rt = Box::new(HudRuntime {
            hwnd: null_mut(),
            tip_hwnd: null_mut(),
            edit_hwnd: null_mut(),
            edit_brush: null_mut(),
            edit_font: null_mut(),
            edit_fg: 0,
            edit_bg: 0,
            orig_edit_proc: 0,
            edit_target: None,
            engine: engine.clone(),
            url,
            theme,
            expanded: cfg.hud.expanded,
            always_on_top: true,
            status_filter: StatusFilter::All,
            source_filter: "all".into(),
            show_hidden: false,
            show_prefs: false,
            show_all_cards: false,
            scroll_y: 0.0,
            max_scroll_y: 0.0,
            scale: 1.0,
            win_x: cfg.hud.x.unwrap_or((wa.left + wa.right) / 2 - 170),
            win_y: cfg.hud.y.unwrap_or(wa.top + 6),
            win_w: 360,
            win_h: 72,
            fonts: GdiFontSet::create(1.0),
            surface: None,
            tip_surface: None,
            hit_regions: Vec::new(),
            dot_hits: Vec::new(),
            hover_id: 0,
            hover_dot_idx: None,
            tracking_mouse: false,
            pressing: false,
            dragging: false,
            dragging_opacity: false,
            preview_opacity: None,
            opacity_slider_rect: None,
            opacity_track: None,
            press_screen_x: 0,
            press_screen_y: 0,
            drag_orig_x: 0,
            drag_orig_y: 0,
            press_client_x: 0.0,
            press_client_y: 0.0,
            banner_msg: None,
            last_snapshot_ver: 0,
        });

        let title_w = wide("ContextSwitch");
        let hwnd = CreateWindowExW(
            WS_EX_LAYERED | WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE,
            main_cls.as_ptr(),
            title_w.as_ptr(),
            WS_POPUP,
            rt.win_x,
            rt.win_y,
            rt.win_w,
            rt.win_h,
            null_mut(),
            null_mut(),
            null_mut(),
            null_mut(),
        );
        if hwnd.is_null() {
            rt.fonts.destroy();
            GdiplusShutdown(gdi_token);
            return Err("CreateWindowExW failed".into());
        }

        let tip_hwnd = CreateWindowExW(
            WS_EX_LAYERED | WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_TRANSPARENT | WS_EX_NOACTIVATE,
            tip_cls.as_ptr(),
            null(),
            WS_POPUP,
            0,
            0,
            10,
            10,
            hwnd,
            null_mut(),
            null_mut(),
            null_mut(),
        );

        let raw_ptr: *mut HudRuntime = &mut *rt;
        SetWindowLongPtrW(hwnd, GWLP_USERDATA, raw_ptr as isize);
        ACTIVE_RUNTIME.with(|c| *c.borrow_mut() = Some(raw_ptr));

        rt.hwnd = hwnd;
        rt.tip_hwnd = tip_hwnd;

        let dpi = GetDpiForWindow(hwnd) as f32;
        let actual_scale = if dpi > 0.0 { (dpi / 96.0).max(1.0) } else { 1.0 };
        if (actual_scale - rt.scale).abs() > 0.01 {
            rt.fonts.destroy();
            rt.scale = actual_scale;
            rt.fonts = GdiFontSet::create(actual_scale);
        }

        if cfg.hud.x.is_none() {
            let (lw, _) = rt.logical_size(&snap);
            rt.win_x = (wa.left + wa.right) / 2 - ((lw * rt.scale) as i32) / 2;
        }
        rt.paint_and_present(false);
        let _ = ShowWindow(hwnd, SW_SHOWNOACTIVATE);

        let hwnd_val = hwnd as usize;
        let wake_hwnd_val = hwnd as usize;
        engine.register_repaint(Arc::new(move || {
            let _ = PostMessageW(hwnd_val as HWND, WM_APP_REFRESH, 0, 0);
        }));
        engine.register_hud_wake(Arc::new(move || {
            let _ = PostMessageW(wake_hwnd_val as HWND, WM_APP_WAKE, 0, 0);
        }));
        engine.set_has_hud(true);

        let _ = SetTimer(hwnd, TIMER_AGE_TICK, 15000, None);

        let mut msg: MSG = std::mem::zeroed();
        while GetMessageW(&mut msg, null_mut(), 0, 0) > 0 {
            let _ = TranslateMessage(&msg);
            let _ = DispatchMessageW(&msg);
        }

        engine.set_has_hud(false);
        ACTIVE_RUNTIME.with(|c| *c.borrow_mut() = None);
        if !tip_hwnd.is_null() {
            let _ = DestroyWindow(tip_hwnd);
        }
        rt.fonts.destroy();
        drop(rt);
        GdiplusShutdown(gdi_token);
        Ok(())
    }
}

/// Write premultiplied BGRA pixels as a 32-bit uncompressed BMP for pixel-accurate visual verification.
fn write_bmp32(path: &Path, w: i32, h: i32, bgra: &[u8]) -> std::io::Result<()> {
    let mut header = [0u8; 54];
    let img_bytes = (w * h * 4) as u32;
    let file_size = 54 + img_bytes;
    header[0..2].copy_from_slice(b"BM");
    header[2..6].copy_from_slice(&file_size.to_le_bytes());
    header[10..14].copy_from_slice(&54u32.to_le_bytes());
    header[14..18].copy_from_slice(&40u32.to_le_bytes());
    header[18..22].copy_from_slice(&w.to_le_bytes());
    header[22..26].copy_from_slice(&(-h).to_le_bytes()); // top-down
    header[26..28].copy_from_slice(&1u16.to_le_bytes());
    header[28..30].copy_from_slice(&32u16.to_le_bytes());

    let mut data = Vec::with_capacity(54 + bgra.len());
    data.extend_from_slice(&header);
    data.extend_from_slice(bgra);
    std::fs::write(path, data)
}

/// Render GDI+ preview frames directly through the production renderer into out_dir as 32bpp RGBA BMPs.
pub fn render_demo_previews(engine: &ContextEngine, out_dir: &Path) -> Result<(), String> {
    std::fs::create_dir_all(out_dir).map_err(|e| e.to_string())?;
    unsafe {
        let mut gdi_token: usize = 0;
        let startup_in = GdiplusStartupInput {
            GdiplusVersion: 1,
            DebugEventCallback: 0,
            SuppressBackgroundThread: 0,
            SuppressExternalCodecs: 0,
        };
        if GdiplusStartup(&mut gdi_token, &startup_in, null_mut()) != 0 {
            return Err("GdiplusStartup failed".into());
        }

        let mut rt = HudRuntime {
            hwnd: null_mut(),
            tip_hwnd: null_mut(),
            edit_hwnd: null_mut(),
            edit_brush: null_mut(),
            edit_font: null_mut(),
            edit_fg: 0,
            edit_bg: 0,
            orig_edit_proc: 0,
            edit_target: None,
            engine: engine.clone(),
            url: "http://127.0.0.1:4789".into(),
            theme: "light".into(),
            expanded: false,
            always_on_top: true,
            status_filter: StatusFilter::All,
            source_filter: "all".into(),
            show_hidden: false,
            show_prefs: false,
            show_all_cards: false,
            scroll_y: 0.0,
            max_scroll_y: 0.0,
            scale: 1.0,
            win_x: 0,
            win_y: 0,
            win_w: 360,
            win_h: 72,
            fonts: GdiFontSet::create(1.0),
            surface: None,
            tip_surface: None,
            hit_regions: Vec::new(),
            dot_hits: Vec::new(),
            hover_id: 0,
            hover_dot_idx: None,
            tracking_mouse: false,
            pressing: false,
            dragging: false,
            dragging_opacity: false,
            preview_opacity: None,
            opacity_slider_rect: None,
            opacity_track: None,
            press_screen_x: 0,
            press_screen_y: 0,
            drag_orig_x: 0,
            drag_orig_y: 0,
            press_client_x: 0.0,
            press_client_y: 0.0,
            banner_msg: None,
            last_snapshot_ver: 0,
        };

        let prev_anchor = rt.engine.get_snapshot().server_time;
        rt.show_prefs = false;
        rt.engine.store.update_settings(&crate::store::SettingsPatch {
            opacity: Some(100),
            language: Some("en".to_string()),
            ..Default::default()
        });
        rt.engine.poll_once(Some(prev_anchor), false);

        // 1. Collapsed white Dynamic Island
        rt.expanded = false;
        rt.theme = "light".into();
        rt.paint_and_present(false);
        if let Some(s) = rt.surface.as_ref() {
            let _ = write_bmp32(&out_dir.join("island_light.bmp"), s.phys_w, s.phys_h, &s.copy_bgra());
        }

        // 2. Expanded Light 2-column Bento panel
        rt.expanded = true;
        rt.theme = "light".into();
        rt.paint_and_present(false);
        if let Some(s) = rt.surface.as_ref() {
            let _ = write_bmp32(&out_dir.join("panel_light.bmp"), s.phys_w, s.phys_h, &s.copy_bgra());
        }

        // 3. Expanded Dark 2-column Bento panel
        rt.expanded = true;
        rt.theme = "dark".into();
        rt.paint_and_present(false);
        if let Some(s) = rt.surface.as_ref() {
            let _ = write_bmp32(&out_dir.join("panel_dark.bmp"), s.phys_w, s.phys_h, &s.copy_bgra());
        }

        // 4. Expanded Simplified Chinese Bento panel with Prefs drawer & 72% glass opacity
        rt.expanded = true;
        rt.theme = "light".into();
        rt.show_prefs = true;
        rt.engine.store.update_settings(&crate::store::SettingsPatch {
            opacity: Some(72),
            language: Some("zh-CN".to_string()),
            ..Default::default()
        });
        rt.engine.poll_once(Some(prev_anchor), false);
        rt.paint_and_present(false);
        if let Some(s) = rt.surface.as_ref() {
            let _ = write_bmp32(&out_dir.join("panel_zh_prefs_glass.bmp"), s.phys_w, s.phys_h, &s.copy_bgra());
        }

        // 5. Realistic long-CJK multi-card stress preview (verifying 2-line limit, title ellipsis, clean footer, scrollbar)
        rt.show_prefs = false;
        rt.engine.store.update_settings(&crate::store::SettingsPatch {
            opacity: Some(100),
            language: Some("zh-CN".to_string()),
            ..Default::default()
        });
        for (idx, title, prog) in [
            (
                "cjk-1",
                "ContextSwitch Opacity & Simplified Chinese Localization Upgrade",
                "已完成 ContextSwitch v0.4.2 的全部实现、测试验证、Windows 本地重装与 GitHub 发布：1. 本次新增功能与修改详情 — 持久化与跨端实时同步",
            ),
            (
                "cjk-2",
                "V 7.1 交易流水数据库（bstock_trades.db）与 Strategy Monitor",
                "一句话怎么操作：现在继续保持当前 5 个底仓与现金理财配置不动，绝不追盘外已经偏贵的标的，也不额外加杠杆，继续观察明日开盘走势",
            ),
            (
                "cjk-3",
                "硕士学位论文答辩 PPT 改造方案（上海理工大学模板兼容版）",
                "已基于 11 月 30 日 15 页版完整同步并生成全新 20 页（16:9 宽屏）第四章专题汇报 PPT，严格沿用原版的暖灰底色与三色标签体系",
            ),
            (
                "cjk-4",
                "Read D:\\interview\\job_sync_profile.md and verify updates",
                "已完成 2026-12-06 晚间双源同步 + 公网自主寻源 + 官网 Playwright 核验与图表更新，在午后 325 家基线基础上净增 4 家经官网实测确认的企业",
            ),
        ] {
            rt.engine.ingest_webhook(
                &serde_json::json!({
                    "id": idx,
                    "title": title,
                    "source": "antigravity",
                    "status": "idle",
                    "progress": prog,
                }),
                Some(prev_anchor - 20.0),
            );
        }
        rt.engine.poll_once(Some(prev_anchor), false);
        rt.paint_and_present(false);
        if let Some(s) = rt.surface.as_ref() {
            let _ = write_bmp32(&out_dir.join("panel_zh_long_cjk_scroll.bmp"), s.phys_w, s.phys_h, &s.copy_bgra());
        }

        rt.fonts.destroy();
        drop(rt);
        GdiplusShutdown(gdi_token);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn win32_palettes_have_zero_yellow_and_blue_waiting() {
        for pal in [WinPalette::light(), WinPalette::dark()] {
            let wait_r = (pal.wait >> 16) & 0xFF;
            let wait_b = pal.wait & 0xFF;
            assert!(wait_b > wait_r && wait_b >= 200);

            let run_r = (pal.run >> 16) & 0xFF;
            let run_g = (pal.run >> 8) & 0xFF;
            let run_b = pal.run & 0xFF;
            assert!(run_g > run_r && run_g > run_b);

            let err_r = (pal.err >> 16) & 0xFF;
            let err_g = (pal.err >> 8) & 0xFF;
            assert!(err_r > err_g);

            let ov_r = (pal.overdue_fg >> 16) & 0xFF;
            let ov_g = (pal.overdue_fg >> 8) & 0xFF;
            assert!(ov_r > ov_g);
        }
    }

    #[test]
    fn source_brands_and_vector_geometries_are_valid() {
        let cases = [
            ("antigravity", "Antigravity"),
            ("claude", "Claude Code"),
            ("codex", "Codex"),
            ("git", "Git"),
            ("webhook", "Hook"),
        ];
        for (src, expected_lbl) in cases {
            let b = source_brand(src);
            assert_eq!(b.label, expected_lbl);
            match b.geometry {
                IconGeometry::Beziers(subs) => {
                    assert!(!subs.is_empty());
                    for sp in subs {
                        assert!(sp.len() >= 4 && (sp.len() - 1) % 3 == 0);
                    }
                }
                IconGeometry::Polygon(pts) => {
                    assert!(pts.len() >= 3);
                }
            }
        }
        assert!(source_brand("antigravity").uses_antigravity_gradient);
        assert_eq!(source_brand("claude").light_icon, rgb(217, 119, 87));
    }

    #[test]
    fn opacity_and_zh_cn_i18n_preserve_legibility() {
        let p60 = WinPalette::light().with_opacity(60);
        let panel_a = (p60.panel >> 24) & 0xFF;
        let card_a = (p60.card >> 24) & 0xFF;
        let text_a = (p60.text >> 24) & 0xFF;
        assert!(panel_a < 200 && panel_a >= 145);
        assert!(card_a > panel_a);
        assert_eq!(text_a, 255);

        let zh = UiStrings::for_lang("zh-CN");
        assert!(zh.is_zh);
        assert_eq!(zh.ack, "确认");
        assert_eq!(zh.format_island_summary(2, 1, 0), "2 运行中  ·  1 等待中");
        assert_eq!(zh.format_overdue(15), "15分+");
    }
}
