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

## The bugs, for a report upstream

Not reported yet. Checked on 2026-12-23: every example below fails in 0.6.1
from crates.io and in the project's `main` at `13d9f8a`, and is right in
PlantUML 1.2026.7 (Java). The project's documents say nothing about reports
written with AI, for or against. Many of its own recent commits name Claude as
co-author.

### 1. An element first named in a link loses its shape (fixed here)

```plantuml
@startuml
[A] --> [B]
@enduml
```

Expected two components, got two interface circles. In the same way
`actor Bob` with `Bob --> (Use)` draws the use case as a second actor.
Declaring `[A]` and `[B]` on lines of their own first avoids it.

Cause: `ensure_description_dummy` calls `unquote`, which strips `[..]`, `(..)`
and `:..:` as well as quotes, and then looks at the first character to choose
the type.

### 2. A declared use case is drawn as a component (fixed here)

```plantuml
@startuml
usecase U
@enduml
```

Expected an ellipse, got a component's box.

Cause: `full_symbol` gives a use case its type but no symbol, and
`entity_symbol` falls back to the component symbol.

### 3. Panic "Not a H or V line!" (fixed here)

```plantuml
@startuml
:rtaodopper;
if (rrhoeandean?) then (s)
elseif () then (s)
:OEtheSESolds the laid pairs;
@enduml
```

The texts look odd because the example was shortened by a program: whether it
panics depends on the exact text widths. It started as an ordinary diagram.

Cause: `direction` in `ftile/snake.rs` compares coordinates with `==`. Two that
should be equal differ by a rounding error, so the line counts as slanted.

### 4. A syntax error is always reported on line 1 (not fixed here)

```plantuml
@startuml
A -> B
A -> B
this is ] no syntax {{
@enduml
```

Expected the line of the error (PlantUML says line 4 of the file), got
`Syntax Error? (line 1)`, wherever the bad line was in the examples tried. The
cause was not looked into. md-viewer shows this message as it is.
