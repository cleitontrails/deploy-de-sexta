//! The sounds of the Godot version, and how far each one carries.

use crate::prelude::*;

pub struct SoundSpec {
    pub file: &'static str,
    /// Distance at which it plays at its own volume, and where it can no longer be heard.
    pub unit: f32,
    pub reach: f32,
}

const fn spec(file: &'static str, unit: f32, reach: f32) -> SoundSpec {
    SoundSpec { file, unit, reach }
}

pub const S_STEP_PLAYER: usize = 0;
pub const S_STEP_MANAGER: usize = 3;
pub const S_DOOR_OPEN: usize = 6;
pub const S_DOOR_CLOSE: usize = 7;
pub const S_DOOR_LOCKED: usize = 8;
pub const S_LOCKER: usize = 9;
pub const S_DENIED: usize = 10;
pub const S_ALARM: usize = 11;
pub const S_EXIT_OPEN: usize = 12;
pub const S_ELEVATOR: usize = 13;
pub const S_CRACKLE: usize = 14;
pub const S_LAMP_HUM: usize = 15;
pub const S_SERVER_HUM: usize = 16;
pub const S_AMBIENT: usize = 17;
pub const S_CHASE: usize = 18;
pub const S_HEARTBEAT: usize = 19;
pub const S_BREATH: usize = 20;
pub const S_FLASHLIGHT: usize = 21;
pub const S_PICKUP: usize = 22;
pub const S_PHONE: usize = 23;
pub const S_VIBRATE: usize = 24;
pub const S_SPOTTED: usize = 25;
pub const S_CAUGHT: usize = 26;
pub const S_HELD: usize = 27;
pub const S_TYPING: usize = 28;
pub const S_ROLLBACK_DONE: usize = 29;
pub const S_SWITCH: usize = 30;
pub const S_MEETING_OFF: usize = 31;
/// Three murmurs for each voice, from the shortest to the longest: Daniel and the player.
pub const S_VOICE: usize = 33;
pub const MURMURS: usize = 3;

// After the voices, second players of the same files, each with its own place.
pub const S_SERVER_EAST: usize = 39;
pub const S_VENDING: usize = 40;
pub const S_DENIED_NEAR: usize = 41;
pub const S_LAMP_HUM_2: usize = 42;
pub const S_LAMP_HUM_3: usize = 43;
pub const S_CRACKLE_2: usize = 44;
pub const S_CRACKLE_3: usize = 45;

// Only in the Rust version: `rust/sounds`.
pub const S_MUG: usize = 46;
pub const S_STAPLER: usize = 47;
pub const S_SHOT: usize = 48;
pub const S_SHOT_HIT: usize = 49;
pub const S_BODY_FALL: usize = 50;
pub const S_VICTORY: usize = 51;
pub const S_FIRE: usize = 52;
pub const S_SPRAY: usize = 53;
pub const S_GULP: usize = 54;
pub const S_KEY: usize = 55;

/// One mouth for the recorded lines of each voice, Daniel and the player: the recording changes with the line.
pub const S_SAID: usize = 56;

/// The players of the crackle, shared by all the lamps.
pub const CRACKLES: [usize; 3] = [S_CRACKLE, S_CRACKLE_2, S_CRACKLE_3];

/// The murmur of a line, by who says it and for how long.
pub fn murmur_of(who: Speaker, seconds: f32) -> usize {
    let voice = match who {
        Speaker::Daniel => 0,
        Speaker::Leo => 1,
    };
    let long = if seconds < 2.3 {
        0
    } else if seconds < 3.5 {
        1
    } else {
        2
    };
    S_VOICE + voice * MURMURS + long
}

/// Without a reach, it plays inside the player's head.
pub const SOUNDS: [SoundSpec; 58] = [
    spec("step_player_1", 10.0, 60.0),
    spec("step_player_2", 10.0, 60.0),
    spec("step_player_3", 10.0, 60.0),
    spec("step_manager_1", 7.0, 32.0),
    spec("step_manager_2", 7.0, 32.0),
    spec("step_manager_3", 7.0, 32.0),
    spec("door_open", 5.0, 26.0),
    spec("door_close", 6.0, 28.0),
    spec("door_locked", 4.0, 14.0),
    spec("locker", 4.0, 16.0),
    spec("reader_denied", 5.0, 24.0),
    spec("reader_alarm", 8.0, 45.0),
    spec("exit_open", 8.0, 45.0),
    spec("elevator", 12.0, 60.0),
    spec("lamp_flicker", 3.5, 18.0),
    spec("lamp_hum", 2.2, 9.0),
    spec("server_hum", 5.0, 13.0),
    spec("ambient", 0.0, 0.0),
    spec("chase_loop", 0.0, 0.0),
    spec("heartbeat", 0.0, 0.0),
    spec("breath", 0.0, 0.0),
    spec("flashlight", 0.0, 0.0),
    spec("pickup", 0.0, 0.0),
    spec("phone_notify", 0.0, 0.0),
    spec("phone_vibrate", 0.0, 0.0),
    spec("sting_spotted", 0.0, 0.0),
    spec("sting_caught", 0.0, 0.0),
    spec("door_held", 7.0, 32.0),
    spec("typing", 3.0, 9.0),
    spec("rollback_done", 12.0, 50.0),
    spec("switch_off", 5.0, 24.0),
    spec("meeting_off", 12.0, 55.0),
    spec("phone_call", 3.0, 12.0),
    spec("murmur_0a", 6.0, 30.0),
    spec("murmur_0b", 6.0, 30.0),
    spec("murmur_0c", 6.0, 30.0),
    spec("murmur_1a", 0.0, 0.0),
    spec("murmur_1b", 0.0, 0.0),
    spec("murmur_1c", 0.0, 0.0),
    spec("server_hum", 4.0, 10.0),
    spec("lamp_hum", 2.5, 11.0),
    spec("reader_denied", 4.0, 14.0),
    spec("lamp_hum", 2.2, 9.0),
    spec("lamp_hum", 2.2, 9.0),
    spec("lamp_flicker", 3.5, 18.0),
    spec("lamp_flicker", 3.5, 18.0),
    spec("mug_break", 9.0, 40.0),
    spec("stapler_drop", 7.0, 34.0),
    spec("gun_shot", 0.0, 0.0),
    spec("gun_hit", 9.0, 40.0),
    spec("body_fall", 9.0, 40.0),
    spec("victory", 0.0, 0.0),
    spec("fire", 6.0, 26.0),
    spec("spray", 4.0, 16.0),
    spec("gulp", 0.0, 0.0),
    spec("key", 3.0, 9.0),
    // Until a line is said, the files of the murmurs hold their places.
    spec("murmur_0a", 6.0, 30.0),
    spec("murmur_1a", 0.0, 0.0),
];

/// Which of the `CRACKLES` plays for the lamp at `at`, given the lamps that they still play for.
/// None when that lamp has not finished or when all of them are busy: nothing is cut halfway.
pub fn free_crackle(busy: [Option<Vec3>; 3], at: Vec3) -> Option<usize> {
    let mut free: Option<usize> = None;
    for i in 0..3 {
        if busy[i] == Some(at) {
            return None;
        }
        if busy[i].is_none() && free.is_none() {
            free = Some(CRACKLES[i]);
        }
    }
    free
}

/// The recordings, inside the program.
pub fn sound_file(name: &str) -> Option<&'static [u8]> {
    macro_rules! sounds {
        ($($name:literal),* $(,)?) => {
            match name {
                $($name => Some(include_bytes!(concat!("../../../assets/sounds/", $name, ".wav")).as_slice()),)*
                "mug_break" => Some(include_bytes!("../../sounds/mug_break.wav")),
                "stapler_drop" => Some(include_bytes!("../../sounds/stapler_drop.wav")),
                "gun_shot" => Some(include_bytes!("../../sounds/gun_shot.wav")),
                "gun_hit" => Some(include_bytes!("../../sounds/gun_hit.wav")),
                "body_fall" => Some(include_bytes!("../../sounds/body_fall.wav")),
                "victory" => Some(include_bytes!("../../sounds/victory.wav")),
                "murmur_0a" => Some(include_bytes!("../../sounds/murmur_0a.wav")),
                "murmur_0b" => Some(include_bytes!("../../sounds/murmur_0b.wav")),
                "murmur_0c" => Some(include_bytes!("../../sounds/murmur_0c.wav")),
                "murmur_1a" => Some(include_bytes!("../../sounds/murmur_1a.wav")),
                "murmur_1b" => Some(include_bytes!("../../sounds/murmur_1b.wav")),
                "murmur_1c" => Some(include_bytes!("../../sounds/murmur_1c.wav")),
                "fire" => Some(include_bytes!("../../sounds/fire.wav")),
                "spray" => Some(include_bytes!("../../sounds/spray.wav")),
                "gulp" => Some(include_bytes!("../../sounds/gulp.wav")),
                "key" => Some(include_bytes!("../../sounds/key.wav")),
                _ => None,
            }
        };
    }
    sounds![
        "ambient",
        "breath",
        "chase_loop",
        "door_close",
        "door_held",
        "door_locked",
        "door_open",
        "elevator",
        "exit_open",
        "flashlight",
        "heartbeat",
        "lamp_flicker",
        "lamp_hum",
        "locker",
        "meeting_off",
        "phone_call",
        "phone_notify",
        "phone_vibrate",
        "pickup",
        "reader_alarm",
        "reader_denied",
        "rollback_done",
        "server_hum",
        "step_manager_1",
        "step_manager_2",
        "step_manager_3",
        "step_player_1",
        "step_player_2",
        "step_player_3",
        "sting_caught",
        "sting_spotted",
        "switch_off",
        "typing",
    ]
}
