# Vendored plantuml-core 0.6.1 — md-viewer patch

[plantuml-core](https://github.com/bjornharrtell/plantuml-rs) 0.6.1 from
crates.io (MIT, `LICENSE` from its repository) without its tests, examples and
lockfile, plus three fixes, each marked `md-viewer patch` in the source:

- `src/classdiagram/commands.rs`, `ensure_description_dummy`: an element first
  named in a link keeps the shape its notation gives it. Its brackets were
  stripped before they were looked at, so `[A] --> [B]` drew two interface
  circles and `Bob --> (Use)` a second actor.
- `src/svek/image_description.rs`, `entity_symbol`: a declared `usecase U` or
  `(Use)` is an ellipse. It was drawn as a component.
- `src/activitydiagram3/ftile/snake.rs`, `direction`: coordinates that differ
  by a rounding error count as equal. Comparing them exactly panicked ("Not a
  H or V line!") on ordinary activity diagrams.

The results were compared with PlantUML 1.2026.7 (Java). The tests are in the
renderer: `egui_commonmark_backend/src/plantuml.rs`.

`cargo publish` ignores `[patch.crates-io]`: the crates.io build of md-viewer
uses the stock crate, without these fixes (a panic still becomes the block's
error message).

Drop this copy once a release of plantuml-core has the fixes.
