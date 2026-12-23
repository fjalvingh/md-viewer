# Feature: Tables stand out by colour

**Status:** ✅ Complete
**Branch:** `feature/softer-dark-theme`
**Date:** 2026-12-23

## Summary

A table was drawn in a border with a line after every column, the last one included, right beside the border, and its header looked like any other row. Tables are now a tinted block with alternating row tints and no border or column lines. The header is set in small bold capitals in an accent colour of the theme, over one rule in that colour.

## Key Discoveries

- **The line after the last column** is egui_extras' resize handle for it. Columns stay resizable: with `noninteractive.bg_stroke` at `Stroke::NONE` a divider shows only while pointed at or dragged.
- **`Painter::with_clip_rect` intersects** with the painter's own clip, so a row background painted from a cell stops at its column. `set_clip_rect` replaces the clip.
- **Header cells need their own measurement.** Cells are measured as body text; bold capitals with letter spacing can be wider even at 0.8 of the size ("illicit"). `widen_for_table_header` and `header_height` measure them as drawn.
- **Capitals are applied in `Style::to_richtext_with_options`,** the last step before the screen, so search ranges and links go by the text as written. Inline code keeps its case. Copying a header by selection copies the capitals.

## Architecture

| Item | Purpose |
|------|---------|
| `TableStyle` (backend `misc.rs`) | Row tint, stripe and header colour; `CommonMarkViewer::table_style`, `None` keeps the bordered table |
| `Style::table_header` | Text of a header cell |
| `paint_table_row`, `StyledRow`, `table_frame_span` | A row's background, or the header's rule, painted from its first cell |
| `Palette::table_style` (app) | The colours per theme |

Markdown and HTML tables share all of it. Inline code backgrounds are a little darker in the themes so they show on a striped row.

## Testing Notes

`tests/styled_tables.rs`: no lines or border, stripes over the full width, wrapped headers inside their row, and rows of a scrolled table where one whole pass puts them. `palette::tests` keep text on the tints at 4.5:1. The scroll and visual regression scripts were not run: they need xdotool.

## Future Improvements

- [ ] Give the front matter table the same style
- [ ] Column alignment (`:---:`, `---:`) is not applied to cells
