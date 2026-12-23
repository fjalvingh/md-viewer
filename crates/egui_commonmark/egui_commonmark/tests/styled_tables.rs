//! Tables drawn with a `TableStyle` (devlog 238): tinted rows under a header
//! in small capitals, without a border or column lines.

mod common;
#[allow(unused_imports)]
use common::{FrameExt as _, PanelExt as _};

use egui::{Color32, Context, Pos2, Rect, Shape};
use egui_commonmark_extended::{CommonMarkCache, CommonMarkViewer, TableStyle};

const STYLE: TableStyle = TableStyle {
    row: Color32::from_rgb(1, 2, 3),
    stripe: Color32::from_rgb(4, 5, 6),
    header_text: Color32::from_rgb(200, 100, 50),
};

#[derive(Default, Debug)]
struct Painted {
    /// Text and its rect, y relative to the content.
    texts: Vec<(String, Rect)>,
    /// Painted rects with their fill and stroke width.
    rects: Vec<(Rect, Color32, f32)>,
    vertical_lines: usize,
}

impl Painted {
    fn rect_of(&self, text: &str) -> Rect {
        let found = self.texts.iter().find(|(t, _)| t == text);
        found
            .unwrap_or_else(|| panic!("{text:?} not in {:?}", self.texts))
            .1
    }
}

fn collect(shape: &Shape, origin: f32, painted: &mut Painted) {
    match shape {
        Shape::Text(text) => painted.texts.push((
            text.galley.text().to_owned(),
            text.galley
                .rect
                .translate(text.pos.to_vec2() - egui::vec2(0.0, origin)),
        )),
        Shape::Rect(rect) => painted.rects.push((
            rect.rect.translate(egui::vec2(0.0, -origin)),
            rect.fill,
            rect.stroke.width,
        )),
        Shape::LineSegment { points, stroke } => {
            if points[0].x == points[1].x && points[0].y != points[1].y && stroke.width > 0.0 {
                painted.vertical_lines += 1;
            }
        }
        Shape::Vec(shapes) => shapes.iter().for_each(|s| collect(s, origin, painted)),
        _ => {}
    }
}

/// The document after a few frames in a pane of this size, scrolled to `offset`.
fn render(md: &str, style: Option<TableStyle>, size: egui::Vec2, offset: f32) -> Painted {
    let ctx = Context::default();
    let mut cache = CommonMarkCache::default();
    let mut painted = Painted::default();
    for _ in 0..4 {
        let input = egui::RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, size)),
            ..Default::default()
        };
        let mut origin = 0.0;
        let full = ctx.run_frame(input, |ctx| {
            egui::CentralPanel::default().show_ctx(ctx, |ui| {
                let out = CommonMarkViewer::new()
                    .table_style(style)
                    .pending_scroll_offset(Some(offset))
                    .show_scrollable("doc", ui, &mut cache, md);
                origin = out.inner_rect.top() - out.state.clamped_offset().y;
            });
        });
        painted = Painted::default();
        for clipped in &full.shapes {
            collect(&clipped.shape, origin, &mut painted);
        }
    }
    painted
}

const SMALL: &str = "| Head one | `codeHead` |\n|---|---|\n| a1 | b1 |\n| a2 | b2 |\n| a3 | b3 |\n";

#[test]
fn a_styled_table_has_tinted_rows_and_no_lines() {
    let size = egui::vec2(600.0, 500.0);
    let plain = render(SMALL, None, size, 0.0);
    assert!(plain.vertical_lines > 0, "without a style the lines stay");
    plain.rect_of("Head one");

    let styled = render(SMALL, Some(STYLE), size, 0.0);
    assert_eq!(styled.vertical_lines, 0);
    let frame = styled
        .rects
        .iter()
        .find(|(_, fill, _)| *fill == STYLE.row)
        .expect("the table's background");
    assert_eq!(frame.2, 0.0, "no border");

    // Capitals on screen, but code keeps its case.
    styled.rect_of("HEAD ONE");
    styled.rect_of("codeHead");

    // Only the second body row is striped, over the whole width.
    let stripes: Vec<Rect> = styled
        .rects
        .iter()
        .filter(|(_, fill, _)| *fill == STYLE.stripe)
        .map(|(rect, ..)| *rect)
        .collect();
    assert_eq!(stripes.len(), 1, "{stripes:?}");
    assert!((stripes[0].width() - frame.0.width()).abs() < 1.5);
    for (cell, inside) in [("a1", false), ("a2", true), ("b2", true), ("a3", false)] {
        let center = styled.rect_of(cell).center();
        assert_eq!(stripes[0].contains(center), inside, "{cell}");
    }
}

#[test]
fn an_html_table_takes_the_style() {
    let md = "<table><tr><th>Head</th><th>Two</th></tr><tr><td>a1</td><td>b1</td></tr></table>\n";
    let styled = render(md, Some(STYLE), egui::vec2(600.0, 500.0), 0.0);
    assert_eq!(styled.vertical_lines, 0);
    styled.rect_of("HEAD");
    assert!(styled.rects.iter().any(|(_, fill, _)| *fill == STYLE.row));
}

/// Its capitals can be wider than the body text the cells are measured as, so
/// a header in a narrow column wraps on its own terms.
#[test]
fn a_wrapped_header_fits_its_row() {
    let filler = "many words of body text to take up the width of this column ".repeat(4);
    let md = format!(
        "| illicit million filling still | willing Williams wins | c |\n|---|---|---|\n| a1 | b1 | {filler} |\n"
    );
    for width in [260.0, 340.0, 420.0, 600.0] {
        let styled = render(&md, Some(STYLE), egui::vec2(width, 900.0), 0.0);
        let first_body_row = styled.rect_of("a1").top();
        for (text, rect) in &styled.texts {
            if text.starts_with("ILLICIT") || text.starts_with("WILLING") {
                assert!(
                    rect.bottom() <= first_body_row,
                    "{width}: {text:?} at {rect:?} runs into the row at {first_body_row}"
                );
            }
        }
    }
}

/// The rows a scrolled view lays out lie where one pass over all of them puts
/// them, and the text after the table does too.
#[test]
fn a_scrolled_styled_table_keeps_its_rows_in_place() {
    let mut md = String::from("Before.\n\n| Name | Remarks |\n|---|---|\n");
    for i in 0..120 {
        let words = "some words that wrap in a narrow column ".repeat(i % 4 + 1);
        md.push_str(&format!("| row{i} | {words} |\n"));
    }
    md.push_str("\nAfter the table.\n");
    let whole = render(&md, Some(STYLE), egui::vec2(420.0, 60_000.0), 0.0);
    let after = whole.rect_of("After the table.").top();

    let mut compared = 0;
    for offset in [0.0, 300.0, after * 0.5, after - 300.0] {
        let view = render(&md, Some(STYLE), egui::vec2(420.0, 500.0), offset);
        for (text, rect) in &view.texts {
            if text.starts_with("row") || text == "After the table." {
                let expected = whole.rect_of(text).top();
                assert!(
                    (rect.top() - expected).abs() < 1.0,
                    "offset {offset}: {text} at {} instead of {expected}",
                    rect.top()
                );
                compared += 1;
            }
        }
    }
    assert!(compared > 20, "{compared}");
}
