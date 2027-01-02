//! Native practice, Arena and Twin Gates share the same poses, timings and
//! hit tests. The match owns damage, shield consumption and control.
use super::*;
use crate::boran as rig;
use rig::{blast, clap, cry, fists, primal, Body, CastClips, Clip, Form, Storm};
#[path = "boran/audition.rs"]
pub(crate) mod audition;
#[path = "boran/brace.rs"]
pub(super) mod brace;
#[path = "boran/brace_sound.rs"]
mod brace_sound;
#[path = "boran/grab.rs"]
pub(super) mod grab;
#[path = "boran/grab_fx.rs"]
pub(super) mod grab_fx;
#[path = "boran/grab_sound.rs"]
mod grab_sound;
#[path = "boran/lightning.rs"]
pub(super) mod lightning;
#[path = "boran/rampage.rs"]
mod rampage;
#[path = "boran/rampage_sound.rs"]
mod rampage_sound;

pub(super) const STORM_DURATION: f32 = 12.;
pub(super) const STORM_RECHARGE: u8 = 2;
pub(super) const FIST_COOLDOWN: f32 = 0.;
pub(super) const LEAP_KNOCKBACK_CM: f32 = 200.;
const STORM_TICKS: u16 = (STORM_DURATION * 120.) as u16;
pub(super) const STORM_COOLDOWN: f32 = 30.;

struct Clips {
    locomotion: [[usize; 8]; 2],
    transform: [usize; 4],
    fists: fists::Clips,
    clap: CastClips,
    leap: CastClips,
    cry: CastClips,
    grab: grab::Clips,
    rampage: CastClips,
    brace: brace::Clips,
    timing: Vec<(f32, f32)>,
}

impl Clips {
    fn load(assets: &Assets) -> Result<Self, String> {
        rampage_sound::RampageSound::preload();
        let get = |name: &str| assets.def(name).ok_or_else(|| format!("Missing {name}"));
        let mut locomotion = [[0; 8]; 2];
        for (row, prefix) in locomotion.iter_mut().zip(["boran-", "boran-storm-"]) {
            for (def, suffix) in row.iter_mut().zip([
                "idle", "walk", "run", "drop", "settle", "brake", "bound", "rise",
            ]) {
                *def = get(&format!("{prefix}{suffix}"))?;
            }
        }
        Ok(Self {
            locomotion,
            transform: [
                get("boran-storm-awaken")?,
                get("boran-storm-release")?,
                get("boran-storm-gather")?,
                get("boran-storm-relax")?,
            ],
            fists: fists::Clips::load(assets)?,
            clap: CastClips::load(assets, "clap")?,
            leap: CastClips::load(assets, "primal")?,
            cry: CastClips::load(assets, "cry")?,
            grab: grab::Clips::load(assets)?,
            rampage: CastClips::load(assets, "rampage")?,
            brace: brace::Clips::load(assets)?,
            timing: assets
                .defs
                .iter()
                .map(|d| (d.paints.first().map_or(0, |p| p.frames.len()) as f32, d.fps))
                .collect(),
        })
    }
}

#[derive(Clone)]
pub(crate) struct Kit {
    clips: Option<Arc<Clips>>,
    pub(crate) body: Body,
    pub(crate) storm: Storm,
    pub(crate) combo: fists::Combo,
    pub(crate) clap: clap::Clap,
    pub(crate) leap: primal::Leap,
    pub(crate) cry: cry::Cry,
    pub(super) grab: grab::Grab,
    rampage: rampage::Rampage,
    brace: brace::Brace,
    storm_ticks: Option<u16>,
    lightning: lightning::Lightning,
    court: blast::Court,
    storm_sound: rig::storm_sound::StormSound,
    cry_sound: rig::cry_sound::CrySound,
}

impl Default for Kit {
    fn default() -> Self {
        Self {
            clips: None,
            body: Body::new(),
            storm: Default::default(),
            combo: Default::default(),
            clap: Default::default(),
            leap: Default::default(),
            cry: Default::default(),
            grab: Default::default(),
            rampage: Default::default(),
            brace: Default::default(),
            storm_ticks: None,
            lightning: Default::default(),
            court: blast::Court::default(),
            storm_sound: Default::default(),
            cry_sound: Default::default(),
        }
    }
}

impl Kit {
    pub(crate) fn new(assets: &Assets) -> Result<Self, String> {
        let clips = assets
            .def("boran-idle")
            .map(|_| Clips::load(assets).map(Arc::new))
            .transpose()?;
        Ok(Self {
            clips,
            ..Self::default()
        })
    }

    pub(crate) fn inherit_recharge(&mut self, cd: &[f32; 8]) {
        self.clap.cooldown = cd[B];
        self.leap.cooldown = cd[C];
        self.cry.inherit_recharge(cd[Q]);
    }

    pub(crate) fn interrupt(&mut self) {
        self.grab.interrupt();
        self.rampage = Default::default();
        self.brace = Default::default();
        let (leap, clap) = (self.leap.cooldown, self.clap.cooldown);
        self.combo = Default::default();
        self.clap = Default::default();
        self.leap = Default::default();
        self.leap.cooldown = leap;
        self.clap.cooldown = clap;
        self.cry.interrupt();
        let charged = self.storm.form == Form::Charged && self.storm_ticks != Some(0);
        self.storm = Default::default();
        if charged {
            self.storm.form = Form::Charged;
        } else {
            self.storm_ticks = None;
        }
        let (p, yaw) = (self.body.pos, self.body.yaw);
        self.body = Body::new();
        self.body.pos = p;
        self.body.yaw = yaw;
    }

    pub(crate) fn sound(&mut self, audio: &impl StormSink) {
        self.grab.audio.play(audio);
        self.rampage.audio.play(audio);
        self.brace.audio.play(audio);
        self.storm_sound.update(self.storm.form, audio);
        self.combo.audio.play(audio);
        self.clap.audio.play(audio);
        self.leap.audio.play(audio);
        self.cry_sound
            .update(self.cry.frame(), self.storm.form == Form::Charged, audio);
    }

    // Keep the exact match indices, including empty slots. A swing, shock
    // front or lightning proc must keep pointing to the same opponent while
    // that opponent's teammates and nearby lane units die or respawn.
    fn bind(&mut self, a: &Arena) {
        let targets = &mut self.court.targets;
        targets.resize(a.foes.len(), blast::Target::default());
        for (i, t) in targets.iter_mut().enumerate() {
            let foe = &a.foes[i];
            let hero = a.hero_target(i) && !foe.lane_unit && !foe.structure;
            t.bind(foe.p, foe.z, foe.p != duel::ABSENT, hero);
        }
    }

    fn contacts(&mut self, a: &mut Arena) {
        for (i, t) in self.court.targets.iter().enumerate() {
            if t.hits == 0 {
                continue;
            }
            let d = towards(a.p, t.pos);
            let hit = if t.strike.heavy {
                // Forward the fist's direction and weight instead of
                // rebuilding it as a generic contact. No stagger stacks.
                if !a.dueling {
                    a.foes[i].flinch = 0.30;
                    a.foes[i].tag("FLINCH", 0.30);
                }
                t.strike.sounding(HitSound::Heavy)
            } else if t.launch_age.is_some() {
                // Use the short arena launch so guard, immunity, full shield
                // absorption and knockdown recovery all resolve normally.
                if !a.dueling && t.hero {
                    let arc = impact::LaunchArc::new(LEAP_KNOCKBACK_CM);
                    let foe = &mut a.foes[i];
                    foe.leap_left = arc.time();
                    foe.flinch = foe.flinch.max(foe.leap_left);
                    a.push_post(i, d, arc.distance);
                }
                Strike {
                    primal_leap: true,
                    ..Strike::blow(d, 3, 0., LEAP_KNOCKBACK_CM)
                }
            } else {
                Strike::touch(d)
            };
            a.strike(i, t.damage, LILAC, hit.from(a.p));
            if t.hero && t.primary_fist && self.storm_left() > 0. {
                self.lightning.prime(i, a.dueling);
            }
            if t.slow > 0. && !a.foes[i].structure {
                a.foes[i].hinder(clap::SLOW, clap::DURATION);
            }
        }
    }

    pub(super) fn carried(&self) -> Option<(usize, Carried)> {
        self.grab.carried()
    }

    pub(super) fn charging(&self) -> bool {
        self.rampage.busy()
    }

    pub(crate) fn rampage_frame(&self) -> Option<f32> {
        self.rampage.frame()
    }

    pub(super) fn rushing(&self) -> bool {
        self.rampage.rushing()
    }

    pub(crate) fn jumping(&self) -> bool {
        self.brace.busy()
    }

    pub(crate) fn jump_height(&self) -> f32 {
        self.brace.height()
    }

    pub(super) fn brace_ready(&self) -> bool {
        self.brace.airborne()
    }

    pub(crate) fn brace_effect(&self) -> Option<(f32, f32)> {
        self.brace.effect()
    }

    pub(super) fn storm_left(&self) -> f32 {
        if self.storm.form == Form::Charged {
            self.storm_ticks.unwrap_or(STORM_TICKS) as f32 / 120.
        } else {
            0.
        }
    }

    pub(super) fn confirm_fist(&mut self, slot: usize) {
        self.lightning.confirm(slot);
    }

    pub(crate) fn chain_effect(&self) -> Option<(Point, Point, f32)> {
        self.lightning.arc
    }

    fn request(&mut self, a: &mut Arena) {
        if self.jumping() {
            if a.buttons.tap[JUMP] {
                self.brace.request(a);
            }
            return;
        }
        if self.charging() {
            return;
        }
        if self.grab.busy() {
            if a.buttons.tap[E] || a.buttons.tap[L] {
                self.grab.recast(a.aim);
            }
            return;
        }
        if a.buttons.tap[L] {
            self.combo.press();
        }
        if self.storm.busy() || self.clap.busy() || self.cry.busy() {
            return;
        }
        // Only Grab can follow the landing hit before Leap's recovery ends.
        if self.leap.busy() {
            if a.want(E) && self.leap.frame().is_some_and(|f| f >= primal::LAND) {
                self.grab.request(a.aim);
            }
            return;
        }
        if a.want(SHIFT) {
            self.rampage.request(a.dash_direction);
        } else if a.buttons.tap[JUMP] {
            self.brace.request(a);
        } else if a.want(E) {
            self.grab.request(a.aim);
        } else if a.want(C) {
            self.leap.request(a.goal);
        } else if a.want(Q) {
            self.cry.request(a.p, self.storm.form, Some(&self.court));
        } else if a.want(B) {
            self.clap.request(facing(a.aim));
        } else if a.want(R) && self.storm.form == Form::Base {
            self.storm.request();
            a.start(R, STORM_COOLDOWN, "WRATH OF THE STORM");
        }
    }

    pub(super) fn step(&mut self, a: &mut Arena) {
        // Match rewinds, forced movement and collisions all change the
        // authoritative position independently of the animation controller.
        self.body.pos = a.p;
        self.body.yaw = a.yaw;
        // A match supplies each caster's own window from the defender.
        // In practice each post keeps its window until caught or grounded.
        if !a.dueling {
            let arc = impact::LaunchArc::new(LEAP_KNOCKBACK_CM);
            for t in &mut a.foes {
                if t.leap_left > 0. {
                    dec(&mut t.leap_left);
                    t.z = arc.height(t.leap_left);
                }
            }
        }
        self.bind(a);
        self.lightning.tick(a);
        // Let existing cooldowns benefit as well. Arena::prepare already
        // took E's regular step, Leap::tick takes C's regular step below.
        if self.storm.form == Form::Charged {
            let left = self.storm_ticks.get_or_insert(STORM_TICKS);
            if *left > 0 {
                for _ in 1..STORM_RECHARGE {
                    dec(&mut self.leap.cooldown);
                    dec(&mut a.cd[C]);
                    dec(&mut a.cd[E]);
                }
                *left -= 1;
            }
            if *left == 0 && !self.storm.busy() {
                // Finish any committed jump, throw, or punch before
                // returning to the base rig. Never start another swing.
                self.storm.request();
            }
        } else {
            self.storm_ticks = None;
        }
        // Reserve R until all twelve empowered seconds have elapsed.
        // On death or a hero switch the normal cooldown continues from 30.
        if self.storm_left() > 0. || (self.storm.busy() &&
            matches!(self.storm.form, Form::Base | Form::Awaken(_))) {
            a.cd[R] = STORM_COOLDOWN;
            a.total[R] = STORM_COOLDOWN;
        }
        // Sync damage and level changes before a new Q. Scale only the
        // fresh grant, never the remaining shield on subsequent steps.
        self.cry.set_shield(a.shield);
        let prior = [self.clap.cooldown, self.leap.cooldown, self.cry.cooldown()];
        let down = a.tumbling() || a.knock.is_some();
        if !down {
            self.request(a);
        }
        if self.cry.cooldown() > prior[2] {
            self.cry.set_shield(a.level_bonus.apply(self.cry.shield()));
        }
        let walk = a.speed < 100.;
        let input = fists::Input {
            direction: a.mv,
            aim: Some(facing(a.aim)),
            walk,
            held: a.buttons.fire,
            charged: self.storm.form == Form::Charged,
            scale: self.storm.form.scale(),
        };
        let before = self.combo.attack().map(|(i, _)| i);
        let punching = !down
            && self.combo.tick(
                &mut self.body,
                &a.walls,
                Some(&mut self.court),
                input,
                self.storm.busy()
                    || self.clap.busy()
                    || self.leap.busy()
                    || self.cry.busy()
                    || self.grab.busy()
                    || self.brace.busy()
                    || self.rampage.busy(),
                STEP,
            );
        if let Some((step, _)) = self.combo.attack() {
            if before != Some(step) {
                a.start(L, FIST_COOLDOWN, "PRIMAL FISTS");
            }
        }
        let available = !down && !punching;
        if available && self.cry.busy() {
            self.cry.stride(&mut self.body, &a.walls, a.mv, walk, STEP);
        } else if available
            && !self.clap.busy()
            && !self.leap.busy()
            && !self.grab.busy()
            && !self.brace.busy()
            && !self.rampage.busy()
        {
            self.storm
                .advance(&mut self.body, &a.walls, a.mv, walk, STEP);
        }
        let form = self.storm.form;
        // Cover the last running step or buffered punch as soon as R is
        // accepted. Never protect the charged form or the reverse transition.
        a.armored = self.storm.busy() && matches!(form, Form::Base | Form::Awaken(_));
        self.court.arena_blast(form, self.body.pos, STEP);
        self.clap.tick(
            &mut self.body,
            &a.walls,
            Some(&mut self.court),
            form,
            available,
            STEP,
        );
        self.leap.tick(
            &mut self.body,
            &a.walls,
            Some(&mut self.court),
            form,
            available,
            STEP,
        );
        self.cry.tick(&mut self.body, form, available, STEP);
        if let Some(clips) = &self.clips {
            self.grab
                .tick(a, &mut self.body, &clips.grab, form, available);
        }
        self.rampage.tick(a, &mut self.body, form, available);
        self.brace.tick(a, &mut self.body, form, available);
        a.shield = self.cry.shield();
        if a.shield > 0. {
            a.meter("WAR CRY", self.cry.remaining() / cry::DURATION);
        }
        for ((slot, remaining, total, name), old) in [
            (B, self.clap.cooldown, clap::COOLDOWN, "THUNDERCLAP"),
            (C, self.leap.cooldown, primal::COOLDOWN, "PRIMAL LEAP"),
            (Q, self.cry.cooldown(), cry::COOLDOWN, "WAR CRY"),
        ]
        .into_iter()
        .zip(prior)
        {
            if remaining > old {
                a.start(slot, total, name);
            }
            a.cd[slot] = remaining;
        }
        a.scale = form.scale();
        if !down {
            a.p = self.body.pos;
            a.yaw = self.body.yaw;
            let height = self.leap.height().max(self.jump_height());
            a.vz = (height - a.z) / STEP;
            a.z = height;
            a.crossing = height > 0. || self.rushing();
            self.contacts(a);
        }
    }

    pub(super) fn model(&self, a: &Arena) -> Object {
        let Some(clips) = &self.clips else {
            // Headless duel tests use the stock atlas. Boran has no entry
            // in the roster socket map and cannot resolve a pose through it.
            return Object {
                opacity: 0.,
                ..Object::default()
            };
        };
        let charged = self.storm.form == Form::Charged;
        let action = self
            .storm
            .take()
            .map(|(i, t)| (clips.transform[i], t))
            .or_else(|| self.grab.pose(&clips.grab))
            .or_else(|| self.rampage.pose(&clips.rampage))
            .or_else(|| self.brace.pose(&clips.brace))
            .or_else(|| self.cry.pose(&clips.cry))
            .or_else(|| self.leap.pose(&clips.leap))
            .or_else(|| self.clap.pose(&clips.clap))
            .or_else(|| self.combo.pose(&clips.fists, charged));
        let (clip, phase) = self.body.pose();
        let looping = action.is_none() && matches!(clip, Clip::Idle | Clip::Walk | Clip::Run);
        let (def, u) = action.unwrap_or((clips.locomotion[charged as usize][clip as usize], phase));
        let (count, fps) = clips.timing[def];
        let index = if looping {
            (u * count + 0.0001).floor().rem_euclid(count)
        } else {
            (sat(u) * (count - 1.)).round()
        };
        Object {
            def,
            motion: Motion::Free,
            pos: a.p,
            turn: a.yaw,
            scale: a.scale,
            roll: 0.0001,
            alt: a.z,
            phase: index / fps,
            speed: 0.,
            opacity: a.alpha,
            flash: a.hurt * 2.7,
            tint: a.tint,
            ..Object::default()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::art;
    use duel::{Boards, Command, Duel, Phase, LIMIT};

    fn game(range: f32) -> (Duel, Boards) {
        let (mut d, b) = Duel::new(art(), [Boran, Scorch]).unwrap();
        d.stage([HOME, add(HOME, [0., range])]);
        d.phase = Phase::Live(LIMIT);
        (d, b)
    }

    fn play(d: &mut Duel, b: &mut Boards, keys: Keys, frames: usize) {
        let mut command = Command::from_keys(
            &keys,
            0.,
            Some([0., 1.]),
            Some(d.players[1].position),
            false,
        );
        for _ in 0..frames {
            d.step(b, art(), [command, Command::default()]);
            command = command.hold();
        }
    }

    #[test]
    fn fists_flinch_both_posts_on_every_contact_and_never_launch() {
        let (mut scene, mut f) = crate::tests::start();
        f.select(&mut scene, art(), Boran, true);
        f.roster.a.foes[0].p = add(HOME, [110., -21.]);
        f.roster.a.foes[1].p = add(HOME, [110., 25.]);
        f.combat.aim = Some([1., 0.]);
        let mut keys = Keys::default();
        keys.hero.attack_held = true;
        for half in 1..=164 {
            f.roster.a.buttons.merge(&keys, true, O);
            f.roster.step(&mut f.combat, &keys, 0.);
            if matches!(half, 18 | 64 | 124) {
                for t in &f.roster.a.foes[..2] {
                    assert_eq!(t.flinch, 0.30);
                    assert_eq!(t.tag, "FLINCH");
                    assert!(!t.held());
                    assert_eq!(t.vel, O);
                }
            }
        }
        for t in &f.roster.a.foes[..2] {
            assert_eq!(t.hit_count, 3);
            assert_eq!(t.flinch, 0.);
            assert_eq!(t.tag_left, 0.);
        }
    }

    #[test]
    fn arena_fists_rock_the_torso_in_sequence_without_locking_actions() {
        let (mut d, mut b) = game(144.);
        let start = d.players[1].position;
        let mut punch = Keys::default();
        punch.hero.attack_held = true;
        for (frames, total, side) in [(9, 11., 1.), (23, 23., -1.), (30, 40., 0.)] {
            play(&mut d, &mut b, punch, frames);
            let f = &d.players[1];
            assert_eq!(f.roster.a.hp, Scorch.hp() - total);
            assert_eq!(f.position, start);
            assert!(!f.roster.tumbling());
            let x = f.roster.a.last_hit[0];
            assert!(if side == 0. {
                x.abs() < 0.01
            } else {
                x * side > 0.2
            });
            let mut upper = Object::default();
            assert!(f.roster.draw_impact(&mut upper, 40.).is_some());
            let mut escape = d.clone();
            let mut keys = Keys::default();
            keys.hero.dash = true;
            keys.mv = [1., 0.];
            let dash = Command::from_keys(&keys, 0., Some([1., 0.]), None, false);
            escape.step(&mut b, art(), [Command::default(), dash]);
            assert_eq!(escape.players[1].action_counts()[SHIFT], 1);
        }
        play(&mut d, &mut b, Keys::default(), 21);
        assert!(d.players[1]
            .roster
            .draw_impact(&mut Object::default(), 40.)
            .is_none());
    }

    #[test]
    fn a_fully_shielded_fist_does_not_flinch() {
        let (mut d, mut b) = Duel::new(art(), [Boran, Boran]).unwrap();
        d.stage([HOME, add(HOME, [0., 120.])]);
        d.phase = Phase::Live(LIMIT);
        let mut keys = Keys::default();
        keys.skills[0] = true;
        let shield = Command::from_keys(&keys, 0., Some([0., -1.]), None, false);
        d.step(&mut b, art(), [Command::default(), shield]);
        let mut punch = Keys::default();
        punch.hero.attack_held = true;
        play(&mut d, &mut b, punch, 10);
        let victim = &d.players[1].roster;
        assert_eq!(victim.a.shield, 45. - 11.);
        assert!(victim.draw_impact(&mut Object::default(), 40.).is_none());
    }

    #[test]
    fn practice_leap_catches_the_rim_post_and_lands_the_other() {
        // Immediate grab on fixed posts and a late grab during sparring.
        for (spar, press, caught) in [(false, 90, 103), (true, 150, 156)] {
            let (mut scene, mut f) = crate::tests::start();
            f.select(&mut scene, art(), Boran, true);
            f.roster.a.spar = spar;
            f.roster.a.timer = 5.;
            let center = add(HOME, [250., 0.]);
            // Beyond the ordinary grab even after stepping in. The second post
            // is inside the blast but outside the forward catch cone.
            f.roster.a.foes[0].p = add(center, [165., 0.]);
            f.roster.a.foes[1].p = add(center, [0., 140.]);
            f.combat.aim = Some([1., 0.]);
            f.combat.skills.ground = Some(center);
            for half in 0..=160 {
                f.roster.a.buttons.tap[C] = half == 0;
                f.roster.a.buttons.tap[E] = half == press;
                f.roster.step(&mut f.combat, &Keys::default(), 0.);
                let a = &f.roster.a;
                if half == 89 {
                    for t in &a.foes[..2] {
                        assert_eq!(t.damage, 22.);
                        assert!(t.leap_left > 0.);
                    }
                }
                if half == caught {
                    assert!(f.roster.boran.grab.hold_left().is_some());
                    assert_eq!(a.foes[0].leap_left, 0.);
                    assert!(a.foes[1].leap_left > 0.);
                }
                if half == 120 {
                    assert!(a.foes[1].z > 30.);
                    assert_eq!(a.foes[1].p[1] > center[1] + 140., spar);
                }
            }
            let a = &f.roster.a;
            assert_eq!(a.uses[E], 1);
            assert_eq!(a.foes[1].z, 0.);
            assert_eq!(a.foes[1].leap_left, 0.);
        }
    }

    #[test]
    fn practice_grab_accepts_the_last_frame_and_hurts_both_posts_at_the_apex() {
        let (mut scene, mut f) = crate::tests::start();
        f.select(&mut scene, art(), Boran, true);
        f.roster.a.foes[0].p = add(HOME, [110., 0.]);
        f.roster.a.foes[1].p = add(HOME, [308., 0.]);
        f.combat.aim = Some([1., 0.]);
        for half in 1..=270 {
            f.roster.a.buttons.tap[E] = half == 1 || half == 148;
            f.roster.step(&mut f.combat, &Keys::default(), 0.);
            if half == 147 {
                assert!(f.roster.boran.grab.hold_left().is_some());
            }
        }
        let a = &f.roster.a;
        assert_eq!(a.foes[0].damage, 38.);
        assert_eq!(a.foes[1].damage, 16.);
        assert_eq!(a.foes[0].z, 0.);
        assert!(f.roster.boran.carried().is_none());
    }

    #[test]
    fn war_cry_counts_the_live_rival_once_and_does_not_restore_spent_shield() {
        for (range, shield) in [(230., 45.), (clap::RANGE, 45.), (clap::RANGE + 1., 30.)] {
            let (mut d, mut b) = game(range);
            let mut keys = Keys::default();
            keys.skills[0] = true;
            play(&mut d, &mut b, keys, 1);
            assert_eq!(d.players[0].roster.a.shield, shield);
            assert_eq!(d.players[1].roster.a.hp, Scorch.hp());
            d.players[1].roster.a.hit(0, 20., ICE);
            play(&mut d, &mut b, Keys::default(), 50);
            assert_eq!(d.players[0].roster.a.shield, shield - 20.);
            assert_eq!(d.players[0].roster.a.hp, Boran.hp());
            assert_eq!(d.players[0].roster.a.uses[Q], 1);
            play(&mut d, &mut b, Keys::default(), 419 - 51);
            assert_eq!(d.players[0].roster.a.shield, shield - 20.);
            play(&mut d, &mut b, Keys::default(), 1);
            assert_eq!(d.players[0].roster.a.shield, 0.);
        }
    }

    #[test]
    fn war_cry_protects_during_a_punch_but_cannot_be_cast_mid_leap() {
        for punching in [true, false] {
            let (mut d, mut b) = game(180.);
            let mut action = Keys::default();
            action.hero.attack_held = punching;
            action.hero.giant = !punching;
            play(&mut d, &mut b, action, 3);
            let mut q = Keys::default();
            q.skills[0] = true;
            play(&mut d, &mut b, q, 1);
            let roster = &d.players[0].roster;
            assert!(roster.boran.cry.frame().is_none());
            assert_eq!(roster.a.shield, if punching { 45. } else { 0. });
            assert_eq!(roster.a.uses[Q], if punching { 1 } else { 0 });
        }
    }

    #[test]
    fn inherited_recharges_keep_ticking_without_granting_a_shield() {
        let (mut d, mut b) = game(180.);
        let roster = &mut d.players[0].roster;
        roster.a.cd[B] = 2.;
        roster.a.cd[C] = 3.;
        roster.a.cd[Q] = 4.;
        roster.boran.inherit_recharge(&roster.a.cd);
        let mut keys = Keys::default();
        keys.skills[0] = true;
        play(&mut d, &mut b, keys, 6);
        let arena = &d.players[0].roster.a;
        for (slot, left) in [(B, 1.9), (C, 2.9), (Q, 3.9)] {
            assert!((arena.cd[slot] - left).abs() < 0.0001);
        }
        assert_eq!(arena.shield, 0.);
        assert_eq!(arena.uses[Q], 0);
    }

    #[test]
    fn awakening_takes_damage_but_resists_launch_and_pull_from_the_input_frame() {
        let (mut d, mut b) = game(260.);
        // A punch keeps the accepted R waiting for the body to become free.
        let mut punch = Keys::default();
        punch.hero.attack_held = true;
        play(&mut d, &mut b, punch, 3);
        let launch = Strike::blow([0., -1.], 3, 200., 1200.);
        let pull = Strike::draw_in([0., 1.], 75.);
        d.players[1].roster.a.dealt.add(9., launch);
        let mut r = Keys::default();
        r.secondary = true;
        play(&mut d, &mut b, r, 1);
        let roster = &d.players[0].roster;
        assert_eq!(roster.a.uses[R], 1);
        assert_eq!(roster.boran.storm.form, Form::Base);
        assert!(roster.boran.storm.busy() && !roster.tumbling());
        assert_eq!(roster.a.hp, Boran.hp() - 9.);

        for _ in 0..45 {
            if matches!(d.players[0].roster.boran.storm.form, Form::Awaken(_)) {
                break;
            }
            play(&mut d, &mut b, Keys::default(), 1);
        }
        let start = d.players[0].position;
        let mut hp = Boran.hp() - 9.;
        for frame in 1..90 {
            assert!(matches!(
                d.players[0].roster.boran.storm.form,
                Form::Awaken(_)
            ));
            if matches!(frame, 1 | 32 | 64 | 88) {
                let hit = if frame == 32 { pull } else { launch };
                d.players[1].roster.a.dealt.add(9., hit);
                hp -= 9.;
            }
            play(&mut d, &mut b, Keys::default(), 1);
            assert_eq!(d.players[0].roster.a.hp, hp);
            assert_eq!(d.players[0].position, start);
            assert!(!d.players[0].roster.tumbling());
        }
        assert_eq!(d.players[0].roster.boran.storm.form, Form::Charged);
        d.players[1].roster.a.dealt.add(9., launch);
        play(&mut d, &mut b, Keys::default(), 1);
        assert_eq!(d.players[0].roster.a.hp, hp - 9.);
        assert!(d.players[0].roster.tumbling());
    }

    #[test]
    fn awakening_blocks_stake_forest_and_light_volley_control_only_until_charged() {
        for (attacker, slot, frames) in [(Varek, C, 24), (Elder, R, 33), (StarBoy, C, 12)] {
            for charged in [false, true] {
                let (mut d, mut b) = Duel::new(art(), [Boran, attacker]).unwrap();
                d.stage([HOME, add(HOME, [-246., 0.])]);
                d.phase = Phase::Live(LIMIT);
                let mut r = Keys::default();
                r.secondary = true;
                play(&mut d, &mut b, r, if charged { 90 } else { 1 });
                let mut cast = Keys::default();
                cast.secondary = slot == R;
                cast.hero.giant = slot == C;
                let mut cmd = Command::from_keys(&cast, 0., Some([1., 0.]), Some(HOME), false);
                for _ in 0..frames {
                    d.step(&mut b, art(), [Command::default(), cmd]);
                    cmd = cmd.hold();
                }
                let source = &d.players[1].roster;
                let target = &d.players[0].roster;
                assert_eq!(source.a.uses[slot], 1);
                if !charged {
                    assert!(
                        matches!(target.boran.storm.form, Form::Awaken(_)),
                        "{attacker:?}"
                    );
                    assert_eq!(d.players[0].position, HOME);
                }
                let cc = source.a.foes[0];
                match attacker {
                    Varek => {
                        assert_eq!(target.a.hp, Boran.hp() - 34.);
                        assert_eq!(cc.stun > 0., charged);
                    }
                    Elder => {
                        assert_eq!(cc.net > 0., charged);
                        assert_eq!(cc.slow > 0., charged);
                    }
                    StarBoy => assert_eq!(source.light.held_target().is_some(), charged),
                    _ => unreachable!(),
                }
            }
        }
    }

    #[test]
    fn trial_attacks_reach_the_real_contact_resolver() {
        for (slot, range, frames, damage) in [
            (L, 95., 75, 40.),
            (B, 270., 41, 20.),
            (C, 320., 46, 22.),
            (R, 110., 50, 35.),
        ] {
            let (mut d, mut b) = game(range);
            let mut keys = Keys::default();
            match slot {
                L => keys.hero.attack_held = true,
                B => keys.skills[2] = true,
                C => keys.hero.giant = true,
                R => keys.secondary = true,
                _ => unreachable!(),
            }
            play(&mut d, &mut b, keys, frames);
            assert_eq!(
                d.players[1].roster.a.hp,
                Scorch.hp() - damage,
                "slot {slot}"
            );
            if slot == B {
                assert_eq!(d.players[0].roster.a.foes[0].slow, clap::SLOW);
            }
            if slot == C {
                assert!(d.players[1].roster.tumbling());
            }
        }
    }
}
