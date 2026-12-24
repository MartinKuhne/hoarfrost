//! Pure-quad vector icon primitives guaranteeing host-independent glyph geometry and optical centering (`UIF-PRIN-006`, `UIF-PRIN-001`).
//!
//! Every pictogram in the `G-6` symbol inventory is constructed here from
//! antialiased [`renderer::Quad`] primitives so icons render identically across
//! hosts with zero font-fallback dependency, full [`Palette`](crate::token::color::Palette)
//! tintability, and symmetric vertical ink bounds centred on their slot.
//!
//! Unit tests live in the sibling `vector_icon_tests.rs` sidecar.

use crate::layout::optical::{OpticalInset, optical_shift};
use crate::token::shape;
use iced::advanced::layout::{self, Layout};
use iced::advanced::renderer;
use iced::advanced::widget::{Tree, Widget};
use iced::mouse;
use iced::{Background, Border, Color, Element, Length, Point, Rectangle, Shadow, Size};

/// Default stroke proportion relative to the icon slot's shorter side.
const STROKE_RATIO: f32 = 0.11;

/// Minimum stroke width so hairlines never vanish at compact rungs.
const MIN_STROKE: f32 = shape::BORDER_HAIRLINE;

/// Maximum stroke width so large slots keep crisp line weight.
const MAX_STROKE: f32 = shape::BORDER_FOCUS;

/// Sub-pixel sampling density along diagonal strokes (capsules per logical pixel).
const SAMPLES_PER_PIXEL: f32 = 3.0;

/// Logical scanline thickness for filled polygons.
const SCANLINE_STEP: f32 = 0.5;

/// Optical horizontal base-to-apex inset difference for side-pointing transport triangles (`UIF-PRIN-006`).
const TRIANGLE_OPTICAL_BIAS: f32 = 0.06;

/// One resolved quad belonging to a [`VectorIcon`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct IconQuad {
    /// Bounding rectangle of the primitive in logical coordinates.
    pub bounds: Rectangle,
    /// Solid fill colour (`Color::TRANSPARENT` for stroke-only rings/frames).
    pub fill: Color,
    /// Border radius and stroke definition.
    pub border: Border,
}

impl IconQuad {
    /// Convert into an antialiased [`renderer::Quad`] (`snap: false` for sub-pixel accuracy).
    #[must_use]
    pub fn to_renderer_quad(self) -> renderer::Quad {
        renderer::Quad {
            bounds: self.bounds,
            border: self.border,
            shadow: Shadow::default(),
            snap: false,
        }
    }
}

/// Host-independent vector icon vocabulary closing the `G-6` symbol-font gap (`UIF-PRIN-006`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum VectorIcon {
    /// Checkmark (`✓`, `U+2713`).
    Check,
    /// Multiplication / close cross (`×` `U+00D7`, `✕` `U+2715`).
    Close,
    /// Horizontal minus dash (`−`, `U+2212`).
    Minus,
    /// Symmetric plus cross (`+`).
    Plus,
    /// Downward V-chevron (`▾`, `U+25BE`).
    ChevronDown,
    /// Upward V-chevron (`▴`, `U+25B4`).
    ChevronUp,
    /// Leftward V-chevron (`<`).
    ChevronLeft,
    /// Rightward V-chevron (`>`).
    ChevronRight,
    /// Filled upward sort triangle (`▲`, `U+25B2`).
    TriangleUp,
    /// Filled downward sort triangle (`▼`, `U+25BC`).
    TriangleDown,
    /// Filled leftward pagination triangle (`◀`, `U+25C0`).
    TriangleLeft,
    /// Filled rightward pagination triangle (`▶`, `U+25B6`).
    TriangleRight,
    /// Skip-to-first transport glyph (`⏮`, `U+23EE`).
    SkipFirst,
    /// Skip-to-last transport glyph (`⏭`, `U+23ED`).
    SkipLast,
    /// Filled five-pointed rating star (`★`, `U+2605`).
    StarFilled,
    /// Outlined five-pointed rating star (`☆`, `U+2606`).
    StarEmpty,
    /// Warning triangle with exclamation mark (`⚠`, `U+26A0`).
    Warning,
    /// Standalone exclamation mark (`!`).
    Exclamation,
    /// Circled information glyph (`ⓘ`, `U+24D8`).
    Info,
    /// Solid status / radio indicator dot (`●` `U+25CF`, `•` `U+2022`).
    Dot,
    /// Horizontal midline three-dot overflow ellipsis (`⋯`, `U+22EF`).
    EllipsisH,
    /// Three-bar navigation toggle (`☰`, `U+2630`).
    Hamburger,
    /// Magnifying glass (`🔍` `U+1F50D`, `⌕` `U+2315`).
    Search,
    /// Password reveal eye (`👁`, `U+1F441`).
    Eye,
    /// User avatar silhouette (`👤`, `U+1F464`).
    Person,
    /// Calendar sheet (`📅` `U+1F4C5`, `🗓` `U+1F5D3`).
    Calendar,
    /// Clock face with hands (`🕒`, `U+1F552`).
    Clock,
    /// Overlapping copy sheets (`📋`, `U+1F4CB`).
    Copy,
    /// Locked pushpin (`📌`, `U+1F4CC`).
    Pin,
    /// Unpinned hollow-head pin (`📍`, `U+1F4CD`).
    Unpin,
    /// Return / Enter corner arrow (`↵`, `U+21B5`).
    ReturnKey,
    /// Outlined empty-state square (`▢`, `U+25A2`).
    Square,
    /// Document page with lines (`🗎`, `U+1F5CE`).
    Document,
    /// Outlined checkbox with tick (`☑`, `U+2611`).
    CheckBox,
    /// Settings gear wheel (`⚙`, `U+2699`).
    Gear,
    /// Circled help question mark (`❓`, `U+2753`).
    Question,
    /// Grid preview tile with ruled rows (`▤`, `U+25A4`).
    GridTile,
    /// Diagonal edit pencil (`✎`, `U+270E`).
    EditPencil,
}

impl VectorIcon {
    /// Every icon variant in declaration order, used by exhaustive geometry gates.
    pub const ALL: [Self; 38] = [
        Self::Check,
        Self::Close,
        Self::Minus,
        Self::Plus,
        Self::ChevronDown,
        Self::ChevronUp,
        Self::ChevronLeft,
        Self::ChevronRight,
        Self::TriangleUp,
        Self::TriangleDown,
        Self::TriangleLeft,
        Self::TriangleRight,
        Self::SkipFirst,
        Self::SkipLast,
        Self::StarFilled,
        Self::StarEmpty,
        Self::Warning,
        Self::Exclamation,
        Self::Info,
        Self::Dot,
        Self::EllipsisH,
        Self::Hamburger,
        Self::Search,
        Self::Eye,
        Self::Person,
        Self::Calendar,
        Self::Clock,
        Self::Copy,
        Self::Pin,
        Self::Unpin,
        Self::ReturnKey,
        Self::Square,
        Self::Document,
        Self::CheckBox,
        Self::Gear,
        Self::Question,
        Self::GridTile,
        Self::EditPencil,
    ];

    /// Resolve a Unicode symbol character (including all 26 `G-6` icon codepoints) to its drawn [`VectorIcon`].
    #[must_use]
    pub const fn from_codepoint(ch: char) -> Option<Self> {
        match ch {
            '\u{2713}' => Some(Self::Check),
            '\u{00D7}' | '\u{2715}' => Some(Self::Close),
            '\u{2212}' => Some(Self::Minus),
            '+' => Some(Self::Plus),
            '\u{25BE}' => Some(Self::ChevronDown),
            '\u{25B4}' => Some(Self::ChevronUp),
            '<' | '\u{2039}' => Some(Self::ChevronLeft),
            '>' | '\u{203A}' | '\u{25B8}' => Some(Self::ChevronRight),
            '\u{25B2}' => Some(Self::TriangleUp),
            '\u{25BC}' => Some(Self::TriangleDown),
            '\u{25C0}' => Some(Self::TriangleLeft),
            '\u{25B6}' => Some(Self::TriangleRight),
            '\u{23EE}' => Some(Self::SkipFirst),
            '\u{23ED}' => Some(Self::SkipLast),
            '\u{2605}' => Some(Self::StarFilled),
            '\u{2606}' => Some(Self::StarEmpty),
            '\u{26A0}' => Some(Self::Warning),
            '!' => Some(Self::Exclamation),
            '\u{24D8}' => Some(Self::Info),
            '\u{25CF}' | '\u{2022}' => Some(Self::Dot),
            '\u{22EF}' => Some(Self::EllipsisH),
            '\u{2630}' => Some(Self::Hamburger),
            '\u{1F50D}' | '\u{2315}' => Some(Self::Search),
            '\u{1F441}' => Some(Self::Eye),
            '\u{1F464}' => Some(Self::Person),
            '\u{1F4C5}' | '\u{1F5D3}' => Some(Self::Calendar),
            '\u{1F552}' => Some(Self::Clock),
            '\u{1F4CB}' => Some(Self::Copy),
            '\u{1F4CC}' => Some(Self::Pin),
            '\u{1F4CD}' => Some(Self::Unpin),
            '\u{21B5}' => Some(Self::ReturnKey),
            '\u{25A2}' => Some(Self::Square),
            '\u{1F5CE}' => Some(Self::Document),
            '\u{2611}' => Some(Self::CheckBox),
            '\u{2699}' => Some(Self::Gear),
            '\u{2753}' => Some(Self::Question),
            '\u{25A4}' => Some(Self::GridTile),
            '\u{270E}' => Some(Self::EditPencil),
            _ => None,
        }
    }

    /// Resolve a single-glyph string or semantic icon slug to a [`VectorIcon`].
    #[must_use]
    pub fn from_glyph(s: &str) -> Option<Self> {
        let trimmed = s.trim();
        let mut chars = trimmed.chars();
        if let (Some(ch), None) = (chars.next(), chars.next()) {
            return Self::from_codepoint(ch);
        }
        match trimmed {
            "check" => Some(Self::Check),
            "close" => Some(Self::Close),
            "minus" => Some(Self::Minus),
            "plus" => Some(Self::Plus),
            "chevron-down" => Some(Self::ChevronDown),
            "chevron-up" => Some(Self::ChevronUp),
            "chevron-left" => Some(Self::ChevronLeft),
            "chevron-right" => Some(Self::ChevronRight),
            "search" => Some(Self::Search),
            "warning" => Some(Self::Warning),
            "info" => Some(Self::Info),
            "calendar" => Some(Self::Calendar),
            "clock" => Some(Self::Clock),
            "copy" => Some(Self::Copy),
            "pin" => Some(Self::Pin),
            "unpin" => Some(Self::Unpin),
            "person" => Some(Self::Person),
            "document" => Some(Self::Document),
            "settings" => Some(Self::Gear),
            "help" => Some(Self::Question),
            "tile" => Some(Self::GridTile),
            _ => None,
        }
    }
}

/// Whether `ch` is guaranteed by drawn [`VectorIcon`] geometry (`G-6`).
#[must_use]
pub const fn covers(ch: char) -> bool {
    VectorIcon::from_codepoint(ch).is_some()
}

/// Paint `icon` centred inside `bounds` in `color` using pure [`renderer::Renderer::fill_quad`] calls.
pub fn draw_icon<R: renderer::Renderer>(
    renderer: &mut R,
    icon: VectorIcon,
    bounds: Rectangle,
    color: Color,
) {
    for q in icon_quads(icon, bounds, color) {
        renderer.fill_quad(q.to_renderer_quad(), Background::Color(q.fill));
    }
}

/// Build a fixed-square [`Element`] painting `icon` at `side × side` logical pixels in `color`.
#[must_use]
pub fn icon_element<'a, Message, Theme, Renderer>(
    icon: VectorIcon,
    side: f32,
    color: Color,
) -> Element<'a, Message, Theme, Renderer>
where
    Message: 'a,
    Theme: 'a,
    Renderer: renderer::Renderer + 'a,
{
    Element::new(IconWidget::new(icon, Size::new(side, side), Some(color)))
}

/// Build a fixed-square [`Element`] painting `icon` at `side × side` logical pixels using the parent's `renderer::Style::text_color`.
#[must_use]
pub fn icon_element_inherited<'a, Message, Theme, Renderer>(
    icon: VectorIcon,
    side: f32,
) -> Element<'a, Message, Theme, Renderer>
where
    Message: 'a,
    Theme: 'a,
    Renderer: renderer::Renderer + 'a,
{
    Element::new(IconWidget::new(icon, Size::new(side, side), None))
}

/// Standalone layout leaf painting a [`VectorIcon`] inside a fixed box.
#[derive(Clone, Copy, Debug)]
pub struct IconWidget {
    icon: VectorIcon,
    size: Size,
    color: Option<Color>,
}

impl IconWidget {
    /// Construct a new [`IconWidget`] for `icon` occupying `size`, optionally overriding the inherited `text_color`.
    #[must_use]
    pub const fn new(icon: VectorIcon, size: Size, color: Option<Color>) -> Self {
        Self { icon, size, color }
    }
}

impl<Message, Theme, Renderer> Widget<Message, Theme, Renderer> for IconWidget
where
    Renderer: renderer::Renderer,
{
    fn size(&self) -> Size<Length> {
        Size::new(
            Length::Fixed(self.size.width),
            Length::Fixed(self.size.height),
        )
    }

    fn layout(
        &mut self,
        _tree: &mut Tree,
        _renderer: &Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        layout::Node::new(limits.resolve(
            Length::Fixed(self.size.width),
            Length::Fixed(self.size.height),
            self.size,
        ))
    }

    fn draw(
        &self,
        _tree: &Tree,
        renderer: &mut Renderer,
        _theme: &Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        _cursor: mouse::Cursor,
        _viewport: &Rectangle,
    ) {
        draw_icon(
            renderer,
            self.icon,
            layout.bounds(),
            self.color.unwrap_or(style.text_color),
        );
    }
}

/// Compute the centered square icon box inside a possibly non-square `bounds`.
fn square_slot(bounds: Rectangle) -> Rectangle {
    let side = bounds.width.min(bounds.height).max(0.0);
    Rectangle {
        x: bounds.x + (bounds.width - side) / 2.0,
        y: bounds.y + (bounds.height - side) / 2.0,
        width: side,
        height: side,
    }
}

/// Resolve the stroke thickness for a square `side`.
fn stroke_for(side: f32) -> f32 {
    (side * STROKE_RATIO).clamp(MIN_STROKE, MAX_STROKE)
}

/// Map normalized `(u, v)` in `[0.0, 1.0]` onto `slot`.
fn pt(slot: Rectangle, u: f32, v: f32) -> Point {
    Point::new(slot.x + u * slot.width, slot.y + v * slot.height)
}

/// Append a filled rounded rectangle in logical coordinates.
fn push_filled_rect(out: &mut Vec<IconQuad>, rect: Rectangle, radius: f32, color: Color) {
    if rect.width <= 0.0 || rect.height <= 0.0 {
        return;
    }
    out.push(IconQuad {
        bounds: rect,
        fill: color,
        border: Border::default().rounded(radius),
    });
}

/// Append a stroked outline rectangle in logical coordinates.
fn push_stroked_rect(
    out: &mut Vec<IconQuad>,
    rect: Rectangle,
    stroke: f32,
    radius: f32,
    color: Color,
) {
    if rect.width <= 0.0 || rect.height <= 0.0 {
        return;
    }
    out.push(IconQuad {
        bounds: rect,
        fill: Color::TRANSPARENT,
        border: Border::default().color(color).width(stroke).rounded(radius),
    });
}

/// Append a filled circular disc centred at `center` with diameter `d`.
fn push_disc(out: &mut Vec<IconQuad>, center: Point, d: f32, color: Color) {
    let r = d / 2.0;
    push_filled_rect(
        out,
        Rectangle::new(Point::new(center.x - r, center.y - r), Size::new(d, d)),
        r,
        color,
    );
}

/// Append a circular ring centred at `center` with outer diameter `d` and `stroke`.
fn push_ring(out: &mut Vec<IconQuad>, center: Point, d: f32, stroke: f32, color: Color) {
    let r = d / 2.0;
    push_stroked_rect(
        out,
        Rectangle::new(Point::new(center.x - r, center.y - r), Size::new(d, d)),
        stroke,
        r,
        color,
    );
}

/// Append a round-capped stroke segment between normalized `(u0, v0)` and `(u1, v1)`.
fn push_segment(
    out: &mut Vec<IconQuad>,
    slot: Rectangle,
    from: (f32, f32),
    to: (f32, f32),
    thickness: f32,
    color: Color,
) {
    let a = pt(slot, from.0, from.1);
    let b = pt(slot, to.0, to.1);
    let dx = b.x - a.x;
    let dy = b.y - a.y;

    // Fast path for axis-aligned strokes: one exact pill quad.
    if dy.abs() <= f32::EPSILON {
        let x0 = a.x.min(b.x) - thickness / 2.0;
        let w = dx.abs() + thickness;
        push_filled_rect(
            out,
            Rectangle::new(
                Point::new(x0, a.y - thickness / 2.0),
                Size::new(w, thickness),
            ),
            thickness / 2.0,
            color,
        );
        return;
    }
    if dx.abs() <= f32::EPSILON {
        let y0 = a.y.min(b.y) - thickness / 2.0;
        let h = dy.abs() + thickness;
        push_filled_rect(
            out,
            Rectangle::new(
                Point::new(a.x - thickness / 2.0, y0),
                Size::new(thickness, h),
            ),
            thickness / 2.0,
            color,
        );
        return;
    }

    let dist = (dx * dx + dy * dy).sqrt();
    let steps = ((dist * SAMPLES_PER_PIXEL).ceil() as usize).max(1);
    for i in 0..=steps {
        let t = i as f32 / steps as f32;
        push_disc(
            out,
            Point::new(a.x + dx * t, a.y + dy * t),
            thickness,
            color,
        );
    }
}

/// Append a connected polyline with round joins and caps.
fn push_polyline(
    out: &mut Vec<IconQuad>,
    slot: Rectangle,
    pts: &[(f32, f32)],
    thickness: f32,
    color: Color,
) {
    for pair in pts.windows(2) {
        push_segment(out, slot, pair[0], pair[1], thickness, color);
    }
}

/// Fill an up- or down-pointing isosceles triangle using horizontal scanlines.
fn push_vertical_triangle(
    out: &mut Vec<IconQuad>,
    slot: Rectangle,
    v_top: f32,
    v_bot: f32,
    u_half_base: f32,
    point_up: bool,
    color: Color,
) {
    let y0 = slot.y + v_top * slot.height;
    let y1 = slot.y + v_bot * slot.height;
    let h = (y1 - y0).max(0.0);
    if h <= 0.0 {
        return;
    }
    let rows = ((h / SCANLINE_STEP).ceil() as usize).max(1);
    let step_h = h / rows as f32;
    let cx = slot.center_x();
    for r in 0..rows {
        let frac = (r as f32 + 0.5) / rows as f32;
        let span = if point_up { frac } else { 1.0 - frac };
        let half_w = (u_half_base * slot.width * span).max(0.5);
        push_filled_rect(
            out,
            Rectangle::new(
                Point::new(cx - half_w, y0 + r as f32 * step_h),
                Size::new(half_w * 2.0, step_h + 0.15),
            ),
            0.0,
            color,
        );
    }
}

/// Fill a left- or right-pointing isosceles triangle using vertical scanlines and optical shift (`UIF-PRIN-006`).
fn push_horizontal_triangle(
    out: &mut Vec<IconQuad>,
    slot: Rectangle,
    u_span: (f32, f32),
    v_half_base: f32,
    point_left: bool,
    apply_optical: bool,
    color: Color,
) {
    let (u_left, u_right) = u_span;
    let bias_px = if apply_optical {
        let delta = TRIANGLE_OPTICAL_BIAS * slot.width;
        let inset = if point_left {
            OpticalInset::new(delta, 0.0, 0.0, 0.0)
        } else {
            OpticalInset::new(0.0, 0.0, delta, 0.0)
        };
        optical_shift(inset).x
    } else {
        0.0
    };

    let x0 = slot.x + u_left * slot.width + bias_px;
    let x1 = slot.x + u_right * slot.width + bias_px;
    let w = (x1 - x0).max(0.0);
    if w <= 0.0 {
        return;
    }
    let cols = ((w / SCANLINE_STEP).ceil() as usize).max(1);
    let step_w = w / cols as f32;
    let cy = slot.center_y();
    for c in 0..cols {
        let frac = (c as f32 + 0.5) / cols as f32;
        let span = if point_left { frac } else { 1.0 - frac };
        let half_h = (v_half_base * slot.height * span).max(0.5);
        push_filled_rect(
            out,
            Rectangle::new(
                Point::new(x0 + c as f32 * step_w, cy - half_h),
                Size::new(step_w + 0.15, half_h * 2.0),
            ),
            0.0,
            color,
        );
    }
}

/// Compute the ten outer/inner vertices of a vertically centred five-pointed star.
fn star_vertices(outer_r: f32, inner_r: f32) -> [(f32, f32); 10] {
    // Shift star origin down so top tip (-outer_r) and bottom two tips (+sin(54 deg)*outer_r)
    // sit symmetrically around v = 0.50: (1.0 - sin(54 deg)) / 2 = 0.0954915.
    let cy = 0.50 + 0.095_491_5 * outer_r;
    let mut pts = [(0.5, 0.5); 10];
    for (i, slot_pt) in pts.iter_mut().enumerate() {
        let angle = -std::f32::consts::FRAC_PI_2 + (i as f32) * (std::f32::consts::PI / 5.0);
        let r = if i % 2 == 0 { outer_r } else { inner_r };
        *slot_pt = (0.50 + r * angle.cos(), cy + r * angle.sin());
    }
    pts
}

/// Fill a star polygon via horizontal scanlines so its silhouette is solid and crisp.
fn push_filled_star(out: &mut Vec<IconQuad>, slot: Rectangle, color: Color) {
    let verts = star_vertices(0.41, 0.175);
    let mut min_v = 1.0_f32;
    let mut max_v = 0.0_f32;
    for &(_, v) in &verts {
        min_v = min_v.min(v);
        max_v = max_v.max(v);
    }
    let y0 = slot.y + min_v * slot.height;
    let y1 = slot.y + max_v * slot.height;
    let h = (y1 - y0).max(0.0);
    let rows = ((h / SCANLINE_STEP).ceil() as usize).max(1);
    let step_h = h / rows as f32;

    for r in 0..rows {
        let v = min_v + ((r as f32 + 0.5) / rows as f32) * (max_v - min_v);
        let mut xs = [0.0_f32; 10];
        let mut count = 0usize;
        for i in 0..10 {
            let (u0, v0) = verts[i];
            let (u1, v1) = verts[(i + 1) % 10];
            if (v0 <= v && v < v1) || (v1 <= v && v < v0) {
                let t = (v - v0) / (v1 - v0);
                xs[count] = u0 + t * (u1 - u0);
                count += 1;
            }
        }
        xs[..count].sort_by(|a, b| a.total_cmp(b));
        let mut k = 0;
        while k + 1 < count {
            let x_start = slot.x + xs[k] * slot.width;
            let x_end = slot.x + xs[k + 1] * slot.width;
            if x_end > x_start {
                push_filled_rect(
                    out,
                    Rectangle::new(
                        Point::new(x_start, y0 + r as f32 * step_h),
                        Size::new(x_end - x_start, step_h + 0.15),
                    ),
                    0.0,
                    color,
                );
            }
            k += 2;
        }
    }
}

/// Build the exact sequence of [`IconQuad`]s that paint `icon` inside `bounds`.
#[must_use]
pub fn icon_quads(icon: VectorIcon, bounds: Rectangle, color: Color) -> Vec<IconQuad> {
    let slot = square_slot(bounds);
    if slot.width <= 0.0 || slot.height <= 0.0 {
        return Vec::new();
    }
    let s = slot.width;
    let t = stroke_for(s);
    let mut out = Vec::new();

    match icon {
        VectorIcon::Check => {
            push_polyline(
                &mut out,
                slot,
                &[(0.20, 0.52), (0.41, 0.73), (0.80, 0.27)],
                t,
                color,
            );
        }
        VectorIcon::Close => {
            push_segment(&mut out, slot, (0.25, 0.25), (0.75, 0.75), t, color);
            push_segment(&mut out, slot, (0.75, 0.25), (0.25, 0.75), t, color);
        }
        VectorIcon::Minus => {
            push_segment(&mut out, slot, (0.24, 0.50), (0.76, 0.50), t, color);
        }
        VectorIcon::Plus => {
            push_segment(&mut out, slot, (0.24, 0.50), (0.76, 0.50), t, color);
            push_segment(&mut out, slot, (0.50, 0.24), (0.50, 0.76), t, color);
        }
        VectorIcon::ChevronDown => {
            push_polyline(
                &mut out,
                slot,
                &[(0.24, 0.37), (0.50, 0.63), (0.76, 0.37)],
                t,
                color,
            );
        }
        VectorIcon::ChevronUp => {
            push_polyline(
                &mut out,
                slot,
                &[(0.24, 0.63), (0.50, 0.37), (0.76, 0.63)],
                t,
                color,
            );
        }
        VectorIcon::ChevronLeft => {
            push_polyline(
                &mut out,
                slot,
                &[(0.63, 0.24), (0.37, 0.50), (0.63, 0.76)],
                t,
                color,
            );
        }
        VectorIcon::ChevronRight => {
            push_polyline(
                &mut out,
                slot,
                &[(0.37, 0.24), (0.63, 0.50), (0.37, 0.76)],
                t,
                color,
            );
        }
        VectorIcon::TriangleUp => {
            push_vertical_triangle(&mut out, slot, 0.26, 0.74, 0.28, true, color);
        }
        VectorIcon::TriangleDown => {
            push_vertical_triangle(&mut out, slot, 0.26, 0.74, 0.28, false, color);
        }
        VectorIcon::TriangleLeft => {
            push_horizontal_triangle(&mut out, slot, (0.24, 0.76), 0.28, true, true, color);
        }
        VectorIcon::TriangleRight => {
            push_horizontal_triangle(&mut out, slot, (0.24, 0.76), 0.28, false, true, color);
        }
        VectorIcon::SkipFirst => {
            push_filled_rect(
                &mut out,
                Rectangle::new(pt(slot, 0.20, 0.24), Size::new(0.11 * s, 0.52 * s)),
                t * 0.3,
                color,
            );
            push_horizontal_triangle(&mut out, slot, (0.35, 0.80), 0.26, true, false, color);
        }
        VectorIcon::SkipLast => {
            push_horizontal_triangle(&mut out, slot, (0.20, 0.65), 0.26, false, false, color);
            push_filled_rect(
                &mut out,
                Rectangle::new(pt(slot, 0.69, 0.24), Size::new(0.11 * s, 0.52 * s)),
                t * 0.3,
                color,
            );
        }
        VectorIcon::StarFilled => {
            push_filled_star(&mut out, slot, color);
        }
        VectorIcon::StarEmpty => {
            let verts = star_vertices(0.39, 0.17);
            let mut closed = [(0.0, 0.0); 11];
            closed[..10].copy_from_slice(&verts);
            closed[10] = verts[0];
            push_polyline(&mut out, slot, &closed, (t * 0.85).max(MIN_STROKE), color);
        }
        VectorIcon::Warning => {
            push_polyline(
                &mut out,
                slot,
                &[(0.50, 0.18), (0.84, 0.82), (0.16, 0.82), (0.50, 0.18)],
                t,
                color,
            );
            push_segment(&mut out, slot, (0.50, 0.42), (0.50, 0.60), t, color);
            push_disc(&mut out, pt(slot, 0.50, 0.72), t * 1.15, color);
        }
        VectorIcon::Exclamation => {
            push_segment(&mut out, slot, (0.50, 0.24), (0.50, 0.56), t, color);
            push_disc(&mut out, pt(slot, 0.50, 0.76), t * 1.15, color);
        }
        VectorIcon::Info => {
            push_ring(&mut out, slot.center(), 0.74 * s, t, color);
            push_disc(&mut out, pt(slot, 0.50, 0.32), t * 1.15, color);
            push_segment(&mut out, slot, (0.50, 0.47), (0.50, 0.70), t, color);
        }
        VectorIcon::Dot => {
            push_disc(&mut out, slot.center(), 0.42 * s, color);
        }
        VectorIcon::EllipsisH => {
            let d = (0.16 * s).max(MIN_STROKE * 1.5);
            for u in [0.23, 0.50, 0.77] {
                push_disc(&mut out, pt(slot, u, 0.50), d, color);
            }
        }
        VectorIcon::Hamburger => {
            for v in [0.27, 0.50, 0.73] {
                push_segment(&mut out, slot, (0.20, v), (0.80, v), t, color);
            }
        }
        VectorIcon::Search => {
            // Ring outer top/left sits at 0.17; handle outer bottom/right sits at 0.83 (0.17 + 0.83 = 1.00).
            let ring_d = 0.48 * s;
            push_ring(&mut out, pt(slot, 0.41, 0.41), ring_d, t, color);
            let end = 0.83 - (t / (2.0 * s));
            push_segment(&mut out, slot, (0.58, 0.58), (end, end), t, color);
        }
        VectorIcon::Eye => {
            push_polyline(
                &mut out,
                slot,
                &[
                    (0.14, 0.50),
                    (0.32, 0.30),
                    (0.50, 0.25),
                    (0.68, 0.30),
                    (0.86, 0.50),
                    (0.68, 0.70),
                    (0.50, 0.75),
                    (0.32, 0.70),
                    (0.14, 0.50),
                ],
                t * 0.9,
                color,
            );
            push_disc(&mut out, slot.center(), 0.22 * s, color);
        }
        VectorIcon::Person => {
            // Head ring outer top = 0.16; shoulder outer bottom = 0.84 (0.16 + 0.84 = 1.00).
            push_ring(&mut out, pt(slot, 0.50, 0.31), 0.30 * s, t, color);
            let bottom_v = 0.84 - (t / (2.0 * s));
            push_polyline(
                &mut out,
                slot,
                &[
                    (0.20, bottom_v),
                    (0.24, 0.63),
                    (0.38, 0.55),
                    (0.62, 0.55),
                    (0.76, 0.63),
                    (0.80, bottom_v),
                ],
                t,
                color,
            );
        }
        VectorIcon::Calendar => {
            // Binding tabs top = 0.16; body bottom = 0.84 (0.16 + 0.84 = 1.00).
            let top_tab = 0.16 + (t / (2.0 * s));
            push_stroked_rect(
                &mut out,
                Rectangle::new(pt(slot, 0.16, 0.23), Size::new(0.68 * s, 0.61 * s)),
                t,
                shape::RADIUS_WIDGET.min(0.12 * s),
                color,
            );
            push_segment(&mut out, slot, (0.33, top_tab), (0.33, 0.29), t, color);
            push_segment(&mut out, slot, (0.67, top_tab), (0.67, 0.29), t, color);
            push_segment(&mut out, slot, (0.18, 0.42), (0.82, 0.42), t * 0.85, color);
        }
        VectorIcon::Clock => {
            push_ring(&mut out, slot.center(), 0.74 * s, t, color);
            push_polyline(
                &mut out,
                slot,
                &[(0.50, 0.30), (0.50, 0.50), (0.66, 0.50)],
                t,
                color,
            );
        }
        VectorIcon::Copy => {
            // Back sheet top = 0.16, front sheet bottom = 0.84 (0.16 + 0.84 = 1.00).
            let r = (0.08 * s).max(1.0);
            push_polyline(
                &mut out,
                slot,
                &[
                    (0.30, 0.70),
                    (0.18, 0.70),
                    (0.18, 0.16 + (t / (2.0 * s))),
                    (0.64, 0.16 + (t / (2.0 * s))),
                    (0.64, 0.28),
                ],
                t * 0.9,
                color,
            );
            push_stroked_rect(
                &mut out,
                Rectangle::new(pt(slot, 0.32, 0.28), Size::new(0.50 * s, 0.56 * s)),
                t,
                r,
                color,
            );
        }
        VectorIcon::Pin => {
            // Solid upright pushpin: top cap = 0.17, needle tip = 0.83 (0.17 + 0.83 = 1.00).
            let half_t = t / (2.0 * s);
            push_segment(
                &mut out,
                slot,
                (0.32, 0.17 + half_t),
                (0.68, 0.17 + half_t),
                t,
                color,
            );
            push_filled_rect(
                &mut out,
                Rectangle::new(pt(slot, 0.37, 0.20), Size::new(0.26 * s, 0.34 * s)),
                t * 0.25,
                color,
            );
            push_segment(&mut out, slot, (0.25, 0.56), (0.75, 0.56), t, color);
            push_segment(
                &mut out,
                slot,
                (0.50, 0.56),
                (0.50, 0.83 - half_t),
                t,
                color,
            );
        }
        VectorIcon::Unpin => {
            // Outlined hollow-head pin: ring top = 0.17, needle tip = 0.83 (0.17 + 0.83 = 1.00).
            let half_t = t / (2.0 * s);
            push_ring(&mut out, pt(slot, 0.50, 0.36), 0.38 * s, t, color);
            push_segment(
                &mut out,
                slot,
                (0.50, 0.55),
                (0.50, 0.83 - half_t),
                t,
                color,
            );
        }
        VectorIcon::ReturnKey => {
            // Vertical stem top = 0.26, lower arrow wing = 0.74 (0.26 + 0.74 = 1.00).
            push_polyline(
                &mut out,
                slot,
                &[(0.76, 0.26), (0.76, 0.58), (0.24, 0.58)],
                t,
                color,
            );
            push_polyline(
                &mut out,
                slot,
                &[(0.40, 0.42), (0.24, 0.58), (0.40, 0.74)],
                t,
                color,
            );
        }
        VectorIcon::Square => {
            push_stroked_rect(
                &mut out,
                Rectangle::new(pt(slot, 0.18, 0.18), Size::new(0.64 * s, 0.64 * s)),
                t,
                (0.10 * s).max(1.0),
                color,
            );
        }
        VectorIcon::Document => {
            push_stroked_rect(
                &mut out,
                Rectangle::new(pt(slot, 0.20, 0.15), Size::new(0.60 * s, 0.70 * s)),
                t,
                (0.08 * s).max(1.0),
                color,
            );
            for v in [0.36, 0.50, 0.64] {
                push_segment(&mut out, slot, (0.33, v), (0.67, v), t * 0.85, color);
            }
        }
        VectorIcon::CheckBox => {
            push_stroked_rect(
                &mut out,
                Rectangle::new(pt(slot, 0.16, 0.16), Size::new(0.68 * s, 0.68 * s)),
                t,
                (0.10 * s).max(1.0),
                color,
            );
            push_polyline(
                &mut out,
                slot,
                &[(0.31, 0.51), (0.45, 0.65), (0.70, 0.36)],
                t * 0.9,
                color,
            );
        }
        VectorIcon::Gear => {
            // Symmetric 4-axis teeth (0.16..0.84) + central ring.
            let half_t = t / (2.0 * s);
            push_segment(
                &mut out,
                slot,
                (0.50, 0.16 + half_t),
                (0.50, 0.26),
                t * 1.1,
                color,
            );
            push_segment(
                &mut out,
                slot,
                (0.50, 0.74),
                (0.50, 0.84 - half_t),
                t * 1.1,
                color,
            );
            push_segment(
                &mut out,
                slot,
                (0.16 + half_t, 0.50),
                (0.26, 0.50),
                t * 1.1,
                color,
            );
            push_segment(
                &mut out,
                slot,
                (0.74, 0.50),
                (0.84 - half_t, 0.50),
                t * 1.1,
                color,
            );
            for &(u0, v0, u1, v1) in &[
                (0.26, 0.26, 0.33, 0.33),
                (0.74, 0.74, 0.67, 0.67),
                (0.74, 0.26, 0.67, 0.33),
                (0.26, 0.74, 0.33, 0.67),
            ] {
                push_segment(&mut out, slot, (u0, v0), (u1, v1), t, color);
            }
            push_ring(&mut out, slot.center(), 0.46 * s, t, color);
        }
        VectorIcon::Question => {
            push_ring(&mut out, slot.center(), 0.74 * s, t, color);
            push_polyline(
                &mut out,
                slot,
                &[
                    (0.40, 0.36),
                    (0.45, 0.29),
                    (0.56, 0.29),
                    (0.61, 0.37),
                    (0.50, 0.47),
                    (0.50, 0.55),
                ],
                t * 0.9,
                color,
            );
            push_disc(&mut out, pt(slot, 0.50, 0.69), t * 1.1, color);
        }
        VectorIcon::GridTile => {
            push_stroked_rect(
                &mut out,
                Rectangle::new(pt(slot, 0.16, 0.16), Size::new(0.68 * s, 0.68 * s)),
                t,
                (0.08 * s).max(1.0),
                color,
            );
            for v in [0.36, 0.52, 0.68] {
                push_segment(&mut out, slot, (0.28, v), (0.72, v), t * 0.85, color);
            }
        }
        VectorIcon::EditPencil => {
            push_polyline(
                &mut out,
                slot,
                &[
                    (0.22, 0.78),
                    (0.26, 0.62),
                    (0.66, 0.22),
                    (0.78, 0.34),
                    (0.38, 0.74),
                    (0.22, 0.78),
                ],
                t * 0.9,
                color,
            );
        }
    }

    out
}

#[cfg(test)]
#[path = "vector_icon_tests.rs"]
mod vector_icon_tests;
