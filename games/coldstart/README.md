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
* **What it is for.** Pieces of the sun came down when it went out, and the great ones out there
  keep them. Carried home to the great fire they make the days lighter and everybody by it
  stronger, for good: ten steps, and the last one is morning. A piece shows from afar, and you
  can carry three.
* **Days and curfews.** By day you loot. When the siren goes there is a minute to find four walls:
  board the windows, put out the lamps, keep low. Behind the boards there is a bench, a stove,
  a guitar and a lot to mend. Some nights are not like the others: a red one, fog, falling
  stars, hounds, a quiet one, an aurora.
* **Guns nobody has seen before.** Ten makers, eleven kinds, five rarities, and parts that decide
  how each one looks, sounds and behaves. Blades block, throw blows back and never run dry.
* **Sixty of them, and each has its way.** Every one is introduced when you first see it, with a
  hint. The nesting doll has two more in it. The janitor gets up again unless it was steel or the
  head. Wallflowers come only while nobody looks; others only while you do. Shoot the gasman while
  he stands among his friends.
* **Keep at it and you run hot:** close kills, clean shots and parries fill the bar, and for some
  seconds you hit harder, reload faster and run faster. Whoever stands back stays cold.
* **The Pit**, a street away from Kindling: ring the bell, and they come out of the gates round
  after round, somebody with a name every fifth. It pays by the round. The machine beside it
  mostly does not.
* **Seventy-four things that can happen** on the way: some are what they look like.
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

## Playing fair

Whoever opens the door keeps the world, and does not simply believe what a guest's machine asks for:
reach, harm, prices and the number of requests are brought within what somebody could really do from
where they stand (`src/sim/fair.rs`). What a friend carries in their own bag is kept by their own
machine and cannot be checked, so play with people you trust. Making things only to sell them,
taking down what you put up, leaving and coming back, and enemies without an end bring no profit;
`tests/fair.rs` and `tests/habits.rs` hold that.

## Where things are

| Folder | What is in it |
|--------|---------------|
| `src/data` | Everything the game knows: guns, blades, creatures, skills, encounters, nights, words. `foes.rs` has every creature with its habits and attacks, `bodies.rs` and `costumes.rs` what they look like. |
| `src/sim` | The rules. No Bevy, no pictures. `world.rs` and `make.rs` make the land, `places.rs` keeps what is near, `ember.rs` is the great fire and running hot, `pit.rs` the Pit and the machine, `far.rs` is what friends are told, `fair.rs` what they may ask for, `trade.rs` the table between two. |
| `src/sound` | What each sound is made of, and the music. |
| `src/client` | Pictures, hands and pages. It asks the rules and never decides. `signs.rs` is the one list that the map, the little map, the compass and the marks in the world are all drawn from; `chart.rs` draws the land itself, on a thread of its own. |
| `src/net.rs` | Friends: a door with a code, and what is said through it. |

For whoever works on it: `COLDSTART_SHOW=<scene> OPNIX_SHOT=<file.png>` sets up a scene, takes its
picture and closes (`src/client/dev.rs` lists them: `fight`, `juice`, `night`, `map`, `trade` and
so on; `at:x,z,yaw,pitch` is any place, `more:x,z,yaw,pitch,0` to `5` the later creatures six at a
time, `fire:x,z,yaw,pitch,n` the great fire with n embers, `omen:x,z,yaw,pitch,n` a special night, `pit`). `OPNIX_FRAMES=60,90,120` takes several,
`COLDSTART_DETAIL=0` to `2` sets the detail, and `OPNIX_BENCH=60` times it instead.
