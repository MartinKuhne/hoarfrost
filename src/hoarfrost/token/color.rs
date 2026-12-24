//! Semantic colour tokens: surfaces, borders, accents, text roles and
//! status colours (`UIF-TOK-005`).
//!
//! The palette is a dark-first elevation model. Every layer above the
//! root canvas is a progressively lighter neutral grey, and each one is
//! held apart from its neighbour by an explicit perimeter border rather
//! than by a shadow — elevation reads as lightness plus outline, which
//! is what keeps a floating menu legible wherever it lands.
//!
//! The token type is `iced::Color`, the same choice the host app's own
//! palette makes (`GUD-003`), so a token here drops straight into an
//! iced style with no conversion step.
//!
//! Two structs, because the interface carries two irreconcilable
//! surfaces. [`Palette`] is the dark application chrome.
//! [`EditorPalette`] is the inverted white-on-black surface the inline
//! document editor borrows for the length of an edit, and stays a
//! separate, self-contained value rather than a flag on the dark palette:
//! it is a different colour world, not a variant of this one.
//!
//! # The polarity split
//!
//! Values are transcribed from `spec.md` §2.5. The
//! palette is built around a **polarity split**: a
//! chromatic signal is no longer one token every context reuses, but a
//! set of role-scoped tokens — the colour you fill *with*, the colour
//! you press *to*, and the colour you stroke *with*.
//!
//! `color.accent.*` carries three of them:
//! [`accent_fill`](Palette::accent_fill) (the solid CTA / selected-row
//! fill), [`accent_fill_active`](Palette::accent_fill_active) (the same
//! fill under a press) and [`accent_border`](Palette::accent_border) (the
//! focus ring, the active tab indicator, the accent stroke).
//! `color.status.danger.*` carries the mirror-image three:
//! [`status_danger_text`](Palette::status_danger_text) (the red you write
//! errors *in*), [`status_danger_fill`](Palette::status_danger_fill) (the
//! red a destructive label sits *on*) and
//! [`status_danger_fill_active`](Palette::status_danger_fill_active) (that
//! background under a press).
//!
//! That shape is not new to this crate — it is what two ledger decisions
//! argued for, and the spec adopts both outright:
//!
//! * **D-5** (gap **G-8**) split `status.danger` into a text red and a
//!   background red because the two roles demand opposite luminance and
//!   no single value can serve them. §2.5 prints the split as
//!   structure rather than leaving it a crate-local addition, and goes
//!   further: the pressed step this crate had to synthesise as
//!   "`status.danger_fill` at 85% opacity" is its own
//!   `status.danger.fill_active`.
//! * **D-6** (gap **G-9**) made the focus ring adaptive because a fixed
//!   accent ring vanished on a saturated fill. §3.0.2 states that
//!   rule directly — resolve to `accent.border`, fall back to
//!   `text.strong` — and, crucially, gives it a token to resolve *from*.
//!
//! The cool-slate neutral ladder keeps `surface.code` between
//! `surface.base` and `surface.raised`, adds [`border_muted`](Palette::border_muted)
//! between `border.subtle` and `border.strong`, harmonizes `accent.text`
//! and `status.success` / `status.warning`, adds four low-luminance
//! `tint.*` tokens for diff lines and severity banners, and carries
//! [`shadow`](Palette::shadow) for tokenized elevation shadows.
//!
//! What this module deliberately does *not* do is arithmetic on
//! contrast. The luminance and WCAG-ratio figures the spec's table
//! carries belong to `token/contrast.rs` (`UIF-TOK-006` /
//! `UIF-VER-001`); the tokens here are the values those rules are
//! measured against, and nothing more.
//!
//! Unit tests live in the sibling `color_tests.rs` sidecar.

use iced::Color;

/// The dark application palette (`UIF-TOK-005`).
///
/// One field per semantic colour token in `spec.md`
/// §2.5. A field name is its token's last two segments in snake_case —
/// `color.surface.base` is [`Palette::surface_base`],
/// `color.border.strong` is [`Palette::border_strong`] — so the spec
/// token is recoverable from the field without a lookup table.
///
/// Read the fields by role, never by value. The point of the set is that
/// a widget asks for "hover fill" and gets whatever hover fill currently
/// means; a widget that compares against a channel value has stopped
/// reading the token and started re-deriving it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Palette {
    /// `color.surface.base` — root window canvas and primary
    /// document/tree pane background. `RGB(11, 12, 16)`.
    ///
    /// The zero of the elevation scale: every other surface is stated as
    /// lightness *relative to base*, so moving this token moves the whole
    /// ladder with it.
    pub surface_base: Color,

    /// `color.surface.sunken` — deep input wells and scrollable log/code
    /// viewport backgrounds. `RGB(5, 6, 9)`.
    ///
    /// The one surface *below* base. It reads as a hole cut into whatever
    /// contains it, which is why it is reserved for content the user
    /// looks *into* rather than chrome the user looks *at*.
    pub surface_sunken: Color,

    /// `color.surface.raised` — navbar, bottom bar, inactive tabs and
    /// subtle list-row hover. `RGB(20, 21, 26)`.
    pub surface_raised: Color,

    /// `color.surface.code` — fenced code blocks and the resting
    /// background of a text input. `RGB(15, 16, 21)`.
    ///
    /// Positioned between [`surface_base`](Palette::surface_base) and
    /// [`surface_raised`](Palette::surface_raised) so code blocks lift
    /// subtly on `base` while resting text inputs recess inside `raised`
    /// cards and `overlay` dialogs.
    pub surface_code: Color,

    /// `color.surface.overlay` — floating surfaces: menus, input
    /// dialogs, modal dialogs, movable overlays and the active tab.
    /// `RGB(25, 26, 32)`.
    ///
    /// The highest surface a whole *card* rests on. Above it the two
    /// remaining surfaces are fills for individual controls and rows,
    /// not for containers.
    pub surface_overlay: Color,

    /// `color.surface.hover` — interactive control hover fill, hovered
    /// menu item, active submenu parent. `RGB(33, 35, 41)`.
    pub surface_hover: Color,

    /// `color.surface.active` — pressed quiet/secondary control fill and
    /// the movable overlay title bar header. `RGB(43, 45, 51)`.
    ///
    /// The lightest surface in the set, keeping the `hover → active`
    /// luminance step at `0.0094` (widest on the ladder).
    pub surface_active: Color,

    /// `color.surface.scrim` — the dimmed backdrop behind blocking
    /// modal dialogs. `RGBA(11, 12, 16, 0.55)`.
    ///
    /// This is [`surface_base`](Palette::surface_base) at 55% alpha, on
    /// purpose: the scrim is not a surface you paint *instead of* the
    /// canvas, it is the canvas pulled forward and dimmed so the modal
    /// card above it reads as the only thing in front.
    pub surface_scrim: Color,

    /// `color.border.subtle` — pane split lines, menu separators,
    /// resting input borders and inactive tab borders. `RGB(46, 48, 54)`.
    ///
    /// Cool-slate resting stroke (`RestingDivider`, exempt from the
    /// `3.00:1` active-chrome floor).
    pub border_subtle: Color,

    /// `color.border.muted` — intermediate structural border rung for
    /// quiet container perimeters between `border.subtle` and
    /// `border.strong`. `RGB(76, 79, 84)`.
    pub border_muted: Color,

    /// `color.border.strong` — floating card perimeters (modals, menus,
    /// movable overlays) and the markdown table perimeter.
    /// `RGB(124, 126, 132)`.
    ///
    /// The stroke that says "this edge is a floating thing", which is
    /// why it is the border a detached card gets on every side.
    pub border_strong: Color,

    /// `color.accent.fill` — solid primary CTA button fill and selected
    /// tree-row background, always under [`text_strong`](Palette::text_strong).
    /// `RGB(93, 96, 238)`.
    ///
    /// The fill half of the accent's polarity split. It is *only* ever a
    /// background: the `UIF-TOK-006` rule 4 foreground lock pins
    /// [`text_strong`](Palette::text_strong) on it (`4.8020:1`) and forbids
    /// every foreground-only accent/status token from rendering on it.
    /// When this colour is needed as a *stroke*, reach for
    /// [`accent_border`](Palette::accent_border) rather than reusing the
    /// fill — that is the whole reason the split exists.
    pub accent_fill: Color,

    /// `color.accent.fill_active` — the pressed primary CTA button fill,
    /// under [`text_strong`](Palette::text_strong). `RGB(82, 85, 222)`.
    ///
    /// The step the pre-split palette had to fake with opacity. Because a
    /// primary CTA is the most-pressed control in the interface and its
    /// fill cannot change hue, the pressed depth had to become its own
    /// token rather than a modifier on the resting one.
    ///
    /// It is darker than [`accent_fill`](Palette::accent_fill) rather than
    /// lighter, which is why the label it carries gains contrast instead
    /// of losing it: `text.strong` reads `5.6559:1` here against
    /// `4.8020:1` on the resting fill.
    pub accent_fill_active: Color,

    /// `color.accent.border` — keyboard focus rings, the active tab's
    /// top indicator, and pressed/focused accent strokes.
    /// `RGB(129, 140, 248)`.
    ///
    /// The stroke half of the accent's polarity split, and the token
    /// `UIF-ATOM-000` §2's dynamic ring rule resolves *from*: the ring
    /// is this colour wherever it clears `MIN_CHROME_CONTRAST`
    /// (`3.00:1`), and falls back to [`text_strong`](Palette::text_strong)
    /// where it cannot.
    ///
    /// It is much lighter than [`accent_fill`](Palette::accent_fill) —
    /// `L = 0.3020` against `0.1687` — which is what lets one token
    /// clear `3.00:1` against every surface in the ladder (worst case
    /// `4.7922:1` on `surface.active`) while still reading as the same
    /// indigo. The cost is that it cannot clear `3.00:1` against a
    /// *saturated* fill, which is exactly the case the adaptive fallback
    /// in `widget::focus` exists to handle.
    pub accent_border: Color,

    /// `color.accent.text` — headings, active links, menu checkmarks
    /// (`✓`) and submenu indicators (`>`). `RGB(147, 168, 255)`.
    ///
    /// Harmonized periwinkle-indigo text-role accent matching the
    /// `accent.fill` / `accent.border` indigo hue family.
    pub accent_text: Color,

    /// `color.text.primary` — default body text and resting control
    /// labels. `RGB(214, 216, 222)`.
    pub text_primary: Color,

    /// `color.text.strong` — emphasised text, hovered and focused control
    /// labels. `RGB(255, 255, 255)`.
    ///
    /// Also the **mandatory** foreground on all four saturated fills —
    /// [`accent_fill`](Palette::accent_fill),
    /// [`accent_fill_active`](Palette::accent_fill_active),
    /// [`status_danger_fill`](Palette::status_danger_fill) and
    /// [`status_danger_fill_active`](Palette::status_danger_fill_active) —
    /// under the `UIF-TOK-006` rule 4 foreground lock.
    pub text_strong: Color,

    /// `color.text.muted` — secondary descriptions, inactive tab
    /// labels, keyboard shortcut hints and section headings.
    /// `RGB(164, 166, 174)`.
    pub text_muted: Color,

    /// `color.text.disabled` — disabled button, menu and input text, and
    /// empty placeholders. `RGB(138, 140, 146)`.
    ///
    /// Exempt from the `4.50:1` active-text floor under `UIF-TOK-006` rule 2
    /// and held inside `[4.00:1, 6.05:1]` across all seven surfaces
    /// (`6.0273:1` on `sunken`, `4.0940:1` on `active`).
    pub text_disabled: Color,

    /// `color.status.success` — completion states and positive status
    /// chips (`✓ parallel`). `RGB(82, 224, 138)`.
    pub status_success: Color,

    /// `color.status.warning` — the unsaved indicator dot (`●`), warning
    /// icons (`⚠`) and the non-selected special-item tint.
    /// `RGB(238, 178, 32)`.
    pub status_warning: Color,

    /// `color.status.danger.text` — validation error **text and icons**,
    /// invalid input borders, and the resting `Danger` button
    /// label/border. `RGB(255, 98, 98)`.
    pub status_danger_text: Color,

    /// `color.status.danger.fill` — the destructive red used **as a
    /// background behind [`text_strong`](Palette::text_strong)**: the
    /// hovered `Danger` button fill and the hovered destructive menu row.
    /// `RGB(216, 28, 20)`.
    ///
    /// **This is a background red. Reach for it when a label is painted
    /// *on* the danger — a filled destructive button or row. It is not
    /// a text colour**; for written errors use
    /// [`status_danger_text`](Palette::status_danger_text).
    ///
    /// It sits on the low side of the disjoint luminance bounds **G-8**
    /// records: `L = 0.1548`, under the `0.183333` ceiling the
    /// white-on-red rule imposes, and below the `0.216697` floor the
    /// red-on-overlay text rule imposes. That is the whole argument for
    /// the split — no value satisfies both, so the roles are separated
    /// instead.
    ///
    /// It is not a surface and must never be mistaken for one. Every
    /// `surface.*` token is a near-neutral grey spanning at most `4`
    /// units of channel spread; this one spans `196`, and it clears every
    /// surface by at least `2.7881:1`, so it never luminance-matches
    /// the layer it is meant to stand out from.
    pub status_danger_fill: Color,

    /// `color.status.danger.fill_active` — the **pressed** destructive
    /// red, behind [`text_strong`](Palette::text_strong).
    /// `RGB(202, 24, 16)`.
    ///
    /// Relative luminance is `0.1325`; clears `3.0162:1` against
    /// `surface.overlay` and `5.7543:1` under `text.strong`.
    pub status_danger_fill_active: Color,

    /// `color.tint.accent` — low-luminance indigo surface tint for subtle
    /// accent banners and active informational rows. `RGB(22, 24, 52)`.
    pub tint_accent: Color,

    /// `color.tint.success` — low-luminance emerald surface tint for added
    /// diff lines and success banners. `RGB(16, 36, 24)`.
    pub tint_success: Color,

    /// `color.tint.warning` — low-luminance amber surface tint for warning
    /// banners and highlighted notices. `RGB(42, 30, 12)`.
    pub tint_warning: Color,

    /// `color.tint.danger` — low-luminance crimson surface tint for deleted
    /// diff lines and danger banners. `RGB(46, 18, 20)`.
    pub tint_danger: Color,

    /// `elevation.shadow` — base drop-shadow color for floating layers
    /// (`Z-Band 1..3`). `RGBA(0, 0, 0, 0.45)`.
    pub shadow: Color,
}

impl Palette {
    /// The dark palette specified by `UIF-TOK-005` (§2.5).
    ///
    /// A `const fn` rather than a `static`: the palette is a value, and
    /// call sites are expected to take it by copy and read fields off it
    /// rather than share one global instance.
    #[must_use]
    pub const fn dark() -> Self {
        Self {
            surface_base: Color::from_rgb8(11, 12, 16),
            surface_sunken: Color::from_rgb8(5, 6, 9),
            surface_raised: Color::from_rgb8(20, 21, 26),
            surface_code: Color::from_rgb8(15, 16, 21),
            surface_overlay: Color::from_rgb8(25, 26, 32),
            surface_hover: Color::from_rgb8(33, 35, 41),
            surface_active: Color::from_rgb8(43, 45, 51),
            surface_scrim: Color::from_rgba8(11, 12, 16, 0.55),
            border_subtle: Color::from_rgb8(46, 48, 54),
            border_muted: Color::from_rgb8(76, 79, 84),
            border_strong: Color::from_rgb8(124, 126, 132),
            accent_fill: Color::from_rgb8(93, 96, 238),
            accent_fill_active: Color::from_rgb8(82, 85, 222),
            accent_border: Color::from_rgb8(129, 140, 248),
            accent_text: Color::from_rgb8(147, 168, 255),
            text_primary: Color::from_rgb8(214, 216, 222),
            text_strong: Color::from_rgb8(255, 255, 255),
            text_muted: Color::from_rgb8(164, 166, 174),
            text_disabled: Color::from_rgb8(138, 140, 146),
            status_success: Color::from_rgb8(82, 224, 138),
            status_warning: Color::from_rgb8(238, 178, 32),
            status_danger_text: Color::from_rgb8(255, 98, 98),
            status_danger_fill: Color::from_rgb8(216, 28, 20),
            status_danger_fill_active: Color::from_rgb8(202, 24, 16),
            tint_accent: Color::from_rgb8(22, 24, 52),
            tint_success: Color::from_rgb8(16, 36, 24),
            tint_warning: Color::from_rgb8(42, 30, 12),
            tint_danger: Color::from_rgb8(46, 18, 20),
            shadow: Color::from_rgba8(0, 0, 0, 0.45),
        }
    }
}

/// The inverted high-contrast surface of the inline document editor
/// (`color.editor.inverted.*`, `UIF-TOK-005`).
///
/// The editor has to look unmistakably different from the dark reading
/// surface it replaces: raw editing on white, reading in the dark. That
/// is a separate colour world rather than a mode flag on
/// [`Palette`], so it is carried as its own self-contained token set —
/// the same shape the app's own `EditorColors` uses.
///
/// [`Default`] is the inverted set, because inversion is the *only*
/// variant this surface has: there is no dark editor to fall back to.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct EditorPalette {
    /// `color.editor.inverted.bg` — the editor's canvas.
    /// `RGB(255, 255, 255)`.
    pub background: Color,

    /// `color.editor.inverted.fg` — the buffer text. `RGB(0, 0, 0)`.
    pub text: Color,

    /// `color.editor.inverted.err` — validation and save-error text.
    /// `RGB(180, 0, 0)`.
    pub error: Color,

    /// `color.editor.inverted.placeholder` — empty-buffer placeholder hint.
    /// `RGB(110, 110, 110)` (`5.10:1` on white).
    pub placeholder: Color,

    /// `color.editor.inverted.selection` — selected text highlight fill.
    /// Reuses `color.accent.fill` (`RGB(93, 96, 238)`, `4.80:1` under `text.strong`).
    pub selection: Color,
}

impl EditorPalette {
    /// The inverted (black text on white) editor palette.
    #[must_use]
    pub const fn inverted() -> Self {
        Self {
            background: Color::from_rgb8(255, 255, 255),
            text: Color::from_rgb8(0, 0, 0),
            error: Color::from_rgb8(180, 0, 0),
            placeholder: Color::from_rgb8(110, 110, 110),
            selection: Color::from_rgb8(93, 96, 238),
        }
    }
}

impl Default for EditorPalette {
    fn default() -> Self {
        Self::inverted()
    }
}

#[cfg(test)]
#[path = "color_tests.rs"]
mod color_tests;
