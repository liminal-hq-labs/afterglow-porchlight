# Pictures for the tour's choosers

Thirteen 180 x 163, 24-bit BMPs, read at run time from `images\` in the program's folder (WLC-54).

- `afterglow-preview-<palette>.bmp` and `afterglow-preview-<palette>-light.bmp` for Dusk, Ember, Aurora, Graphite and Indigo: the Appearance-page previews of the Afterglow themes repository, rendered by its `desktop/appearance/render.py` (from `preview-template.svg` and the palette's colours) at commit `51d0178`, where the dark palettes draw their dark chrome over the classic (cream) window body. Replace them by rendering again, not by hand.
- `afterglow-pointer-default.bmp`, `afterglow-pointer-outline.bmp` and `afterglow-pointer-large.bmp`: the arrow of each pointer set on a plain tile, drawn by `art/gen_pointer_previews.py FORK_ROOT pages/afterglow/images` from the fork's `ocr_normal.cur`, `afterglow-outline-arrow.cur` and `afterglow-large-arrow.cur`.

Without this folder next to the program the choosers show each choice's words in a box, and everything still works.
