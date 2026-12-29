//! Every campaign level is driven through the real physics by the pilot.

use slipstone::{campaign, physics::{Course, clock}, pilot};

#[test]
fn every_level_can_be_finished_and_the_times_are_right() {
    let only = std::env::var("LEVEL").ok();
    let mut wrong = Vec::new();
    let mut times = Vec::new();
    for (i, entry) in campaign::all().iter().chain(campaign::bonus()).enumerate() {
        if only.as_ref().is_some_and(|o| !entry.level.name.contains(o.as_str())) {
            continue;
        }
        let course = Course::new(&entry.level);
        match pilot::best(&course, &entry.route) {
            Some((run, nerve)) => {
                let ms = run.ms.unwrap();
                times.push(ms);
                println!("{:2} {:<16} {} nerve {nerve:.2} falls {}", i + 1, entry.level.name, clock(ms), run.falls);
                if run.falls > 0 {
                    wrong.push(format!("{}: fell, last at {}", entry.level.name, run.last));
                } else if ms.abs_diff(entry.level.par) > 30 {
                    wrong.push(format!("{}: takes {ms}, the table says {}", entry.level.name, entry.level.par));
                }
            }
            None => {
                times.push(0);
                for nerve in [0.8, 1.0, 1.2] {
                    let run = pilot::drive(&course, &entry.route, nerve, 150.0);
                    let way = entry.route.get(run.reached);
                    println!("{:2} {:<16} FAILED nerve {nerve} falls {} reached {}/{} at {} gems {}/{} wanted {way:?}", i + 1, entry.level.name, run.falls, run.reached, entry.route.len(), run.last, run.gems, course.gems);
                }
                wrong.push(format!("{}: never finished", entry.level.name));
            }
        }
    }
    println!("{times:?}");
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}
