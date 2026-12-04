# Porchlight's icon

Four lantern options in the Liminal HQ app-icon language (a full-bleed near-black plate with one glyph, as Planboard, Folio, Jar and Quill's current logo have; surveyed in `~/Documents/Liminal HQ/Afterglow/Icon designs/liminal-icon-language.md`), with option 1 built into `AGPORCH.EXE` until the owner picks. The light is Afterglow's gold in its stepped tones, as a halo, rays and a cone; there is no sun and no horizon. The contact sheet that sets each option beside Quill's real logo, Planboard, Folio, Lintel and a screen saver is `~/Documents/Liminal HQ/Afterglow/Icon designs/porchlight-icon-options.png`.

| Option | Silhouette | Borrows from, and why |
| --- | --- | --- |
| 1, Hanging lantern | A lantern on its hook, glass and flame, a halo and six short rays | Planboard's plate, brand gradient and cream glow; Quill's single warm glyph centred on a dark ground |
| 2, Wall light | A bracket on the wall holding a small lantern, with a cone of light falling from it | Lintel's doorway frame in spirit (a structure that frames light); the Afterglow wallpapers' stepped halo |
| 3, Lamp post | A lantern on a post with a flared foot, a halo and rays above | Folio's tall centred glyph; Jar's single-object plate |
| 4, Globe lamp | A round lamp under a cap, a bright core and a ring of rays | The savers' round twilight moon and the Display icon's disc, in the plate language |

## Files

- `gen_icons.py` draws the masters: `masters/porchlight-N.svg` on a 512 grid (rendered at 48 and 32 px) and `masters/porchlight-N-16.svg`, placed pixel by pixel for 16 px as the family's hand-tuned frames are. Edit the generator, never a master.
- `render_icons.py` packs 16, 32 and 48 px as 32-bit BGRA BMP frames with an all-zero AND mask, the form Afterglow's own icons take and ReactOS 0.4.16 loads, into `../platforms/win32/res/agporch.ico`. `--check` is the golden check (WLC-33); `--options DIR` also writes each option's icon, for the contact sheet.
- `SUMS` holds the hashes of the masters, the committed icon and the two scripts.
- `contact_sheet.py` draws the review sheet from the options and the survey's sibling frames.

To change option or design: edit `gen_icons.py` or `CHOSEN` in `render_icons.py`, run `python3 art/render_icons.py`, look at the result at 16, 32 and 48 px on classic grey and on the Dusk desktop, and commit the masters, the icon and `SUMS` together.

## Pointer-set pictures

`gen_pointer_previews.py FORK_ROOT OUT_DIR` draws the three pictures of the tour's pointer chooser (WLC-54) from the fork's arrow cursors into `pages/afterglow/images`; the palette previews beside them are the themes repository's own renders (see that folder's README).
