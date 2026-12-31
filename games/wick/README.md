# WICK

First person horror, alone or with up to three friends. A dark mansion in a thunderstorm, and nothing to see by
but a flashlight that runs down. Children sit in cages and cry. You have the key to their locks, and when all are
free a door opens: not out, but deeper into the house. Small dark figures with glowing eyes come to your light. The
closer they are, the louder. And now and then somebody tall walks through the rooms.

```bash
cargo run --release -p wick
```

| | Keys | Pad (Xbox) |
|---|---|---|
| Move, look | WASD, mouse | sticks |
| Touch: charge, take, open and shut doors. Hold: unlock a cage, get a friend up | E | A |
| Flashlight on and off: off you are hard to see, and see nothing | Q or right button | X |
| Run, until out of breath | left shift | left stick, pressed |
| Strike, with what is in your hand | left button or F | right trigger |
| First, second, third weapon | 1, 2, 3 | |
| Next weapon | R | right bumper |

They see a flashlight from 9 m, somebody in the dark from 3.4 m, and hear running feet within 9 m through walls.
While one snores it has seen nobody. When it does, it stops, its head shakes, it screeches, and a second later
it comes: faster than you walk, slower than you run. A shut door holds it for a second and a half. A freed
child laughs, runs off and is gone, and a lamp burns on its cage: there they do not go, and the flashlight can be charged.

Knives and pokers lie about. You carry up to three, and each is good for one time, also when one has hold of you:
after the knife it stays away for half a minute, after the poker it lies there for twelve seconds.

**Four parts**: the great hall, the east wing, the cellars and the children's ward, each with more or faster
creatures than the one before. Only the last one leads outside.

**The tall one** comes at a random time in every part, stays for a while, and goes again. She only walks, but
farther than the others does she see a light, no door holds her long, and a weapon stops her for four seconds.

**Together**: who is caught lies in the dark until a friend holds TOUCH beside them; the small ones scatter
for a while then. With an empty flashlight one can take charge from a friend's. In every part there is one more
cage, and it comes last. When everybody who stands is through the door all go on, also those who lay on the floor. The
night is lost when nobody stands, and won when everybody who stands is outside.

## Where things are

| File | Holds | Knows about drawing? |
|---|---|---|
| `src/place.rs` | the four maps, drawn in letters, and walls | no |
| `src/walker.rs` | one player: steps, battery, weapons, fear, being caught | no |
| `src/house.rs` | what all share: cages, doors, the small ones | no |
| `src/small.rs` | what one of the small ones sees and does, and the tall one | no |
| `src/round.rs` | one night: ties player, house, menus and the other machines together | no |
| `src/loose.rs` | what falls, rolls and swings: only for the eye, each machine by itself | at its end |
| `src/scene.rs`, `src/storm.rs` | the house, light, bodies, hands; rain and lightning | yes |
| `src/stuff.rs`, `src/pictures.rs` | furniture; what hangs on the walls | yes |
| `src/board.rs` | words and bars over the picture | yes |
| `src/heard.rs` | every sound and the music, as recipes | - |
| `src/pages.rs` | the page before and the page after | - |
| `src/lib.rs` | what the game says about itself: name, keys, settings | - |

Each frame every machine moves its own `Walker`, which says what the host must hear (`Did`). The host moves
the `House` on and tells everyone what came of it (`News`). Alone, one is the host of an empty room.

## Try

1. In `place.rs`, change letters in `LEVELS`. `cargo test -p wick` says if something cannot be reached, or stands before a door.
2. In `small.rs`, set `HUNT_METRES_PER_SECOND` to 2.6. (You walk 2.7 and run 4.4.)
3. In `loose.rs`, set `FALL` to 1.6, as on the moon.

## Not there yet

A place on the shelf of `opnix_zone`, and in `packaging/`.
