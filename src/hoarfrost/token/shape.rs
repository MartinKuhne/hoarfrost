//! Corner radii and stroke weights (`UIF-TOK-003`).
//!
//! The radii form a nesting: the larger the surface, the rounder its
//! corners, so a widget's radius tells you which layer of the interface it
//! belongs to before you read its contents. Strokes are deliberately
//! coarser — one resting weight and one attention weight — so a focus ring
//! is never mistakable for a border.
//!
//! Values are logical pixels.
//!
//! Unit tests live in the sibling `shape_tests.rs` sidecar.

/// `radius.window` — the outer application window frame radius.
///
/// The largest radius in the set; nothing inside the frame may be rounder
/// than the frame containing it.
pub const RADIUS_WINDOW: f32 = 8.0;

/// `radius.card` — floating modal dialogs, input dialogs, movable overlay
/// windows and menu cards.
pub const RADIUS_CARD: f32 = 6.0;

/// `radius.xs` — tightly inset inner corner radius for elements nested
/// inside `radius.card` (`6px`) or `radius.widget` (`4px`) with `<= 4px`
/// padding (menu rows, command palette rows, keycap pills, swatch wells).
pub const RADIUS_XS: f32 = 2.0;

/// `radius.widget` — interactive controls: buttons, text inputs,
/// dropdowns, checkboxes and code blocks.
pub const RADIUS_WIDGET: f32 = 4.0;

/// `radius.pill` — status chips and numeric count badges.
///
/// A deliberately absurd radius rather than a measured one: any value this
/// far past the height of the chip renders as a fully rounded capsule at
/// every size the chip can take.
pub const RADIUS_PILL: f32 = 999.0;

/// `border.hairline` — the default structural stroke: dividers, card
/// perimeters, resting input borders and table borders.
pub const BORDER_HAIRLINE: f32 = 1.0;

/// `border.focus` — the attention stroke: the keyboard focus ring, the
/// active tab accent bar, and the focused or invalid input border.
///
/// Twice [`BORDER_HAIRLINE`], so an element signalling focus never reads
/// as one that simply has a heavier border.
pub const BORDER_FOCUS: f32 = 2.0;

/// Solve the concentric corner radius for a nested box inside an outer
/// rounded container (`UIF-TOK-003`).
///
/// Computes `max(0, outer_radius - inset)` so nested 45° corners stay
/// visually parallel rather than pinching.
#[must_use]
pub fn concentric_radius(outer_radius: f32, inset: f32) -> f32 {
    (outer_radius - inset.max(0.0)).max(0.0)
}

/// Tokenized elevation drop-shadow rungs for floating layers (`UIF-TOK-003`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Elevation {
    /// Flush workspace surfaces (`Z-Band 0`).
    #[default]
    None,
    /// Compact popovers, menus, and pickers (`Z-Band 2`).
    Flyout,
    /// Movable utility overlays and toasts (`Z-Band 1`).
    Overlay,
    /// Blocking modals and the command palette (`Z-Band 3`).
    Modal,
}

impl Elevation {
    /// Resolve this elevation rung into an `iced::Shadow` using the palette's
    /// shadow colour token so no raw colour constructor leaves `token/color.rs`.
    #[must_use]
    pub const fn shadow(self, palette: &crate::token::color::Palette) -> iced::Shadow {
        match self {
            Self::None => iced::Shadow {
                color: iced::Color::TRANSPARENT,
                offset: iced::Vector::new(0.0, 0.0),
                blur_radius: 0.0,
            },
            Self::Flyout => iced::Shadow {
                color: palette.shadow,
                offset: iced::Vector::new(0.0, 4.0),
                blur_radius: 12.0,
            },
            Self::Overlay => iced::Shadow {
                color: palette.shadow,
                offset: iced::Vector::new(0.0, 8.0),
                blur_radius: 20.0,
            },
            Self::Modal => iced::Shadow {
                color: palette.shadow,
                offset: iced::Vector::new(0.0, 12.0),
                blur_radius: 32.0,
            },
        }
    }
}

#[cfg(test)]
#[path = "shape_tests.rs"]
mod shape_tests;
