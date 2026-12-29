# Gapworks: the plan

Build a brick contraption on a workbench, wire it up yourself, map it to a
controller, then drive it across desks, kitchens, garages and gardens.

## The loop

```
pick a level -> look at the obstacle -> workbench -> wire motors -> map the controller
      ^                                                                     |
      +---- stars, new parts <---- finish <---- drive it, fail, tweak <-----+
```

Failure is cheap: one key flips between bench and level, and the machine comes
back exactly as it was built.

## What comes from the engine, and what is new

| Piece | Source |
|---|---|
| Windowing, ECS, PBR rendering | Bevy 0.16, as the other games |
| Procedural surface textures, noise, RNG, WAV encoding | `oz_core` |
| UDP transport, join codes, invites, LAN | `oz_net::meet` |
| Sticks, dead zones, menu stepping, pad names (Xbox / PS / Nintendo) | `oz_input` |
| Clipboard, config folder | `oz_client` |
| **Bricks, joints, drivetrains, wiring, levels, physics** | **new crate `oz_brick`** (pure Rust, headless, Rapier 3D underneath) |
| **The game** | **new `games/gapworks`** |

The first rule of the engine still holds: `oz_brick` never renders, the game
never decides. The same `oz_brick::Sim` runs in the game, on a multiplayer
host and in the tests that prove the levels.

## How parts connect

Everything sits on a cube grid (one cell = one stud) in any of 24 orientations.

* **Touching solid faces lock together.** No glue step. Click a joint between
  two parts with the link tool to make it *loose* so they can slide past.
* **Moving parts have two or more halves** (a motor's case and its shaft).
  Whatever touches the shaft turns with it. Building groups parts into rigid
  bodies by flood fill, with a real physics joint at each moving part.
* **The editor never locks a mechanism by accident**: a new part that touches
  both sides of a hinge attaches to the side you clicked and stays loose on
  the other.
* **Gears mesh by being next to each other** (8, 24, 40 teeth: radii 0.5, 1.5
  and 2.5 studs, so every pair meets on whole-stud spacing). Belts join any
  two pulleys and slip when overloaded; gears never slip.
* **Ropes, bungees and springs** join any two rope eyes. A winch reels.

That gives the interesting combinations: motor > gears > axle (torque for
speed), winch > rope > boom (crane), servo > hinge > flap (ramp), piston >
slider (reach), differential > two axles, grapple > winch (climb).

## Control: you wire it

* A **receiver** has eight channels. Drag a wire from it to a motor, servo,
  piston, winch, fan, magnet or light.
* Each channel is mapped on the **in-game controller**: pick the channel, then
  press the key, stick or button you want. Modes: *hold*, *toggle*, *stay*
  (like a crane lever). Speed, reverse and smoothing per channel.
* **Sensors** (bumper, distance, tilt), timers and logic gates are signal
  sources too, so a machine can react without the driver.
* **Batteries** set how much power is shared: overload them and all sags.

## Parts, by family (150+)

bricks, beams, plates and slopes | wheels, treads, skis, casters | axles,
gears, pulleys, differential, worm drive | motors, servos, pistons, winches,
fans, rockets | hinges, ball joints, sliders, shocks | ropes, hooks, magnets,
grapples, sticky pads | receiver, batteries, sensors, logic | weights,
balloons, floats | seats, lights, stickers and other show parts.

Structure and wheels can be made of **plastic, wood, steel, rubber, foam or
glide**: weight, grip, bounce and float are all real physics numbers. Every
piece can have its own colour, finish and stickers.

## Levels

Fourteen places of five levels: bedroom desks, kitchen, garage, living room,
mall, backyard, playground, night workshop, bathroom, classroom, beach, snow
day, building site, museum at night. Each stands in a furnished set
(`scenery.rs`) that never reaches into the driving lane. Obstacles: gaps, steps, steep and
slippery slopes, low ceilings, rubble, swinging bridges, moving lifts,
buttons and doors, cargo, water, walls.

Three stars: finish; finish light (part count); finish fast.

**Proof that every level can be won.** `oz_brick::designs` holds reference
machines built from ordinary parts. For every level, a test takes only parts
the story has unlocked by then, builds, wires and drives real machines through
the real simulation, and must reach the flag. At least two different
machines must win each level, so there is never one right answer.

## Modes

Story, Creative (everything unlocked, any level), Multiplayer rounds. Rounds:
everyone gets the same level and parts, a build timer, then all machines drive
together in one world on the host. Points by finishing order or distance.
Co-op: the team wins when everyone is across, so machines can tow each other.

## Editor controls

| | Mouse / keys | Controller |
|---|---|---|
| Orbit / pan / zoom | right drag / middle drag / wheel | right stick / LB + right stick / triggers |
| Pointer | mouse | left stick |
| Place, select | left click | A |
| Rotate | R (T, Y other axes) | X |
| Delete | X, Delete | B |
| Undo, redo | Ctrl Z, Ctrl Y | D-pad left, right |
| Copy, duplicate, mirror | Ctrl C / V, Ctrl D, M | tool wheel |
| Test drive | Space / F5 | Start menu / Y |

A controller moves a real pointer, so nothing is mouse only. In menus the
D-pad also steps between buttons.

## Order of work

1. `oz_brick`: parts, build model, physics compile, drivetrain, control. Tests.
2. Levels, reference machines, solver, proof tests.
3. Game: rendering, workbench, driving, menus, saves, settings, tutorial.
4. Sound and music. 5. Multiplayer. 6. Dev mode, docs, screenshots.

## Looking at it

`GAPWORKS_SHOTS=folder gapworks 1 26 51` photographs a winning machine on each
of those levels in the real renderer and leaves.
