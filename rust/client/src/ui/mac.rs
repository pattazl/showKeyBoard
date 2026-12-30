//! macOS 原生浮窗（NSWindow + NSView 自绘）与事件循环。
//!
//! 对应原 Slint 的 `KeyOverlay` / `CtrlOverlay`：
//! - 无边框、透明背景、始终置顶、不抢焦点、不进入 Mission Control
//! - 圆角背景 + 可选 1px 边框 + 自定义字体/颜色，文本垂直居中、左对齐（左右各 4pt 边距）
//! - 渐隐通过 NSWindow.alphaValue 实现
//! - 定位使用 Quartz 顶部原点物理像素直接换算，避免 AppKit 自动夹紧/翻转带来的偏移
//!
//! 所有调用都发生在 UI 主线程（run_loop 内），因此视图绘制状态保存在线程局部表中，
//! 由 `set_*` 写入、`drawRect:` 读取。
#![allow(dead_code)]

use std::cell::RefCell;
use std::collections::HashMap;
use std::ffi::c_void;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::OnceLock;

use cocoa::base::{id, nil};
use cocoa::foundation::{NSAutoreleasePool, NSPoint, NSRect, NSSize, NSString};
use objc::declare::ClassDecl;
use objc::runtime::{Class, Object, Sel};
use objc::{class, msg_send, sel, sel_impl};

use super::Color;

/// NSStatusWindowLevel：高于普通窗口，低于系统弹窗/菜单
const NS_WINDOW_LEVEL_STATUS: i64 = 25;
const NS_COLLECTION_CAN_JOIN_ALL_SPACES: u64 = 1 << 0;
const NS_COLLECTION_STATIONARY: u64 = 1 << 4;
const NS_COLLECTION_FULLSCREEN_AUXILIARY: u64 = 1 << 8;
const NS_BACKING_BUFFERED: u64 = 2;
const NS_WINDOW_ANIMATION_NONE: i64 = 2;
/// NSStringDrawingUsesLineFragmentOrigin | NSStringDrawingUsesFontLeading
const NS_STRING_DRAWING_OPTS: u64 = 1 | 2;

/// 文本左右内边距（pt）
pub const TEXT_INSET_PT: f64 = 4.0;
/// 换行判定余量（pt）：吸收字形宽度的小数误差，避免内容刚好贴边时
/// 「测量判换行、绘制仍单行」或反之导致的窗口高度抖动。
pub const TEXT_SLACK_PT: f64 = 1.0;

/// 视图实际可用于文本的宽度（pt）。
///
/// 测量（ui.rs 的高度计算）与绘制（drawRect）必须调用同一个函数，
/// 否则两侧换行阈值不一致，会出现文字未换行但窗口已变成两行高的问题。
pub fn text_max_width_pt(view_w_pt: f64) -> f64 {
    (view_w_pt - 2.0 * TEXT_INSET_PT + TEXT_SLACK_PT).max(1.0)
}

struct ViewState {
    label: String,
    bg: Color,
    txt: Color,
    edge: Color,
    show_edge: bool,
    font_name: String,
    font_size: f32,
    font_weight: i32,
    corner: f32,
    /// 按下/释放示意图模式：Some 时视图只画示意图（不画背景/文本）
    press: Option<PressState>,
    /// 示意图填充色（取 guiBgcolor）
    press_color: Color,
    /// 示意图边框色（取 guiBgcolor 的反色）
    press_edge: Color,
    /// 示意图尺寸基准（物理像素，绘制时按 scale 换算成 pt）
    press_margin: i32,
    /// 当前显示器缩放（物理像素 -> pt）
    scale: f32,
}

/// 按下/释放状态示意图：椭圆表示鼠标，矩形表示键盘
#[derive(Clone, Copy, Default, PartialEq)]
pub struct PressState {
    pub mouse: bool,
    pub key: bool,
}

thread_local! {
    /// 以 NSView 指针为键保存绘制状态（UI 全在主线程，无需加锁）
    static VIEW_STATES: RefCell<HashMap<usize, ViewState>> =
        RefCell::new(HashMap::new());
}

// ---------------- 绘制 ----------------

fn ns_color(c: Color) -> id {
    unsafe {
        msg_send![class!(NSColor),
            colorWithCalibratedRed: (c.r as f64) / 255.0
            green: (c.g as f64) / 255.0
            blue: (c.b as f64) / 255.0
            alpha: (c.a as f64) / 255.0]
    }
}

/// 与 winutil::measure_text 共用同一字体构造，保证测量与渲染参数完全一致
fn make_font(name: &str, size: f32, weight: i32) -> id {
    crate::winutil::ns_font(name, size.max(1.0) as f64, weight >= 600)
}

extern "C" fn is_opaque(_this: &mut Object, _cmd: Sel) -> bool {
    false
}

type CTLineRef = *const c_void;
type CGContextRef = *mut c_void;

#[repr(C)]
#[derive(Clone, Copy)]
struct CGAffineTransform {
    a: f64,
    b: f64,
    c: f64,
    d: f64,
    tx: f64,
    ty: f64,
}

const CG_AFFINE_IDENTITY: CGAffineTransform = CGAffineTransform {
    a: 1.0,
    b: 0.0,
    c: 0.0,
    d: 1.0,
    tx: 0.0,
    ty: 0.0,
};

#[link(name = "CoreText", kind = "framework")]
extern "C" {
    fn CTLineCreateWithAttributedString(string: *const c_void) -> CTLineRef;
    fn CTLineGetTypographicBounds(
        line: CTLineRef,
        ascent: *mut f64,
        descent: *mut f64,
        leading: *mut f64,
    ) -> f64;
    fn CTLineGetImageBounds(line: CTLineRef, context: CGContextRef) -> NSRect;
    fn CTLineDraw(line: CTLineRef, context: CGContextRef);
}

#[link(name = "CoreGraphics", kind = "framework")]
extern "C" {
    fn CGContextSaveGState(c: CGContextRef);
    fn CGContextRestoreGState(c: CGContextRef);
    fn CGContextSetTextMatrix(c: CGContextRef, t: CGAffineTransform);
    fn CGContextSetTextPosition(c: CGContextRef, x: f64, y: f64);
}

#[link(name = "CoreFoundation", kind = "framework")]
extern "C" {
    fn CFRelease(cf: *const c_void);
}

/// 单行文本按字形真实轮廓（CTLine image bounds）垂直居中。
///
/// NSString 的行框居中对普通文字够用，但 🖱️ 等 emoji/symbol 的实际字形在
/// fallback 字体行框内会偏上；用 image bounds 反算 baseline 才能把可见轮廓居中。
/// 文本需要换行时返回 false，由调用方走 NSString 的多行绘制。
unsafe fn draw_single_line_centered(
    text: id,
    font: id,
    color: id,
    max_w: f64,
    bounds: NSRect,
) -> bool {
    // CoreText 使用自己的属性键；颜色交给 CGContext，NSColor 不作为 CTColor 传入。
    // 注意：kCTFontAttributeName 的实际取值是 "NSFont"（不是 "CTFont"），
    // 写错会静默回退到 Helvetica 12，导致单行文本字号/字体与多行绘制不一致。
    let key_font: id = NSString::alloc(nil).init_str("NSFont");
    let key_color: id = NSString::alloc(nil).init_str("CTForegroundColorFromContext");
    let ct_attrs: id = msg_send![class!(NSMutableDictionary), dictionary];
    let yes: id = msg_send![class!(NSNumber), numberWithBool: true];
    let _: () = msg_send![ct_attrs, setObject: font forKey: key_font];
    let _: () = msg_send![ct_attrs, setObject: yes forKey: key_color];
    let _: () = msg_send![key_font, release];
    let _: () = msg_send![key_color, release];

    let attr_text: id = msg_send![class!(NSAttributedString), alloc];
    let attr_text: id = msg_send![attr_text, initWithString: text attributes: ct_attrs];
    if attr_text == nil {
        return false;
    }
    let line = CTLineCreateWithAttributedString(attr_text as *const c_void);
    if line.is_null() {
        let _: () = msg_send![attr_text, release];
        return false;
    }

    let mut ascent = 0.0f64;
    let mut descent = 0.0f64;
    let mut leading = 0.0f64;
    let width = CTLineGetTypographicBounds(line, &mut ascent, &mut descent, &mut leading);
    // 与测量共用同一阈值：max_w 已包含 TEXT_SLACK_PT，超过即换行，交回多行绘制
    if width > max_w {
        CFRelease(line);
        let _: () = msg_send![attr_text, release];
        return false;
    }

    let ns_ctx: id = msg_send![class!(NSGraphicsContext), currentContext];
    let ctx: CGContextRef = if ns_ctx == nil {
        std::ptr::null_mut()
    } else {
        msg_send![ns_ctx, CGContext]
    };
    if ctx.is_null() {
        CFRelease(line);
        let _: () = msg_send![attr_text, release];
        return false;
    }

    CGContextSaveGState(ctx);
    CGContextSetTextMatrix(ctx, CG_AFFINE_IDENTITY);
    let image = CTLineGetImageBounds(line, ctx);
    let mid_y = bounds.origin.y + bounds.size.height * 0.5;
    let baseline = if image.size.width > 0.0 && image.size.height > 0.0 {
        // image bounds 以 baseline 为原点：把可见轮廓的中心对齐窗口中心
        mid_y - (image.origin.y + image.size.height * 0.5)
    } else {
        // 空白文本没有字形轮廓，退回 typographic bounds
        mid_y + (descent - ascent) * 0.5
    };
    // CoreText 默认使用当前 CGContext 的填充色
    let _: () = msg_send![color, setFill];
    CGContextSetTextPosition(ctx, bounds.origin.x + 4.0, baseline);
    CTLineDraw(line, ctx);
    CGContextRestoreGState(ctx);

    CFRelease(line);
    let _: () = msg_send![attr_text, release];
    true
}

extern "C" fn draw_rect(this: &mut Object, _cmd: Sel, _dirty: NSRect) {
    unsafe {
        let bounds: NSRect = msg_send![this, bounds];
        let key = (this as *mut Object) as usize;
        // 按下/释放示意图：矩形=键盘、椭圆=鼠标，填充 guiBgcolor，1px 反色边框。
        // 描边居中在路径上，各边内缩 0.5pt 避免被视图裁掉一半。
        let press = VIEW_STATES.with(|m| {
            m.borrow()
                .get(&key)
                .map(|s| (s.press, s.press_color, s.press_edge, s.press_margin, s.scale))
        });
        if let Some((Some(press), color, edge, margin, scale)) = press {
            let sc = if scale > 0.0 { scale as f64 } else { 1.0 };
            let m = margin as f64 / sc;
            if m > 0.0 {
                let mouse_w = (m * 4.5).max(1.0); // 鼠标形状宽度 = guiMargin * 4.5
                let key_w = (m * 9.0).max(1.0);   // 键盘形状宽度 = guiMargin * 9
                let sh = (m * 3.0).max(1.0);      // 高度 = guiMargin * 3
                let gap = m * 2.0;                // 两个形状间距 = guiMargin * 2
                // 填充不透明度交给窗口 alphaValue（guiOpacity）统一控制，避免二次衰减
                let fill = ns_color(Color::from_argb_u8(255, color.r, color.g, color.b));
                let stroke = ns_color(edge);
                if press.mouse {
                    let inner = NSSize::new((mouse_w - 1.0).max(1.0), (sh - 1.0).max(1.0));
                    let r = NSRect::new(NSPoint::new(0.5, 0.5), inner);
                    let path: id =
                        msg_send![class!(NSBezierPath), bezierPathWithOvalInRect: r];
                    let _: () = msg_send![fill, setFill];
                    let _: () = msg_send![path, fill];
                    let _: () = msg_send![stroke, setStroke];
                    let _: () = msg_send![path, setLineWidth: 1.0f64];
                    let _: () = msg_send![path, stroke];
                }
                if press.key {
                    let inner = NSSize::new((key_w - 1.0).max(1.0), (sh - 1.0).max(1.0));
                    let r = NSRect::new(NSPoint::new(mouse_w + gap + 0.5, 0.5), inner);
                    let path: id = msg_send![class!(NSBezierPath), bezierPathWithRect: r];
                    let _: () = msg_send![fill, setFill];
                    let _: () = msg_send![path, fill];
                    let _: () = msg_send![stroke, setStroke];
                    let _: () = msg_send![path, setLineWidth: 1.0f64];
                    let _: () = msg_send![path, stroke];
                }
            }
            return;
        }
        let state = VIEW_STATES.with(|m| {
            m.borrow().get(&key).map(|s| {
                (
                    s.label.clone(),
                    s.bg,
                    s.txt,
                    s.edge,
                    s.show_edge,
                    s.font_name.clone(),
                    s.font_size,
                    s.font_weight,
                    s.corner,
                )
            })
        });
        let Some((
            label,
            bg,
            txt,
            edge,
            show_edge,
            font_name,
            font_size,
            font_weight,
            corner,
        )) = state
        else {
            return;
        };

        // 背景（圆角，alpha=0 表示透明背景）
        let path: id = msg_send![class!(NSBezierPath),
            bezierPathWithRoundedRect: bounds
            xRadius: corner as f64
            yRadius: corner as f64];
        if bg.a > 0 {
            let c = ns_color(bg);
            let _: () = msg_send![c, setFill];
            let _: () = msg_send![path, fill];
        }
        if show_edge {
            // 描边居中在路径上，直接用整块 bounds 会被视图裁掉一半；
            // 内缩 0.5pt 让 1px 边框完整落在可视区内
            let border_rect = NSRect::new(
                NSPoint::new(0.5, 0.5),
                NSSize::new(
                    (bounds.size.width - 1.0).max(1.0),
                    (bounds.size.height - 1.0).max(1.0),
                ),
            );
            let border_path: id = msg_send![class!(NSBezierPath),
                bezierPathWithRoundedRect: border_rect
                xRadius: (corner - 0.5).max(0.0)
                yRadius: (corner - 0.5).max(0.0)];
            let c = ns_color(edge);
            let _: () = msg_send![c, setStroke];
            let _: () = msg_send![border_path, setLineWidth: 1.0f64];
            let _: () = msg_send![border_path, stroke];
        }
        if label.is_empty() {
            return;
        }

        // 文本属性：NSFontAttributeName / NSForegroundColorAttributeName
        let font = make_font(&font_name, font_size, font_weight);
        let color = ns_color(txt);
        let key_font: id = NSString::alloc(nil).init_str("NSFont");
        let key_color: id = NSString::alloc(nil).init_str("NSColor");
        let attrs: id = msg_send![class!(NSMutableDictionary), dictionary];
        let _: () = msg_send![attrs, setObject: font forKey: key_font];
        let _: () = msg_send![attrs, setObject: color forKey: key_color];
        let _: () = msg_send![key_font, release];
        let _: () = msg_send![key_color, release];

        let text: id = NSString::alloc(nil).init_str(&label);
        let max_w = text_max_width_pt(bounds.size.width);
        if !label.contains('\n')
            && !label.contains('\r')
            && draw_single_line_centered(text, font, color, max_w, bounds)
        {
            let _: () = msg_send![text, release];
            return;
        }
        let text_rect: NSRect = msg_send![text,
            boundingRectWithSize: NSSize::new(max_w, 1.0e7)
            options: NS_STRING_DRAWING_OPTS
            attributes: attrs];
        let th = text_rect.size.height.max(1.0);
        let ty = bounds.origin.y + (bounds.size.height - th) * 0.5;
        let draw = NSRect::new(
            NSPoint::new(bounds.origin.x + 4.0, ty),
            NSSize::new(max_w, th),
        );
        // 与测量（boundingRectWithSize）显式使用同一组 options：
        // 行框一致，emoji/symbol 触发字体 fallback 撑高行框时也能垂直居中
        let _: () = msg_send![text,
            drawWithRect: draw
            options: NS_STRING_DRAWING_OPTS
            attributes: attrs];
        let _: () = msg_send![text, release];
    }
}

fn view_class() -> &'static Class {
    static CLS: OnceLock<&'static Class> = OnceLock::new();
    CLS.get_or_init(|| unsafe {
        let mut decl = ClassDecl::new("SkbPopupView", class!(NSView))
            .expect("register SkbPopupView failed");
        decl.add_method(
            sel!(drawRect:),
            draw_rect as extern "C" fn(&mut Object, Sel, NSRect),
        );
        decl.add_method(
            sel!(isOpaque),
            is_opaque as extern "C" fn(&mut Object, Sel) -> bool,
        );
        decl.register()
    })
}

// ---------------- 浮窗 ----------------

pub struct PopupWindow {
    win: id,
    view: id,
}

impl PopupWindow {
    pub fn new(_id: usize) -> Option<PopupWindow> {
        unsafe {
            let frame = NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(10.0, 10.0));
            let win: id = msg_send![class!(NSWindow), alloc];
            // styleMask = 0（无边框）：不会抢焦点，也不显示标题栏
            let win: id = msg_send![win,
                initWithContentRect: frame
                styleMask: 0u64
                backing: NS_BACKING_BUFFERED
                defer: false];
            if win == nil {
                return None;
            }
            let _: () = msg_send![win, setReleasedWhenClosed: false];
            let _: () = msg_send![win, setOpaque: false];
            let clear: id = msg_send![class!(NSColor), clearColor];
            let _: () = msg_send![win, setBackgroundColor: clear];
            let _: () = msg_send![win, setHasShadow: false];
            let _: () = msg_send![win, setLevel: NS_WINDOW_LEVEL_STATUS];
            let _: () = msg_send![win,
                setCollectionBehavior: (NS_COLLECTION_CAN_JOIN_ALL_SPACES
                    | NS_COLLECTION_STATIONARY
                    | NS_COLLECTION_FULLSCREEN_AUXILIARY)];
            let _: () = msg_send![win, setHidesOnDeactivate: false];
            let _: () = msg_send![win, setIgnoresMouseEvents: true];
            let _: () = msg_send![win, setAnimationBehavior: NS_WINDOW_ANIMATION_NONE];

            let cls = view_class();
            let view: id = msg_send![cls, alloc];
            let view: id = msg_send![view, initWithFrame: frame];
            if view == nil {
                let _: () = msg_send![win, release];
                return None;
            }
            // setContentView: 会 retain，随后释放我们自己的引用
            let _: () = msg_send![win, setContentView: view];
            let _: () = msg_send![view, release];

            VIEW_STATES.with(|m| {
                m.borrow_mut().insert(
                    view as usize,
                    ViewState {
                        label: String::new(),
                        bg: Color::default(),
                        txt: Color::from_argb_u8(255, 255, 255, 255),
                        edge: Color::default(),
                        show_edge: false,
                        font_name: String::new(),
                        font_size: 20.0,
                        font_weight: 400,
                        corner: 0.0,
                        press: None,
                        press_color: Color::default(),
                        press_edge: Color::default(),
                        press_margin: 0,
                        scale: 1.0,
                    },
                );
            });
            Some(PopupWindow { win, view })
        }
    }

    fn update(&self, f: impl FnOnce(&mut ViewState)) {
        let key = self.view as usize;
        VIEW_STATES.with(|m| {
            if let Some(st) = m.borrow_mut().get_mut(&key) {
                f(st);
            }
        });
        unsafe {
            let _: () = msg_send![self.view, setNeedsDisplay: true];
        }
    }

    pub fn set_label(&self, s: &str) {
        let s = s.to_string();
        self.update(|st| st.label = s);
    }

    pub fn set_bg_color(&self, c: Color) {
        self.update(|st| st.bg = c);
    }

    pub fn set_txt_color(&self, c: Color) {
        self.update(|st| st.txt = c);
    }

    pub fn set_edge_color(&self, c: Color) {
        self.update(|st| st.edge = c);
    }

    pub fn set_show_edge(&self, b: bool) {
        self.update(|st| st.show_edge = b);
    }

    pub fn set_font_name(&self, name: &str) {
        let name = name.to_string();
        self.update(|st| st.font_name = name);
    }

    pub fn set_font_size(&self, px: i32) {
        self.update(|st| st.font_size = px as f32);
    }

    pub fn set_font_weight(&self, weight: i32) {
        self.update(|st| st.font_weight = weight);
    }

    /// 原生 AppKit 坐标本身就是点（pt），Retina 由系统处理；这里仅记录缩放，
    /// 供「按下/释放示意图」把物理像素换算成 pt。
    pub fn set_scale(&self, scale: f32) {
        let s = if scale > 0.0 { scale } else { 1.0 };
        self.update(|st| st.scale = s);
    }

    /// 切换为「按下/释放状态示意图」模式：视图只画形状，
    /// 整体不透明度用 NSWindow.alphaValue 承载（对应 Windows 的 layered alpha）。
    pub fn set_press_mode(&self, margin: i32, color: Color, opacity: u8) {
        // 边框取 guiBgcolor 的反色，1px 实线
        let edge = Color::from_argb_u8(255, 255 - color.r, 255 - color.g, 255 - color.b);
        self.update(|st| {
            st.press = Some(PressState::default());
            st.press_color = color;
            st.press_edge = edge;
            st.press_margin = margin.max(0);
            st.label.clear();
            st.bg = Color::default();
            st.show_edge = false;
        });
        unsafe {
            let _: () = msg_send![self.win, setAlphaValue: (opacity as f64 / 255.0).clamp(0.0, 1.0)];
        }
    }

    /// 更新鼠标/键盘按下状态，返回状态是否发生变化（未变化时不重绘）
    pub fn set_press_state(&self, mouse: bool, key: bool) -> bool {
        let want = PressState { mouse, key };
        let changed = VIEW_STATES.with(|m| {
            m.borrow()
                .get(&(self.view as usize))
                .map(|st| st.press.map(|p| p != want).unwrap_or(false))
                .unwrap_or(false)
        });
        if !changed {
            return false;
        }
        self.update(|st| {
            if st.press.is_some() {
                st.press = Some(want);
            }
        });
        true
    }

    pub fn set_corner_radius(&self, r: f32) {
        self.update(|st| st.corner = r.max(0.0));
    }

    /// 用 Quartz 顶部原点物理像素定位（x 为屏幕左侧绝对坐标）。
    /// `y_from_visible_top=true` 时 y 表示「菜单栏下方可视区顶部」的偏移。
    pub fn set_frame(
        &self,
        x: i32,
        y: i32,
        w: u32,
        h: u32,
        scale: f32,
        y_from_visible_top: bool,
    ) {
        let scale = if scale > 0.0 { scale as f64 } else { 1.0 };
        let w_pt = (w as f64 / scale).round().max(1.0);
        let h_pt = (h as f64 / scale).round().max(1.0);
        let x_pt = (x as f64 / scale).round();
        let mut y_top_pt = (y as f64 / scale).round();
        if y_from_visible_top {
            y_top_pt +=
                crate::winutil::screen_visible_top_physical(x, y, scale) as f64 / scale;
        }
        // AppKit 全局坐标以主屏左下角为原点，Quartz 顶部原点需翻转
        let screen_h = core_graphics::display::CGDisplay::main().bounds().size.height;
        let y_appkit = screen_h - y_top_pt - h_pt;
        unsafe {
            let rect =
                NSRect::new(NSPoint::new(x_pt, y_appkit), NSSize::new(w_pt, h_pt));
            // 位置与尺寸一次提交，避免分步设置导致 frame 被重算
            let _: () = msg_send![self.win, setFrame: rect display: cocoa::base::YES];
        }
    }

    pub fn set_fade(&self, alpha: f32) {
        unsafe {
            let _: () = msg_send![self.win, setAlphaValue: alpha.clamp(0.0, 1.0) as f64];
        }
    }

    pub fn show(&self) {
        unsafe {
            let _: () = msg_send![self.win, orderFrontRegardless];
        }
    }

    /// 重新声明置顶层级（与按键浮窗一致），供状态刷新时调用。
    /// 不调用 orderFrontRegardless：隐藏状态下重新排序会把窗口显示出来。
    pub fn set_topmost(&self) {
        unsafe {
            let _: () = msg_send![self.win, setLevel: NS_WINDOW_LEVEL_STATUS];
        }
    }

    pub fn hide(&self) {
        unsafe {
            let _: () = msg_send![self.win, orderOut: nil];
        }
    }

    /// 每帧复查窗口样式：点击穿透 + 始终置顶
    pub fn apply_styles(&self, click_through: bool) {
        unsafe {
            let _: () = msg_send![self.win, setIgnoresMouseEvents: click_through];
            let _: () = msg_send![self.win, setLevel: NS_WINDOW_LEVEL_STATUS];
        }
    }
}

impl Drop for PopupWindow {
    fn drop(&mut self) {
        let key = self.view as usize;
        // 先移除绘制状态，再销毁窗口：状态表以裸 view 指针为键，
        // 若先 release 再移除，销毁过程中该地址可能被系统复用给新视图，
        // 移除就会误删新窗口的状态（内容丢失/串图）
        VIEW_STATES.with(|m| {
            m.borrow_mut().remove(&key);
        });
        unsafe {
            let _: () = msg_send![self.win, orderOut: nil];
            let _: () = msg_send![self.win, close];
            let _: () = msg_send![self.win, release];
        }
    }
}

/// relayout 用：直接用原生 frame 重建窗口位置（不经过 winit 的坐标换算）
pub fn set_native_frame(
    comp: &PopupWindow,
    x: i32,
    y: i32,
    w: i32,
    h: i32,
    scale: f32,
    y_from_visible_top: bool,
) {
    comp.set_frame(
        x,
        y,
        w.max(1) as u32,
        h.max(1) as u32,
        scale,
        y_from_visible_top,
    );
}

// ---------------- 事件循环 ----------------

static EXIT: AtomicBool = AtomicBool::new(false);

/// 请求退出 UI 主循环（托盘菜单 / 跨夜重启使用）
pub fn request_exit() {
    EXIT.store(true, Ordering::Relaxed);
}

/// UI 主循环：每轮调用一次 `tick`，再派发一轮 AppKit 事件。
///
/// 不能用 CFRunLoopRunInMode 单纯泵 run loop：NSStatusItem 的点击、菜单弹出、
/// 悬浮提示都依赖 NSApplication 的事件分发（等价 `-[NSApplication run]` 内部的
/// nextEventMatchingMask + sendEvent），只泵 run loop 时图标可见但点击无响应。
/// 每轮都建独立的 autorelease pool，避免长期运行堆积自动释放对象。
/// tick 返回值为下次事件等待时长（毫秒）：空闲时拉长，活跃时缩短，
/// 与 Windows SetTimer 动态降频语义一致。
pub fn run_loop(mut tick: Box<dyn FnMut() -> u32>) {
    unsafe {
        let app: id = msg_send![class!(NSApplication), sharedApplication];
        if app != nil {
            // NSApplicationActivationPolicyAccessory = 1（菜单栏应用）
            let _: () = msg_send![app, setActivationPolicy: 1i64];
            let _: () = msg_send![app, finishLaunching];
        }
        // NSDefaultRunLoopMode 的取值就是 "kCFRunLoopDefaultMode"
        let mode: id = NSString::alloc(nil).init_str("kCFRunLoopDefaultMode");
        while !EXIT.load(Ordering::Relaxed) {
            let pool: id = NSAutoreleasePool::new(nil);
            let next_ms = tick();
            // 空闲（next_ms>=200）时拉长事件等待时长，避免忙等造成 CPU 占用；
            // 活跃（20ms）时保持原响应度。默认 20ms 与原行为一致。
            let wait_s = (next_ms.max(20) as f64) / 1000.0;
            let until: id =
                msg_send![class!(NSDate), dateWithTimeIntervalSinceNow: wait_s];
            let event: id = msg_send![app,
                nextEventMatchingMask: u64::MAX
                untilDate: until
                inMode: mode
                dequeue: true];
            if event != nil {
                let _: () = msg_send![app, sendEvent: event];
            }
            let _: () = msg_send![app, updateWindows];
            let _: () = msg_send![pool, release];
        }
        let _: () = msg_send![mode, release];
    }
}
