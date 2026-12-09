use crate::config::{RgbaColor, TrayConfig, TrayIconStyle, TrayTextSize};
use std::ffi::c_void;
use std::path::PathBuf;
use std::sync::OnceLock;
use windows_sys::Win32::UI::WindowsAndMessaging::{GetSystemMetrics, SM_CXSMICON};

const PIXEL_FORMAT_32BPP_ARGB: i32 = 0x0026_200A;
const SMOOTHING_MODE_ANTI_ALIAS: i32 = 4;
const PIXEL_OFFSET_MODE_HALF: i32 = 4;
const TEXT_RENDERING_ANTI_ALIAS_GRID_FIT: i32 = 4;
const UNIT_PIXEL: i32 = 2;
const FONT_STYLE_REGULAR: i32 = 0;
const FONT_STYLE_BOLD: i32 = 1;
const STRING_ALIGN_CENTER: i32 = 1;
const WRAP_MODE_TILE: i32 = 0;

#[repr(C)]
struct GdiplusStartupInput {
    gdiplus_version: u32,
    debug_event_callback: usize,
    suppress_background_thread: i32,
    suppress_external_codecs: i32,
}

#[repr(C)]
struct PointF {
    x: f32,
    y: f32,
}

#[repr(C)]
struct RectF {
    x: f32,
    y: f32,
    width: f32,
    height: f32,
}

#[link(name = "gdiplus")]
unsafe extern "system" {
    fn GdiplusStartup(
        token: *mut usize,
        input: *const GdiplusStartupInput,
        output: *mut c_void,
    ) -> i32;
    fn GdipCreateBitmapFromScan0(
        width: i32,
        height: i32,
        stride: i32,
        format: i32,
        scan0: *mut u8,
        bitmap: *mut *mut c_void,
    ) -> i32;
    fn GdipGetImageGraphicsContext(image: *mut c_void, graphics: *mut *mut c_void) -> i32;
    fn GdipSetSmoothingMode(graphics: *mut c_void, smoothing_mode: i32) -> i32;
    fn GdipSetPixelOffsetMode(graphics: *mut c_void, pixel_offset_mode: i32) -> i32;
    fn GdipSetTextRenderingHint(graphics: *mut c_void, hint: i32) -> i32;
    fn GdipGraphicsClear(graphics: *mut c_void, color: u32) -> i32;
    fn GdipCreateSolidFill(color: u32, brush: *mut *mut c_void) -> i32;
    fn GdipCreateLineBrush(
        point1: *const PointF,
        point2: *const PointF,
        color1: u32,
        color2: u32,
        wrap_mode: i32,
        line_gradient: *mut *mut c_void,
    ) -> i32;
    fn GdipCreatePen1(color: u32, width: f32, unit: i32, pen: *mut *mut c_void) -> i32;
    fn GdipCreatePath(brush_mode: i32, path: *mut *mut c_void) -> i32;
    fn GdipAddPathArc(
        path: *mut c_void,
        x: f32,
        y: f32,
        width: f32,
        height: f32,
        start_angle: f32,
        sweep_angle: f32,
    ) -> i32;
    fn GdipClosePathFigure(path: *mut c_void) -> i32;
    fn GdipFillPath(graphics: *mut c_void, brush: *mut c_void, path: *mut c_void) -> i32;
    fn GdipDrawPath(graphics: *mut c_void, pen: *mut c_void, path: *mut c_void) -> i32;
    fn GdipFillEllipse(
        graphics: *mut c_void,
        brush: *mut c_void,
        x: f32,
        y: f32,
        width: f32,
        height: f32,
    ) -> i32;
    fn GdipDrawEllipse(
        graphics: *mut c_void,
        pen: *mut c_void,
        x: f32,
        y: f32,
        width: f32,
        height: f32,
    ) -> i32;
    fn GdipCreateFontFamilyFromName(
        name: *const u16,
        font_collection: *mut c_void,
        font_family: *mut *mut c_void,
    ) -> i32;
    fn GdipCreateFont(
        font_family: *mut c_void,
        em_size: f32,
        style: i32,
        unit: i32,
        font: *mut *mut c_void,
    ) -> i32;
    fn GdipCreateStringFormat(
        format_attributes: i32,
        language: u16,
        format: *mut *mut c_void,
    ) -> i32;
    fn GdipSetStringFormatAlign(format: *mut c_void, align: i32) -> i32;
    fn GdipSetStringFormatLineAlign(format: *mut c_void, align: i32) -> i32;
    fn GdipDrawString(
        graphics: *mut c_void,
        string: *const u16,
        length: i32,
        font: *const c_void,
        layout_rect: *const RectF,
        string_format: *const c_void,
        brush: *const c_void,
    ) -> i32;
    fn GdipDeletePath(path: *mut c_void) -> i32;
    fn GdipDeletePen(pen: *mut c_void) -> i32;
    fn GdipDeleteBrush(brush: *mut c_void) -> i32;
    fn GdipDeleteFont(font: *mut c_void) -> i32;
    fn GdipDeleteFontFamily(font_family: *mut c_void) -> i32;
    fn GdipDeleteStringFormat(format: *mut c_void) -> i32;
    fn GdipDeleteGraphics(graphics: *mut c_void) -> i32;
    fn GdipDisposeImage(image: *mut c_void) -> i32;
}

static GDIPLUS_TOKEN: OnceLock<usize> = OnceLock::new();

fn ensure_gdiplus() {
    GDIPLUS_TOKEN.get_or_init(|| {
        let mut token = 0usize;
        let input = GdiplusStartupInput {
            gdiplus_version: 1,
            debug_event_callback: 0,
            suppress_background_thread: 0,
            suppress_external_codecs: 0,
        };
        unsafe {
            GdiplusStartup(&mut token, &input, std::ptr::null_mut());
        }
        token
    });
}

fn to_argb(c: RgbaColor) -> u32 {
    ((c.a as u32) << 24) | ((c.r as u32) << 16) | ((c.g as u32) << 8) | (c.b as u32)
}

fn to_wide_null(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(Some(0)).collect()
}

pub fn effective_tray_colors(percent: u8, cfg: &TrayConfig) -> (RgbaColor, RgbaColor) {
    let base_text = cfg.text_color.to_rgba();
    let base_bg = if percent >= cfg.danger_level {
        cfg.danger_color.to_rgba()
    } else if percent >= cfg.warning_level {
        cfg.warning_color.to_rgba()
    } else {
        cfg.bg_color.to_rgba()
    };
    (base_text, base_bg)
}

unsafe fn create_rounded_rect_path(x: f32, y: f32, w: f32, h: f32, r: f32) -> *mut c_void {
    let mut path: *mut c_void = std::ptr::null_mut();
    unsafe {
        GdipCreatePath(0, &mut path);
        let d = (r * 2.0).min(w).min(h).max(0.5);
        GdipAddPathArc(path, x, y, d, d, 180.0, 90.0);
        GdipAddPathArc(path, x + w - d, y, d, d, 270.0, 90.0);
        GdipAddPathArc(path, x + w - d, y + h - d, d, d, 0.0, 90.0);
        GdipAddPathArc(path, x, y + h - d, d, d, 90.0, 90.0);
        GdipClosePathFigure(path);
    }
    path
}

fn render_bitmap_gdiplus(size: usize, percent: u8, cfg: &TrayConfig) -> Vec<u8> {
    ensure_gdiplus();

    let (text_color, bg_color) = effective_tray_colors(percent, cfg);
    let mut bgra = vec![0u8; size * size * 4];
    let s = size as f32;

    unsafe {
        let mut bitmap: *mut c_void = std::ptr::null_mut();
        if GdipCreateBitmapFromScan0(
            size as i32,
            size as i32,
            (size * 4) as i32,
            PIXEL_FORMAT_32BPP_ARGB,
            bgra.as_mut_ptr(),
            &mut bitmap,
        ) != 0
            || bitmap.is_null()
        {
            return bgra;
        }

        let mut graphics: *mut c_void = std::ptr::null_mut();
        if GdipGetImageGraphicsContext(bitmap, &mut graphics) == 0 && !graphics.is_null() {
            GdipSetSmoothingMode(graphics, SMOOTHING_MODE_ANTI_ALIAS);
            GdipSetPixelOffsetMode(graphics, PIXEL_OFFSET_MODE_HALF);
            GdipSetTextRenderingHint(graphics, TEXT_RENDERING_ANTI_ALIAS_GRID_FIT);
            GdipGraphicsClear(graphics, 0x0000_0000);

            let pad = if size >= 24 { 1.0 } else { 0.5 };
            let box_size = s - pad * 2.0;

            let top_col = RgbaColor {
                r: bg_color.r.saturating_add(18),
                g: bg_color.g.saturating_add(18),
                b: bg_color.b.saturating_add(18),
                a: bg_color.a,
            };
            let bot_col = RgbaColor {
                r: bg_color.r.saturating_sub(20),
                g: bg_color.g.saturating_sub(20),
                b: bg_color.b.saturating_sub(20),
                a: bg_color.a,
            };

            let p1 = PointF { x: 0.0, y: pad };
            let p2 = PointF { x: 0.0, y: s - pad };
            let mut bg_brush: *mut c_void = std::ptr::null_mut();
            GdipCreateLineBrush(
                &p1,
                &p2,
                to_argb(top_col),
                to_argb(bot_col),
                WRAP_MODE_TILE,
                &mut bg_brush,
            );

            let mut border_pen: *mut c_void = std::ptr::null_mut();
            let ring_col = if cfg.transparent_bg {
                RgbaColor {
                    r: bg_color.r,
                    g: bg_color.g,
                    b: bg_color.b,
                    a: 230,
                }
            } else {
                RgbaColor {
                    r: 255,
                    g: 255,
                    b: 255,
                    a: 95,
                }
            };
            GdipCreatePen1(
                to_argb(ring_col),
                if size >= 24 { 1.2 } else { 1.0 },
                UNIT_PIXEL,
                &mut border_pen,
            );

            match cfg.icon_style {
                TrayIconStyle::Circle => {
                    if !cfg.transparent_bg && !bg_brush.is_null() {
                        GdipFillEllipse(graphics, bg_brush, pad, pad, box_size, box_size);
                    }
                    if cfg.draw_border && !border_pen.is_null() {
                        GdipDrawEllipse(graphics, border_pen, pad, pad, box_size, box_size);
                    }
                }
                style => {
                    let radius = match style {
                        TrayIconStyle::FluentRounded => (s * 0.25).max(3.5),
                        TrayIconStyle::Pill => (s * 0.40).max(5.0),
                        TrayIconStyle::ClassicSquare => 1.0,
                        TrayIconStyle::Circle => unreachable!(),
                    };
                    let path = create_rounded_rect_path(pad, pad, box_size, box_size, radius);
                    if !path.is_null() {
                        if !cfg.transparent_bg && !bg_brush.is_null() {
                            GdipFillPath(graphics, bg_brush, path);
                        }
                        if cfg.draw_border && !border_pen.is_null() {
                            GdipDrawPath(graphics, border_pen, path);
                        }
                        GdipDeletePath(path);
                    }
                }
            }

            if !bg_brush.is_null() {
                GdipDeleteBrush(bg_brush);
            }
            if !border_pen.is_null() {
                GdipDeletePen(border_pen);
            }

            // Crisp vector Segoe UI text
            let fg = if cfg.transparent_bg && percent >= cfg.warning_level {
                bg_color
            } else {
                text_color
            };
            let label = if cfg.show_percentage_text {
                format!("{}", percent.min(99))
            } else {
                "M".to_string()
            };

            let font_name = to_wide_null("Segoe UI");
            let mut family: *mut c_void = std::ptr::null_mut();
            if GdipCreateFontFamilyFromName(font_name.as_ptr(), std::ptr::null_mut(), &mut family)
                == 0
                && !family.is_null()
            {
                let ratio = match cfg.text_size {
                    TrayTextSize::Compact => 0.48,
                    TrayTextSize::Medium => 0.58,
                    TrayTextSize::Large => 0.68,
                };
                let em_size = (s * ratio).max(8.0);
                let style = if cfg.bold_text {
                    FONT_STYLE_BOLD
                } else {
                    FONT_STYLE_REGULAR
                };

                let mut font: *mut c_void = std::ptr::null_mut();
                if GdipCreateFont(family, em_size, style, UNIT_PIXEL, &mut font) == 0
                    && !font.is_null()
                {
                    let mut fmt: *mut c_void = std::ptr::null_mut();
                    // StringFormatFlagsNoWrap (0x1000) | NoClip (0x4000)
                    GdipCreateStringFormat(0x5000, 0, &mut fmt);
                    if !fmt.is_null() {
                        GdipSetStringFormatAlign(fmt, STRING_ALIGN_CENTER);
                        GdipSetStringFormatLineAlign(fmt, STRING_ALIGN_CENTER);

                        let mut txt_brush: *mut c_void = std::ptr::null_mut();
                        GdipCreateSolidFill(to_argb(fg), &mut txt_brush);
                        if !txt_brush.is_null() {
                            let rect = RectF {
                                x: -s * 0.1,
                                y: -s * 0.04,
                                width: s * 1.2,
                                height: s * 1.12,
                            };
                            let wtext = to_wide_null(&label);
                            GdipDrawString(
                                graphics,
                                wtext.as_ptr(),
                                -1,
                                font,
                                &rect,
                                fmt,
                                txt_brush,
                            );
                            GdipDeleteBrush(txt_brush);
                        }
                        GdipDeleteStringFormat(fmt);
                    }
                    GdipDeleteFont(font);
                }
                GdipDeleteFontFamily(family);
            }

            GdipDeleteGraphics(graphics);
        }

        GdipDisposeImage(bitmap);
    }

    bgra
}

fn encode_dib(size: usize, bgra_top_down: &[u8]) -> Vec<u8> {
    let pixel_bytes = size * size * 4;
    let row_stride_and = ((size + 31) / 32) * 4;
    let and_mask_bytes = row_stride_and * size;

    let mut out = Vec::with_capacity(40 + pixel_bytes + and_mask_bytes);
    out.extend_from_slice(&40u32.to_le_bytes());
    out.extend_from_slice(&(size as i32).to_le_bytes());
    out.extend_from_slice(&((size * 2) as i32).to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes());
    out.extend_from_slice(&32u16.to_le_bytes());
    out.extend_from_slice(&0u32.to_le_bytes());
    out.extend_from_slice(&(pixel_bytes as u32).to_le_bytes());
    out.extend_from_slice(&0i32.to_le_bytes());
    out.extend_from_slice(&0i32.to_le_bytes());
    out.extend_from_slice(&0u32.to_le_bytes());
    out.extend_from_slice(&0u32.to_le_bytes());

    let stride = size * 4;
    for y in (0..size).rev() {
        let start = y * stride;
        out.extend_from_slice(&bgra_top_down[start..start + stride]);
    }
    out.resize(out.len() + and_mask_bytes, 0);
    out
}

pub fn render_ico_bytes(percent: u8, cfg: &TrayConfig) -> Vec<u8> {
    let sm = unsafe { GetSystemMetrics(SM_CXSMICON) }.clamp(16, 48) as usize;
    let mut sizes = vec![sm];
    for extra in [16usize, 20, 24, 32] {
        if !sizes.contains(&extra) {
            sizes.push(extra);
        }
    }

    let dibs: Vec<(usize, Vec<u8>)> = sizes
        .into_iter()
        .map(|sz| {
            let bmp = render_bitmap_gdiplus(sz, percent, cfg);
            (sz, encode_dib(sz, &bmp))
        })
        .collect();

    let count = dibs.len() as u16;
    let header_len = 6 + (dibs.len() * 16);
    let mut out = Vec::with_capacity(header_len + dibs.iter().map(|(_, d)| d.len()).sum::<usize>());

    out.extend_from_slice(&0u16.to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes());
    out.extend_from_slice(&count.to_le_bytes());

    let mut offset = header_len as u32;
    for (sz, dib) in &dibs {
        out.push(if *sz >= 256 { 0 } else { *sz as u8 });
        out.push(if *sz >= 256 { 0 } else { *sz as u8 });
        out.push(0);
        out.push(0);
        out.extend_from_slice(&1u16.to_le_bytes());
        out.extend_from_slice(&32u16.to_le_bytes());
        out.extend_from_slice(&(dib.len() as u32).to_le_bytes());
        out.extend_from_slice(&offset.to_le_bytes());
        offset += dib.len() as u32;
    }

    for (_, dib) in dibs {
        out.extend_from_slice(&dib);
    }
    out
}

pub fn tray_cache_dir() -> PathBuf {
    let base = std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(std::env::temp_dir);
    let dir = base.join("MemReduct");
    let _ = std::fs::create_dir_all(&dir);
    dir
}

pub fn write_tray_icon_file(slot_b: bool, percent: u8, cfg: &TrayConfig) -> PathBuf {
    let filename = if slot_b { "tray_b.ico" } else { "tray_a.ico" };
    let path = tray_cache_dir().join(filename);
    let bytes = render_ico_bytes(percent, cfg);
    let _ = std::fs::write(&path, bytes);
    path
}