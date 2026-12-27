use super::*;
use crate::tests::art;
use susuki::{assets::Solid, collide::Collider};

fn rush(axis: V, walls: Vec<Collider>) -> (Arena, Travel) {
    let mut a = Arena::new(art(), &World::new(walls), Elder).unwrap();
    a.p = O;
    a.z = 38.;
    a.mv = axis;
    let mut travel = Travel::default();
    travel.double(&mut a);
    (a, travel)
}

#[test]
fn root_rush_extends_by_fifteen_percent_at_the_original_speed() {
    let axis = [0.6, -0.8];
    let (mut a, mut travel) = rush(axis, vec![]);
    let mut dives = 0;
    a.mv = [-1., 0.];
    for tick in 1..=86 {
        a.fx.tick();
        assert!(travel.step(&mut a, &mut dives));
        let expected = (tick as f32 * STEP * (252. / 0.62)).min(289.8);
        assert!(dist(a.p, mul(axis, expected)) < 0.01);
        assert_eq!(travel.rush.is_some(), tick < 86);
    }
    assert_eq!(a.total[JUMP], 5.5);
    assert_eq!(a.vz, -82.);
}

#[test]
fn root_rush_still_stops_at_cover_in_the_extended_portion() {
    let wall = Collider::new(Solid::Round(10.), [290., 0.], 0., 1., HEIGHT, 0);
    let (mut a, mut travel) = rush([1., 0.], vec![wall]);
    let mut dives = 0;
    for _ in 0..85 {
        a.fx.tick();
        if !travel.step(&mut a, &mut dives) {
            break;
        }
    }
    assert!(travel.rush.is_none());
    assert!((a.p[0] - 270.).abs() < 0.1);
    assert!(a.free(a.p, RADIUS));
}
