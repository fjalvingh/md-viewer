# Feature: Headings stand out

**Status:** ✅ Complete
**Branch:** `feature/softer-dark-theme`
**Date:** 2026-12-23

## Summary

Headings fell away in the text: they had the body's colour and stood as far from the text above as from the text below. They now have the theme's accent, the colour of table headers (devlog 238), and more room above. A rule above them was considered and not needed.

## Key Discoveries

- **`heading_spacing_above` had no effect** in the document's wrapping layout: `add_space` moves sideways there, so devlog 143 made `typography_spacing` skip it. An empty row (`set_row_height`, then `end_row`) does leave vertical room, but only half of it: egui grows a ui when something is drawn, and `available_rect_before_wrap` takes the middle between the ui's bottom and a cursor below it. `expand_to_include_y` after the empty row gives all of it.
- **The room must not depend on the pass.** A viewport slice can start at any heading, so whether to leave it goes by the heading's source offset, not by "is this the first block laid out".
- A heading's recorded position is now below the room, so an outline jump still puts the heading itself 50 pt under the pane top.

## Architecture

| Item | Purpose |
|------|---------|
| `CommonMarkOptions::heading_color`, `CommonMarkViewer::heading_color` | Heading text colour; links and inline code keep theirs |
| `heading_start_spacing` | Leaves an empty row in a wrapping layout |

md-viewer passes `Palette::table_style().header_text` and `heading_spacing_above(1.0)`. No room at the start of the document, or in lists and quotes.

## Testing Notes

`tests/heading_space.rs`: room above only, none at the top or in a quote, and scrolled views where one whole pass puts the text. `palette::tests` keep the accent at 4.5:1 on the page.
