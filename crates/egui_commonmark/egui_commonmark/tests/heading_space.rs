//! `heading_spacing_above` leaves room above a heading in the document's
//! wrapping layout (devlog 239), the same in every slice.

mod common;
#[allow(unused_imports)]
use common::{FrameExt as _, PanelExt as _};

use egui::{Context, Pos2, Rect, Shape};
use egui_commonmark_extended::{CommonMarkCache, CommonMarkViewer};

fn collect(shape: &Shape, origin: f32, texts: &mut Vec<(String, f32)>) {
    match shape {
        Shape::Text(text) => {
            texts.push((text.galley.text().to_owned(), text.pos.y - origin));
        }
        Shape::Vec(shapes) => shapes.iter().for_each(|s| collect(s, origin, texts)),
        _ => {}
    }
}

/// The painted texts and their content y, in a pane `height` tall scrolled to
/// `offset`.
fn render(md: &str, spacing: f32, height: f32, offset: f32) -> Vec<(String, f32)> {
    let ctx = Context::default();
    let mut cache = CommonMarkCache::default();
    let mut texts = Vec::new();
    for _ in 0..4 {
        let input = egui::RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, egui::vec2(500.0, height))),
            ..Default::default()
        };
        let mut origin = 0.0;
        let full = ctx.run_frame(input, |ctx| {
            egui::CentralPanel::default().show_ctx(ctx, |ui| {
                let out = CommonMarkViewer::new()
                    .heading_spacing_above(spacing)
                    .pending_scroll_offset(Some(offset))
                    .show_scrollable("doc", ui, &mut cache, md);
                origin = out.inner_rect.top() - out.state.clamped_offset().y;
            });
        });
        texts.clear();
        for clipped in &full.shapes {
            collect(&clipped.shape, origin, &mut texts);
        }
    }
    texts
}

fn y(texts: &[(String, f32)], text: &str) -> f32 {
    let found = texts.iter().find(|(t, _)| t == text);
    found
        .unwrap_or_else(|| panic!("{text:?} not in {texts:?}"))
        .1
}

#[test]
fn a_heading_is_set_apart_from_the_text_above_it_only() {
    let md = "# Title\n\nabove\n\n## Section\n\nbelow\n\n> ## Quoted\n";
    let gaps = |spacing| {
        let texts = render(md, spacing, 900.0, 0.0);
        (
            y(&texts, "Title"),
            y(&texts, "Section") - y(&texts, "above"),
            y(&texts, "below") - y(&texts, "Section"),
            y(&texts, "Quoted") - y(&texts, "below"),
        )
    };
    let (small, large) = (gaps(1.0), gaps(3.0));
    assert_eq!(small.0, large.0, "none at the top of the document");
    // Two more body lines, all of them: egui halves a gap the ui does not reach.
    assert!(large.1 > small.1 + 25.0, "{small:?} {large:?}");
    assert!((large.2 - small.2).abs() < 0.5, "{small:?} {large:?}");
    assert!((large.3 - small.3).abs() < 0.5, "{small:?} {large:?}");
}

#[test]
fn a_scrolled_view_leaves_the_same_room() {
    let mut md = String::new();
    for i in 0..80 {
        md.push_str(&format!("## Head {i}\n\nText {i}\n\n"));
    }
    let whole = render(&md, 2.0, 40_000.0, 0.0);
    let end = y(&whole, "Text 79");
    let mut compared = 0;
    for step in 0..12 {
        for (text, top) in render(&md, 2.0, 400.0, end * step as f32 / 12.0) {
            if text.starts_with("Head") || text.starts_with("Text") {
                let expected = y(&whole, &text);
                assert!(
                    (top - expected).abs() < 1.0,
                    "{text}: {top}, not {expected}"
                );
                compared += 1;
            }
        }
    }
    assert!(compared > 40, "{compared}");
}
