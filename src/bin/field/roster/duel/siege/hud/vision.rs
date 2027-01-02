//! Fog belongs to this viewer's maps. It never removes combat slots or changes
//! simulation state, even in a rollback or when the local camera is panned.
use super::*;
use susuki::collide::Shape;

const HERO_VISION: f32 = 650.;
const TROOP_VISION: f32 = 320.;

pub(super) struct Vision<const N: usize> {
    pub(super) heroes: [bool; N],
    sources: Vec<(V, f32)>,
    blockers: Vec<(V, f32)>,
}

impl<const N: usize> Vision<N> {
    pub(super) fn new(map: &Battlefield<N>, players: [&Field; N], local: usize) -> Self {
        let team = local & 1;
        let alive = |i: usize| !map.down(i) && players[i].roster.a.hp > 0.;
        let mut sources = Vec::with_capacity(TROOPS + N / 2);
        for i in (team..N).step_by(2).filter(|&i| alive(i)) {
            sources.push((players[i].position, HERO_VISION));
        }
        for u in &map.units {
            if u.team == team && u.alive() {
                sources.push((u.p, TROOP_VISION));
            }
        }
        // The only boxes are the convex boundary. Interior groves, rocky
        // islands and hostile Branch Walls are all round in the local world.
        let blockers = players[local]
            .roster
            .a
            .walls
            .colliders
            .iter()
            .filter_map(|c| match c.shape {
                Shape::Circle { r } => Some((c.pos, r)),
                Shape::Box { .. } => None,
            })
            .collect();
        let mut sight = Self {
            heroes: [false; N],
            sources,
            blockers,
        };
        sight.heroes = std::array::from_fn(|i| {
            let f = players[i];
            alive(i)
                && (i & 1 == team
                    || (!f.ward.concealed() && !f.ward.phasing() && sight.sees(f.position)))
        });
        sight
    }

    pub(super) fn sees(&self, p: V) -> bool {
        self.light_at(p) > 0
    }

    fn light_at(&self, p: V) -> u8 {
        let mut light = 0;
        for &(from, range) in &self.sources {
            let delta = sub(p, from);
            let d2 = dot(delta, delta);
            if d2 > range * range
                || self.blockers.iter().any(|&(center, radius)| {
                    (center[0] - from[0]).abs() <= delta[0].abs() + radius
                        && (center[1] - from[1]).abs() <= delta[1].abs() + radius
                        && near_segment(from, p, center) < radius
                })
            {
                continue;
            }
            // Feather the last fifth of each disc. Overlap uses whichever
            // friendly observer has the clearer view, never additive light.
            if d2 < 0.64 * range * range {
                return 4;
            }
            let band = ((d2 / (range * range) - 0.64) * 8.).floor() as u8;
            light = light.max(3 - band);
        }
        light
    }

    // Sample the terrain shading only. Icons always use exact world-space
    // tests, including tiny gaps between branches. Merge fog runs per row.
    pub(super) fn shade(&self, ui: &mut Ui, [x, y, w, h]: [f32; 4]) {
        let step = (w / 300.).ceil().max(1.);
        let cols = (w / step).ceil() as usize;
        let rows = (h / step).ceil() as usize;
        for row in 0..rows {
            let top = row as f32 * step;
            let height = step.min(h - top);
            let wy = (top + height * 0.5 - h * 0.5) * 2. * HALF[1] / (h - 6.);
            let mut start = 0.;
            let mut alpha = 0;
            for col in 0..=cols {
                let left = (col as f32 * step).min(w);
                let wx = (left + step * 0.5 - w * 0.5) * 2. * HALF[0] / (w - 10.);
                let next = if col == cols {
                    0
                } else {
                    (4 - self.light_at(at(wx, wy))) * 39
                };
                if alpha != next {
                    if alpha > 0 {
                        ui.rect(x + start, y + top, left - start, height, [3, 8, 24, alpha]);
                    }
                    start = left;
                    alpha = next;
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::art;

    #[test]
    fn both_teams_share_live_scouts_and_forget_enemies_immediately() {
        let (mut d, _) = Contest::new(art(), [Scorch; 4]).unwrap();
        d.set_siege();
        for team in 0..2 {
            let enemy = team ^ 1;
            let mate = team + 2;
            let mut p = [at(1900., ROAD); 4];
            p[team] = at(-1400., -ROAD);
            p[mate] = at(-HERO_VISION, -ROAD);
            p[enemy] = at(0., -ROAD);
            d.stage(p);
            let m = d.siege.as_mut().unwrap();
            let players = d.players.each_ref().map(Box::as_ref);
            let seen = |m: &Battlefield<4>, local| Vision::new(m, players, local).heroes;
            assert!(seen(m, team)[enemy] && seen(m, mate)[enemy]);
            assert!(!seen(m, team)[enemy + 2]);
            assert!(seen(m, enemy)[enemy + 2]);
            m.respawn[mate] = 60;
            assert!(!seen(m, team)[enemy]);
            m.units[team * TROOPS] = Unit {
                team,
                hp: MAX_SWORD_HP,
                p: at(TROOP_VISION + 1., -ROAD),
                ..Unit::default()
            };
            assert!(!seen(m, team)[enemy]);
            m.units[team * TROOPS].p = at(TROOP_VISION, -ROAD);
            assert!(seen(m, team)[enemy] && seen(m, mate)[enemy]);
            m.units[team * TROOPS].owner = Some(mate);
            assert!(seen(m, team)[enemy]);
            m.units[team * TROOPS].hp = 0.;
            assert!(!seen(m, team)[enemy]);
            m.respawn[mate] = 0;
        }
    }

    #[test]
    fn moving_a_concealed_rival_cannot_shift_either_teams_map_portraits() {
        let maps = [(95., 43., false), (124., 55., false), (742., 313., true)];
        for local in 0..2 {
            let enemy = local ^ 1;
            let mut heroes = [Scorch, Scorch, Varek, Colossus];
            heroes[enemy] = Kumbaba;
            let (mut d, mut boards) = Contest::new(art(), heroes).unwrap();
            d.set_siege();
            d.siege
                .as_mut()
                .unwrap()
                .progress
                .fill(Progress::complete());
            d.phase = Phase::Live(LIMIT);
            let lane = sign(local) * ROAD;
            let mut positions = [at(1900., -lane); 4];
            positions[local] = at(0., lane);
            positions[local + 2] = at(-1400., -lane);
            positions[enemy] = at(170., lane);
            d.stage(positions);

            let render = |d: &Contest<4>, hidden: bool| {
                let map = d.siege.as_ref().unwrap();
                let players = d.players.each_ref().map(Box::as_ref);
                let sight = Vision::new(map, players, local);
                let expected =
                    std::array::from_fn::<_, 4, _>(|i| i & 1 == local || (i == enemy && !hidden));
                assert_eq!(sight.heroes, expected);
                maps.map(|(w, h, large)| {
                    let mut ui = Ui::default();
                    ui.clear(if w == 95. { [480., 270.] } else { [800., 450.] });
                    map.map_frame(&mut ui, players, local, [8., 8., w, h], large, &sight);
                    // Outlines must be relative to the viewer on both maps.
                    let has_colour = |colour| ui.quads.iter().any(|q| q.colour == colour);
                    assert!(has_colour([64, 158, 255, 255]));
                    assert_eq!(has_colour([255, 66, 75, 255]), !hidden);
                    // Resolve the UV through Ui so it includes the active font height.
                    let mut samples = Ui::default();
                    for (i, hero) in heroes.iter().copied().enumerate() {
                        if large {
                            hero.portrait(&mut samples, [0., 0., 24., 24.]);
                        } else {
                            let (s, row) = if w >= 110. { (10., 272.) } else { (8., 282.) };
                            let x = 1056. + hero as usize as f32 * s;
                            samples.image([0., 0., s, s], [x, row, s, s], [255; 4]);
                        }
                        let uv = samples.quads.last().unwrap().uv;
                        assert_eq!(
                            ui.quads.iter().filter(|q| q.uv == uv).count(),
                            expected[i] as usize,
                            "team {local}, map {w}, hero {hero:?}, concealed {hidden}"
                        );
                    }
                    ui.quads
                })
            };
            // Confirm the same renderer shows the rival before Mirage.
            render(&d, false);
            for tick in 0..38 {
                let mut commands = [Command::default(); 4];
                if tick == 0 {
                    commands[enemy].buttons = 1 << E;
                }
                d.step(&mut boards, art(), commands);
            }
            assert!(d.players[enemy].ward.concealed());
            // Only the rival moves. A leaked collision candidate could shift a
            // friendly portrait or stem without changing the number of quads.
            positions[enemy] = positions[local];
            d.stage(positions);
            let near = render(&d, true);
            positions[enemy] = at(1900., lane);
            d.stage(positions);
            let far = render(&d, true);
            for ((w, _, _), (a, b)) in maps.into_iter().zip(near.into_iter().zip(far)) {
                assert_eq!(a.len(), b.len(), "team {local}, map {w}");
                for (n, (a, b)) in a.iter().zip(&b).enumerate() {
                    assert_eq!(
                        (a.rect, a.uv, a.colour),
                        (b.rect, b.uv, b.colour),
                        "team {local}, map {w}, quad {n}"
                    );
                }
            }
        }
    }

    #[test]
    fn trees_block_sight_and_a_hidden_rival_never_displaces_a_map_marker() {
        let (mut d, _) = Duel::new(art(), [Scorch; 2]).unwrap();
        d.set_siege();
        let tree = at(754.5, -607.5);
        d.stage([add(tree, [-180., 0.]), add(tree, [180., 0.])]);
        let m = d.siege.as_mut().unwrap();
        let players = d.players.each_ref().map(Box::as_ref);
        m.selected[0] = Some(Target::Hero(1));
        let sight = Vision::new(m, players, 0);
        assert_eq!(sight.heroes, [true, false]);
        assert!(sight.sees(add(tree, [-160., -170.])));
        assert_eq!(m.inspection(players, 0, &sight), None);
        for (size, big) in [([158., 72.], false), ([742., 313.], true)] {
            let render = |s: &Vision<2>| {
                let mut ui = Ui::default();
                ui.clear([800., 450.]);
                m.map_frame(&mut ui, players, 0, [8., 8., size[0], size[1]], big, s);
                ui.quads.len()
            };
            let count = render(&sight);
            let mut revealed = Vision::new(m, players, 0);
            revealed.heroes[1] = true;
            assert!(render(&revealed) > count);
        }
    }
}
