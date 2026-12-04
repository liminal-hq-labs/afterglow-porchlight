# Porchlight's icon

Three options in the Afterglow desktop icon language, with option 1 built into `AGPORCH.EXE` until the owner picks. The language is surveyed in `~/Documents/Liminal HQ/Afterglow/Icon designs/liminal-icon-language.md`: the dusk plate, a lit rim on the top and left, no ink outline, gold as the one accent in three stepped tones, and the bottom-left corner left plain for ReactOS's shortcut arrow. The contact sheet that sets each option beside Quill, the screen savers and Afterglow's browser icon is `~/Documents/Liminal HQ/Afterglow/Icon designs/porchlight-icon-options.png`.

| Option | Picture | Borrows from, and why |
| --- | --- | --- |
| 1, Doorway | A dark doorway with the stepped sun window lit inside it and the door standing open | The maze saver's stepped sun window (gold, brand gold and pale, nested), because it is the family's own drawing of light at the end of a passage; Lintel's doorway (a beam and two posts) for the frame; the dusk plate of the other savers |
| 2, Porch lamp | A wall lantern glowing in stepped gold, with a low half sun on the horizon behind it | The wallpapers' stepped halo and the Display icon's half sun on a horizon; Quill's single warm glyph centred on a dark ground |
| 3, Lit window | A house on the horizon at dusk with a lit window and door, the sun going down behind layered hills | The Dusk wallpaper's layered hills and half-set sun, and the twilight saver's composition (a warm shape on a dusk plate) |

## Files

- `gen_icons.py` draws the masters: `masters/porchlight-N.svg` on a 48 grid (rendered at 48 and 32 px) and `masters/porchlight-N-16.svg`, placed pixel by pixel for 16 px as Afterglow's hand-tuned frames are. Edit the generator, never a master.
- `render_icons.py` packs 16, 32 and 48 px as 32-bit BGRA BMP frames with an all-zero AND mask, the form Afterglow's own icons take and ReactOS 0.4.16 loads, into `../platforms/win32/res/agporch.ico`. `--check` is the golden check (WLC-33); `--options DIR` also writes each option's icon, for the contact sheet.
- `SUMS` holds the hashes of the masters, the committed icon and the two scripts.
- `contact_sheet.py` draws the review sheet from the options and the sibling icons on the author's machine.

To change option or design: edit `gen_icons.py` or `CHOSEN` in `render_icons.py`, run `python3 art/render_icons.py`, look at the result at 16, 32 and 48 px on classic grey and on the Dusk desktop, and commit the masters, the icon and `SUMS` together.
