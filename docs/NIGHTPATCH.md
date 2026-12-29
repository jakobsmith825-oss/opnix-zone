# Nightpatch: the plan

A studio you share. Build a room, fill it with racks, desks, tape machines and plants, patch it
all together with cables, and make real music in it with friends. An original game on the Opnix
Zone framework; players are Iron Town's television-headed robots.

## What decides everything else

1. **Everybody runs the whole studio.** Only what people *do* goes over the network (a knob, a
   plug, a key, a placed sofa), never audio. Each machine makes all the sound itself, at full
   quality, and mixes it for its own player's ears.
2. **Everything that makes or takes sound is a module with jacks.** A filter in a rack, a mixer
   on a desk, a tape machine and a loudspeaker are the same kind of thing (`oz_rack::Def`), so any
   jack can be patched to any other, across the room.
3. **Sound only leaves through the air or a pair of headphones.** Loudspeakers and acoustic
   instruments stand somewhere, face somewhere and are heard from where you stand. Headphones
   plugged into a headphone station carry exactly what that station is fed.
4. **The host decides.** Changes are `Op`s the host checks, numbers and passes on. Your own hand
   on a knob or key is heard at once.
5. **Adding a module is one entry.** Its panel, jacks, lights, label and help come from the entry.

## Parts

| Where | What |
|---|---|
| `crates/oz_rack` | Pure Rust, no Bevy, no sound card: module catalogue, DSP, patch graph, tape reels, speakers in a room, headphones |
| `games/nightpatch/src/studio.rs` | The studio as data: room, things, cables, players; every change is an `Op` |
| `games/nightpatch/src/session.rs` | Hosting, joining by code, late joiners |
| `games/nightpatch/src/sound.rs` | The sound card and what the engine is told |
| `games/nightpatch/src/things.rs` | The catalogue: adding a piece of furniture is one line here and a shape in `build.rs` or `more.rs` |
| `games/nightpatch/src/{panel,build,more,room}.rs` | Panels, furniture, the room |
| `games/nightpatch/src/outside.{rs,wgsl}` | The nine places outside: shapes, and a shader for sky, city, ground, water and leaves |
| `games/nightpatch/src/show.rs` | Living pictures (televisions, boards, the dance floor), stage lights, the mirror ball |
| `games/nightpatch/src/arcade.rs` | The game in the arcade cabinet |
| `games/nightpatch/src/shots.rs` | Drives the game from a script, for pictures |
| `games/nightpatch/src/hands.rs` | Pointing, turning, plugging, playing, placing |

Signals are volts, as on real racks: audio about 5 V each way, pitch 1 V per octave from C4,
gates 0 or 8 V.
