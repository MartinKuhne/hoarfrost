//! Empirical ink-containment and vertical-centering tests for [`crate::vector_icon`] (`UIF-PRIN-006`).

use super::*;
use crate::test_helpers::Capture;
use crate::token::color::Palette;
use crate::token::size;
use iced::alignment;
use iced::widget::container;

/// High-contrast magenta probe background outside every palette colour.
const PROBE_BG: Color = Color {
    r: 1.0,
    g: 0.0,
    b: 1.0,
    a: 1.0,
};

/// Sub-pixel 4× raster scale matching `checkbox_ink_probe`.
const SCALE: f32 = 4.0;

/// Probe viewport large enough to reveal any escaping ink.
const VIEWPORT: Size = Size::new(64.0, 64.0);

/// Maximum allowed vertical center drift in logical pixels.
const CENTRE_TOLERANCE: f32 = 0.5;

/// Measure the physical-to-logical ink bounding box of `root` against `PROBE_BG`.
fn measure_ink(cap: &mut Capture, root: Element<'_, ()>) -> Option<Rectangle> {
    let frame = cap.frame_at(VIEWPORT, SCALE, PROBE_BG, root);
    let phys = frame.physical_size();
    let mut min_x = u32::MAX;
    let mut min_y = u32::MAX;
    let mut max_x = 0u32;
    let mut max_y = 0u32;

    for py in 0..phys.height {
        for px in 0..phys.width {
            let rgb = frame.pixel(px as f32 / SCALE, py as f32 / SCALE);
            let dr = (rgb[0] as i32 - 255).abs();
            let dg = rgb[1] as i32;
            let db = (rgb[2] as i32 - 255).abs();
            if dr.max(dg).max(db) > 4 {
                min_x = min_x.min(px);
                min_y = min_y.min(py);
                max_x = max_x.max(px + 1);
                max_y = max_y.max(py + 1);
            }
        }
    }

    if max_x == 0 || max_y == 0 {
        return None;
    }

    Some(Rectangle {
        x: min_x as f32 / SCALE,
        y: min_y as f32 / SCALE,
        width: (max_x - min_x) as f32 / SCALE,
        height: (max_y - min_y) as f32 / SCALE,
    })
}

#[test]
fn every_g6_icon_symbol_resolves_to_a_vector_icon() {
    const G6_ICONS: [char; 26] = [
        '\u{21B5}',
        '\u{22EF}',
        '\u{23ED}',
        '\u{23EE}',
        '\u{24D8}',
        '\u{25B2}',
        '\u{25B4}',
        '\u{25B6}',
        '\u{25BC}',
        '\u{25BE}',
        '\u{25C0}',
        '\u{25CF}',
        '\u{2605}',
        '\u{2606}',
        '\u{2630}',
        '\u{26A0}',
        '\u{2713}',
        '\u{2715}',
        '\u{1F441}',
        '\u{1F464}',
        '\u{1F4C5}',
        '\u{1F4CB}',
        '\u{1F4CC}',
        '\u{1F4CD}',
        '\u{1F50D}',
        '\u{1F552}',
    ];

    for ch in G6_ICONS {
        assert!(
            covers(ch),
            "G-6 icon U+{:04X} ({ch}) must be covered by drawn VectorIcon geometry",
            ch as u32
        );
    }
}

#[test]
fn from_glyph_recognises_codepoints_slugs_and_rejects_unknown_prose() {
    assert_eq!(VectorIcon::from_glyph("✓"), Some(VectorIcon::Check));
    assert_eq!(VectorIcon::from_glyph("  🔍 "), Some(VectorIcon::Search));
    assert_eq!(
        VectorIcon::from_glyph("calendar"),
        Some(VectorIcon::Calendar)
    );
    assert_eq!(VectorIcon::from_glyph("settings"), Some(VectorIcon::Gear));
    assert_eq!(VectorIcon::from_glyph(""), None);
    assert_eq!(VectorIcon::from_glyph("Apply"), None);
}

#[test]
fn empty_bounds_produce_no_quads() {
    let palette = Palette::dark();
    assert!(
        icon_quads(
            VectorIcon::Check,
            Rectangle::new(Point::ORIGIN, Size::ZERO),
            palette.text_strong
        )
        .is_empty()
    );
}

#[test]
fn inherited_icon_element_paints_with_parent_text_color() {
    let mut cap = Capture::new();
    let palette = Palette::dark();
    let el: Element<'_, ()> = container(icon_element_inherited(VectorIcon::Check, size::ICON_MD))
        .width(Length::Fixed(VIEWPORT.width))
        .height(Length::Fixed(VIEWPORT.height))
        .align_x(alignment::Horizontal::Center)
        .align_y(alignment::Vertical::Center)
        .style(move |_theme| container::Style {
            text_color: Some(palette.status_success),
            ..Default::default()
        })
        .into();

    let ink = measure_ink(&mut cap, el).expect("inherited icon must paint ink");
    assert!((ink.center_y() - VIEWPORT.height / 2.0).abs() <= CENTRE_TOLERANCE);
}

#[test]
fn every_vector_icon_is_contained_and_vertically_centred_in_its_slot() {
    let mut cap = Capture::new();
    let fg = Palette::dark().text_strong;

    for side in [size::ICON_SM, size::ICON_MD, size::ICON_LG] {
        let slot_top = (VIEWPORT.height - side) / 2.0;
        let slot_left = (VIEWPORT.width - side) / 2.0;
        let slot_center_y = VIEWPORT.height / 2.0;

        for icon in VectorIcon::ALL {
            let el: Element<'_, ()> = container(icon_element(icon, side, fg))
                .width(Length::Fixed(VIEWPORT.width))
                .height(Length::Fixed(VIEWPORT.height))
                .align_x(alignment::Horizontal::Center)
                .align_y(alignment::Vertical::Center)
                .into();

            let ink = measure_ink(&mut cap, el)
                .unwrap_or_else(|| panic!("{icon:?} at {side}px painted zero ink"));

            assert!(
                ink.x >= slot_left - 0.5
                    && ink.y >= slot_top - 0.5
                    && (ink.x + ink.width) <= slot_left + side + 0.5
                    && (ink.y + ink.height) <= slot_top + side + 0.5,
                "{icon:?} at {side}px escaped its slot [{slot_left}..{}, {slot_top}..{}]: {ink:?}",
                slot_left + side,
                slot_top + side
            );

            let dy = ink.center_y() - slot_center_y;
            assert!(
                dy.abs() <= CENTRE_TOLERANCE,
                "{icon:?} at {side}px is vertically off-centre by {dy:+.3}px (ink={ink:?}, slot_cy={slot_center_y:.2})"
            );
        }
    }
}
