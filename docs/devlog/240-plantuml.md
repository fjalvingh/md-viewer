# Feature: PlantUML diagrams

**Status:** ✅ Complete
**Branch:** `feature/plantuml`
**Date:** 2026-12-23

## Summary

` ```plantuml ` and ` ```puml ` blocks are drawn as diagrams, in the viewer and
in exported pages, without Java or Graphviz.

## Features

- [x] Viewer: background rendering, dark mode, lightbox (mermaid's path)
- [x] HTML export, print and PDF
- [x] `title="…"` of the fence as the caption
- [x] A renderer panic is the block's error, not the end of the app

## Key Discoveries

### Choosing the renderer

Compared with PlantUML 1.2026.7 (Java) on 17 diagrams:

| Crate | Result |
|-------|--------|
| `plantuml-core` 0.6.1 | Matches in layout; wrong shapes for some components and use cases (fixed here) |
| `plantuml-little` 1.2026.2-4 | Overlapping boxes, forks drawn in a row, elements missing |
| `puml` 0.3.0 | Did not compile with Rust 1.92, which the test used; not pursued |

`plantuml-core` also does no I/O: an `!include` of a file is refused, so a
document from elsewhere cannot read files.

### Three fixes in the vendored crate

See `crates/plantuml-core/PATCH.md`. One of them, an exact comparison of
floats, panicked on a real document's diagram with one line repeated: 144 of
168,000 mutated diagrams hit it, all at that one place.

### `panic = "abort"` had to go

With it, `catch_unwind` does nothing, and any panic in a renderer thread ends
the app with the reader's unsaved edits. The release profile unwinds now.

### The labels need the font the layout was measured with

`plantuml-core` has Liberation Sans's widths built in. With mermaid's font list
(DejaVu Sans first, 14 % wider) `textLength` squeezed the letters together, so
`with_installed_fonts` gives PlantUML its own list.

## Architecture

| Function | Purpose |
|----------|---------|
| `plantuml::is_plantuml` | Whether a fence is PlantUML |
| `plantuml::diagram_source` | Adds `@startuml` / `@enduml` and the caption |
| `plantuml::plantuml_svg` | Block to SVG, for the viewer and the export |
| `CodeBlock::render_diagram` | Mermaid's `render_mermaid`, for both kinds |
| `catch_renderer_panic` | Panic to error, also for mermaid and math |

## Future Improvements

- Report the bugs upstream (`crates/plantuml-core/PATCH.md` has examples and
  causes) and drop the vendored copy once they are fixed there.
- Resolve `!include` of files beside the document, if someone asks for it.

## Size

The Linux release binary went from 51.7 to 64.0 MB: the renderer with its
Graphviz port and bundled themes, and the unwinding tables. The two were not
measured apart.
