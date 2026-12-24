//! User preferences kept between sessions, in an ini file. What the file lacks or has wrong falls
//! back to the default; what is out of range is clamped.

pub const MIN_SENSITIVITY: f32 = 0.2;
pub const MAX_SENSITIVITY: f32 = 3.0;

#[derive(Clone, Copy, PartialEq)]
pub struct Settings {
    pub mouse_sensitivity: f32,
    /// 0..1, linear, over everything.
    pub volume: f32,
    pub fullscreen: bool,
    /// Pictures per second while playing: 30, or 60 for whoever has a machine to spare.
    pub frame_limit: u32,
}

impl Default for Settings {
    fn default() -> Settings {
        Settings { mouse_sensitivity: 1.0, volume: 1.0, fullscreen: false, frame_limit: 30 }
    }
}

impl Settings {
    pub fn parse(text: &str) -> Settings {
        let mut s = Settings::default();
        let mut section = "";
        for raw in text.lines() {
            let line = raw.trim();
            if line.starts_with("[") {
                section = line;
                continue;
            }
            let Some(pair) = line.split_once("=") else { continue };
            let key = pair.0.trim();
            let stored = pair.1.trim();
            if section == "[input]" && key == "mouse_sensitivity" {
                s.mouse_sensitivity = number(stored, s.mouse_sensitivity, MIN_SENSITIVITY, MAX_SENSITIVITY);
            } else if section == "[audio]" && key == "volume" {
                s.volume = number(stored, s.volume, 0.0, 1.0);
            } else if section == "[video]" && key == "fullscreen" && (stored == "true" || stored == "false") {
                s.fullscreen = stored == "true";
            } else if section == "[video]" && key == "fps" && (stored == "30" || stored == "60") {
                s.frame_limit = if stored == "60" { 60 } else { 30 };
            }
        }
        s
    }

    pub fn format(&self) -> String {
        format!(
            "[input]\nmouse_sensitivity={}\n[audio]\nvolume={}\n[video]\nfullscreen={}\nfps={}\n",
            self.mouse_sensitivity, self.volume, self.fullscreen, self.frame_limit
        )
    }
}

pub fn number(text: &str, fallback: f32, low: f32, high: f32) -> f32 {
    let Ok(parsed) = text.parse::<f64>() else {
        return fallback;
    };
    let value = parsed as f32;
    if !value.is_finite() {
        return fallback;
    }
    value.clamp(low, high)
}
