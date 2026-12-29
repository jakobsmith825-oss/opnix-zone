# For whoever works here: people and agents

Opnix Zone is an engine (`crates/`) and the games made from it (`games/`), in Rust on Bevy. There
are no asset files: every model, sound, song, letter and map is made by code.

## Before you write anything

1. Read [`docs/api/README.md`](docs/api/README.md). It lists every module of the engine, and is
   generated from the source. The page of each crate gives every public item with what it is for.
2. If the engine has it, use it.
3. **If it is not there and it is generic, add it to the engine, not to your game.** Generic means
   that a game about something else could use it as it is. Next to that code there is nothing
   about your game: no names of monsters, no story, no numbers that only suit you. Pass those in.
4. If two games have the same thing, it belongs in the engine. Move it, and make both use it.

| Crate | What goes in it |
|---|---|
| `oz_core` | Rules, shapes and numbers that need no Bevy: chance, noise, collision, maps, models as data, bodies |
| `oz_sound` | Instruments, songs, sound effects, the mixer. No Bevy |
| `oz_input` | Keyboard, mouse, controllers; names of buttons, rebinding, rumble |
| `oz_net` | Finding each other by a code, and sending messages. No servers |
| `oz_engine` | The window, the picture, creatures, words on the screen, sound out loud, pictures and timings for testing |
| `oz_sim` | The rules of a shooter: guns, bots, match modes, replication. Headless |
| `oz_client` | The look and the menus of a shooter |

Dependencies only go up that table. A game that is not a shooter needs neither of the last two.

## A new game

Begin with the smallest whole one:

```bash
cargo run -p oz_engine --example first_game
```

Copy `crates/oz_engine/examples/first_game.rs` to `games/<name>/src/main.rs`, and a `Cargo.toml`
from `games/hush`. The workspace takes in every folder in `games/`. Then keep these three apart,
as HUSH does:

* `data/` says what there is: weapons, creatures, places, as tables of structs.
* `sim/` is the rules. It knows nothing of Bevy's renderer, takes input and gives back events, and
  is given its chance from a seed. It can be played by a test in no time at all.
* `client/` shows it and is all that touches the screen, the sound and the hands of the player.
  It decides nothing.

For a shooter read [`docs/MAKING_A_GAME.md`](docs/MAKING_A_GAME.md) instead.
[`docs/ARCHITECTURE.md`](docs/ARCHITECTURE.md) says how the parts work.

## Code says what it is

* **No magic numbers.** A number that means something has a name and a unit: `const SETTLE_FRAMES:
  u32 = 18`, `reload_seconds`, `range_metres`.
* **Data carries what it is.** If a gun is a struct, the struct holds all there is to know of that
  gun: its name, class, calibre, damage, how it is held, what may be fitted. Nothing elsewhere asks
  "is it number 7?"; it asks the struct. Use an enum rather than two bools or an index.
* **Name the fields.** A table of structs with named fields, not a function taking nine numbers.
* **Names before comments.** A comment says why, or what cannot be seen; it does not repeat the code.
* Every public item of the engine has a line of documentation, and every module says at its top
  what it is for and how to begin. That text is what the next one reads.
* Delete what nothing uses. Git remembers it.

## It has to be fast

The games run on weak laptops without a graphics card, on very wide screens. The engine does the
heavy part, if you let it:

* `start::EnginePlugin` and `eye::WorldEye` (or `present`): the world is drawn small and each
  pixel of the screen is written once.
* `lod`: what is far is plainer, what is too small is not drawn. Give small things a `Reach`. Put
  `AsItIs` on a mesh that you rewrite as you go.
* `pace::Worth`: ask it how many lights and how much mist are worth drawing.
* Share meshes and materials. A new material for each thing is a new draw for each thing.
* Make nothing big in a frame of the game: on another thread, or while loading.
* Do not touch a component that has not changed (`if a != b { a = b }`): Bevy sends it all again.

Measure before and after, one at a time, and write down both:

```bash
OPNIX_BENCH=60 cargo run --release -p hush
```

```bash
OPNIX_PROFILE=5 cargo run --release -p hush --features hush/profile
```

The first prints the time of a frame and what was in it; the second what each system and each
render pass took.

## Check it

```bash
cargo clippy --workspace --all-targets
```

```bash
cargo test --workspace
```

```bash
cargo run -p api_docs
```

The last writes `docs/api` again; a test fails if it is out of date. Look at what you made, too:
`OPNIX_SHOT=file.png` takes a picture of any game made with `EnginePlugin` and closes it, and
`HUSH_SHOW=<scene>` (`games/hush/src/client/dev.rs`) or `OPNIX_AUTOSTART=1` (Iron Town) get to
somewhere worth looking at. Without a screen, use `xvfb-run`.

When what goes over the wire or into a save changes, raise its `VERSION`, or old friends and old
saves are read as nonsense.
