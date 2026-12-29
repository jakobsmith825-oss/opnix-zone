# The printed guide

`make.mjs` lays out the magazine: about 120 pages of every foe, blow, suit, skill, spell, meeting
and secret in HUSH. What things do and are called comes from the game's own tables, so the book
is right whenever it is printed. Only its advice is written by hand, in `words.mjs`, and
`make.mjs` stops if that names a skill, suit or calling that no longer exists.

It needs Node with Playwright, Python with Pillow, and `Xvfb`. From the root of the repository:

```bash
cargo run -p hush --example guide_facts > target/guide_facts.json
```

```bash
cargo build -p hush && python3 games/hush/guide/photos.py target/guide_facts.json target/guide_pics
```

The photographs are taken by the game itself (`HUSH_PHOTO=1`, see `src/client/dev.rs`), two at a
time, and those already there are kept. `python3 … suit_ ui_map` takes only the ones that begin so.

The letters are Grenze Gotisch, Sofia Sans, Sofia Sans Condensed and VT323, all under the SIL Open
Font License. `fonts.sh` fetches them from npm:

```bash
bash games/hush/guide/fonts.sh target/guide_fonts
```

```bash
node games/hush/guide/make.mjs target/guide_facts.json target/guide_pics target/guide_fonts target/guide
```

That leaves `target/guide/HUSH-guide.pdf`, and `index.html` beside it for a screen of any width.
It says which pages are too full, and which pictures are missing.
