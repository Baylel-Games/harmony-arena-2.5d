use super::super::tests::{advance, court};
use super::*;
use crate::tests::art;
use susuki::{assets::Solid, collide::Collider};

#[test]
fn aim_can_reverse_until_commit_then_lands_automatically_and_allows_space() {
    let (mut s, mut f) = court();
    let goal = add(HOME, [0., 215.]);
    for tick in 1..=DURATION {
        let mut k = Keys::default();
        k.hero.dash = tick == 1 || tick == 70;
        f.combat.skills.ground = Some(if tick == COMMIT {
            goal
        } else {
            add(HOME, [0., -245.])
        });
        f.begin_action(&mut s, art(), &k);
        let airborne = f.roster.wind.jete.clears_ground(&f.roster.a);
        f.tick(&mut s, &k);
        assert_eq!(airborne, tick != DURATION);
        assert_eq!(f.roster.a.z > 0., airborne);
        assert_eq!(f.roster.a.immune, tick <= ASCENT);
        assert_eq!(f.roster.a.current().id, "wind-jete");
        if tick == COMMIT - 1 {
            assert!(f.position[1] < HOME[1] - 100.);
        }
    }
    assert_eq!(f.action_counts()[SHIFT], 1);
    assert!(dist(goal, f.position) < 0.01);
    assert!(f.roster.a.cd[SHIFT] > 8.);
    let mut k = Keys::default();
    k.hero.jump = true;
    f.update(&mut s, art(), &k, 0., STEP);
    assert!(f.roster.wind.footwork.turning() && f.roster.a.immune);
}

#[test]
fn cursor_range_and_thin_cover_limit_the_landing() {
    for wall in [false, true] {
        let (mut s, mut f) = court();
        if wall {
            f.roster.a.walls = World::new(vec![Collider::new(
                Solid::Box([70., 1.]),
                add(HOME, [0., 93.]),
                0.,
                1.,
                [0., 78.],
                0,
            )]);
        }
        let mut k = Keys::default();
        k.hero.dash = true;
        f.combat.skills.ground = Some(add(HOME, [0., 600.]));
        f.update(&mut s, art(), &k, 0., STEP);
        advance(&mut s, &mut f, DURATION as usize - 1);
        let range = dist(HOME, f.position);
        if wall {
            assert!((72. ..84.).contains(&range), "range={range}");
        } else {
            assert!((range - REACH).abs() < 0.02, "range={range}");
        }
    }
}
