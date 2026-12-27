//! One uninterrupted 60 Hz practice take. After the starting positions,
//! only camera and inputs are scripted. Contacts and cooldowns run live.
use super::*;

pub(in crate::roster) const FRAMES: u32 = 1080;
const TARGET: usize = 1;

impl Field {
    pub(in crate::roster) fn varek_show(&mut self, scene: &mut Scene, assets: &Assets, dt: f32) {
        let n = self.frames;
        let goal = self.roster.a.foes[TARGET].p;
        let axis = towards(HOME, goal);
        if n == 0 {
            // A short running approach covers 84 units. Start far enough
            // back to demonstrate a 330-unit stake before the close one.
            self.roster.a.foes[0].p = duel::ABSENT;
            self.roster.a.foes[0].hidden = true;
            self.position = offset(goal, axis, -414.);
            self.yaw = facing(axis);
        }
        let mut keys = Keys::default();
        let stride = match n {
            // Return just inside the full chain length, then jump back to
            // put the central flask on the target without moving the dummy.
            6..=26 | 124..=133 | 628..=681 => 1.,
            401..=437 => -1.,
            _ => 0.,
        };
        // Convert the recorded world direction into the current camera's
        // movement keys so --turn changes the shot, never the reach.
        keys.mv = screen_to_world(mul(axis, stride), -self.angle);
        keys.hero.giant = matches!(n, 36 | 709);
        keys.hero.attack_held = (158..224).contains(&n);
        keys.skills[0] = matches!(n, 300 | 812);
        keys.hero.jump = n == 401;
        keys.skills[1] = matches!(n, 460 | 956);
        keys.primary = n == 984;
        self.combat.held = keys.hero.attack_held;
        self.combat.target = Some(TARGET);
        self.combat.aim = Some(towards(self.position, goal));
        self.combat.skills.ground = Some(goal);

        // Room for the cross above the dummy and the edge of the last wave.
        // Keep the entire backflip in a fixed frame on both attempts.
        let f = n as f32;
        let opening = 1. - smooth((f - 18.) / 45.);
        let wide = smooth((f - 394.) / 62.) - smooth((f - 624.) / 68.);
        let wave = smooth((f - 934.) / 62.);
        let center = mix(HOME, goal, 0.42 - 0.39 * (opening + wide) + 0.42 * wave);
        self.free_center = Some(add(center, screen_to_world([0., -82.], self.angle)));
        self.advance(scene, assets, &keys, dt);
    }

    pub(in crate::roster) fn varek_show_report(&self, cut: bool) -> bool {
        let a = &self.roster.a;
        let hits = a.foes[TARGET].hit_count;
        let complete = a.uses == [4, 0, 2, 2, 2, 0, 0, 1] && hits == 17 && a.z == 0.;
        let ok = a.hero == Varek && (cut || complete) && a.p.iter().all(|n| n.is_finite());
        println!(
            "VAREK  practice take  {} frames  casts {:?}  hits {}  ok {}",
            self.frames, a.uses, hits, ok
        );
        ok
    }
}

#[test]
fn varek_show_contacts_follow_live_inputs_at_two_yaws() {
    let art = crate::tests::art();
    let mut takes = vec![];
    for angle in [0., 0.67] {
        let (mut scene, mut field) = crate::tests::start();
        field.select(&mut scene, art, Hero::from_scene("varek-show"), true);
        field.demo = "varek-show".into();
        field.scripted = true;
        let mut contacts = vec![];
        let mut hits = 0;
        for frame in 0..FRAMES {
            field.auto(&mut scene, art, angle, 1. / 60.);
            let a = &field.roster.a;
            let dummy = a.foes[TARGET];
            if dummy.hit_count > hits {
                contacts.push(frame);
                hits = dummy.hit_count;
            }
            if frame == 36 {
                assert!((dist(a.p, dummy.p) - 330.).abs() < 2.);
            }
            if frame == 51 {
                assert!((dist(a.p, dummy.p) - 196.).abs() < 2.);
            }
            if frame == 57 {
                assert!(dummy.stun > 0. && dummy.hit_count == 1);
                assert_eq!(a.shield, 30.);
                assert!((dist(a.p, dummy.p) - 62.).abs() < 0.1);
            }
            if frame == 84 {
                assert!((a.z - 74.).abs() < 0.01);
            }
            if frame == 103 {
                assert!(a.z == 0. && (dist(a.p, dummy.p) - 222.).abs() < 0.1);
            }
            if matches!(frame, 182 | 207 | 237) {
                let cast = field.roster.varek.cast.as_ref().unwrap();
                let head = model::mace(cast, cast.f, None);
                assert!(dist(xy(head), dummy.p) < 6. && dummy.flash > 0.);
            }
            if frame == 328 {
                let cross = a.fx.def_for("varek-cross");
                let o = a.fx.still.iter().find(|o| o.def == cross).unwrap();
                assert!(dist(o.pos, dummy.p) < 0.01 && (o.turn + angle).abs() < 0.001);
            }
            if frame == 580 {
                assert!(dummy.chill > 0. && dummy.slow == 0.4);
            }
            if frame == 709 {
                assert!(dist(a.p, dummy.p) < 125.);
            }
        }
        println!("Varek practice hit frames at {angle} rad: {contacts:?}");
        assert!(field.done() && field.report(false));
        takes.push(contacts);
    }
    assert_eq!(takes[0], takes[1]);
}
