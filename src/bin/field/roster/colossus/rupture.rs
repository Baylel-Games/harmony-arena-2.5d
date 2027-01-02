//! Fault Line. Trace the court once at the slam. Rows share the same
//! sample for collision, cracked ground, thrown paving and the rising ice.
use super::*;
use tempo::fault::*;

#[derive(Clone, Copy, Default)]
struct Bank {
    station: f32,
    sides: [f32; 2],
}

#[derive(Clone)]
pub(super) struct Crack {
    from: V,
    d: V,
    age: f32,
    hit: crate::HitMask,
    side_hit: crate::HitMask,
    scale: f32,
    rows: Vec<Bank>,
    cover: u8,
}

impl Crack {
    fn reach(a: &Arena, from: V, d: V, range: f32, radius: f32) -> V {
        let walls = a.fault_walls.as_deref().unwrap_or(&a.walls);
        Arena::reach_in(walls, from, d, range, radius)
    }

    pub(super) fn survey(a: &Arena, d: V) -> Self {
        let mut wave = Self {
            from: a.p,
            d,
            age: 0.,
            hit: 0,
            side_hit: 0,
            scale: 1. + a.value(R) / 100.,
            rows: Vec::with_capacity(ROWS),
            cover: a.masonry,
        };
        wave.trace(a, RANGE);
        wave
    }

    fn trace(&mut self, a: &Arena, limit: f32) {
        self.rows.clear();
        let last = Self::reach(a, self.from, self.d, limit, 3.);
        let distance = dist(self.from, last).min(limit);
        let end = ((distance - FIRST) / SPACING)
            .ceil()
            .clamp(0., (ROWS - 1) as f32) as usize;
        for i in 0..=end {
            let station = (FIRST + SPACING * i as f32).min(distance);
            let p = offset(self.from, self.d, station);
            let width = if i == end { FINISH } else { HALF_WIDTH } * self.scale;
            let sides =
                [-1., 1.].map(|s| dist(p, Self::reach(a, p, mul(side(self.d), s), width, 2.)));
            self.rows.push(Bank { station, sides });
        }
    }

    pub(super) fn view(&self) -> (V, f32, f32) {
        let travel = (self.rows.len() - 1) as f32 * INTERVAL + 0.26;
        (self.d, self.age.min(travel), (self.age - travel).max(0.))
    }

    pub(super) fn telegraph(a: &mut Arena, d: V, t: f32) {
        let stop = dist(a.p, Self::reach(a, a.p, d, RANGE, 3.));
        let fill = smooth(t / 0.83);
        let end = offset(a.p, d, stop.min(740.));
        a.fx.streak(pt(a.p, 1.5), pt(end, 1.5), 1.7, ICE, 0.38 + fill * 0.36);
        let across = side(d);
        // Paired fault marks preview the lateral hit limit, even when the
        // camera cannot see the end of the cast. No marks through cover.
        for sign in [-1., 1.] {
            for i in 0..8 {
                let at = 25. + (i as f32 + (t * 1.7).fract()) * 75.;
                if at > stop {
                    break;
                }
                let center = offset(a.p, d, at);
                let edge = Self::reach(
                    a,
                    center,
                    mul(across, sign),
                    HALF_WIDTH * (1. + a.value(R) / 100.),
                    1.,
                );
                let alpha = (1. - i as f32 / 10.) * (0.59 + 0.41 * fill);
                let toe = offset(edge, d, -42.);
                a.fx.streak(pt(toe, 2.), pt(edge, 2.), 3.4, ICE, alpha);
                let tip = offset(offset(edge, d, -23.), across, -sign * 14.);
                a.fx.streak(pt(tip, 2.), pt(edge, 2.), 3.4, SNOW, alpha);
                a.fx.piece("mote", pt(edge, 2.), 0.87, facing(d), SNOW, alpha);
            }
        }
        for i in 0..2 {
            let hand = a.socket(i);
            a.fx.glow(hand, ICE, 0.47 + fill * 0.73);
            a.fx.star(hand, 5. + fill * 12., ICE, 0.75 * fill);
            if pulse(t, 0.025) {
                a.fx.debris("shard", hand, 1, SNOW, 69.);
            }
        }
    }

    fn contact(&mut self, a: &mut Arena, j: usize) {
        let end = j + 1 == self.rows.len();
        let reach = if end { FINISH } else { HALF_WIDTH } * self.scale;
        let here = self.rows[j].station;
        let prev = if j == 0 {
            here
        } else {
            self.rows[j - 1].station
        };
        let stop = self.rows.last().unwrap().station;
        if a.special(R) {
            let middle = offset(self.from, self.d, here);
            for sign in [-1., 1.] {
                let lateral = mul(side(self.d), sign);
                let center = Self::reach(a, middle, lateral, reach * 0.85, 2.);
                if dist(center, middle) < reach * 0.5 {
                    continue;
                }
                let width = reach * 0.34;
                a.fx.shock(center, width, SNOW, 0.22);
                a.fx.streak(
                    pt(offset(center, self.d, prev - here), 4.),
                    pt(center, 4.),
                    4.,
                    SNOW,
                    0.87,
                );
                for i in 0..a.foes.len() {
                    let p = a.foes[i].p;
                    if self.side_hit & (1 << i) == 0
                        && a.enemy(i)
                        && !a.foes[i].ground_immune
                        && near_segment(offset(center, self.d, prev - here), center, p)
                            < width + 15.
                        && a.clear(center, p)
                    {
                        self.side_hit |= 1 << i;
                        a.arc_to(center, i, 30., SNOW);
                    }
                }
            }
        }
        for i in 0..a.foes.len() {
            if self.hit & (1 << i) != 0 || a.foes[i].ground_immune {
                continue;
            }
            let target = a.foes[i].p;
            let station = dot(sub(target, self.from), self.d);
            // A stopped final burst cannot reach around the back of a wall.
            if station < FIRST - tempo::court(330.) - 15.
                || (stop < RANGE - 0.1 && station > stop + FIRST + 15.)
            {
                continue;
            }
            // A flat moving section between rows, then a circular finale.
            if !end && (station > here + 15. || (j != 0 && station < prev - 15.)) {
                continue;
            }
            let at = if end { here } else { station.clamp(prev, here) };
            let contact = offset(self.from, self.d, at);
            let edge = (dist(target, contact) - 15.).max(0.);
            if edge > reach {
                continue;
            }
            let last = Self::reach(
                a,
                contact,
                towards(contact, target),
                dist(contact, target),
                1.,
            );
            if dist(last, target) >= 1. {
                continue;
            }
            self.hit |= 1 << i;
            let force = 1. - 0.32 * smooth((edge / reach - 0.48) / 0.52);
            let launch = dir(offset(self.d, towards(contact, target), 0.31));
            a.strike(
                i,
                68. * force,
                ICE,
                Strike::blow(launch, 3, 200. * force, LAUNCH_CM * force).from(contact),
            );
            a.push(i, launch, tempo::court(LAUNCH_CM) * force);
            a.foes[i].tag("LAUNCH", 0.65);
        }
    }

    /// Hide the still buried layers as each blade rises, without shrinking
    /// its footprint into a tiny needle. It falls back into the rift after
    /// the first crest, leaving the trench readable for the whole aftermath.
    fn blade(fx: &mut Effects, base: V, yaw: f32, height: f32, visible: f32, alpha: f32) {
        if height < 5. || visible <= 0.005 || alpha <= 0.01 {
            return;
        }
        let scale = height / 96.;
        let buried = (1. - visible) * height;
        let mut blade = fx.obj("fault-blade", pt(base, -buried), scale, yaw, WHITE, alpha);
        blade.layer_range[0] = (buried / (scale * susuki::scene::SLICE_THICK)).ceil() as u16;
        fx.still.push(blade);
    }

    fn draw_row(&self, a: &mut Arena, j: usize, t: f32) {
        let fx = &mut a.fx;
        let row = self.rows[j];
        let p = offset(self.from, self.d, row.station);
        let end = j + 1 == self.rows.len();
        let yaw = facing(self.d);
        let across = side(self.d);
        let close = 1. - smooth((t - (AFTERMATH - 0.68)) / 0.68);
        let opening = smooth(t / 0.085);
        let heat = 1. - smooth((t - 0.12) / 0.47);
        let crest = 1. - smooth((t - 0.22) / 0.40);
        let rise = smooth((t - RISE) / (CREST - RISE));
        let alpha = close * (1. - 0.6 * smooth((t - 1.1) / 2.45));
        let cut = if j == 0 { 0. } else { self.rows[j - 1].station };
        let mid = offset(self.from, self.d, 0.5 * (cut + row.station));
        let wave = if end { FINISH } else { HALF_WIDTH } * self.scale;
        let width = (row.sides[0] + row.sides[1]) * 0.5;
        let peak = (j as f32 * 2.39996).sin();
        let centre = offset(
            mid,
            across,
            (row.sides[1] - row.sides[0]) * 0.45 + 6. * peak,
        );
        let scale = (width / 70.).min(2.3) * if j == 0 { 0.56 } else { 1. };
        let mut bed = fx.obj(
            "rift",
            pt(centre, 0.45),
            scale,
            yaw + 0.085 * peak,
            WHITE,
            close * opening,
        );
        let shade = (135. + 120. * heat) as u8;
        bed.tint = [shade; 3];
        fx.still.push(bed);
        if heat > 0. {
            fx.streak(
                pt(offset(self.from, self.d, cut), 3.),
                pt(p, 3.),
                7.,
                SNOW,
                heat * 0.92,
            );
        }

        for (i, sign) in [-1., 1.].into_iter().enumerate() {
            let r = row.sides[i];
            if r < 24. {
                continue;
            }
            let noise = (j as f32 * 4.71 + sign * 2.).cos();
            let lip = offset(mid, across, sign * r * (0.70 + 0.12 * noise));
            let kick = opening * (0.13 + 0.87 * crest) * close;
            let mut slab = fx.obj(
                "fault-slab",
                pt(lip, kick * 13. - 4.),
                (r / 129.).min(1.26) * (0.82 + noise * 0.32),
                yaw + peak * 0.54 * sign,
                WHITE,
                alpha * opening,
            );
            slab.roll = sign * kick * (0.85 + noise * 0.38);
            fx.still.push(slab);
            if heat > 0. {
                let q = offset(mid, across, r * sign * 0.90);
                fx.streak(pt(q, 4.), pt(offset(q, self.d, 28.), 4.), 2.5, ICE, heat);
            }
        }

        if !j.is_multiple_of(4) && !end {
            let i = usize::from((j * 37) % 13 < 6);
            let sign = i as f32 * 2. - 1.;
            let r = row.sides[i];
            let h = tempo::court(3. * (41. + (j * 29 % 94) as f32))
                * (1. + 0.85 * crest)
                * sat(r / 82.)
                * 1.28;
            let flank = offset(mid, across, sign * r * 0.39);
            Self::blade(
                fx,
                flank,
                yaw - sign * (0.64 + 0.42 * peak),
                h,
                rise * close,
                alpha,
            );
            Self::blade(
                fx,
                offset(p, across, -sign * row.sides[1 - i] * 0.49),
                yaw - sign * 0.42,
                h * 0.65,
                rise * close,
                alpha,
            );
        }
        if end || j == 0 {
            let count = if end { 11 } else { 4 };
            for k in 0..count {
                let angle = k as f32 * 2.4;
                let side_len = row.sides[usize::from(angle.sin() > 0.)];
                let stagger = 0.013 * (k % 6) as f32;
                let up = smooth((t - 0.018 - stagger) / 0.174);
                let fan = if end {
                    102. + 121. * crest
                } else {
                    25. + 21. * crest
                };
                let h = tempo::court(3. * fan)
                    * (1. + 0.62 * (2.78 * k as f32).cos())
                    * sat(side_len / 66.);
                let retreat = (wave * 0.42 * (0.7 - angle.cos())).min(row.station * 0.7);
                let point = offset(
                    offset(p, self.d, -retreat),
                    across,
                    side_len * 0.7 * angle.sin(),
                );
                Self::blade(fx, point, yaw - angle.sin() * 0.82, h, up * close, alpha);
            }
        }
        if cross_at(t, CONTACT) {
            fx.debris(
                "shard",
                pt(p, 12.),
                if end { 26 } else { 6 },
                WHITE,
                wave * 1.62,
            );
            fx.debris(
                "rubble",
                pt(mid, 9.),
                if end { 14 } else { 4 },
                WHITE,
                wave * 1.2,
            );
            fx.glow(pt(p, 27.), ICE, if end { 2. } else { 1.32 });
            if end {
                fx.shock(p, wave, SNOW, 0.29);
                fx.flash(pt(p, 33.), 78., SNOW);
            }
        }
    }

    pub(super) fn step(&mut self, a: &mut Arena) -> bool {
        self.age += STEP;
        if a.masonry != self.cover {
            self.cover = a.masonry;
            self.trace(a, self.rows.last().unwrap().station);
        }
        for i in 0..self.rows.len() {
            let age = self.age - i as f32 * INTERVAL;
            if age < 0. {
                break;
            }
            if age >= AFTERMATH {
                continue;
            }
            if cross_at(age, CONTACT) {
                self.contact(a, i);
            }
            self.draw_row(a, i, age);
        }
        self.age <= AFTERMATH + self.rows.len() as f32 * INTERVAL
    }
}
