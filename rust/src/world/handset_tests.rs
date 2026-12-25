//! The phone at the last moment.

use crate::prelude::*;

/// Nothing between the player and his face, whether he comes or the fire does.
#[test]
fn capture_the_phone_is_not_in_the_hand() {
    let with_phone = |seed| {
        let mut o = new_office(seed);
        o.player.at = v3(7.4, 0.0, -20.0);
        o.tick(STEP, Controls { phone_pressed: true, ..Controls::default() });
        stay(&mut o, 1.0);
        assert!(o.player.handset.raise == 1.0);
        o
    };
    let mut o = with_phone(5);
    o.summon(v3(7.4, 0.0, -14.0), 0.0);
    stay(&mut o, 10.0);
    assert!(caught_by(&o) == Some(Reason::Sight));
    assert!(!o.player.handset.is_in_hand() && !o.player.handset.is_out);
    let mut o = with_phone(5);
    o.start_fire();
    let fire = o.fire.as_mut().unwrap();
    let i = fire.piece_at(o.player.at).unwrap();
    fire.pieces[i].starts = -100.0;
    fire.heat = 0.99;
    assert!(wait_for(&mut o, 10.0, |o| !o.running) && caught_by(&o) == Some(Reason::Fire));
    assert!(!o.player.handset.is_in_hand() && !o.player.handset.is_out);
}
