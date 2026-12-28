//! Every setting there is, in one table: the settings screen, saving and loading all read it.

use crate::save::Settings;

pub enum Shape {
    /// Lowest, highest, step.
    Slide(f32, f32, f32),
    Switch,
    Pick(&'static [&'static str]),
}

pub struct Setting {
    /// Its name in the settings file.
    pub id: &'static str,
    pub tab: usize,
    pub title: &'static str,
    pub about: &'static str,
    pub shape: Shape,
    pub get: fn(&Settings) -> f32,
    pub set: fn(&mut Settings, f32),
}

pub const TABS: [&str; 5] = ["PLAY", "PICTURE", "SCREEN", "SOUND", "CONTROLS"];

macro_rules! slide {
    ($tab:expr, $title:expr, $field:ident, $lo:expr, $hi:expr, $step:expr, $about:expr) => {
        Setting { id: stringify!($field), tab: $tab, title: $title, about: $about, shape: Shape::Slide($lo, $hi, $step), get: |s| s.$field, set: |s, v| s.$field = v }
    };
}
macro_rules! switch {
    ($tab:expr, $title:expr, $field:ident, $about:expr) => {
        Setting { id: stringify!($field), tab: $tab, title: $title, about: $about, shape: Shape::Switch, get: |s| s.$field as u8 as f32, set: |s, v| s.$field = v > 0.5 }
    };
}
macro_rules! pick {
    ($tab:expr, $title:expr, $field:ident, $names:expr, $about:expr) => {
        Setting { id: stringify!($field), tab: $tab, title: $title, about: $about, shape: Shape::Pick($names), get: |s| s.$field as f32, set: |s, v| s.$field = v as u8 }
    };
}

pub static SETTINGS: &[Setting] = &[
    // ---- Play
    switch!(0, "RACE YOUR GHOST", ghost, "YOUR BEST RUN ROLLS ALONG BESIDE YOU"),
    switch!(0, "RACE THE HOUSE", house_ghost, "A GHOST OF THE RUN THAT SET THE PLATINUM TIME"),
    switch!(0, "SPLITS", show_splits, "AT EACH CHECKPOINT, HOW FAR AHEAD OR BEHIND YOUR BEST YOU ARE"),
    switch!(0, "TIPS WHILE PLAYING", show_tips, "SHOWS WHICH BUTTON DOES WHAT UNTIL YOU HAVE USED IT"),
    switch!(0, "FALLING STARTS OVER", hardcore, "A FALL PUTS YOU BACK AT THE START, CLOCK AND ALL. FOR SPEEDRUNS"),
    switch!(0, "ASSIST: STRONG BRAKES", brakes, "LET GO AND THE MARBLE STOPS QUICKLY. TIMES STILL COUNT"),
    // ---- Picture
    slide!(1, "MARBLE OUTLINE", outline, 0.0, 1.0, 0.1, "A LINE ROUND THE MARBLE SO IT STANDS OUT. ZERO TURNS IT OFF"),
    switch!(1, "MARBLE LIGHT", marble_light, "THE MARBLE LIGHTS THE TRACK AROUND IT"),
    switch!(1, "LANDING RING", landing_ring, "IN THE AIR, A RING SHOWS WHERE YOU WILL COME DOWN"),
    switch!(1, "TRAILS", show_trails, "STREAKS BEHIND THE MARBLES"),
    slide!(1, "BRIGHTNESS", brightness, 0.5, 1.6, 0.1, "FOR DARK ROOMS AND BRIGHT ONES"),
    slide!(1, "GLOW", bloom, 0.0, 2.0, 0.1, "HOW MUCH BRIGHT THINGS SHINE"),
    slide!(1, "COLOR", color, 0.0, 1.6, 0.1, "FROM GREY TO VIVID"),
    slide!(1, "SPARKS", particles, 0.0, 1.0, 0.25, "SPARKS, DUST AND CONFETTI. FEWER IS FASTER"),
    switch!(1, "WEATHER", weather, "PETALS, RAIN, SNOW AND EMBERS IN THE AIR"),
    switch!(1, "SHADOWS", shadows, "TURN OFF ON SLOW COMPUTERS"),
    pick!(1, "QUALITY", quality, &["LOW", "MEDIUM", "HIGH"], "SMOOTH EDGES, GLOW AND HOW MUCH IS IN THE AIR"),
    // ---- Screen
    switch!(2, "FULLSCREEN", fullscreen, "FILL THE WHOLE SCREEN"),
    switch!(2, "WAIT FOR SCREEN", vsync, "NO TEARING. OFF: A LITTLE QUICKER TO ANSWER"),
    slide!(2, "FIELD OF VIEW", fov, 50.0, 110.0, 5.0, "WIDER FEELS FASTER"),
    slide!(2, "CAMERA DISTANCE", camera_distance, 0.6, 1.8, 0.1, "HOW FAR BEHIND THE MARBLE"),
    slide!(2, "CAMERA HEIGHT", camera_height, 0.4, 1.8, 0.1, "LOW AND FAST, OR HIGH AND CLEAR"),
    slide!(2, "SCREEN SHAKE", shake, 0.0, 1.0, 0.1, "ZERO TURNS IT OFF"),
    slide!(2, "SIZE OF NUMBERS", hud_size, 0.6, 1.6, 0.1, "CLOCK, SPEED AND GEMS WHILE RACING"),
    switch!(2, "SHOW SPEED", show_speed, "THE SPEEDOMETER"),
    pick!(2, "SPEED IN", units, &["KM/H", "MPH", "M/S"], "WHAT THE SPEEDOMETER COUNTS"),
    switch!(2, "SHOW MEDAL TIMES", show_medals, "THE NEXT MEDAL STILL WITHIN REACH, UNDER THE CLOCK"),
    switch!(2, "SHOW FRAME RATE", show_fps, "FRAMES PER SECOND, IN THE CORNER"),
    // ---- Sound
    slide!(3, "SOUND EFFECTS", sound, 0.0, 1.0, 0.1, "BUMPS, GEMS, SPRINGS AND THE REST"),
    slide!(3, "MUSIC", music, 0.0, 1.0, 0.1, "IT DRIVES HARDER THE FASTER YOU GO"),
    slide!(3, "ROLLING AND WIND", rolling, 0.0, 1.0, 0.1, "HEARING YOUR SPEED HELPS"),
    switch!(3, "QUIET WHEN AWAY", quiet_away, "SILENT WHILE ANOTHER WINDOW IS IN FRONT"),
    // ---- Controls
    slide!(4, "CAMERA SPEED", camera_speed, 0.2, 3.0, 0.1, "RIGHT STICK AND MOUSE"),
    slide!(4, "CAMERA FOLLOWS", camera_assist, 0.0, 1.0, 0.1, "TURNS BEHIND YOU BY ITSELF. ZERO: NEVER"),
    switch!(4, "CAMERA UPSIDE DOWN", invert_y, "UP LOOKS DOWN"),
    switch!(4, "CAMERA MIRRORED", invert_x, "LEFT LOOKS RIGHT"),
    slide!(4, "RUMBLE", rumble, 0.0, 1.0, 0.1, "THE CONTROLLER SHAKES WITH HITS"),
    Setting { id: "deadzone", tab: 4, title: "STICK DEAD ZONE", about: "RAISE IT IF THE MARBLE ROLLS WITH NOBODY TOUCHING THE STICK", shape: Shape::Slide(0.0, 0.4, 0.02), get: |s| s.tuning.deadzone, set: |s, v| s.tuning.deadzone = v },
    Setting { id: "curve", tab: 4, title: "GENTLE STICK MIDDLE", about: "HIGHER: FINER CONTROL FOR SMALL PUSHES", shape: Shape::Slide(0.0, 1.0, 0.1), get: |s| s.tuning.curve, set: |s, v| s.tuning.curve = v },
];

impl Setting {
    pub fn shown(&self, s: &Settings) -> String {
        let v = (self.get)(s);
        match self.shape {
            Shape::Switch => if v > 0.5 { "ON" } else { "OFF" }.into(),
            Shape::Pick(names) => names[(v as usize).min(names.len() - 1)].into(),
            Shape::Slide(_, hi, _) if hi > 10.0 => format!("{v:.0}"),
            Shape::Slide(..) => format!("{:.0}%", v * 100.0),
        }
    }

    /// 0..1 along its range, for a bar.
    pub fn along(&self, s: &Settings) -> Option<f32> {
        match self.shape {
            Shape::Slide(lo, hi, _) => Some(((self.get)(s) - lo) / (hi - lo)),
            _ => None,
        }
    }

    /// One step up or down; switches and picks go round.
    pub fn step(&self, s: &mut Settings, by: i32) {
        let v = (self.get)(s);
        let v = match self.shape {
            Shape::Switch => 1.0 - v,
            Shape::Pick(names) => (v as i32 + by).rem_euclid(names.len() as i32) as f32,
            Shape::Slide(lo, hi, step) => (((v - lo) / step).round() + by as f32).mul_add(step, lo).clamp(lo, hi),
        };
        (self.set)(s, v);
    }

    pub fn load(&self, s: &mut Settings, text: &str) {
        let v = match text {
            "true" => 1.0,
            "false" => 0.0,
            _ => match text.parse::<f32>() {
                Ok(v) if v.is_finite() => v,
                _ => return,
            },
        };
        let (lo, hi) = match self.shape {
            Shape::Switch => (0.0, 1.0),
            Shape::Pick(names) => (0.0, names.len() as f32 - 1.0),
            Shape::Slide(lo, hi, _) => (lo, hi),
        };
        (self.set)(s, v.clamp(lo, hi));
    }

    /// Back to how it came.
    pub fn reset(&self, s: &mut Settings) {
        (self.set)(s, (self.get)(&Settings::default()));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_setting_moves_saves_and_comes_back() {
        let fresh = Settings::default();
        for (i, o) in SETTINGS.iter().enumerate() {
            assert!(SETTINGS[..i].iter().all(|p| p.id != o.id), "{} twice", o.id);
            let mut s = Settings::default();
            o.step(&mut s, -1);
            o.step(&mut s, -1);
            if matches!(o.shape, Shape::Switch) {
                o.step(&mut s, 1);
            }
            assert_ne!((o.get)(&s), (o.get)(&fresh), "{} does nothing", o.id);
            let mut back = Settings::default();
            o.load(&mut back, &(o.get)(&s).to_string());
            assert!(((o.get)(&back) - (o.get)(&s)).abs() < 1e-4, "{}", o.id);
            o.reset(&mut back);
            assert_eq!((o.get)(&back), (o.get)(&fresh));
        }
    }
}
