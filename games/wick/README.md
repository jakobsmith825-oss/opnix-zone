# WICK

First person horror, alone or with up to three friends. A dark mansion in a thunderstorm, the front door is
shut, and the lantern burns down. Light the four candelabras and the door opens. Small dark figures with
glowing eyes come to your light. The closer they are, the louder.

```bash
cargo run --release -p wick
```

| | Keys | Pad (Xbox) |
|---|---|---|
| Move, look | WASD, mouse | sticks |
| Touch: light, fill, take. Hold: get a friend up | E or left button | A |
| Hood: hard to see, saves oil, little light | Q or right button | X |

They see an open lantern from 11 m, a hooded one from 3.4 m, and never go where candles burn.

**Together**: who is caught lies in the dark until a friend holds TOUCH beside them; the small ones scatter
for a while then. With an empty lantern one can take a light from a friend's. A fifth candelabra, in the
nursery where they wake, has to be lit last. The night is lost when nobody stands, and won when
everybody who stands is outside.

## Where things are

| File | Holds | Knows about drawing? |
|---|---|---|
| `src/place.rs` | the map, drawn in letters, and walls | no |
| `src/walker.rs` | one player: steps, oil, fear, being caught | no |
| `src/house.rs` | what all share: candles, door, the small ones | no |
| `src/small.rs` | what one of the small ones sees and does | no |
| `src/round.rs` | one night: ties player, house, menus and the other machines together | no |
| `src/scene.rs`, `src/storm.rs` | the house, light, bodies; rain and lightning | yes |
| `src/board.rs` | words and bars over the picture | yes |
| `src/heard.rs` | every sound and both songs, as recipes | - |
| `src/pages.rs` | the page before and the page after | - |
| `src/lib.rs` | what the game says about itself: name, keys, settings | - |

Each frame every machine moves its own `Walker`, which says what the host must hear (`Did`). The host moves
the `House` on and tells everyone what came of it (`News`). Alone, one is the host of an empty room.

## Try

1. In `place.rs`, change letters in `PLAN`. `cargo test -p wick` says if something cannot be reached.
2. In `small.rs`, set `HUNT_METRES_PER_SECOND` to 2.6. (You walk 2.7.)
3. In `house.rs`, set `SMALL_PER_FRIEND` to 3.

## Not there yet

More than one map. A place on the shelf of `opnix_zone`, and in `packaging/`.
