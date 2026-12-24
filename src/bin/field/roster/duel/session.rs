use super::*;
use super::{camera::View, sync::Match};
use crate::net::{Link, Notice, Route};
use std::sync::mpsc::TryRecvError;

#[derive(Default)]
pub(super) struct Cursor {
    pub heading: Option<V>,
    pub point: Option<V>,
    pub lock: bool,
}
pub(super) struct Room {
    pub hero: Hero,
    pub side: usize,
    pub invite: Option<String>,
    pub note: &'static str,
    pub error: Option<&'static str>,
    pub link: Option<Link>,
    pub route: Option<Route>,
    pub issued: Option<std::time::Instant>,
}
impl Room {
    fn new(hero: Hero, side: usize) -> Self {
        Self {
            hero,
            side,
            invite: None,
            note: if side == 0 {
                "CREATING ROOM"
            } else {
                "CONNECTING"
            },
            error: None,
            link: None,
            route: None,
            issued: None,
        }
    }
    fn copy(&mut self) {
        if let Some(code) = &self.invite {
            #[cfg(windows)]
            let copied = clipboard_win::set_clipboard_string(code).is_ok();
            #[cfg(not(windows))]
            let copied = {
                use std::io::Write;
                std::env::var("ARENA_INVITE_PATH").ok().is_some_and(|p| {
                    std::fs::File::create_new(p)
                        .and_then(|mut file| file.write_all(code.as_bytes()))
                        .is_ok()
                })
            };
            self.note = if copied {
                "INVITE COPIED"
            } else {
                "PRESS F7 TO COPY"
            };
        }
    }
    fn open(&mut self) -> Result<(), &'static str> {
        let hero = self.hero as u8;
        self.link = Some(if self.side == 0 {
            Link::host(hero, false)?
        } else {
            #[cfg(windows)]
            let text = clipboard_win::get_clipboard_string().map_err(|_| "COPY AN INVITE FIRST")?;
            #[cfg(not(windows))]
            let text = std::env::var("ARENA_INVITE").map_err(|_| "NO ARENA INVITE")?;
            Link::join(&text, hero, false)?
        });
        Ok(())
    }
}
pub(crate) struct Game {
    pub(super) solo: Box<Field>,
    pub(super) room: Option<Room>,
    pub(super) battle: Option<Box<Match>>,
    pub(super) camera: View,
    pub(super) action: u8,
    pub(super) aim: Cursor,
    pub(super) hud: bool,
    pub(super) size: V,
    pub(super) preview: bool,
    snare: bool,
    pub(super) rematch: Option<Hero>,
    pub(super) vote_click: bool,
    saved: Option<Box<Scene>>,
    reel: Option<Box<reel::Reel>>,
    input: Command,
    elapsed: f32,
    audio: sfx::Bus,
}
impl Game {
    pub(crate) fn new(
        field: Field,
        assets: &Assets,
        args: &Args,
        scene: &mut Scene,
    ) -> Result<Self, String> {
        let mirage = matches!(args.scene.as_deref(), Some("duel-mirage" | "duel-rival"));
        let snare = snare::target(args);
        let preview = args.bench
            && (snare.is_some()
                || mirage
                || matches!(args.scene.as_deref(), Some("duel" | "rematch")));
        let mut game = Self {
            camera: View {
                angle: field.angle,
                tilt: field.tilt,
                ..View::default()
            },
            solo: Box::new(field),
            room: None,
            battle: None,
            action: 0,
            aim: Cursor::default(),
            hud: true,
            size: [800., 450.],
            preview,
            snare: snare.is_some(),
            rematch: None,
            vote_click: false,
            saved: None,
            reel: None,
            input: Command::default(),
            elapsed: 0.,
            audio: sfx::Bus::default(),
        };
        if args.scene.as_deref() == Some("trailer") {
            game.size = [args.size.0 as f32, args.size.1 as f32];
            game.saved = Some(Box::new(std::mem::replace(scene, meadow::arena().scene)));
            game.reel = Some(Box::new(reel::Reel::new(assets, game.size)?));
        } else if preview {
            let side = usize::from(args.scene.as_deref() == Some("duel-rival"));
            let heroes = if let Some(hero) = snare {
                [Bekonto, hero]
            } else if mirage {
                [Kumbaba, Bekonto]
            } else {
                [Scorch, Colossus]
            };
            game.room = Some(Room::new(heroes[side], side));
            game.enter(scene, assets, heroes[1 - side])
                .map_err(str::to_string)?;
            if game.snare {
                game.hud = false;
                game.camera.viewer = None;
                game.size = [args.size.0 as f32, args.size.1 as f32];
                let m = game.battle.as_mut().unwrap();
                m.view
                    .stage([add(HOME, [-125., 0.]), add(HOME, [105., 0.])]);
                m.view.phase = Phase::Live(LIMIT);
            } else if args.scene.as_deref() == Some("rematch") {
                let m = game.battle.as_mut().unwrap();
                m.view.score = [2, 1];
                m.view.phase = Phase::Won(0);
                m.view.votes = [false, true];
                game.rematch = Some(Bekonto);
            }
        } else if args.bench && args.scene.as_deref() == Some("online") {
            let mut r = Room::new(Kumbaba, 0);
            r.note = "ROOM PREVIEW";
            r.invite = Some(String::new());
            game.room = Some(r);
        }
        Ok(game)
    }
    fn enter(
        &mut self,
        scene: &mut Scene,
        assets: &Assets,
        hero: Hero,
    ) -> Result<(), &'static str> {
        let r = self.room.as_mut().ok_or("NO ROOM")?;
        if self.battle.is_some() {
            return Err("ROOM OCCUPIED");
        }
        let mut heroes = [r.hero; 2];
        heroes[1 - r.side] = hero;
        let mut m = Box::new(Match::new(assets, heroes, r.side).map_err(|_| "CANNOT LOAD HEROES")?);
        r.invite = None;
        self.camera.viewer = Some(r.side);
        self.saved = Some(Box::new(std::mem::replace(scene, meadow::arena().scene)));
        self.camera.fit(&m.view, self.size, 0., true);
        self.camera.paint(&mut m.view, &mut m.boards, assets, scene);
        self.battle = Some(m);
        self.input = Command::default();
        self.aim = Cursor::default();
        self.elapsed = 0.;
        self.hud = true;
        self.rematch = None;
        self.vote_click = false;
        self.audio = sfx::Bus::default();
        Ok(())
    }
    fn leave(&mut self, scene: &mut Scene) {
        self.room = None;
        self.battle = None;
        if let Some(old) = self.saved.take() {
            *scene = *old;
        }
        self.solo.input = Keys::default();
        self.solo.combat.held = false;
        self.solo.roster.wait_click = true;
        self.solo.roster.queued = None;
        self.solo.roster.picking = true;
        self.preview = false;
        self.audio = sfx::Bus::default();
    }
    fn select_room(&mut self, scene: &mut Scene, action: u8) {
        if action == 3 {
            self.leave(scene);
            return;
        }
        if let Some(room) = &mut self.room {
            if room.error.is_none() {
                if action == 1 {
                    room.copy()
                }
                return;
            }
            self.leave(scene)
        }
        let hero = if self.solo.roster.picking {
            self.solo.roster.cursor
        } else {
            self.solo.roster.hero()
        };
        let mut room = Room::new(hero, usize::from(action == 2));
        if self.solo.hero != 0 {
            room.error = Some("USE THE ARENA MAP");
        } else {
            room.error = room.open().err();
        }
        self.room = Some(room);
    }
    fn poll(&mut self, scene: &mut Scene, assets: &Assets) -> Result<(), &'static str> {
        while let Some(r) = &mut self.room {
            let Some(link) = &r.link else { break };
            let notice = match link.from_net.try_recv() {
                Ok(n) => n,
                Err(TryRecvError::Empty) => break,
                Err(_) => return Err("CONNECTION CLOSED"),
            };
            match notice {
                Notice::Invite(code) => {
                    r.invite = Some(code);
                    r.issued = Some(std::time::Instant::now());
                    r.copy();
                }
                Notice::Ready(index) => self.enter(
                    scene,
                    assets,
                    *HEROES.get(index as usize).ok_or("UNKNOWN HERO")?,
                )?,
                Notice::Error(s) => return Err(s),
                Notice::Route(route) => r.route = Some(route),
                Notice::Frame(data) => self.battle.as_mut().ok_or("NO MATCH")?.ingest(data)?,
            }
        }
        Ok(())
    }
    fn play_frame(
        &mut self,
        scene: &mut Scene,
        assets: &Assets,
        k: &Keys,
        angle: f32,
        dt: f32,
    ) -> Result<(), &'static str> {
        self.poll(scene, assets)?;
        let Some(m) = &mut self.battle else {
            return Ok(());
        };
        let link = self
            .room
            .as_ref()
            .and_then(|r| r.link.as_ref())
            .ok_or("NO CONNECTION")?;
        if k.hero.overlay {
            self.hud = !self.hud;
        }
        let vote = std::mem::take(&mut self.vote_click);
        if matches!(m.view.phase, Phase::Won(_)) {
            let current = m.view.players[m.local].roster.hero();
            if !m.view.votes[m.local] && self.input.buttons & VOTE == 0 {
                if let Some(&hero) = k
                    .hero
                    .choose
                    .checked_sub(1)
                    .and_then(|i| HEROES.get(i as usize))
                {
                    self.rematch = Some(hero);
                }
                self.input = if vote || k.hero.reset {
                    Command::vote(self.rematch.unwrap_or(current))
                } else {
                    Command::default()
                };
            }
        } else {
            self.rematch = None;
            self.input.merge(Command::from_keys(
                k,
                angle,
                self.aim.heading,
                self.aim.point,
                self.aim.lock,
            ));
        }
        // Recover a slow client's clock gently. Never skip or invent inputs.
        let rate = if m.backlog() > 2 { 1.12 } else { 1. };
        self.elapsed = (self.elapsed + dt * 60. * rate).min(7.);
        if m.waiting() {
            m.reconcile(assets)?;
        }
        while self.elapsed + 1e-5 >= 1. {
            if m.waiting() {
                self.elapsed = 1.;
                break;
            }
            link.send(m.submit(self.input)?)?;
            self.elapsed -= 1.;
            self.input = self.input.hold();
        }
        m.reconcile(assets)?;
        self.camera.angle = angle;
        self.camera.fit(&m.view, self.size, dt, false);
        self.camera.paint(&mut m.view, &mut m.boards, assets, scene);
        Ok(())
    }
}
impl Play for Game {
    fn has_sound(&self) -> bool {
        self.solo.hero == 0
    }
    fn sound(&mut self, _scene: &Scene, sound: &mut susuki::sound::Sound, angle: f32) {
        if self.reel.is_some() {
            return;
        }
        if let Some(m) = &self.battle {
            self.audio.duel(
                if self.preview { &m.view } else { &m.confirmed },
                (!self.preview).then_some((&m.view, m.local)),
                angle,
                sound,
            );
        } else if self.room.is_none() && !self.solo.roster.picking {
            self.audio.practice(&self.solo, sound);
        }
    }
    fn sequence(&mut self) -> Option<&mut susuki::cinematic::Sequence> {
        self.reel.as_mut().map(|r| &mut r.clock)
    }
    fn direct(&self, scene: &Scene, _assets: &Assets, shot: &mut susuki::cinematic::Shot) {
        if let Some(r) = &self.reel {
            r.direct(scene, shot)
        }
    }
    fn cue(&mut self, name: &str, _scene: &mut Scene) {
        if let Some(r) = &mut self.reel {
            r.cue(name)
        }
    }
    fn finish_sequence(
        &mut self,
        _end: susuki::cinematic::End,
        scene: &mut Scene,
        _assets: &Assets,
    ) {
        self.reel = None;
        self.leave(scene)
    }
    fn hero_controls(&self) -> bool {
        true
    }
    fn hero_digits(&self) -> bool {
        if let Some(m) = &self.battle {
            m.view.players[m.local].roster.hero() == Bekonto
        } else {
            self.room.is_none() && self.solo.hero_digits()
        }
    }
    fn update(&mut self, scene: &mut Scene, assets: &Assets, k: &Keys, angle: f32, dt: f32) {
        if let Some(r) = &mut self.reel {
            r.tick(scene, assets, dt);
            return;
        }
        let action = std::mem::take(&mut self.action).max(k.hero.online);
        if (k.hero.trailer || action == 4) && self.room.is_none() && self.solo.hero == 0 {
            if let Ok(reel) = reel::Reel::new(assets, self.size) {
                self.saved = Some(Box::new(std::mem::replace(scene, meadow::arena().scene)));
                self.reel = Some(Box::new(reel));
            }
            return;
        }
        if action != 0 && (action != 3 || self.room.is_some()) {
            self.select_room(scene, action);
            return;
        }
        if self.room.is_none() {
            self.solo.update(scene, assets, k, angle, dt);
            return;
        }
        if let Err(s) = self.play_frame(scene, assets, k, angle, dt) {
            if let Some(r) = &mut self.room {
                r.error = Some(s);
                r.link = None;
                r.invite = None;
            }
            self.battle = None;
            if let Some(old) = self.saved.take() {
                *scene = *old;
            }
        }
    }
    fn auto(&mut self, scene: &mut Scene, assets: &Assets, angle: f32, dt: f32) {
        if let Some(r) = &mut self.reel {
            r.tick(scene, assets, dt);
            return;
        }
        if self.preview {
            let m = self.battle.as_mut().unwrap();
            let t = m.view.frame;
            if self.snare {
                m.view.step(&mut m.boards, assets, snare::controls(t));
                snare::frame(&mut self.camera, &m.view, self.size, angle, self.solo.tilt);
                self.camera.paint(&mut m.view, &mut m.boards, assets, scene);
                return;
            }
            let controls = std::array::from_fn(|i| {
                let mut c = Command {
                    buttons: LOCK,
                    ..Default::default()
                };
                if t >= READY as u32 {
                    let n = (t - READY as u32) % 390;
                    if m.view.players[0].roster.hero() == Kumbaba {
                        if i == 0 {
                            if n == 5 {
                                c.buttons |= 1 << E;
                            }
                            if (31..117).contains(&n) {
                                c.mv[1] = 127;
                            }
                        } else if n == 79 {
                            c.buttons |= 1 << C;
                        }
                        return c;
                    }
                    if n == if i == 0 { 8 } else { 60 } {
                        c.buttons |= 1 << R
                    }
                    if n == if i == 0 { 144 } else { 170 } {
                        c.buttons |= 1 << E
                    }
                    if n % 60 == 33 {
                        c.buttons |= 1 << L
                    }
                    if (190..212).contains(&n) {
                        c.mv[0] = if i == 0 { 127 } else { -127 }
                    }
                }
                c
            });
            m.view.step(&mut m.boards, assets, controls);
            self.camera.angle = angle;
            self.camera.fit(&m.view, self.size, dt, false);
            self.camera.paint(&mut m.view, &mut m.boards, assets, scene);
        } else if self.room.is_none() {
            self.solo.auto(scene, assets, angle, dt)
        }
    }
    fn done(&self) -> bool {
        if let Some(r) = &self.reel {
            return r.frame >= reel::FRAMES;
        }
        if self.snare {
            return self.battle.as_ref().unwrap().view.frame >= snare::FRAMES;
        }
        if self.room.is_some() {
            false
        } else {
            self.solo.done()
        }
    }
    fn report(&self, cut: bool) -> bool {
        if let Some(r) = &self.reel {
            println!("Harmony Arena / Susuki sequence / {} frames", r.frame);
            return cut || r.frame >= reel::FRAMES;
        }
        if self.preview {
            let d = &self.battle.as_ref().unwrap().view;
            println!(
                "duel frame {} hp {:?} phase {:?}",
                d.frame,
                d.players.each_ref().map(|f| f.roster.a.hp),
                d.phase
            );
            return d.frame > 0;
        }
        self.room.is_some() || self.solo.report(cut)
    }
    fn focus(&self) -> V {
        if self.battle.is_some() {
            self.camera.center
        } else {
            self.solo.focus()
        }
    }
    fn camera(&self) -> Option<(V, f32)> {
        if self.battle.is_some() {
            Some((self.camera.center, self.camera.angle))
        } else {
            self.solo.camera()
        }
    }
    fn tilt(&self) -> Option<f32> {
        if self.battle.is_some() {
            Some(self.camera.tilt)
        } else {
            self.solo.tilt()
        }
    }
    fn toggle_view(&mut self) {
        if self.battle.is_some() {
            self.camera.tilt = if self.camera.tilt > 28. { 22. } else { TILT }
        } else {
            self.solo.toggle_view();
            self.camera.tilt = self.solo.tilt;
        }
    }
    fn frame(&mut self, frame: &mut Frame) {
        if let Some(r) = &self.reel {
            r.light(frame);
            return;
        }
        if let Some(m) = &self.battle {
            self.camera.lights(&m.view, frame);
            if self.hud {
                frame.globals.shadow[1] = -1. - m.local as f32;
            }
        } else {
            self.solo.frame(frame)
        }
    }
    fn ui(&mut self, ui: &mut Ui, input: &UiInput) -> app::Ask {
        self.size = ui.size;
        if self.snare {
            return app::Ask::Nothing;
        }
        if let Some(r) = &mut self.reel {
            r.size = ui.size;
            r.graphics(ui);
            return app::Ask::Nothing;
        }
        if self.battle.is_some() {
            self.battle_ui(ui, input)
        } else if self.room.is_some() {
            self.room_ui(ui, input)
        } else {
            self.solo.ui(ui, input);
            if self.solo.hero == 0
                && (self.solo.roster.picking || (!self.solo.scripted && self.solo.display_keys))
            {
                self.entry_ui(ui, input);
            }
        }
        app::Ask::Nothing
    }
    fn status(&self) -> String {
        if self.reel.is_some() {
            return "TRAILER   /   SPACE SKIP   M MUTE".into();
        }
        if self.room.is_some() {
            "1V1   /   F9 LEAVE ROOM".into()
        } else {
            self.solo.status()
        }
    }
}

#[cfg(test)]
mod wire_tests {
    use super::*;
    use crate::tests::{art, start};
    use std::{
        io::Write,
        process::{Command as Process, Stdio},
        time::{Duration, Instant},
    };

    // Run the two independent clients in different processes. An anonymous
    // inherited pipe takes the place of pasting the invitation in these tests.
    // No multiplayer secrets are written to test output or the filesystem.
    #[test]
    #[ignore = "Uses internet relay"]
    fn two_process_duel() {
        let guest = std::env::var_os("ARENA_CHILD").is_some();
        let relay = std::env::var_os("ARENA_VIA_RELAY").is_some();
        let full = std::env::var_os("ARENA_FULL_MATCH").is_some();
        let mixed = std::env::var_os("ARENA_MIXED_FPS").is_some();
        let hz = if !mixed {
            60
        } else if guest {
            30
        } else {
            144
        };
        let args = app::parse_with(DIRS, std::iter::empty(), HELP).unwrap();
        let (mut scene, field) = start();
        let mut game = Game::new(field, art(), &args, &mut scene).unwrap();
        let side = usize::from(guest);
        let mut room = Room::new(if guest { Colossus } else { Scorch }, side);
        let mut child = None;
        if guest {
            let mut s = String::new();
            std::io::stdin().read_line(&mut s).unwrap();
            room.link = Some(Link::join(s.trim(), room.hero as u8, relay).unwrap());
        } else {
            let link = Link::host(room.hero as u8, relay).unwrap();
            let Notice::Invite(code) = link.from_net.recv_timeout(Duration::from_secs(30)).unwrap()
            else {
                panic!("no room")
            };
            let mut p = Process::new(std::env::current_exe().unwrap())
                .env("ARENA_CHILD", "yes")
                .args([
                    "--exact",
                    "roster::duel::session::wire_tests::two_process_duel",
                    "--ignored",
                    "--nocapture",
                ])
                .stdin(Stdio::piped())
                .stdout(Stdio::piped())
                .spawn()
                .unwrap();
            writeln!(p.stdin.take().unwrap(), "{code}").unwrap();
            room.link = Some(link);
            child = Some(p);
        }
        game.room = Some(room);
        let start = Instant::now();
        while game.battle.is_none() {
            game.poll(&mut scene, art()).unwrap();
            assert!(start.elapsed() < Duration::from_secs(32));
            std::thread::sleep(Duration::from_millis(2));
        }
        let start = Instant::now();
        let mut slowest = Duration::ZERO;
        let mut tick = 0;
        const END: u32 = 564;
        let mut digest = None;
        let mut won = None;
        let mut after = None;
        let mut stalled = false;
        let mut waiting = 0;
        let mut hitch = Duration::ZERO;
        loop {
            let n = game.battle.as_ref().unwrap().view.frame;
            let mut k = Keys::default();
            let t = n.saturating_sub(READY as u32);
            if t > 0 && t < 25 {
                k.mv[0] = if guest { -1. } else { 1. }
            }
            if t % 43 == 26 {
                k.primary = true
            }
            if (54..57).contains(&(t % 270)) {
                k.secondary = true
            }
            if t % 270 == 106 {
                k.skills[1] = true
            }
            if t % 270 == 245 {
                k.hero.giant = true
            }
            if full {
                let m = game.battle.as_ref().unwrap();
                if let Phase::Won(winner) = m.confirmed.phase {
                    let (_, frame) = *won.get_or_insert((winner, n));
                    k.hero.choose = if guest { 5 } else { 6 };
                    k.hero.reset = n - frame >= if guest { 46 } else { 18 };
                } else if won.is_none() && n > END {
                    k = Keys::default();
                    // A projectile user keeps firing after each reset.
                    // The defender attacks back, avoiding a time-limit draw.
                    let d = &m.view;
                    if let Phase::Live(left) = d.phase {
                        let t = LIMIT - left;
                        if guest {
                            k.secondary = t == 63;
                            k.hero.giant = t == 222;
                        } else {
                            k.hero.attack_held = true;
                            k.primary = t % 28 == 2;
                            k.secondary = t == 8;
                            k.skills[2] = t == 265;
                        }
                    }
                }
            }
            game.aim.lock = true;
            let before = Instant::now();
            let angle = if guest { 1.3 } else { 0. };
            if tick == 190 && guest {
                game.toggle_view();
                game.size = [470., 266.];
            }
            if mixed && guest && !stalled && n >= 323 {
                stalled = true;
                hitch = Duration::from_millis(570);
                std::thread::sleep(hitch);
            }
            game.play_frame(&mut scene, art(), &k, angle, 1. / hz as f32)
                .unwrap();
            if game.battle.as_ref().unwrap().waiting() {
                waiting += 1;
            }
            slowest = slowest.max(before.elapsed());
            let m = game.battle.as_ref().unwrap();
            if m.confirmed.frame >= END + 8 {
                digest.get_or_insert_with(|| m.digest_at(END).unwrap());
                if !full {
                    break;
                }
                if won.is_some() && m.confirmed.round == 1 && m.confirmed.score == [0, 0] {
                    let at = *after.get_or_insert(n);
                    if n >= at + 18 {
                        break;
                    }
                }
            }
            tick += 1;
            assert!(start.elapsed() < Duration::from_secs(if full { 120 } else { 28 }));
            let deadline = Duration::from_secs_f64(tick as f64 / hz as f64) + hitch;
            if let Some(wait) = deadline.checked_sub(start.elapsed()) {
                std::thread::sleep(wait)
            }
        }
        let m = game.battle.as_ref().unwrap();
        let route = game.room.as_ref().unwrap().route.unwrap();
        if relay {
            assert!(!route.direct);
        }
        let dmg = m
            .confirmed
            .players
            .each_ref()
            .map(|p| p.roster.hero().hp() - p.roster.a.hp);
        if full {
            assert!(
                after.is_some() && won.is_some() && matches!(m.confirmed.phase, Phase::Ready(_))
            );
            assert_eq!(
                m.confirmed.players.each_ref().map(|p| p.roster.hero()),
                [StarBoy, Bekonto]
            );
            assert_eq!(game.hero_digits(), guest);
            println!(
                "winner={} rematch Star Boy v Bekonto frame {}",
                won.unwrap().0,
                m.confirmed.frame
            );
        } else {
            assert!(dmg[0] + dmg[1] > 0. || m.confirmed.round > 1);
        }
        if mixed && !guest {
            assert!(waiting > 0, "did not exercise prediction limit");
        }
        println!("render rate {hz}Hz, waited {waiting} frames for discarded wall clock time");
        let id = digest.unwrap();
        println!("side={side} digest={id} damage={dmg:?} route={route:?} longest step={slowest:?} elapsed={:?}",start.elapsed());
        if let Some(child) = child {
            let r = child.wait_with_output().unwrap();
            let msg = String::from_utf8_lossy(&r.stdout);
            println!("{msg}");
            assert!(r.status.success());
            assert!(msg.contains(&format!("digest={id} ")));
            if full {
                assert!(msg.contains(&format!("winner={} ", won.unwrap().0)));
            }
            let until = Instant::now();
            while game.room.as_ref().unwrap().error.is_none() {
                game.update(&mut scene, art(), &Keys::default(), 0., 1. / 60.);
                assert!(until.elapsed() < Duration::from_secs(15));
                std::thread::sleep(Duration::from_millis(10));
            }
            let mut k = Keys::default();
            k.hero.online = 3;
            game.update(&mut scene, art(), &k, 0., 1. / 60.);
            assert!(game.solo.roster.picking && game.room.is_none() && game.battle.is_none());
            assert_eq!(scene.objects.len(), start_count());
        } else {
            // Keep the connection live long enough for the final peer inputs.
            std::thread::sleep(Duration::from_millis(650));
        }
    }
    fn start_count() -> usize {
        start().0.objects.len()
    }
}

#[cfg(test)]
mod menu_tests {
    use super::*;
    use crate::tests::{art, start};
    use susuki::cinematic::End;

    fn start_game() -> (Game, Scene) {
        let args = app::parse_with(DIRS, std::iter::empty(), HELP).unwrap();
        let (mut scene, mut f) = start();
        f.roster.picking = true;
        let g = Game::new(f, art(), &args, &mut scene).unwrap();
        (g, scene)
    }
    #[test]
    fn menu_actions_and_skipping_a_cinematic_never_open_a_room() {
        let (mut g, mut scene) = start_game();
        let objects = scene.objects.len();
        let mut ui = Ui::default();
        for (x, id) in [(329., 1), (472., 2), (615., 4)] {
            ui.clear([802., 452.]);
            g.ui(
                &mut ui,
                &UiInput {
                    pointer: Some([x, 431.]),
                    click: true,
                    ..Default::default()
                },
            );
            assert_eq!(g.action, id);
            assert!(g.room.is_none() && g.battle.is_none());
        }
        let k = Keys::default();
        g.update(&mut scene, art(), &k, 0., 1. / 60.);
        assert!(g.sequence().is_some() && g.has_sound());
        for _ in 0..2 {
            g.update(&mut scene, art(), &k, 0., 1. / 60.);
        }
        assert!(g.room.is_none());
        g.finish_sequence(End::Skipped, &mut scene, art());
        assert!(g.sequence().is_none() && g.solo.roster.picking);
        assert_eq!(scene.objects.len(), objects);
        g.update(
            &mut scene,
            art(),
            &Keys {
                hero: app::HeroKeys {
                    trailer: true,
                    ..Default::default()
                },
                ..Default::default()
            },
            0.,
            0.016,
        );
        assert!(g.sequence().is_some());
        g.finish_sequence(End::Completed, &mut scene, art());
        assert!(g.sequence().is_none() && g.room.is_none());
    }
    #[test]
    fn a_rotated_cursor_finds_the_hovering_opponent_at_multiple_zoom_levels() {
        let (mut g, mut scene) = start_game();
        g.room = Some(Room::new(Bekonto, 1));
        g.enter(&mut scene, art(), StarBoy).unwrap();
        let mut ui = Ui::default();
        for (angle, tilt, height, scale, size) in [
            (0., 33., 119., 1., [802., 452.]),
            (1.34, 22., 246., 1., [482., 272.]),
            (-1.51, 33., 57., 2.8, [960., 540.]),
        ] {
            let m = g.battle.as_mut().unwrap();
            let foe = &mut m.view.players[0].roster.a;
            foe.z = height;
            foe.scale = scale;
            let position = foe.p;
            g.camera.angle = angle;
            g.camera.tilt = tilt;
            g.camera.fit(&m.view, size, 1. / 60., true);
            ui.clear(size);
            ui.view.center = app::whole(g.camera.center);
            ui.view.angle = angle;
            ui.view.squash = tilt.to_radians().sin();
            ui.view.rise = tilt.to_radians().cos() * susuki::scene::SLICE_THICK;
            ui.zoom = g.camera.zoom;
            let p = ui.over(
                position,
                (height + 42. * scale) / susuki::scene::SLICE_THICK,
            );
            ui.zoom = 1.;
            g.ui(
                &mut ui,
                &UiInput {
                    pointer: Some(p),
                    moved: true,
                    ..Default::default()
                },
            );
            assert!(g.aim.lock, "miss at {p:?}");
            assert!(g.hero_digits());
            assert!(p[0] >= 0. && p[0] < size[0] && p[1] >= 0. && p[1] < size[1]);
            assert_eq!(ui.zoom, 1.);
            assert!(ui
                .quads
                .iter()
                .all(|q| q.rect.iter().all(|v| v.is_finite())));
        }
    }
}
