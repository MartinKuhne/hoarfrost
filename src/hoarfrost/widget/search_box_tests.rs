//! Tests for search box widget and model (`UIF-PANE-003`, `UIF-PRIN-006`).

use super::*;
use iced::Element;

#[test]
fn test_search_box_constants() {
    assert_eq!(SEARCH_INPUT_HEIGHT, 32.0);
    assert_eq!(SEARCH_ACTION_SIZE, 28.0);
    assert_eq!(SEARCH_PLACEHOLDER, "Search content…");
    assert_eq!(GLYPH_SEARCH, '🔍');
    assert_eq!(GLYPH_CLEAR, '×');
}

#[test]
fn test_search_box_model() {
    let empty = SearchBoxModel::new("");
    assert_eq!(empty.query, "");
    assert!(!empty.is_active());
    assert_eq!(empty.trailing_glyph(), GLYPH_SEARCH);

    let with_text = SearchBoxModel::new("find something");
    assert_eq!(with_text.query, "find something");
    assert!(with_text.is_active());
    assert_eq!(with_text.trailing_glyph(), GLYPH_CLEAR);

    let active_empty = SearchBoxModel::new("").with_active(true);
    assert!(active_empty.is_active());
    assert_eq!(active_empty.trailing_glyph(), GLYPH_CLEAR);
}

#[test]
fn test_search_box_renders_cleanly() {
    #[allow(dead_code)]
    #[derive(Clone, Debug)]
    enum Msg {
        Input(String),
        Submit,
        Clear,
    }

    let search_box = SearchBox::new("query")
        .with_placeholder("Search notes…")
        .on_input(Msg::Input)
        .on_submit(Msg::Submit)
        .on_clear(Msg::Clear);

    let _el: Element<'_, Msg> = search_box.into();
}

#[test]
fn test_search_box_trailing_icon_is_rendered_and_centered() {
    use iced::{Point, Rectangle, Size};

    const SCALE: f32 = 4.0;
    const PROBE_BG: Color = Color {
        r: 1.0,
        g: 0.0,
        b: 1.0,
        a: 1.0,
    };
    let viewport = Size::new(240.0, 80.0);
    let box_origin = Point::new(20.0, 20.0);
    let box_width = 200.0;
    let btn_bounds = Rectangle::new(
        Point::new(
            box_origin.x + box_width - SEARCH_ACTION_SIZE,
            box_origin.y + (SEARCH_INPUT_HEIGHT - SEARCH_ACTION_SIZE) / 2.0,
        ),
        Size::new(SEARCH_ACTION_SIZE, SEARCH_ACTION_SIZE),
    );
    let mut cap = crate::test_helpers::Capture::new();

    for (label, query) in [("idle search", ""), ("active clear", "filter")] {
        let el: Element<'_, ()> = iced::widget::column![
            iced::widget::Space::new().height(Length::Fixed(box_origin.y)),
            iced::widget::row![
                iced::widget::Space::new().width(Length::Fixed(box_origin.x)),
                iced::widget::container(SearchBox::new(query).on_clear(()))
                    .width(Length::Fixed(box_width))
                    .height(Length::Fixed(SEARCH_INPUT_HEIGHT)),
            ],
        ]
        .into();

        let frame = cap.frame_at(viewport, SCALE, PROBE_BG, el);

        let x0 = (btn_bounds.x * SCALE).round() as u32;
        let y0 = (btn_bounds.y * SCALE).round() as u32;
        let x1 = ((btn_bounds.x + btn_bounds.width) * SCALE).round() as u32;
        let y1 = ((btn_bounds.y + btn_bounds.height) * SCALE).round() as u32;

        let mut min_x = u32::MAX;
        let mut min_y = u32::MAX;
        let mut max_x = 0u32;
        let mut max_y = 0u32;

        for py in y0..y1 {
            for px in x0..x1 {
                let p = frame.pixel(px as f32 / SCALE, py as f32 / SCALE);
                let delta = (p[0] as i32 - 255)
                    .abs()
                    .max(p[1] as i32)
                    .max((p[2] as i32 - 255).abs());
                if delta > 6 {
                    min_x = min_x.min(px);
                    min_y = min_y.min(py);
                    max_x = max_x.max(px + 1);
                    max_y = max_y.max(py + 1);
                }
            }
        }

        assert!(
            max_x > 0 && max_y > 0,
            "{label}: trailing action button must paint icon ink"
        );
        let ink = Rectangle::new(
            Point::new(min_x as f32 / SCALE, min_y as f32 / SCALE),
            Size::new(
                (max_x - min_x) as f32 / SCALE,
                (max_y - min_y) as f32 / SCALE,
            ),
        );
        assert!(
            ink.width >= 5.0 && ink.height >= 5.0,
            "{label}: trailing icon ink {ink:?} too small"
        );
        assert!(
            (ink.center_x() - btn_bounds.center_x()).abs() <= 0.75,
            "{label}: trailing icon x center {:.2} drifted from button center {:.2}",
            ink.center_x(),
            btn_bounds.center_x()
        );
        assert!(
            (ink.center_y() - btn_bounds.center_y()).abs() <= 0.75,
            "{label}: trailing icon y center {:.2} drifted from button center {:.2}",
            ink.center_y(),
            btn_bounds.center_y()
        );
    }
}
