# COLD START

The sun went out. The people are gone, and what walks about now are bots with borrowed
memories: a few of them kind, most of them not. A co-op survival RPG in first person for one
to four, in a city and a country without an end.

```bash
cargo run --release -p coldstart
```

* **The world is made as you go**, from one number: downtown, suburbs, works, woods, high roads,
  fields, low ground, ash, snow and glass, with railways, trails, settlements and towers you
  climb for what is on the roof. The farther from Kindling, the worse they are, and the better
  what they leave.
* **Days and curfews.** By day you loot. When the siren goes there is a minute to find four walls:
  board the windows, put out the lamps, keep low. Behind the boards there is a bench, a stove,
  a guitar and a lot to mend.
* **Guns nobody has seen before.** Ten makers, eleven kinds, five rarities, and parts that decide
  how each one looks, sounds and behaves. Blades block, throw blows back and never run dry.
* **Friends.** A door with a code: no server and no account. You share one map, notes and marks; trade
  across a table where nothing changes hands until both shake on it; hand rounds over; pick
  each other up; ride in one car; travel to whoever is far off.
* **Cars and dirt bikes** want an engine, tyres, a battery and fuel, and are driven from the seat
  or from behind.
* **Skills grow by doing**, with perks to choose, and things to read that say what happened here.

## Getting about

The pack has six pages: gear, stuff, map, self, friends, pages. It opens where you left it; the
bumpers, Q and E or the number keys change pages, and holding the pack button goes straight to
the map. On the map one press puts a mark, which everybody sees on the map, the compass, the
little map and in the world, with a way there by road. Another button leaves a note: loot,
danger, shelter or a car.

Every key and button can be changed under **Settings**, and so can shaking, flashes, sway, slow
moments, rumble and the three volumes. Settings and lives are kept in the user's config folder
under `opnix-zone/coldstart`, or in `COLDSTART_HOME`.

## Where things are

| Folder | What is in it |
|--------|---------------|
| `src/data` | Everything the game knows: guns, blades, creatures, skills, encounters, words. |
| `src/sim` | The rules. No Bevy, no pictures. `world.rs` and `make.rs` make the land, `places.rs` keeps what is near, `far.rs` is what friends are told, `trade.rs` the table between two. |
| `src/sound` | What each sound is made of, and the music. |
| `src/client` | Pictures, hands and pages. It asks the rules and never decides. `signs.rs` is the one list that the map, the little map, the compass and the marks in the world are all drawn from; `chart.rs` draws the land itself, on a thread of its own. |
| `src/net.rs` | Friends: a door with a code, and what is said through it. |

For whoever works on it: `COLDSTART_SHOW=<scene> OPNIX_SHOT=<file.png>` sets up a scene, takes its
picture and closes (`src/client/dev.rs` lists them: `fight`, `juice`, `night`, `map`, `trade` and
so on; `at:x,z,yaw,pitch` is any place). `OPNIX_FRAMES=60,90,120` takes several,
`COLDSTART_DETAIL=0` to `2` sets the detail, and `OPNIX_BENCH=60` times it instead.
