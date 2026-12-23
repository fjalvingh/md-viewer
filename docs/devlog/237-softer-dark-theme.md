# Feature: Softer dark theme, Warm Paper and Low Contrast

**Status:** ✅ Complete
**Branch:** `feature/softer-dark-theme`
**Date:** 2026-12-23

## Summary

The dark theme showed `#E0E0E0` text on `#121212`, with headings and bold text in pure white, which glares. It is now grey on charcoal. The light theme is unchanged.

View → Theme also gains three themes ported from storyapp's reader schemes: Warm Paper (`#2E2A22` on `#F2EAD6`), Low Contrast Light (`#55524C` on `#EAE7E0`) and Low Contrast Dark (`#C9C4BB` on `#1E1E1E`). Those schemes define only a background and a text colour; borders, button fills, table stripes, inline code and selection are shades chosen to go with them, and links take storyapp's accents (`#3B5BDB` light, `#748FFC` low-contrast dark).

| Colour | Before | After |
|--------|--------|-------|
| Background (panels, windows) | `#121212` | `#222428` |
| Text fields | `#1E1E1E` | `#2B2D32` |
| Body text | `#E0E0E0` | `#C4C7CC` |
| Headings, bold | `#FFFFFF` | `#DCDEE2` |
| Inline code background | `#404040` | `#36393F` |
| Borders | `#3C3C3C` | `#44474D` |

## Key Discoveries

### Headings and bold text ignore `override_text_color`

egui draws `RichText::strong()` in `Visuals::strong_text_color()`, which is `widgets.active.fg_stroke.color`: pure white in `Visuals::dark()`. Setting only `override_text_color` leaves them white.

### Weak text fades into a lighter background

Weak text (quotes, hints) is the body colour at `weak_text_alpha`, so a lighter background and darker text both lower its contrast. The alpha is 0.7 instead of egui's 0.6 to keep it at 4.5:1 or more.

## Architecture

| Function | Purpose |
|----------|---------|
| `Palette` (`src/palette.rs`) | The themes: `label`, `id` (saved state), `is_dark`, `visuals`, `restored` |
| `Paper`, `Night` | The colours of a tinted light theme and of a dark one, turned into `egui::Visuals` |
| `MarkdownApp::palette_for(dark)` | The theme light or dark mode shows |

`dark_mode` stays a light/dark flag beside the two chosen palettes: everything that asks only "light or dark" (egui's theme, code themes, diagrams, the system theme, Ctrl+D) keeps working. The user's View → Colors choices are applied over the theme as before.

## Testing Notes

- `palette::tests` pin storyapp's colours, keep all text of every theme but the older plain Light at 4.5:1 or more, and restore a saved theme only for its own mode.
- Each new theme was picked from the menu on Xvfb with real clicks.
- The plain light theme's document pane is pixel-identical to before.
- Compared on Xvfb with screenshots before and after.

## Future Improvements

- [ ] Text and background rows in View → Colors
- [ ] The dark colours of exported HTML pages (`PAGE_CSS`) are still brighter on darker
