use crate::prelude::*;

const ALL: [Stance; 7] = [Stance::Walk, Stance::Chase, Stance::Reach, Stance::Stoop, Stance::Hurt, Stance::Kneel, Stance::Fallen];

#[test]
fn daniel_every_pose_is_sound_stands_on_the_floor_and_fits_under_the_ceiling() {
    for detail in [FINE, PLAIN] {
        for (i, b) in build_bodies(detail).iter().enumerate() {
            assert!(is_sound(&b.mesh) && inside_out(&b.mesh) < 0.01, "{i}");
            assert!(b.mesh.lo.y > -0.03 && b.mesh.lo.y < 0.05 && b.mesh.hi.y < 2.3, "{i}: {:?} {:?}", b.mesh.lo, b.mesh.hi);
            assert!(b.mesh.lo.x > -0.95 && b.mesh.hi.x < 0.95 && b.mesh.lo.z > -1.6 && b.mesh.hi.z < 1.2, "{i}");
        }
    }
}

#[test]
fn daniel_each_stance_has_its_own_body_and_the_steps_come_around() {
    let of = |stance, stride, moving| body_of(Pose { stance, stride, moving, ..Pose::default() });
    let first: Vec<usize> = ALL.iter().map(|s| of(*s, 0.0, true)).collect();
    assert!((1..first.len()).all(|i| !first[..i].contains(&first[i])));
    assert!(of(Stance::Walk, 0.3, true) != of(Stance::Walk, 1.3, true));
    assert!(of(Stance::Walk, 0.3, true) == of(Stance::Walk, 2.3, true));
    assert!(of(Stance::Walk, 0.3, false) == of(Stance::Walk, 1.7, false));
    assert!(of(Stance::Fallen, 0.2, false) == of(Stance::Fallen, 1.0, false));
}

#[test]
fn daniel_the_light_of_the_phone_comes_from_the_phone() {
    let bodies = build_bodies(PLAIN);
    for stance in ALL {
        let pose = Pose { stance, stride: 0.0, moving: true, ..Pose::default() };
        let mut phone = bodies[body_of(pose)].phone;
        if stance == Stance::Fallen {
            phone = placed(v3(0.0, FALLEN_LIFT, 0.0), v3(88.0, 0.0, 0.0)).transform_point3(phone);
        }
        assert!(phone.distance(phone_spot(stance)) < 0.25, "{stance:?} {phone:?}");
    }
}

/// The badge is taken from over his belly, and not from inside it.
#[test]
fn daniel_on_the_floor_the_badge_lies_on_his_belly() {
    let fallen = &build_bodies(FINE)[body_of(Pose { stance: Stance::Fallen, ..Pose::default() })];
    let down = placed(v3(0.0, FALLEN_LIFT, 0.0), v3(88.0, 0.0, 0.0));
    let points = fallen.mesh.vertices.iter().map(|c| down.transform_point3(c.at));
    let top = points.filter(|p| p.x.abs() < 0.12 && (p.z - 1.05).abs() < 0.08).map(|p| p.y).fold(0.0, f32::max);
    assert!((0.0..0.09).contains(&(BADGE_HEIGHT - top)), "{top}");
}
