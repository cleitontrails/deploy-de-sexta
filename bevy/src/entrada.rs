//! Teclado, mouse e janela, do Bevy para o jogo.

use crate::partida::Match;
use bevy::input::mouse::AccumulatedMouseMotion;
use bevy::prelude::*;
use bevy::window::{CursorGrabMode, CursorOptions, MonitorSelection, PrimaryWindow, WindowMode};
use nucleo::prelude as jogo;
use nucleo::prelude::{Controls, Input, PlayerTuning, Screen};

#[derive(Resource, Default)]
pub struct Entered(pub Input);

const SLOTS: [KeyCode; jogo::PACK_SLOTS] = [KeyCode::Digit1, KeyCode::Digit2, KeyCode::Digit3, KeyCode::Digit4];

/// O mesmo que `read_controls` em `rust/src/game/window.rs`, com as teclas do Bevy.
pub fn controls(keys: &ButtonInput<KeyCode>, mouse: &ButtonInput<MouseButton>, moved: Vec2) -> Controls {
    use KeyCode::*;
    let slope = PlayerTuning::default().radians_per_pixel;
    let axis = |more, less| f32::from(keys.pressed(more)) - f32::from(keys.pressed(less));
    Controls {
        right: axis(KeyD, KeyA),
        ahead: axis(KeyW, KeyS),
        run: keys.any_pressed([ShiftLeft, ShiftRight]),
        crouch: keys.any_pressed([ControlLeft, ControlRight, KeyC]),
        crouch_pressed: keys.any_just_pressed([ControlLeft, ControlRight, KeyC]),
        // Sem mouse: `G` mira e o espaço atira. Os botões continuam valendo.
        aim: keys.pressed(KeyG) || mouse.pressed(MouseButton::Right),
        use_pressed: keys.just_pressed(KeyE),
        use_held: keys.pressed(KeyE),
        light_pressed: keys.just_pressed(KeyF),
        throw_pressed: keys.just_pressed(KeyR),
        fire_pressed: keys.just_pressed(Space) || mouse.just_pressed(MouseButton::Left),
        fire_held: keys.pressed(Space) || mouse.pressed(MouseButton::Left),
        slam_pressed: keys.just_pressed(KeyQ),
        phone_pressed: keys.just_pressed(Tab),
        pack_pressed: keys.just_pressed(KeyB),
        slot_pressed: SLOTS.iter().position(|key| keys.just_pressed(*key)),
        step: i32::from(keys.any_just_pressed([KeyD, ArrowRight])) - i32::from(keys.any_just_pressed([KeyA, ArrowLeft])),
        lift: i32::from(keys.any_just_pressed([KeyS, ArrowDown])) - i32::from(keys.any_just_pressed([KeyW, ArrowUp])),
        pan: (axis(ArrowRight, ArrowLeft), axis(ArrowDown, ArrowUp)),
        list_step: i32::from(keys.just_pressed(ArrowDown)) - i32::from(keys.just_pressed(ArrowUp)),
        zoom_pressed: keys.just_pressed(KeyZ),
        center_pressed: keys.just_pressed(KeyX),
        turn: -moved.x * slope,
        tilt: -moved.y * slope,
    }
}

#[allow(clippy::too_many_arguments)]
pub fn read(
    mut entered: ResMut<Entered>,
    keys: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    moved: Res<AccumulatedMouseMotion>,
    window: Single<(&Window, &CursorOptions), With<PrimaryWindow>>,
    mut last: Local<Option<Vec2>>,
) {
    use KeyCode::*;
    let (window, cursor) = *window;
    let captured = !cursor.visible;
    let frame = jogo::Frame::of(window.physical_width() as f32, window.physical_height() as f32);
    let at = window.physical_cursor_position();
    let pointer_moved = !captured && at.is_some() && *last != at;
    *last = at.or(*last);
    let at = last.unwrap_or_default();
    let pointer = frame.in_block((at.x, at.y));
    let click = !captured && mouse.just_pressed(MouseButton::Left);
    let use_key = keys.just_pressed(KeyE);
    // Com o cursor solto, o movimento é dele, e não de quem olha.
    let turned = if captured { moved.delta } else { Vec2::ZERO };
    entered.0 = Input {
        controls: controls(&keys, &mouse, turned),
        up: keys.any_just_pressed([ArrowUp, KeyW]),
        down: keys.any_just_pressed([ArrowDown, KeyS]),
        left: keys.any_just_pressed([ArrowLeft, KeyA]),
        right: keys.any_just_pressed([ArrowRight, KeyD]),
        confirm: use_key || keys.any_just_pressed([Enter, Space]),
        use_key,
        escape: keys.just_pressed(Escape),
        pointer_x: pointer.0,
        pointer_y: pointer.1,
        pointer_moved,
        click,
        drag: click || (!captured && mouse.pressed(MouseButton::Left)),
        focused: window.focused,
    }
}

/// Tela cheia ou janela, e o cursor preso só durante o jogo.
pub fn set_window(now: Res<Match>, window: Single<(&mut Window, &mut CursorOptions), With<PrimaryWindow>>) {
    let (mut window, mut cursor) = window.into_inner();
    let mode = window_mode(now.session.settings.fullscreen);
    if window.mode != mode {
        window.mode = mode
    }
    let captured = now.session.screen == Screen::Playing;
    if cursor.visible == captured {
        cursor.visible = !captured;
        cursor.grab_mode = if captured { CursorGrabMode::Locked } else { CursorGrabMode::None }
    }
}

pub fn window_mode(fullscreen: bool) -> WindowMode {
    if fullscreen { WindowMode::BorderlessFullscreen(MonitorSelection::Current) } else { WindowMode::Windowed }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn with(keys: &[KeyCode], buttons: &[MouseButton]) -> Controls {
        let (mut down, mut mouse) = (ButtonInput::default(), ButtonInput::default());
        keys.iter().for_each(|key| down.press(*key));
        buttons.iter().for_each(|button| mouse.press(*button));
        controls(&down, &mouse, Vec2::ZERO)
    }

    #[test]
    fn shift_and_ctrl_count_on_both_sides() {
        for shift in [KeyCode::ShiftLeft, KeyCode::ShiftRight] {
            assert!(with(&[shift], &[]).run && !with(&[shift], &[]).crouch)
        }
        for ctrl in [KeyCode::ControlLeft, KeyCode::ControlRight, KeyCode::KeyC] {
            assert!(with(&[ctrl], &[]).crouch && !with(&[ctrl], &[]).run)
        }
    }

    #[test]
    fn r_throws_a_click_fires_and_q_slams() {
        assert!(with(&[KeyCode::KeyR], &[]).throw_pressed && !with(&[KeyCode::KeyR], &[]).slam_pressed);
        assert!(with(&[KeyCode::KeyQ], &[]).slam_pressed && !with(&[KeyCode::KeyQ], &[]).throw_pressed);
        assert!(with(&[], &[MouseButton::Left]).fire_pressed && !with(&[], &[MouseButton::Left]).throw_pressed)
    }

    #[test]
    fn g_aims_and_space_fires_like_the_buttons_of_the_mouse() {
        assert!(with(&[KeyCode::KeyG], &[]).aim && with(&[], &[MouseButton::Right]).aim);
        let c = with(&[KeyCode::Space], &[]);
        assert!(c.fire_pressed && c.fire_held && !c.aim)
    }

    #[test]
    fn the_numbers_choose_the_slots_of_the_backpack() {
        for (slot, key) in SLOTS.into_iter().enumerate() {
            assert_eq!(with(&[key], &[]).slot_pressed, Some(slot))
        }
        assert_eq!(with(&[KeyCode::Digit5], &[]).slot_pressed, None)
    }

    #[test]
    fn walking_both_ways_at_once_goes_nowhere() {
        let c = with(&[KeyCode::KeyW, KeyCode::KeyS, KeyCode::KeyD], &[]);
        assert!(c.ahead == 0.0 && c.right == 1.0)
    }
}
