# Wetriem Rendering Engine Notes

## Repository structure
- `crates/engine`: core rendering library.
  - `dom.rs`: DOM node types.
  - `html.rs`: HTML tokenizer + parser for supported subset.
  - `css.rs`: CSS tokenizer/parser + selector matching.
  - `style.rs`: style resolution and cascade.
  - `layout.rs`: block layout (vertical flow) and snapshot helpers.
  - `paint.rs`: conversion from layout tree to draw commands.
  - `raster.rs`: software rasterizer and PNG writing.
  - `color.rs`: color parsing and RGBA helpers.
- `crates/cli`: command-line interface (`render` command).
- `examples/hello.html`: demo HTML+CSS input.
- `tests`: integration + golden tests.

## Commands
- Format: `cargo fmt`
- Tests: `cargo test`
- Demo render:
  - `cargo run -- render examples/hello.html out.png --width 800 --height 600`

## Supported MVP subset
### HTML
- Tags: `html`, `body`, `div`, `p`, `span`.
- Attributes: `id`, `class`, `style`.
- Text nodes are parsed but ignored by layout/paint.
- Strict parser assumptions; malformed HTML behavior is unspecified.

### CSS
- Selectors: tag, `.class`, `#id`.
- Declarations: `width`, `height`, `margin`, `padding`, `background-color`, `display` (block only).
- Units: `px` for lengths.
- Colors: `#RRGGBB` plus `red`, `green`, `blue`, `black`, `white`, `gray`.

## Conventions
- Keep dependencies minimal.
- Prefer deterministic tests and snapshot-like assertions for layout.
- Preserve software-only rendering path (no browser/JS).
