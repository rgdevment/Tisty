# Diagrams

Tisty's official plugin for diagrams: it draws the `mermaid` and `mmd` blocks of
a document, opens each in a window to work on it by hand or in its text, and
gives the drawing for paper, Word and what is shared. Without it Tisty still
draws those blocks, only to be looked at; no document loses a word.

- `src/block.ts` draws a block in its place, `src/window.tsx` is the window where
  it is worked on, and `src/picture.ts` answers with its drawing as an SVG.
- `src/studio/` is the diagram window itself: mind maps, tables, flows and
  classes are laid out and drawn here. Every other kind is drawn by Mermaid.
- Mermaid is not in this package. The manifest declares `mermaid@12` in `uses`,
  and Tisty lends the one copy it carries.
- Only a plugin Tisty reviewed may claim those blocks, and one at a time.
- `LICENSE`: AGPL-3.0-only, like Tisty.
- Code takes nothing from Tisty but `tisty-api` and its own files; CI fails on
  anything else.

`tests/` holds its tests, and `npm run build` writes `package/`, the bytes Tisty
signs and serves.
