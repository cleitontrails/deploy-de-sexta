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
pub const S_STEP_CREW: usize = 27;
pub const S_HELD: usize = 30;
pub const S_TYPING: usize = 31;
pub const S_ROLLBACK_DONE: usize = 32;
pub const S_TOTEM_BUSY: usize = 33;
pub const S_TOTEM_STEP: usize = 34;
pub const S_SWITCH: usize = 35;
pub const S_MEETING_OFF: usize = 36;
pub const S_PHONE_CALL: usize = 37;
pub const S_VOICE: usize = 38;

// After the lines, second players of the same files, each with its own place.
pub const S_SERVER_EAST: usize = 68;
pub const S_VENDING: usize = 69;
pub const S_DENIED_NEAR: usize = 70;
pub const S_LAMP_HUM_2: usize = 71;
pub const S_LAMP_HUM_3: usize = 72;
pub const S_CRACKLE_2: usize = 73;
pub const S_CRACKLE_3: usize = 74;

// Only in the Rust version: `rust/sounds`.
pub const S_MUG: usize = 75;
pub const S_STAPLER: usize = 76;
pub const S_SHOT: usize = 77;
pub const S_SHOT_HIT: usize = 78;
pub const S_BODY_FALL: usize = 79;
pub const S_VICTORY: usize = 80;

/// The players of the crackle, shared by all the lamps.
pub const CRACKLES: [usize; 3] = [S_CRACKLE, S_CRACKLE_2, S_CRACKLE_3];

// Lines, counted from `S_VOICE`. The first ten are Daniel's.
/// What Daniel says about each rescue after the first.
pub const V_ANGRY: usize = 10;
pub const V_BRIAN_JOIN: usize = 13;
pub const V_BRIAN_WARN: usize = 14;
pub const V_BRIAN_WAIT: usize = 16;
pub const V_BRIAN_HIDE: usize = 17;
pub const V_BRIAN_CHAT: usize = 19;

/// Of whoever was saved, by `Who.index`.
pub const V_THANKS: usize = 22;
pub const V_GREETING: usize = 25;
pub const V_HOLD: usize = 28;
pub const V_SHOUT: usize = 29;

/// Without a reach, it plays inside the player's head.
pub const SOUNDS: [SoundSpec; 81] = [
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
    spec("step_player_1", 4.0, 18.0),
    spec("step_player_2", 4.0, 18.0),
    spec("step_player_3", 4.0, 18.0),
    spec("door_held", 7.0, 32.0),
    spec("typing", 3.0, 9.0),
    spec("rollback_done", 12.0, 50.0),
    spec("totem_busy", 3.0, 12.0),
    spec("totem_step", 6.0, 28.0),
    spec("switch_off", 5.0, 24.0),
    spec("meeting_off", 12.0, 55.0),
    spec("phone_call", 3.0, 12.0),
    spec("voice_minutinho", 6.0, 30.0),
    spec("voice_alinhamento", 6.0, 30.0),
    spec("voice_online", 6.0, 30.0),
    spec("voice_achei", 6.0, 30.0),
    spec("voice_rapidinho", 6.0, 30.0),
    spec("voice_cade", 6.0, 30.0),
    spec("voice_sistema", 6.0, 30.0),
    spec("voice_despesas", 6.0, 30.0),
    spec("voice_convocacao", 6.0, 30.0),
    spec("voice_sei", 6.0, 30.0),
    spec("voice_quem", 6.0, 30.0),
    spec("voice_onde", 6.0, 30.0),
    spec("voice_saida", 6.0, 30.0),
    spec("voice_b_que", 4.0, 20.0),
    spec("voice_b_vindo", 4.0, 20.0),
    spec("voice_b_vindo", 4.0, 20.0),
    spec("voice_b_espera", 4.0, 20.0),
    spec("voice_b_abaixei", 4.0, 20.0),
    spec("voice_b_abaixei", 4.0, 20.0),
    spec("voice_b_mil", 4.0, 20.0),
    spec("voice_b_sexta", 4.0, 20.0),
    spec("voice_b_mil", 4.0, 20.0),
    spec("voice_g_nota", 4.0, 20.0),
    spec("voice_m_acabou", 4.0, 20.0),
    spec("voice_h_renovado", 4.0, 20.0),
    spec("voice_g_espera", 4.0, 20.0),
    spec("voice_m_espera", 4.0, 20.0),
    spec("voice_h_espera", 4.0, 20.0),
    spec("voice_h_porta", 4.0, 20.0),
    spec("voice_m_grito", 14.0, 70.0),
    spec("server_hum", 4.0, 10.0),
    spec("lamp_hum", 2.5, 11.0),
    spec("reader_denied", 4.0, 14.0),
    spec("lamp_hum", 2.2, 9.0),
    spec("lamp_hum", 2.2, 9.0),
    spec("lamp_flicker", 3.5, 18.0),
    spec("lamp_flicker", 3.5, 18.0),
    spec("mug_break", 9.0, 40.0),
    spec("stapler_drop", 7.0, 34.0),
    spec("staple_shot", 0.0, 0.0),
    spec("staple_hit", 9.0, 40.0),
    spec("body_fall", 9.0, 40.0),
    spec("victory", 0.0, 0.0),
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

/// What each line says, in the order of the voices above.
pub fn voice_text(line: usize) -> String {
    match line {
        0 => "Tem um minutinho?".to_string(),
        1 => "Só um alinhamento rápido...".to_string(),
        2 => "Eu vi você online...".to_string(),
        3 => "Te achei!".to_string(),
        4 => "É rapidinho!".to_string(),
        5 => "Cadê você?".to_string(),
        6 => format!("É sobre o {}.", names().deploy_system),
        7 => format!("Vi que você não lançou no {}.", names().expenses),
        8 => "Te mandei uma convocação.".to_string(),
        9 => "Eu sei que você está online.".to_string(),
        10 => "Quem soltou ele?".to_string(),
        11 => "Aonde vocês vão? Eu não liberei ninguém.".to_string(),
        12 => "NINGUÉM SAI SEM FALAR COMIGO.".to_string(),
        13 => format!("Cara, o que aconteceu com o {}?", names().deploy_system),
        14 => "Ele tá vindo.".to_string(),
        15 => "Abaixa. É ele.".to_string(),
        16 => "Ei, me espera.".to_string(),
        17 => "Abaixei.".to_string(),
        18 => "Quieto. Quieto.".to_string(),
        19 => "Eu aceitei a mesma reunião umas mil vezes.".to_string(),
        20 => "Nunca mais faço deploy na sexta.".to_string(),
        21 => "Os outros ainda estão lá. Travados.".to_string(),
        22 => "Era só um café...".to_string(),
        23 => "Acabou? Acabou mesmo?".to_string(),
        24 => "Assinei sem ler.".to_string(),
        25 => "Tô aqui. Vai lá.".to_string(),
        26 => "Essa reunião dava para ser um e-mail.".to_string(),
        27 => "Cuidado com ele.".to_string(),
        28 => "Deixa que eu seguro!".to_string(),
        _ => format!("{}, tem um minutinho?", names().manager),
    }
}

/// The lines that suit what he is doing.
pub fn voice_lines(mood: Mood) -> Vec<usize> {
    match mood {
        Mood::Patrol => vec![0, 1, 2, 6, 7],
        Mood::Investigate => vec![2, 0, 5],
        Mood::Search => vec![5, 8, 2],
        Mood::Chase => vec![3, 4, 6],
        Mood::Inspect => vec![5, 9],
    }
}

/// The recordings, inside the program.
pub fn sound_file(name: &str) -> Option<&'static [u8]> {
    macro_rules! sounds {
        ($($name:literal),* $(,)?) => {
            match name {
                $($name => Some(include_bytes!(concat!("../../../assets/sounds/", $name, ".wav")).as_slice()),)*
                "mug_break" => Some(include_bytes!("../../sounds/mug_break.wav")),
                "stapler_drop" => Some(include_bytes!("../../sounds/stapler_drop.wav")),
                "staple_shot" => Some(include_bytes!("../../sounds/staple_shot.wav")),
                "staple_hit" => Some(include_bytes!("../../sounds/staple_hit.wav")),
                "body_fall" => Some(include_bytes!("../../sounds/body_fall.wav")),
                "victory" => Some(include_bytes!("../../sounds/victory.wav")),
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
        "totem_busy",
        "totem_step",
        "typing",
        "voice_achei",
        "voice_alinhamento",
        "voice_b_abaixei",
        "voice_b_espera",
        "voice_b_mil",
        "voice_b_que",
        "voice_b_sexta",
        "voice_b_vindo",
        "voice_cade",
        "voice_convocacao",
        "voice_despesas",
        "voice_g_espera",
        "voice_g_nota",
        "voice_h_espera",
        "voice_h_porta",
        "voice_h_renovado",
        "voice_m_acabou",
        "voice_m_espera",
        "voice_m_grito",
        "voice_minutinho",
        "voice_onde",
        "voice_online",
        "voice_quem",
        "voice_rapidinho",
        "voice_saida",
        "voice_sei",
        "voice_sistema",
    ]
}
