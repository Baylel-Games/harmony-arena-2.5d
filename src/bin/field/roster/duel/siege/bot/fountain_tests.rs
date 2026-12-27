use super::*;
use crate::tests::art;

#[test]
fn bot_drinks_at_each_friendly_fountain_then_resumes_its_lane() {
    let (mut original, mut boards) = Duel::new(art(), [Scorch; 2]).unwrap();
    original.set_siege();
    original.phase = Phase::Live(LIMIT);
    for well in original.siege.as_ref().unwrap().fountains {
        let mut d = original.clone();
        let i = well.team;
        // Start on the road and let the normal movement controls do the work.
        let mut spawn = [base(0), base(1)];
        spawn[i] = add(well.p, [0., (HOME[1] - well.p[1]).signum() * 165.]);
        d.stage(spawn);
        d.players[i].roster.a.hp = Scorch.hp() * 0.40;
        let mut drinks = 0;
        for _ in 0..90 {
            let map = d.siege.as_ref().unwrap();
            let cmd = map.bot(&d, i);
            if cmd.keys().hero.interact {
                assert!(well.in_range(i, &d.players[i]));
                assert!(!cmd.hold().keys().hero.interact);
                drinks += 1;
            }
            let mut input = [Command::default(); 2];
            input[i] = cmd;
            d.step(&mut boards, art(), input);
        }
        let map = d.siege.as_ref().unwrap();
        assert_eq!(drinks, 1, "failed to use fountain at {:?}", well.p);
        assert!(map.fountain_cd[i] > 0 && map.fountain_hot[i] > 0);
        assert!(dist(d.players[i].position, well.p) > DRINK_RANGE);
    }
}

#[test]
fn bot_skips_unavailable_or_blocked_fountains() {
    let (mut d, _) = Duel::new(art(), [Scorch; 2]).unwrap();
    d.set_siege();
    let map = d.siege.as_mut().unwrap();
    let well = map.fountains[0];
    let i = well.team;
    let f = &mut d.players[i];
    f.position = add(well.p, [0., (HOME[1] - well.p[1]).signum() * 165.]);
    f.roster.a.p = f.position;
    assert!(map.nearby_fountain(f, i, None).is_none());
    f.roster.a.hp = Scorch.hp() * 0.25;
    assert!(map.nearby_fountain(f, i, None).is_some());
    assert!(map.nearby_fountain(f, 1 - i, None).is_none());
    map.fountain_cd[i] = 60;
    assert!(map.nearby_fountain(f, i, None).is_none());
    map.fountain_cd[i] = 0;
    map.fountains[0].hp = 0.;
    assert!(map.nearby_fountain(f, i, None).is_none());
    map.fountains[0] = well;

    let mid = mix(f.position, well.p, 0.5);
    assert!(map.nearby_fountain(f, i, Some(mid)).is_none());
    map.posts[0].p = mid;
    assert!(map.nearby_fountain(f, i, None).is_none());
    map.posts[0].hp = 0.;
    assert!(map.nearby_fountain(f, i, None).is_some());
    f.roster.a.walls = World::new(vec![Collider::new(
        Solid::Round(20.),
        mid,
        0.,
        1.,
        HEIGHT,
        usize::MAX,
    )]);
    assert!(map.nearby_fountain(f, i, None).is_none());
}
