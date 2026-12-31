# WICK

First person, alone. Under the old church it is dark, the gate is shut, and the lantern burns down.
Light four cold braziers and the gate opens. A burning brazier fills the lantern again.

```bash
cargo run --release -p wick
```

| | Keys | Pad (Xbox) |
|---|---|---|
| Move, look | WASD, mouse | sticks |
| Touch: light, fill, take | E or left button | A |
| Hood: little light, saves oil | Q or right button | X |

## Where things are

| File | Holds | Knows about drawing? |
|---|---|---|
| `src/place.rs` | the map, drawn in letters, and walls | no |
| `src/delve.rs` | the rules, and every number worth tuning at the top | no |
| `src/round.rs` | one descent: from the menu, through the rules, to the result | no |
| `src/scene.rs` | stone, fire, lantern, camera | yes |
| `src/board.rs` | words and bars over the picture | yes |
| `src/heard.rs` | every sound and both songs, as recipes | - |
| `src/pages.rs` | the page before and the page after | - |
| `src/lib.rs` | what the game says about itself: name, keys, settings | - |

Each frame: `round::run` gives the player's hands to `Delve::step`, which answers with a list of what
happened (`Fx`). Scene, board and sound read that list. So a new thing is a new `Fx`, and one line in each.

## Try

1. In `place.rs`, change letters in `PLAN`. `cargo test -p wick` says if something cannot be reached.
2. In `delve.rs`, set `OIL_SECONDS` to 30.
3. In `scene.rs`, change `LANTERN` or `FIRE`, and see how the whole place turns.

## Not there yet

Somebody else down there. Playing together (the menu offers it, but a room has one place). More than one
map. A place on the shelf of `opnix_zone`, and in `packaging/`.
