# WICK

First person horror, alone or with up to three friends. A dark mansion in a thunderstorm, the front door is
shut, and the lantern burns down. In four rooms children sit in cages. They look like what
hunts you, but their eyes are blue. Take the lantern to them: fire opens the locks, and when all are free the
door opens. Small dark figures with glowing eyes come to your light. The closer they are, the louder.

```bash
cargo run --release -p wick
```

| | Keys | Pad (Xbox) |
|---|---|---|
| Move, look | WASD, mouse | sticks |
| Touch: fill, take, open and shut doors. Hold: get a friend up | E | A |
| Hood: hard to see, saves oil, little light | Q or right button | X |
| Run, until out of breath | left shift | left stick, pressed |
| Strike, with a knife or a poker | left button or F | right trigger |

They see an open lantern from 9 m, a hooded one from 3.4 m, and hear running feet within 9 m through walls.
While one snores it has seen nobody. When it does, it stops, its head shakes, it screeches, and a second later
it comes: faster than you walk, slower than you run. A shut door holds it for a second and a half. Near a freed
child, who keeps the flame, they do not go, and the lantern can be filled there.

Knives and pokers lie about. One fits in the free hand and is good for one time, also when one has hold of you:
after the knife it stays away for half a minute, after the poker it lies there for twelve seconds.

**Together**: who is caught lies in the dark until a friend holds TOUCH beside them; the small ones scatter
for a while then. With an empty lantern one can take a light from a friend's. A fifth cage, in the
nursery where they wake, comes last. The night is lost when nobody stands, and won when
everybody who stands is outside.

## Where things are

| File | Holds | Knows about drawing? |
|---|---|---|
| `src/place.rs` | the map, drawn in letters, and walls | no |
| `src/walker.rs` | one player: steps, oil, fear, being caught | no |
| `src/house.rs` | what all share: cages, doors, the small ones | no |
| `src/small.rs` | what one of the small ones sees and does | no |
| `src/round.rs` | one night: ties player, house, menus and the other machines together | no |
| `src/scene.rs`, `src/storm.rs` | the house, light, bodies, hands; rain and lightning | yes |
| `src/stuff.rs`, `src/pictures.rs` | furniture; what hangs on the walls | yes |
| `src/board.rs` | words and bars over the picture | yes |
| `src/heard.rs` | every sound and both songs, as recipes | - |
| `src/pages.rs` | the page before and the page after | - |
| `src/lib.rs` | what the game says about itself: name, keys, settings | - |

Each frame every machine moves its own `Walker`, which says what the host must hear (`Did`). The host moves
the `House` on and tells everyone what came of it (`News`). Alone, one is the host of an empty room.

## Try

1. In `place.rs`, change letters in `PLAN`. `cargo test -p wick` says if something cannot be reached.
2. In `small.rs`, set `HUNT_METRES_PER_SECOND` to 2.6. (You walk 2.7 and run 4.4.)
3. In `house.rs`, set `SMALL_PER_FRIEND` to 3.

## Not there yet

More than one map. A place on the shelf of `opnix_zone`, and in `packaging/`.
