//! PlantUML diagrams (```` ```plantuml ```` and ```` ```puml ````), rendered to
//! SVG by the vendored `plantuml-core`: no Java, no Graphviz, and nothing is
//! read from disk or the network, so an `!include` of a file is refused.

use std::borrow::Cow;

/// Whether a fence's info string names a PlantUML diagram.
pub fn is_plantuml(info: &str) -> bool {
    let lang = info.split_whitespace().next().unwrap_or_default();
    lang.eq_ignore_ascii_case("plantuml") || lang.eq_ignore_ascii_case("puml")
}

/// The `title="..."` of a fence's info string, if it has one with text.
fn fence_title(info: &str) -> Option<&str> {
    let mut rest = info;
    while let Some(at) = rest.find("title=\"") {
        let (before, value) = (&rest[..at], &rest[at + "title=\"".len()..]);
        let end = value.find('"')?;
        // `subtitle="..."` is another attribute.
        if before.is_empty() || before.ends_with(char::is_whitespace) {
            return Some(value[..end].trim()).filter(|title| !title.is_empty());
        }
        rest = &value[end + 1..];
    }
    None
}

/// The text `plantuml-core` gets for a block: with the `@startuml` / `@enduml`
/// lines a block may leave out, and the fence's title as the caption of a
/// diagram that has no title or caption of its own. The caption goes last, so
/// the line numbers in PlantUML's messages stay the block's.
fn diagram_source<'a>(source: &'a str, info: &str) -> Cow<'a, str> {
    let has_start = source
        .lines()
        .any(|line| line.trim_start().starts_with("@start"));
    let is_uml = !has_start
        || source
            .lines()
            .any(|line| line.trim_start().starts_with("@startuml"));
    let has_caption = source.lines().any(|line| {
        matches!(
            line.split_whitespace().next(),
            Some("title" | "caption" | "newpage")
        )
    });
    let caption = fence_title(info).filter(|_| is_uml && !has_caption);
    if has_start && caption.is_none() {
        return Cow::Borrowed(source);
    }

    let body = source.trim_end();
    let mut out = String::with_capacity(source.len() + 64);
    if !has_start {
        out.push_str("@startuml\n");
    }
    let (body, end) = match body.rfind("@enduml") {
        Some(at) if has_start => body.split_at(at),
        _ => (body, "@enduml"),
    };
    out.push_str(body.trim_end());
    out.push('\n');
    if let Some(caption) = caption {
        out.push_str("caption ");
        out.push_str(caption);
        out.push('\n');
    }
    out.push_str(end);
    out.push('\n');
    Cow::Owned(out)
}

/// `plantuml-core` measures text as Liberation Sans, so a wider font would be
/// squeezed into its boxes. Arial and Arimo have the same widths.
const SANS_FONTS: &str =
    "Liberation Sans, Arimo, Arial, Helvetica, Noto Sans, DejaVu Sans, sans-serif";
const MONO_FONTS: &str =
    "Liberation Mono, Cousine, Courier New, DejaVu Sans Mono, Noto Sans Mono, monospace";

/// The SVG with real font names for the generic ones, which `resvg` maps to
/// fonts that may not be installed, and with fallbacks after a named font.
fn with_installed_fonts(svg: &str) -> String {
    const ATTR: &str = "font-family=\"";
    let mut out = String::with_capacity(svg.len() + 256);
    let mut rest = svg;
    while let Some(at) = rest.find(ATTR) {
        let (before, value) = rest.split_at(at + ATTR.len());
        out.push_str(before);
        let end = value.find('"').unwrap_or(value.len());
        match &value[..end] {
            "sans-serif" => out.push_str(SANS_FONTS),
            "monospace" => out.push_str(MONO_FONTS),
            named => {
                out.push_str(named);
                out.push_str(", ");
                out.push_str(SANS_FONTS);
            }
        }
        rest = &value[end..];
    }
    out.push_str(rest);
    out
}

/// A PlantUML block as SVG text, or why there is none (a syntax error, an
/// `!include` of a file). `info` is the fence's info string. Never panics in a
/// build that unwinds: a renderer bug becomes the error.
pub fn plantuml_svg(source: &str, info: &str) -> Result<String, String> {
    let source = diagram_source(source, info);
    crate::misc::catch_renderer_panic(|| {
        plantuml_core::render(&source)
            .map(|svg| with_installed_fonts(&svg))
            .map_err(|err| err.to_string())
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_first_word_of_the_fence_names_the_language() {
        for info in ["plantuml", "puml", "PlantUML", "plantuml title=\"A b\""] {
            assert!(is_plantuml(info), "{info}");
        }
        for info in ["", "rust", "mermaid", "text plantuml"] {
            assert!(!is_plantuml(info), "{info}");
        }
    }

    #[test]
    fn a_fence_title_becomes_the_caption() {
        let source = diagram_source("a -> b\n", "plantuml title=\"How it runs\"");
        assert_eq!(source, "@startuml\na -> b\ncaption How it runs\n@enduml\n");
        let source = diagram_source("@startuml\na -> b\n@enduml\n", "puml title=\"T\"");
        assert_eq!(source, "@startuml\na -> b\ncaption T\n@enduml\n");
        // Its own title wins, and other attributes are not titles.
        let own = "@startuml\ntitle Mine\na -> b\n@enduml\n";
        assert_eq!(diagram_source(own, "plantuml title=\"T\""), own);
        assert_eq!(fence_title("plantuml subtitle=\"x\""), None);
        assert_eq!(fence_title("plantuml title=\"\""), None);
        assert_eq!(fence_title("plantuml title=\"open"), None);
        // `caption` is no mind map syntax.
        let mind = "@startmindmap\n* a\n@endmindmap\n";
        assert_eq!(diagram_source(mind, "plantuml title=\"T\""), mind);
    }

    #[test]
    fn labels_use_the_font_the_layout_was_measured_with() {
        let svg = with_installed_fonts(
            "<g font-family=\"sans-serif\"><text font-family=\"monospace\">C</text>\
             <text font-family=\"'Verdana'\">V</text></g>",
        );
        assert_eq!(
            svg,
            format!(
                "<g font-family=\"{SANS_FONTS}\"><text font-family=\"{MONO_FONTS}\">C</text>\
                 <text font-family=\"'Verdana', {SANS_FONTS}\">V</text></g>"
            )
        );
    }

    #[test]
    fn an_activity_diagram_renders_with_its_text() {
        let svg = plantuml_svg(
            "start\nif (watch?) then (yes)\n  :route;\nelse (no)\n  :wait;\nendif\nstop\n",
            "plantuml title=\"Press\"",
        )
        .unwrap();
        for text in ["watch?", "route", "wait", "Press"] {
            assert!(svg.contains(text), "{text} missing in {svg}");
        }
    }

    /// The vendored crate's patches (crates/plantuml-core/PATCH.md): stock
    /// 0.6.1 draws `[A]` first seen in a link as an interface's circle and a
    /// use case as an actor or a component.
    #[test]
    fn link_endpoints_and_use_cases_keep_their_shape() {
        let svg = plantuml_svg("[A] --> [B]", "plantuml").unwrap();
        assert_eq!(svg.matches("<ellipse").count(), 0, "{svg}");
        assert_eq!(svg.matches("<rect").count(), 8, "{svg}");
        for source in [
            "actor Bob\nBob --> (Use)",
            "usecase U\nactor Bob\nBob --> U",
        ] {
            let svg = plantuml_svg(source, "plantuml").unwrap();
            assert_eq!(svg.matches("<ellipse").count(), 2, "{svg}");
            assert_eq!(svg.matches("<rect").count(), 0, "{svg}");
        }
    }

    /// Stock 0.6.1 panics here ("Not a H or V line!") on a rounding error.
    #[test]
    fn a_rounding_error_in_an_arrow_does_not_panic() {
        let source = "start\n:the laid pairs kept as locked copper;\n\
            :Stage 1: the pair nets alone;\n\
            if (every pair laid whole and clean?) then (yes)\n\
            elseif (a pair tried and not laid,\\nand pairs.stop on?) then (yes)\n\
            :STOPPED: the SES holds the laid pairs;\n:exit status 4;\nstop\n\
            else (no)\nendif\n:the laid pairs kept as locked copper;\n\
            :Stage 2: the rest routed round them\\n(pairs not laid: two loose nets);\n\
            if (every pair laid?) then (yes)\n:exit status 0, 1 or 3 as before;\n\
            else (no)\n:FAILED: the pairs named;\n:exit status 4;\nendif\nstop\n";
        let svg = plantuml_svg(source, "plantuml");
        assert!(svg.is_ok(), "{svg:?}");
    }

    #[test]
    fn a_renderer_panic_becomes_an_error() {
        let result: Result<(), String> = crate::misc::catch_renderer_panic(|| panic!("bug"));
        assert!(result.is_err());
    }

    #[test]
    fn a_file_is_never_included() {
        let err = plantuml_svg("!include /etc/hostname\na -> b", "plantuml").unwrap_err();
        assert!(err.contains("cannot include"), "{err}");
    }
}
