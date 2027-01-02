//! Client-side targeting. Feed the original one-shot skill inputs into both
//! practice and Command::from_keys only when the player confirms.
use super::*;

#[derive(Clone, Copy)]
struct Pending {
    hero: Hero,
    slot: usize,
    mode: CastMode,
}

#[derive(Default)]
pub(super) struct Casting {
    pending: Option<Pending>,
    block_attack: bool,
    block_guard: bool,
}

fn button(keys: &mut Keys, slot: usize) -> &mut bool {
    match slot {
        C => &mut keys.hero.giant,
        Q => &mut keys.skills[0],
        E => &mut keys.skills[1],
        R => &mut keys.secondary,
        SHIFT => &mut keys.hero.dash,
        _ => unreachable!(),
    }
}

impl Casting {
    pub(super) fn cancel(&mut self) -> bool {
        self.pending.take().is_some()
    }

    pub(super) fn ui_input(&self, mut input: UiInput) -> UiInput {
        if self.block_attack {
            input.click = false;
            input.held = false;
        }
        input
    }

    pub(super) fn draw(&self, ui: &mut Ui, pointer: Option<V>) {
        if let Some(p) = self.pending {
            hud::target_prompt(ui, p.hero, p.slot, p.mode, pointer);
        }
    }

    // Consume the entire mouse gesture. Otherwise the frame after confirming
    // starts a basic attack, or the cancelled cast turns into a charged guard.
    pub(super) fn suppress_held(&mut self, keys: &mut Keys) {
        if self.block_attack {
            self.block_attack = keys.hero.attack_held && !keys.primary;
            if self.block_attack {
                keys.hero.attack_held = false;
            }
        }
        if self.block_guard {
            self.block_guard = keys.hero.guard_held && !keys.skills[2];
            if self.block_guard {
                keys.hero.guard_held = false;
            }
        }
    }

    /// Returns the confirmation position, in pixels of the displayed picture.
    pub(super) fn route(
        &mut self,
        keys: &mut Keys,
        roster: &Roster,
        settings: &settings::Settings,
        progress: Option<Progress>,
    ) -> Option<V> {
        let hero = roster.hero();
        if keys.hero.focus_lost
            || keys.hero.reset
            || keys.hero.selector
            || keys.hero.choose != 0
            || keys.hero.change
            || roster.picking
            || roster.knocked_out()
            || roster.a.hp <= 0.
        {
            self.cancel();
            return None;
        }
        if self
            .pending
            .is_some_and(|p| p.hero != hero || progress.is_some_and(|xp| !xp.has(p.slot)))
        {
            self.cancel();
        }
        for slot in C..=SHIFT {
            if !*button(keys, slot) || progress.is_some_and(|xp| !xp.has(slot)) {
                continue;
            }
            // Time-limited follow-ups keep their direct recast shortcuts.
            let recast = match (hero, slot) {
                (Boran, E) => roster.boran.carried().is_some(),
                (Colossus, E) => roster.ice.winter_live(),
                (Colossus, SHIFT) => roster.ice.rolling(),
                (Elder, E) => roster.grove.recast(E),
                (Bekonto, R) => roster.hunter.airborne_volley(),
                _ => false,
            };
            let mode = settings.cast_mode(hero, slot);
            let previous = self.pending.take();
            if mode == CastMode::Quick || recast {
                continue;
            }
            *button(keys, slot) = false;
            if slot == SHIFT {
                keys.hero.dash_at = None;
            }
            if mode != CastMode::Click || !previous.is_some_and(|p| p.slot == slot) {
                self.pending = Some(Pending { hero, slot, mode });
            }
        }
        let p = self.pending?;
        if keys.skills[2] {
            self.cancel();
            self.block_guard = keys.hero.guard_held;
            keys.skills[2] = false;
            keys.hero.guard_held = false;
            return None;
        }
        let pointer = match p.mode {
            CastMode::Click if keys.primary => {
                self.block_attack = keys.hero.attack_held;
                keys.primary = false;
                keys.hero.attack_held = false;
                keys.hero.click_at.take().or(keys.hero.pointer)
            }
            CastMode::Release if !keys.hero.cast_held[p.slot - C] => keys.hero.pointer,
            _ => return None,
        };
        self.cancel();
        *button(keys, p.slot) = true;
        if p.slot == SHIFT {
            keys.hero.dash_at = pointer;
        }
        pointer
    }
}

impl Game {
    pub(super) fn practice_cast(&mut self, keys: &mut Keys) {
        let p = self
            .casting
            .route(keys, &self.solo.roster, &self.settings, None);
        if let Some(p) = p {
            let mut ui = self.press_view();
            ui.view.center = app::whole(self.solo.focus());
            ui.zoom = self.solo.court_zoom;
            let marks = self.solo.roster.target_marks(ui.view.angle, self.solo.tilt);
            self.solo.combat.pointer_at(
                &mut ui,
                &UiInput {
                    pointer: Some(p),
                    moved: true,
                    held: keys.hero.attack_held,
                    ..Default::default()
                },
                self.solo.position,
                marks,
                self.solo.roster.tracking_shot(),
            );
        }
    }

    // The UI's hover pass runs after update. Re-evaluate the *current* cursor
    // on click/release, including a target that moved since the last frame.
    pub(super) fn aim_cast<const N: usize>(&mut self, m: &sync::Simulation<N>, p: V) {
        let ui = self.press_view();
        let me = &m.view.players[m.local];
        let map = m.view.siege.as_ref();
        let free = me.roster.hero() == Boran
            && (me.roster.height() > 0. || me.roster.boran.carried().is_some());
        let target = if free {
            None
        } else {
            dive_target(&ui, p, &m.view.snapshot(), m.local, map.is_some(), None)
        };
        let ground = combat::pointer_ground(&ui, p, me.position);
        let snap = if free {
            None
        } else {
            target.or_else(|| map.and_then(|map| map.hover(&ui, Some(p), m.local)))
        };
        self.aim = Cursor {
            ground: Some(ground),
            heading: snap
                .map(|at| towards(me.position, at))
                .or_else(|| combat::pointer_aim(&ui, p, me.position)),
            point: Some(snap.unwrap_or(ground)),
            lock: target.is_some(),
            over_self: false,
        };
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::{art, start};

    fn practice() -> (Game, Scene) {
        let args = app::parse_with(DIRS, std::iter::empty(), HELP).unwrap();
        let (mut scene, mut field) = start();
        field.select(&mut scene, art(), Varek, true);
        (Game::new(field, art(), &args, &mut scene).unwrap(), scene)
    }

    fn key(slot: usize) -> Keys {
        Keys {
            sprint: false,
            ..learn_input(slot)
        }
    }

    #[test]
    fn each_mode_emits_one_edge_at_confirmation_for_all_five_slots() {
        let (mut g, _) = practice();
        let roster = &g.solo.roster;
        for slot in C..=SHIFT {
            for mode in [CastMode::Quick, CastMode::Click, CastMode::Release] {
                g.settings.set_cast_mode(None, slot, Some(mode));
                let mut press = key(slot);
                press.hero.cast_held[slot - C] = true;
                press.hero.pointer = Some([310., 180.]);
                let mut cast = Casting::default();
                cast.route(&mut press, roster, &g.settings, None);
                assert_eq!(*button(&mut press, slot), mode == CastMode::Quick);
                let mut hold = Keys::default();
                hold.hero.cast_held = press.hero.cast_held;
                cast.route(&mut hold, roster, &g.settings, None);
                assert!(!*button(&mut hold, slot));
                let at = Some([505., 266.]);
                let mut confirm = Keys::default();
                confirm.hero.pointer = at;
                if mode == CastMode::Click {
                    confirm.primary = true;
                    confirm.hero.attack_held = true;
                    confirm.hero.click_at = at;
                }
                let point = cast.route(&mut confirm, roster, &g.settings, None);
                assert_eq!(point, if mode == CastMode::Quick { None } else { at });
                assert_eq!(*button(&mut confirm, slot), mode != CastMode::Quick);
                assert!(
                    !confirm.primary
                        && !confirm.hero.attack_held
                        && confirm.hero.click_at.is_none()
                );
                if slot == SHIFT {
                    assert_eq!(confirm.hero.dash_at, point);
                }
                let mut next = Keys::default();
                cast.route(&mut next, roster, &g.settings, None);
                assert!(!*button(&mut next, slot) && cast.pending.is_none());
            }
        }
    }

    #[test]
    fn practice_confirm_suppresses_the_held_mouse_until_a_new_attack() {
        let (mut g, mut scene) = practice();
        g.settings
            .set_cast_mode(Some(Varek), Q, Some(CastMode::Click));
        g.update(&mut scene, art(), &key(Q), 0., 1. / 60.);
        assert_eq!(g.solo.action_counts(), [0; 8]);
        let mut keys = Keys {
            primary: true,
            ..Default::default()
        };
        keys.hero.attack_held = true;
        let mut ui = Ui::default();
        for n in 0..95 {
            keys.hero.click_at = (n == 0).then_some([507., 203.]);
            g.update(&mut scene, art(), &keys, 0., 1. / 60.);
            ui.clear([800., 450.]);
            g.ui(
                &mut ui,
                &UiInput {
                    held: true,
                    pointer: Some([507., 203.]),
                    click: n == 0,
                    ..Default::default()
                },
            );
            keys.primary = false;
        }
        let mut counts = [0; 8];
        counts[Q] = 1;
        assert_eq!(g.solo.action_counts(), counts);
        keys.primary = true;
        g.update(&mut scene, art(), &keys, 0., 1. / 60.);
        assert_eq!(g.solo.action_counts()[L], 1);
    }

    #[test]
    fn release_is_cancelled_by_escape_right_click_focus_loss_or_hero_switch() {
        let (mut g, _) = practice();
        g.settings.set_cast_mode(None, E, Some(CastMode::Release));
        for cancel in 0..4 {
            let mut k = key(E);
            k.hero.cast_held[E - C] = true;
            g.practice_cast(&mut k);
            assert!(g.casting.pending.is_some() && !k.skills[1]);
            let mut stop = Keys::default();
            match cancel {
                0 => assert!(g.text_input(app::TextKey::Cancel)),
                1 => {
                    stop.skills[2] = true;
                    stop.hero.guard_held = true;
                }
                2 => stop.hero.focus_lost = true,
                _ => stop.hero.choose = 3,
            }
            g.practice_cast(&mut stop);
            assert!(!stop.skills[1] && !stop.skills[2] && !stop.hero.guard_held);
            assert!(g.casting.pending.is_none());
        }
        // A press and release between two frames is still a valid cast.
        let mut tap = key(E);
        g.practice_cast(&mut tap);
        assert!(tap.skills[1] && g.casting.pending.is_none());
    }

    #[test]
    fn twin_gates_learns_before_targeting_and_transmits_only_the_released_cast() {
        let (mut g, _) = practice();
        let mut m = Match::on_map(art(), [Varek, Scorch], 0, true).unwrap();
        m.view.phase = Phase::Live(LIMIT);
        g.settings.set_cast_mode(None, E, Some(CastMode::Click));
        g.settings
            .set_cast_mode(Some(Varek), E, Some(CastMode::Release));
        g.gather(&m, &learn_input(E), 0.);
        let learn = std::mem::take(&mut g.input);
        assert_eq!(learn.learn_slot(), Some(E));
        assert!(g.casting.pending.is_none());
        m.view
            .step(&mut m.boards, art(), [learn, Command::default()]);
        let mut down = key(E);
        down.hero.cast_held[E - C] = true;
        g.gather(&m, &down, 0.);
        assert_eq!(g.input.buttons & TAP_MASK, 0);
        let mut up = Keys::default();
        up.hero.pointer = Some([530., 190.]);
        g.gather(&m, &up, 0.);
        assert_eq!(g.input.buttons & TAP_MASK, 1 << E);
        let point = g.input.point;
        g.aim.point = Some([15., 20.]);
        g.gather(&m, &Keys::default(), 0.);
        assert_eq!(g.input.point, point);
        let cmd = Command::decode(g.input.encode(2, 1, 0), 2).unwrap().0;
        assert_eq!(cmd.buttons & TAP_MASK, 1 << E);
        assert_eq!(cmd.hold().buttons & TAP_MASK, 0);
    }
}
