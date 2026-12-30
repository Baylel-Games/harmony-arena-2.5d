//! Room interactions live on the same 120 Hz clock as enemy attacks.
//! Static positions are shared by the triggers, volumes, floor and minimap.
use super::{actors::CLAP_RADIUS, road::*, *};

pub(super) const WINDS: [V; 3] = [at(507., 509.), at(933., 509.), at(720., 245.)];
pub(super) const RIFTS: [V; 2] = [at(422., 408.), at(1018., 408.)];
pub(super) const GRATES: [V; 3] = [at(338., 404.), at(720., 404.), at(1102., 404.)];
pub(super) const REEDS: [V; 3] = [at(713., 485.), at(356., 390.), at(1131., 337.)];
pub(super) const GATES: [V; 2] = [at(358., 262.), at(1055., 564.)];
pub(super) const SEALS: [V; 3] = [at(720., 407.), at(332., 402.), at(1108., 402.)];
pub(super) const SPIKES: [V; 3] = [at(441., 287.), at(718., 410.), at(1024., 534.)];
pub(super) const SEAL_RADIUS: f32 = 52.;
pub(super) const FROST_RANGE: f32 = 204.;
pub(super) const FROST: Tint = [104, 207, 255];
const SEAL_RECHARGE: f32 = 9.;
pub(super) fn winds(stage: usize) -> [V; 3] {
    if stage == MARSH {
        REEDS
    } else {
        WINDS
    }
}
pub(super) fn gates(stage: usize) -> [V; 2] {
    if stage == LOOM {
        GATES
    } else {
        RIFTS
    }
}
pub(super) fn grates(stage: usize) -> [V; 3] {
    if stage == BASTION {
        SPIKES
    } else {
        GRATES
    }
}
pub(super) const CHIMES: [V; 4] = [
    at(413., 282.),
    at(1027., 282.),
    at(413., 522.),
    at(1027., 522.),
];
pub(super) const WIND_RADIUS: f32 = 63.;
pub(super) const RIFT_RADIUS: f32 = 54.;
pub(super) const CHIME_RADIUS: f32 = 39.;
pub(super) const PLATE_HALF: f32 = 82.;
pub(super) const PLATE_DEPTH: f32 = 66.;
const WAKE: f32 = 0.92;
const UP: f32 = 0.60;
const RESET: f32 = 3.10;
const WIND_RECHARGE: f32 = 4.;
const RIFT_RECHARGE: f32 = 3.;
const HERO_BIT: u16 = 1 << SLOTS;

#[derive(Default, Clone, Copy)]
pub(super) struct Plate {
    elapsed: f32,
    hits: u16,
}
impl Plate {
    pub fn warning(self) -> bool {
        self.elapsed > 0. && self.elapsed < WAKE
    }
    pub fn raised(self) -> bool {
        (WAKE..WAKE + UP).contains(&self.elapsed)
    }
    pub fn rise(self) -> f32 {
        if !self.raised() {
            return 0.;
        }
        let age = self.elapsed - WAKE;
        smooth((age / 0.052).min((UP - age) / 0.12))
    }
    fn indicator(self) -> [f32; 4] {
        let (progress, state) = if self.elapsed == 0. {
            (1., 0.)
        } else if self.warning() {
            (self.elapsed / WAKE, 1.)
        } else if self.raised() {
            (self.rise(), 2.)
        } else {
            ((self.elapsed - WAKE - UP) / RESET, 3.)
        };
        [9., PLATE_HALF, progress, state]
    }
}
#[derive(Default)]
pub(super) struct Devices {
    pub tailwind: f32,
    pub wind_wait: [f32; 3],
    pub rift_wait: f32,
    locked: bool,
    pub plates: [Plate; 3],
    pub seal_wait: [f32; 3],
    pub rung: [bool; 4],
}

impl Devices {
    // Data in the four components is shape, world radius, charge, and state.
    pub fn each(&self, stage: usize, fighting: bool, mut add: impl FnMut(V, [f32; 4])) {
        match stage {
            WHISTLE | MARSH => {
                for (p, wait) in winds(stage).into_iter().zip(self.wind_wait) {
                    add(p, [7., WIND_RADIUS, 1. - wait / WIND_RECHARGE, 0.]);
                }
            }
            HOLLOW | LOOM => {
                for p in gates(stage) {
                    add(
                        p,
                        [8., RIFT_RADIUS, 1. - self.rift_wait / RIFT_RECHARGE, 0.],
                    );
                }
            }
            WATCH | BASTION => {
                for (p, plate) in grates(stage).into_iter().zip(self.plates) {
                    add(
                        p,
                        if fighting {
                            plate.indicator()
                        } else {
                            [9., PLATE_HALF, 1., 0.]
                        },
                    );
                }
            }
            CLOISTER => {
                for (p, wait) in SEALS.into_iter().zip(self.seal_wait) {
                    add(
                        p,
                        [11., SEAL_RADIUS, 1. - wait / SEAL_RECHARGE, FROST_RANGE],
                    );
                }
            }
            DANCER => {
                for (p, rung) in CHIMES.into_iter().zip(self.rung) {
                    if !rung {
                        add(p, [10., CHIME_RADIUS, 1., 0.]);
                    }
                }
            }
            _ => {}
        }
    }
}

impl Run {
    pub(super) fn road_movement(&mut self, map: &Layout, from: V, k: &Keys) {
        let player = self.f.position;
        let grounded = self.f.roster.height() < ABOVE;
        match map.stage {
            WHISTLE | MARSH => {
                dec(&mut self.devices.tailwind);
                for (i, p) in winds(map.stage).into_iter().enumerate() {
                    dec(&mut self.devices.wind_wait[i]);
                    if self.devices.wind_wait[i] == 0. && grounded && dist(p, player) <= WIND_RADIUS
                    {
                        self.devices.tailwind = 2.2;
                        self.devices.wind_wait[i] = WIND_RECHARGE;
                        self.pop(player, 95., "TAILWIND", AQUA);
                        self.flare(p, 79., AQUA, 0.36);
                        self.sound_at(Cue::WindLink, p, 0.42, 1.22);
                    }
                }
                // Extend only a voluntary ground stride. Never amplify a
                // dash, a launch, knockback or a stationary casting pose.
                let step = sub(player, from);
                let forward = dir(screen_to_world(k.mv, self.f.angle));
                if grounded
                    && self.devices.tailwind > 0.
                    && dot(step, forward) > 0.
                    && len(step) <= self.hero().ground_speed(k) * STEP * 1.10
                {
                    let walls = if self.hero().new_kit() {
                        &self.f.roster.a.walls
                    } else {
                        &self.f.world
                    };
                    let next = walls
                        .move_circle(player, mul(step, 0.60), RADIUS, HEIGHT)
                        .pos;
                    if map.free(next, RADIUS - 0.1) {
                        self.f.position = next;
                        self.f.roster.a.p = next;
                    }
                    if pulse(self.time, 0.061) {
                        self.f
                            .roster
                            .a
                            .fx
                            .burst(pt(from, 10.), 2, [137, 255, 219], 36.);
                    }
                }
            }
            HOLLOW | LOOM => {
                let rifts = gates(map.stage);
                dec(&mut self.devices.rift_wait);
                if rifts.iter().all(|&p| dist(p, player) > RIFT_RADIUS + 12.) {
                    self.devices.locked = false;
                }
                if !grounded || self.devices.locked || self.devices.rift_wait > 0. {
                    return;
                }
                let Some(i) = rifts.iter().position(|&p| dist(player, p) <= RIFT_RADIUS) else {
                    return;
                };
                let other = rifts[1 - i];
                // An enemy or temporary wall can stand in the receiver.
                // Try its rim before applying the same collision sweep as
                // normal movement. Do not spend the portal if it is blocked.
                let receive = std::iter::once(other)
                    .chain((0..12).map(|j| offset(other, polar(tau_step(j, 12)), 45.)));
                let target = receive
                    .filter(|&p| {
                        map.free(p, RADIUS)
                            && self.f.roster.a.walls.depth(p, RADIUS, HEIGHT) < 0.02
                            && self.f.world.depth(p, RADIUS, HEIGHT) < 0.02
                    })
                    .max_by(|a, b| {
                        let clearance = |p: V| {
                            self.monsters
                                .iter()
                                .filter(|m| m.targetable())
                                .map(|m| dist(m.p, p) - m.kind.radius())
                                .fold(57., f32::min)
                                - 0.25 * dist(p, other)
                        };
                        clearance(*a).total_cmp(&clearance(*b))
                    });
                let Some(target) = target else { return };
                self.f.position = target;
                self.f.roster.a.p = target;
                self.f.combat.target = None;
                self.devices.rift_wait = RIFT_RECHARGE;
                self.devices.locked = true;
                self.grace = self.grace.max(0.55);
                self.center = self.road_focus();
                let color = if map.stage == LOOM {
                    self.sever_threads();
                    AQUA
                } else {
                    LILAC
                };
                for p in [player, target] {
                    self.flare(p, 84., color, 0.38);
                    self.f.roster.a.fx.burst(pt(p, 19.), 16, color, 105.);
                }
                self.beam(rifts[i], other, 3.8, color, 0.23);
                self.sound_at(Cue::RiftStep, target, 0.58, 1.);
            }
            CLOISTER if self.state == Screen::Fight => {
                for (i, p) in SEALS.into_iter().enumerate() {
                    dec(&mut self.devices.seal_wait[i]);
                    if grounded && self.devices.seal_wait[i] == 0. && dist(p, player) <= SEAL_RADIUS
                    {
                        self.devices.seal_wait[i] = SEAL_RECHARGE;
                        self.frost_seal(p);
                    }
                }
            }
            _ => {}
        }
    }

    // The strand has thickness. Test the crossing itself as well as either
    // needle and the ends of the route, including a parallel, grazing cut.
    fn sever_threads(&mut self) {
        let [p, q] = GATES;
        let separation = |u, v, w| dot(sub(w, u), side(sub(v, u)));
        let spans = |u, v, a, b| separation(u, v, a) * separation(u, v, b) < 0.;
        let crosses = |a, b| {
            (spans(p, q, a, b) && spans(a, b, p, q))
                || [
                    near_segment(a, b, p),
                    near_segment(a, b, q),
                    near_segment(p, q, a),
                    near_segment(p, q, b),
                ]
                .into_iter()
                .any(|d| d <= actors::NEEDLE_RADIUS)
        };
        let mut cut = [false; SLOTS];
        for d in &self.danger {
            if let Hazard::Thread { a, b, .. } = d.what {
                cut[d.owner] |= crosses(a, b);
            }
        }
        let mut severed = false;
        for (i, live) in cut.into_iter().enumerate().take(self.monsters.len()) {
            if live {
                self.cut_thread(i);
                severed = true;
            }
            // The thread becomes live at the end of the cast. Travelling a
            // single frame earlier should interrupt the same visible strand.
            if let Some(c) = self.monsters[i]
                .cast
                .filter(|c| c.act == Thread && crosses(c.from, c.to))
            {
                self.monsters[i].stun(0.65);
                self.flare(c.from, 34., PINK, 0.23);
                self.flare(c.to, 34., PINK, 0.23);
                self.sound_at(Cue::Snap, c.from, 0.36, 1.2);
                severed = true;
            }
        }
        if severed {
            self.pop(self.f.position, 99., "THREAD CUT", AQUA);
        }
    }

    fn frost_seal(&mut self, p: V) {
        self.flare(p, FROST_RANGE, FROST, 0.51);
        self.sound_at(Cue::WingChime, p, 0.54, 0.81);
        self.f.roster.a.fx.burst(pt(p, 15.), 28, FROST, 193.);
        for i in 0..self.monsters.len() {
            let m = &mut self.monsters[i];
            if !m.targetable() || m.carried || dist(m.p, p) > FROST_RANGE {
                continue;
            }
            let at = m.p;
            let revive = m.cast.is_some_and(|c| c.act == Kindle);
            m.stun(1.65);
            if revive {
                self.pop(at, 96., "LANTERN OUT", FROST);
            }
            self.beam(p, at, 2.7, FROST, 0.26);
            self.flare(at, 49., FROST, 0.39);
            self.damage_enemy(i, 16., false);
        }
    }

    pub(super) fn break_resonance(&mut self, p: V) {
        self.danger
            .retain(|d| !matches!(d.what, Hazard::Wave { bell: true, .. }));
        for i in 0..self.monsters.len() {
            let m = &mut self.monsters[i];
            if m.kind == Moth && m.targetable() {
                let at = m.p;
                m.stun(2.2);
                self.beam(p, at, 4., AQUA, 0.46);
                self.flare(at, 72., AQUA, 0.49);
            }
        }
    }

    pub(super) fn advance_plates(&mut self) {
        for (index, p) in grates(self.stage).into_iter().enumerate() {
            let contains =
                |q: V| (q[0] - p[0]).abs() <= PLATE_HALF && (q[1] - p[1]).abs() <= PLATE_DEPTH;
            let mut inside = if self.f.roster.height() < ABOVE && contains(self.f.position) {
                HERO_BIT
            } else {
                0
            };
            for (i, m) in self.monsters.iter().enumerate() {
                if m.targetable()
                    && !m.carried
                    && self.f.roster.a.foes[i].z < ABOVE
                    && contains(m.p)
                {
                    inside |= 1 << i;
                }
            }
            let mut plate = self.devices.plates[index];
            if plate.elapsed == 0. {
                if inside == 0 {
                    continue;
                }
                self.sound_at(Cue::BellDraw, p, 0.46, 0.82);
            }
            let raised = plate.raised();
            plate.elapsed += STEP;
            if plate.raised() {
                if !raised {
                    self.f.roster.a.fx.burst(pt(p, 14.), 12, ORANGE, 119.);
                    self.sound_at(Cue::SteelHit, p, 0.67, 0.81);
                }
                let hit = inside & !plate.hits;
                plate.hits |= inside;
                if hit & HERO_BIT != 0 {
                    self.hurt(usize::MAX, p, 14., false);
                }
                for i in 0..self.monsters.len() {
                    if hit & (1 << i) != 0 {
                        self.monsters[i].stun(1.05);
                        self.damage_enemy(i, 32., false);
                    }
                }
            }
            if plate.elapsed >= WAKE + UP + RESET {
                plate = Plate::default();
            }
            self.devices.plates[index] = plate;
        }
    }

    pub(super) fn counter_chime(&mut self, i: usize, c: Cast) {
        let dancer = self.monsters[i].p;
        let mut damage = 0.;
        for (j, p) in CHIMES.into_iter().enumerate() {
            if self.devices.rung[j] || near_segment(c.from, c.to, p) > CLAP_RADIUS + CHIME_RADIUS {
                continue;
            }
            self.devices.rung[j] = true;
            self.beam(p, dancer, 5., SUN, 0.43);
            self.flare(p, 103., SUN, 0.54);
            self.pop(p, 71., "COUNTERCHIME", SUN);
            self.sound_at(Cue::BellJudgment, p, 0.44, 1.1 + j as f32 * 0.08);
            damage += 30.;
        }
        // A single strip can hit two bells at once. Resolve them together
        // so the total and the phase change each appear only once.
        if damage > 0. {
            self.flare(dancer, 58., AQUA, 0.37);
            self.damage_enemy(i, damage, false);
        }
    }
}
