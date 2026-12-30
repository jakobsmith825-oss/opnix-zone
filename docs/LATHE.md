# LATHE: make a game

LATHE is a program to make games with, in the spirit of Godot: a tree of nodes, an inspector, a
script editor, and tools for models, sprites, sounds and songs, all in one window. What it makes
runs on Opnix Zone's own parts, so every made game has pause menus, settings, rebinding,
controller prompts, lighting, music and rooms with a join code before its maker writes a line.

    cargo run --release -p lathe            # the editor
    cargo run --release -p lathe -- play coin_dash
    cargo run -p lathe -- docs              # writes docs/lathe from the code

[`docs/lathe`](lathe/README.md) is the reference for whoever makes a game. It is generated.

## Six decisions

**1. Everything is a node with properties.** A scene is a tree of nodes; a scene can stand inside
another. A kind of node (`Walker`, `Zone`, `Lamp`, `Camera`...) is *one entry* in
`oz_lathe::kinds`: its properties, their types, ranges and defaults, and what it signals. The
inspector, the files, the scripts, the network and the manual all read that entry.

**2. The documentation is part of the type.** Properties, signals and every function a script can
call are declared with a `///` line that the macro *requires*: leave it out and LATHE does not
compile. The types shown are the Rust types themselves (`oz_lathe::doc::Word`). Hovering, F1, the
HELP tab, completion while typing, and `docs/lathe` are views of that one table, and a test fails
when the written pages are behind. Scripts work the same way: `export("speed", 5, "How fast it
swims")` *is* the inspector's slider and its help, and a `---` line over a function documents it
to everybody else who uses that script.

**3. Scripts are Luau.** Lua as people know it, with types, `+=` and real vectors; it runs in a
sandbox (no files, no network, a script that never ends is stopped), so a stranger's game is safe
to open. Anything but `tick` may simply `wait(2)`.

**4. Every game is a co-op game.** The host runs the one true `Stage`; the others send what their
hands do and are shown what came of it. Whoever writes a game never sees this: `Start` puts one
player scene in for each person, `player:held("jump")` reads that person's buttons, wherever they
sit. Playing alone is hosting with nobody else there, so there is no second path. A guest's own
walker is moved at once on their machine and corrected gently. Friends need not own the game: it
is sent to them when they join. Extra controllers on one machine are more players on one screen.

**5. An edit is a message.** Whatever changes a project is an `Edit`, and applying one gives the
edit that undoes it. That one idea is undo, redo, and building the same game together in a room.

**6. No screen in the core.** `crates/oz_lathe` knows nothing of Bevy: projects, nodes, physics,
scripts, co-op. Whole games are played through in tests. `tools/lathe` draws it and is the editor.

## What is where

```
crates/oz_lathe   no Bevy
  doc       what a documented thing is; the words for types
  value     what a property can hold
  kinds     every kind of node
  scene     nodes and trees;  project - everything a game consists of, and its folder
  assets    models, sprites, sounds, songs and tiles, as data
  edit      edits, undo, redo
  stage     a game that runs: nodes, physics, players, timers
  api       every function a script can call;  script - the engine that runs them
  net       what goes between host and guests
  book      the manual, made from all of the above
tools/lathe       the program
  draw      a stage or a scene, drawn with oz_arcade's easel
  player    a project as an oz_arcade game: menus, rooms, settings
  editor    the desk: tree, inspector, view, script, model, sprite, sound, song, help
  demos     the games it comes with, each to show a different side of it
  export    a game as one program of its own
```

## Any kind of game

| A game of this kind | is made from |
|---|---|
| 3D platformer, adventure | `Walker` (moves: free), `Camera` (behind), `Zone`, `Mover` |
| Platformer from the side | `Sky.flat`, `Walker` (moves: side), `Grid`, `Camera` (side), sprites |
| First person | `Walker` (moves: look), `Camera` (eyes), `world.ray` |
| Seen from above, twin stick | `Walker` (moves: free), `Camera` (above) |
| Physics toy, racing, bowling | `Body`, `Joint`, `body:push` |
| Puzzle, board, cards | nodes moved by `node:tween`, `Choices`, `wait` |
| Building, voxels | `Grid`, `grid:put`, `grid:take` |
| Tower defence, survival | `Spawner`, `walker:go` (finds its way), groups |

## Using it with a controller

The desk is dense, as such programs are, so a controller drives a pointer: the left stick moves
it, South clicks, East goes back or opens a menu, the bumpers change the workspace, the right
stick scrolls or turns the view, and a keyboard comes up on the screen where text is wanted.
