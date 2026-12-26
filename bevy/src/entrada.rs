//! Teclado, mouse e janela, do Bevy para o jogo.

use crate::partida::Match;
use bevy::input::ButtonState;
use bevy::input::keyboard::KeyboardInput;
use bevy::input::mouse::AccumulatedMouseMotion;
use bevy::prelude::*;
use bevy::window::{CursorGrabMode, CursorOptions, MonitorSelection, PrimaryWindow, WindowMode};
use nucleo::prelude as jogo;
use nucleo::prelude::{Controls, Input, PlayerTuning, Screen, Typed};

#[derive(Resource, Default)]
pub struct Entered(pub Input);

const SLOTS: [KeyCode; jogo::PACK_SLOTS] = [KeyCode::Digit1, KeyCode::Digit2, KeyCode::Digit3, KeyCode::Digit4];

/// O mesmo que `read_controls` em `rust/src/game/window.rs`, com as teclas do Bevy.
pub fn controls(keys: &ButtonInput<KeyCode>, mouse: &ButtonInput<MouseButton>, moved: Vec2, typed: Typed) -> Controls {
    use KeyCode::*;
    let slope = PlayerTuning::default().radians_per_pixel;
    let axis = |more, less| f32::from(keys.pressed(more)) - f32::from(keys.pressed(less));
    Controls {
        right: axis(KeyD, KeyA),
        ahead: axis(KeyW, KeyS),
        run: keys.any_pressed([ShiftLeft, ShiftRight]),
        crouch: keys.any_pressed([ControlLeft, ControlRight, KeyC]),
        use_pressed: keys.just_pressed(KeyE),
        use_held: keys.pressed(KeyE),
        light_pressed: keys.just_pressed(KeyF),
        throw_pressed: keys.just_pressed(KeyR),
        fire_pressed: mouse.just_pressed(MouseButton::Left),
        fire_held: mouse.pressed(MouseButton::Left),
        slam_pressed: keys.just_pressed(KeyQ),
        phone_pressed: keys.just_pressed(Tab),
        pack_pressed: keys.just_pressed(KeyB),
        typed,
        enter_pressed: keys.any_just_pressed([Enter, NumpadEnter]),
        slot_pressed: SLOTS.iter().position(|key| keys.just_pressed(*key)),
        step: i32::from(keys.any_just_pressed([KeyD, ArrowRight])) - i32::from(keys.any_just_pressed([KeyA, ArrowLeft])),
        turn: -moved.x * slope,
        tilt: -moved.y * slope,
    }
}

/// O que se escreveu e o que se apagou, na ordem.
pub fn typed<'a>(events: impl Iterator<Item = &'a KeyboardInput>) -> Typed {
    let mut all = Typed::default();
    for event in events.filter(|event| event.state == ButtonState::Pressed) {
        if event.key_code == KeyCode::Backspace {
            all.erase()
        } else if let Some(text) = &event.text {
            text.chars().for_each(|letter| all.push(letter))
        }
    }
    all
}

#[allow(clippy::too_many_arguments)]
pub fn read(
    mut entered: ResMut<Entered>,
    keys: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    moved: Res<AccumulatedMouseMotion>,
    mut events: MessageReader<KeyboardInput>,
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
        controls: controls(&keys, &mouse, turned, typed(events.read())),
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
    use bevy::input::keyboard::Key;

    fn with(keys: &[KeyCode], buttons: &[MouseButton]) -> Controls {
        let (mut down, mut mouse) = (ButtonInput::default(), ButtonInput::default());
        keys.iter().for_each(|key| down.press(*key));
        buttons.iter().for_each(|button| mouse.press(*button));
        controls(&down, &mouse, Vec2::ZERO, Typed::default())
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

    #[test]
    fn what_is_typed_and_erased_in_one_frame_keeps_the_order() {
        let press = |key_code, text: Option<&str>| KeyboardInput {
            key_code,
            logical_key: Key::Dead(None),
            state: ButtonState::Pressed,
            text: text.map(Into::into),
            repeat: false,
            window: Entity::PLACEHOLDER,
        };
        let keys = [press(KeyCode::KeyA, Some("a")), press(KeyCode::Backspace, Some("\u{8}")), press(KeyCode::Digit1, Some("1"))];
        let written: String = typed(keys.iter()).keys().map(|key| key.unwrap_or('<')).collect();
        assert_eq!(written, "A<1")
    }
}
