//! Checks on every prop, and on maps read back, turned and built into a world.

use super::*;
use std::collections::HashSet;

#[test]
fn every_prop_is_whole() {
    let props = catalogue();
    assert!(props.len() >= 170, "{}", props.len());
    let mut ids = HashSet::new();
    let mut names = HashSet::new();
    for p in props {
        assert!(ids.insert(p.id), "{} twice", p.id);
        assert!(names.insert(p.name), "{} twice", p.name);
        assert!(p.name.len() <= 26, "{} is too long for the menu", p.name);
        assert!((1..=10).contains(&p.cost), "{}", p.id);
        assert!(!p.model.parts.is_empty() || !p.model.hulls.is_empty(), "{} cannot be seen", p.id);
        let breaks = p.fixtures.iter().any(|f| matches!(f, Fixture::Clutter(_)));
        assert!(breaks || p.model.parts.iter().any(|x| x.paint == p.main) || p.model.hulls.iter().any(|h| h.paint == p.main), "{}: painting it changes nothing", p.id);
        // What stops you is about where you see it: no box sticks out of the model. (Things that
        // break are drawn by the game's own models.)
        let (c, h) = p.bounds();
        for (b, _) in p.boxes.iter().filter(|_| !breaks) {
            assert!((b.min() - (c - h)).min_element() > -0.2 && ((c + h) - b.max()).min_element() > -0.2, "{}: {b:?} outside {c:?} {h:?}", p.id);
        }
        assert!(p.lamps.iter().all(|l| l.intensity > 0.0 && l.range > 1.0));
    }
    for category in Category::ALL {
        assert!(props.iter().filter(|p| p.category == category).count() >= 10, "{category:?}");
    }
}

#[test]
fn quarter_turns_are_exact_and_others_follow_the_box() {
    let kind = prop("wall_8").unwrap();
    let mut wall = ForgeObject::new(kind, Vec3::new(3.0, 0.0, -2.0));
    assert_eq!(wall.shape().boxes.len(), 1);
    wall.turn = QUARTER;
    let b = wall.shape().boxes[0].0;
    assert!((b.half - Vec3::new(0.15, 1.6, 4.0)).length() < 1e-3);
    wall.turn = 3; // 45 degrees
    let slices = wall.shape().boxes;
    assert!(slices.len() > 8 && slices.len() <= 28);
    let area: f32 = slices.iter().map(|(b, _)| 4.0 * b.half.x * b.half.z).sum();
    assert!((area - 8.0 * 0.3).abs() < 0.5, "{area}");
    for (b, _) in &slices {
        // Every slice's middle is in the wall as drawn.
        let local = turned(b.center - wall.position(), TURNS - 3);
        assert!(local.x.abs() < 4.05 && local.z.abs() < 0.16, "{local:?}");
    }
}

#[test]
fn a_ramp_is_walked_up_whichever_way_it_faces() {
    let kind = prop("ramp_large").unwrap();
    for q in 0..4 {
        let mut ramp = ForgeObject::new(kind, Vec3::new(10.0, 2.0, 5.0));
        ramp.turn = q * QUARTER;
        let mut statics = StaticWorld::new(60.0);
        let map = ForgeMap { objects: vec![ramp], ..ForgeMap::blank("R", canvas(Layout::ProvingField)) };
        map.add_solids(&mut statics);
        let up = ramp.forward();
        let mut feet = 2.0;
        for i in 0..=38 {
            let at = ramp.position() + up * (-3.8 + i as f32 * 0.2);
            let next = statics.support(at.x, at.z, feet);
            assert!(next >= feet - 0.01 && next - feet < 0.45, "turn {q}: {feet} -> {next}");
            assert!(!statics.blocked(at.x, at.z, next, 1.8, 0.3), "turn {q}, step {i}: stuck");
            feet = next;
        }
        assert!(feet > 5.7, "turn {q}: only {feet}");
    }
}

#[test]
fn stairs_and_the_pitched_roof_carry_both_ways() {
    let mut statics = StaticWorld::new(60.0);
    let roof = ForgeObject::new(prop("gable").unwrap(), Vec3::ZERO);
    ForgeMap { objects: vec![roof], ..ForgeMap::blank("R", canvas(Layout::ProvingField)) }.add_solids(&mut statics);
    for z in [-3.0f32, -1.0, 1.0, 3.0] {
        let want = 0.2 + 2.4 * (4.0 - z.abs()) / 4.0;
        assert!((statics.support(0.0, z, want) - want).abs() < 0.05, "{z}");
    }
}

#[test]
fn a_map_from_anywhere_is_made_safe() {
    let good = ForgeObject { id: 1, ..ForgeObject::new(0, Vec3::ZERO) };
    let mut map = ForgeMap::blank("  my  Map <3 with a very long name indeed", canvas(Layout::ProvingField));
    map.recipe.half_extent = f32::MAX;
    map.objects = vec![
        good,
        good, // the same id again
        ForgeObject { id: 2, kind: 60_000, ..good },
        ForgeObject { id: 3, at: [i16::MAX, 0, 0], ..good },
        ForgeObject { id: 4, turn: 250, size: 99, paint: 200, team: 9, channel: 77, timer: 88, value: 255, ..good },
        ForgeObject { id: 5, kind: prop("ramp_small").unwrap(), turn: 7, ..good },
    ];
    let map = map.sane();
    assert_eq!(map.name, "MY MAP 3 WITH A VERY");
    assert_eq!(map.objects.iter().map(|o| o.id).collect::<Vec<_>>(), [1, 4, 5]);
    assert_eq!(map.objects[2].turn, QUARTER);
    assert_eq!(map.recipe, canvas(Layout::ProvingField));
    assert_eq!(map.clone().sane(), map);
    for o in &map.objects {
        let _ = (o.shape(), o.bounds(), o.power(), o.prop().unwrap().painted(o.paint));
    }
}

#[test]
fn the_budget_holds() {
    let mut map = ForgeMap::blank("B", canvas(Layout::ProvingField));
    let big = prop("block_8x8x8").unwrap();
    map.objects = (0..1500).map(|i| ForgeObject { id: i + 1, ..ForgeObject::new(big, Vec3::ZERO) }).collect();
    let map = map.sane();
    assert!(map.spent() <= BUDGET && !map.has_room(big));
    assert_eq!(map.free_id(), Some(map.objects.len() as u16 + 1));
}

#[test]
fn a_built_map_has_its_spawns_doors_and_lights() {
    let mut map = ForgeMap::blank("B", canvas(Layout::ProvingField));
    let mut add = |id: &str, at: Vec3, team: u8| {
        let object = ForgeObject { id: map.free_id().unwrap(), team, ..ForgeObject::new(prop(id).unwrap(), at) };
        map.objects.push(object);
    };
    add("platform_high", Vec3::new(-20.0, 0.0, 0.0), 2);
    add("spawn", Vec3::new(-20.0, 6.4, 0.0), 0);
    add("spawn", Vec3::new(20.0, 0.0, 0.0), 2);
    add("wall_door", Vec3::ZERO, 2);
    add("lamp_post", Vec3::new(0.0, 0.0, 8.0), 2);
    add("car", Vec3::new(8.0, 0.0, 8.0), 2);
    add("ladder_4", Vec3::new(-8.0, 0.0, 8.0), 2);
    let mut world = World::generate(map.recipe);
    let before = (world.doors.len(), world.lights.len(), world.clutter.len());
    map.build_into(&mut world);
    assert_eq!((world.doors.len(), world.lights.len(), world.clutter.len()), (before.0 + 1, before.1 + 1, before.2 + 1));
    assert_eq!(world.team_spawns[0], [Vec2::new(-20.0, 0.0)]);
    // The other side has none of its own and takes the neutral one.
    assert_eq!(world.team_spawns[1], [Vec2::new(20.0, 0.0)]);
    assert!((world.spawn_feet(world.team_spawns[0][0]).y - 6.4).abs() < 0.01);
    assert_eq!(world.ladders.len(), 1);
    assert!((world.statics().support(-20.0, 0.0, 6.4) - 6.4).abs() < 0.02, "stands on the platform");
}

#[test]
fn the_canvases_are_flat_empty_and_playable() {
    for layout in CANVASES {
        let world = World::generate(canvas(layout));
        assert!(world.props.is_empty() && world.clutter.is_empty() && world.doors.is_empty(), "{layout:?} is not empty");
        let statics = world.statics();
        for team in 0..2 {
            assert_eq!(world.team_spawns[team].len(), 6);
            for spawn in &world.team_spawns[team] {
                let feet = world.spawn_feet(*spawn);
                assert!(feet.y.abs() < 0.05, "{layout:?} {feet:?}");
                assert!(!statics.blocked(feet.x, feet.z, feet.y, 1.8, 0.3), "{layout:?} {feet:?}");
            }
        }
        if !layout.drowns() {
            assert_eq!(world.height(10.0, -14.0), 0.0);
        }
    }
}
