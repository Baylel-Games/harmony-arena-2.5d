use super::*;
use super::{camera::View, sync::Match};
use crate::net::Route;
#[cfg(not(all(feature = "playgama", target_arch = "wasm32")))]
use crate::net::{Link, Notice};
use std::sync::mpsc::TryRecvError;
mod party;
mod weather;
use party::Party;

#[derive(Default)]
pub(super) struct Cursor {
    pub heading: Option<V>,
    pub point: Option<V>,
    pub lock: bool,
}
pub(super) struct Room {
    pub hero: Hero,
    pub side: usize,
    pub siege: bool,
    pub offline: bool,
    pub invite: Option<String>,
    pub note: &'static str,
    pub error: Option<&'static str>,
    #[cfg(not(all(feature = "playgama", target_arch = "wasm32")))]
    pub link: Option<Link>,
    pub party: Option<Party>,
    pub route: Option<Route>,
    pub issued: Option<web_time::Instant>,
}
impl Room {
    fn new(hero: Hero, side: usize) -> Self {
        Self {
            hero,
            side,
            siege: false,
            offline: false,
            invite: None,
            note: if side == 0 {
                "CREATING ROOM"
            } else {
                "CONNECTING"
            },
            error: None,
            #[cfg(not(all(feature = "playgama", target_arch = "wasm32")))]
            link: None,
            party: None,
            route: None,
            issued: None,
        }
    }
    fn copy(&mut self) {
        if let Some(code) = &self.invite {
            #[cfg(windows)]
            let copied = clipboard_win::set_clipboard_string(code).is_ok();
            #[cfg(target_arch = "wasm32")]
            let copied = crate::browser::copy_invite(code);
            #[cfg(not(any(windows, target_arch = "wasm32")))]
            let copied = {
                use std::io::Write;
                std::env::var("ARENA_INVITE_PATH").ok().is_some_and(|p| {
                    std::fs::File::create_new(p)
                        .and_then(|mut file| file.write_all(code.as_bytes()))
                        .is_ok()
                })
            };
            self.note = if copied {
                if cfg!(all(feature = "playgama", target_arch = "wasm32")) {
                    "SHARE THE ROOM CODE"
                } else if cfg!(target_arch = "wasm32") {
                    "SHARE THE INVITE LINK"
                } else {
                    "CODE COPIED"
                }
            } else {
                "PRESS F7 TO COPY"
            };
        }
    }
    #[cfg(not(all(feature = "playgama", target_arch = "wasm32")))]
    fn open(&mut self, text: &str) -> Result<(), &'static str> {
        let hero = self.hero as u8;
        self.link = Some(if self.side == 0 {
            if self.siege {
                Link::host_siege(hero, false)?
            } else {
                Link::host(hero, false)?
            }
        } else {
            let link = Link::join(text, hero, false)?;
            self.siege = link.siege;
            link
        });
        Ok(())
    }
}
pub(crate) struct Game {
    pub(super) solo: Box<Field>,
    pub(super) room: Option<Room>,
    pub(super) battle: Option<Box<Match>>,
    three: Option<Box<sync::Simulation<3>>>,
    pub(super) four: Option<Box<sync::Simulation<4>>>,
    pub(super) camera: View,
    free_camera: camera::FreeCamera,
    pub(super) action: u8,
    pub(super) twin: bool,
    pub(super) tactical: bool,
    pub(super) bot_hero: Hero,
    // Optional fixed bench view. Follow play in interactive matches.
    observer: Option<(V, V)>,
    push_preview: bool,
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
    audition: hud::Audition,
    settings: settings::Settings,
    weather: weather::Cycle,
    music: bool,
}
impl Game {
    pub(crate) fn new(
        field: Field,
        assets: &Assets,
        args: &Args,
        scene: &mut Scene,
    ) -> Result<Self, String> {
        sfx::Bus::preload();
        let mirage = matches!(args.scene.as_deref(), Some("duel-mirage" | "duel-rival"));
        let snare = snare::target(args);
        let stage = args.scene.as_deref().unwrap_or_default();
        let siege = stage == "siege" || stage.starts_with("siege-");
        let twin = siege || stage == "twin-gates";
        let preview = args.bench
            && (siege
                || snare.is_some()
                || mirage
                || matches!(args.scene.as_deref(), Some("duel" | "rematch")));
        let mut game = Self {
            free_camera: Default::default(),
            camera: View {
                angle: field.angle,
                tilt: field.tilt,
                ..View::default()
            },
            solo: Box::new(field),
            room: None,
            battle: None,
            three: None,
            four: None,
            action: 0,
            twin,
            tactical: false,
            bot_hero: Colossus,
            push_preview: preview && stage == "siege-push",
            observer: match stage {
                "siege-map" if preview => Some((HOME, [6650., 3000.])),
                "siege-camp" if preview => Some((siege::at(-siege::CROSS, -380.), [655., 382.])),
                "siege-gate" if preview => Some((siege::at(-1881., -65.), [780., 455.])),
                "siege-south" if preview => Some((siege::at(942., 550.), [1780., 1020.])),
                "siege-forest" if preview => Some((siege::at(-942., -480.), [1795., 1020.])),
                "siege-wave" if preview => Some((siege::at(0., siege::ROAD - 33.), [520., 298.])),
                _ => None,
            },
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
            audition: hud::Audition::default(),
            settings: settings::Settings::new(args),
            weather: weather::Cycle::new(args),
            // Existing benchmark scenes are used for isolated FX captures.
            music: !args.bench
                || matches!(
                    stage,
                    "audio" | "music" | "siege-mix" | "siege-menu" | "siege-switch"
                ),
        };
        if args.bench && stage == "audio" {
            game.settings.open = true;
        }
        if (twin && !preview) || (args.bench && matches!(stage, "soundcheck" | "audio" | "music")) {
            game.solo.roster.picking = true;
        }
        if args.scene.as_deref() == Some("trailer") {
            game.size = [args.size.0 as f32, args.size.1 as f32];
            game.saved = Some(Box::new(std::mem::replace(scene, meadow::arena().scene)));
            game.reel = Some(Box::new(reel::Reel::new(assets, game.size)?));
        } else if preview {
            let side = usize::from(matches!(stage, "duel-rival" | "siege-rival"));
            let heroes = if siege {
                let left = Hero::from_scene(stage.strip_prefix("siege-").unwrap_or("scorch"));
                [left, Self::rival(left)]
            } else if let Some(hero) = snare {
                [Bekonto, hero]
            } else if mirage {
                [Kumbaba, Bekonto]
            } else {
                [Scorch, Colossus]
            };
            let mut r = Room::new(heroes[side], side);
            r.siege = siege;
            r.offline = siege;
            game.room = Some(r);
            game.enter(scene, assets, heroes[1 - side])
                .map_err(str::to_string)?;
            game.tactical = stage == "siege-plan";
            if game.observer.is_some() {
                game.hud = false;
                game.size = [args.size.0 as f32, args.size.1 as f32];
                game.camera.viewer = None;
            } else if game.snare {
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
        } else if args.bench {
            game.preview_lobby(stage, scene, assets)?;
        }
        Ok(game)
    }
    fn in_match(&self) -> bool {
        self.battle.is_some() || self.three.is_some() || self.four.is_some()
    }
    #[cfg(all(feature = "playgama", target_arch = "wasm32"))]
    fn play_menu(&self) -> Option<(V, V)> {
        // Use the same logical coordinates for drawing and consuming combat
        // clicks. Keep the compact button below the local player's XP toast.
        if !self.hud || self.tactical || self.preview || self.options().hero.is_none() {
            return None;
        }
        let [w, h] = self.size;
        if w > 610. {
            return Some(([40., h - 25.], [56., 17.]));
        }
        let tight = w < 490. || h < 295.;
        let gap = if tight { 6. } else { 12. };
        let card = if tight { 36. } else { 46. };
        let xp = if self.in_match() && self.twin {
            36.
        } else {
            0.
        };
        let y = gap + card + xp + 4.;
        Some(([gap + 28., y], [56., 17.]))
    }
    fn local_match(&self) -> Option<(Hero, Phase)> {
        fn hero_and_phase<const N: usize>(m: &sync::Simulation<N>) -> (Hero, Phase) {
            (m.view.players[m.local].roster.hero(), m.view.phase)
        }
        self.battle
            .as_deref()
            .map(hero_and_phase)
            .or_else(|| self.three.as_deref().map(hero_and_phase))
            .or_else(|| self.four.as_deref().map(hero_and_phase))
    }
    fn options(&self) -> settings::Context {
        let picker = self.room.is_none() && self.solo.roster.picking;
        let hero = if let Some((hero, phase)) = self.local_match() {
            matches!(phase, Phase::Ready(_) | Phase::Live(_)).then_some(hero)
        } else {
            (self.room.is_none() && !picker).then(|| self.solo.roster.hero())
        };
        settings::Context {
            hero,
            picker,
            room: self.room.is_some(),
            online: self.room.as_ref().is_some_and(|r| !r.offline),
            hosting: self.room.as_ref().is_some_and(Room::hosting_match),
        }
    }

    pub(super) fn cycle_bot(&mut self) {
        self.bot_hero = HEROES[(self.bot_hero as usize + 1) % HEROES.len()];
    }
    // Opponents for repeatable two-bot capture scenes only. Interactive
    // picks always respect the BOT badge, including numeric shortcuts.
    pub(in crate::roster) fn rival(hero: Hero) -> Hero {
        match hero {
            Scorch | Abaraku | Bekonto => Colossus,
            Kumbaba => StarBoy,
            Colossus | StarBoy | Elder => Scorch,
        }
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
        self.twin = r.siege;
        let mut m = Box::new(
            if r.siege {
                Match::on_map(assets, heroes, r.side, true)
            } else {
                Match::new(assets, heroes, r.side)
            }
            .map_err(|_| "CANNOT LOAD HEROES")?,
        );
        if r.party.is_none() {
            r.invite = None;
        }
        self.prepare(scene, assets, &mut m);
        self.battle = Some(m);
        Ok(())
    }
    fn leave(&mut self, scene: &mut Scene) {
        self.room = None;
        self.clear_battle(scene);
        self.solo.input = Keys::default();
        self.solo.combat.held = false;
        self.solo.roster.wait_click = true;
        self.solo.roster.queued = None;
        self.solo.roster.picking = true;
        self.preview = false;
        self.tactical = false;
        self.observer = None;
        self.push_preview = false;
    }
    fn poll(&mut self, scene: &mut Scene, assets: &Assets) -> Result<(), &'static str> {
        self.poll_party(scene, assets)?;
        #[cfg(not(all(feature = "playgama", target_arch = "wasm32")))]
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
                    r.issued = Some(web_time::Instant::now());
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
        if let Some(mut m) = self.three.take() {
            let result = self.group_frame(&mut m, scene, assets, k, angle, dt);
            self.three = Some(m);
            result
        } else if let Some(mut m) = self.four.take() {
            let result = self.group_frame(&mut m, scene, assets, k, angle, dt);
            self.four = Some(m);
            result
        } else if let Some(mut m) = self.battle.take() {
            self.gather(&m, k, angle);
            let result = if self.room.as_ref().is_some_and(|r| r.offline) {
                self.elapsed = (self.elapsed + dt * 60.).min(7.);
                while self.elapsed + 1e-5 >= 1. {
                    let bot = m.view.siege.as_ref().unwrap().bot(&m.view, 1);
                    m.view.step(&mut m.boards, assets, [self.input, bot]);
                    self.input = self.input.hold();
                    self.elapsed -= 1.;
                }
                Ok(())
            } else {
                self.online_frame(&mut m, assets, dt)
            };
            self.draw_match(&mut m, scene, assets, angle);
            self.battle = Some(m);
            result
        } else {
            self.lobby_keys(k);
            Ok(())
        }
    }
    fn group_frame<const N: usize>(
        &mut self,
        m: &mut sync::Simulation<N>,
        scene: &mut Scene,
        assets: &Assets,
        keys: &Keys,
        angle: f32,
        dt: f32,
    ) -> Result<(), &'static str> {
        self.gather(m, keys, angle);
        self.online_frame(m, assets, dt)?;
        self.draw_match(m, scene, assets, angle);
        Ok(())
    }
    fn gather<const N: usize>(&mut self, m: &sync::Simulation<N>, k: &Keys, angle: f32) {
        if let Some(map) = m
            .view
            .siege
            .as_ref()
            .filter(|_| matches!(m.view.phase, Phase::Ready(_) | Phase::Live(_)))
        {
            let progress = map.progress[m.local];
            let me = &m.view.players[m.local];
            let click = k
                .hero
                .click_at
                .filter(|_| self.hud && !self.tactical)
                .and_then(|p| hud::BarLayout::new(me.roster.hero(), self.size).slot(p));
            let shortcut = if k.sprint {
                [
                    false,
                    k.skills[2],
                    k.hero.giant,
                    k.skills[0],
                    k.skills[1],
                    k.secondary,
                    k.hero.dash,
                    k.hero.jump,
                ]
                .into_iter()
                .position(|v| v)
                .filter(|&slot| progress.available(slot))
            } else {
                None
            };
            if let Some(slot) = click.or(shortcut) {
                // A HUD click, including a disabled icon, consumes the mouse
                // press until release and must never leak an auto attack.
                self.settings.block_mouse |= k.hero.attack_held || k.hero.guard_held;
                let mut cmd = if progress.available(slot) {
                    Command::learn(slot)
                } else {
                    Command::default()
                };
                cmd.mv = dir(screen_to_world(k.mv, angle)).map(|d| (d * 127.).round() as i8);
                self.input.merge(cmd);
                return;
            }
        }
        // The large map is a local overlay. No camera, command or game
        // clock depends on it. Tapping an ability returns to combat.
        if self.twin && self.hud && matches!(m.view.phase, Phase::Live(_)) {
            if k.hero.practice_cover {
                self.tactical = !self.tactical;
            } else if k.primary
                || k.secondary
                || k.skills.iter().any(|&v| v)
                || k.hero.giant
                || (k.hero.harmony && m.view.players[m.local].roster.hero() == Kumbaba)
                || k.hero.dash
                || k.hero.jump
            {
                self.tactical = false;
            }
        } else {
            self.tactical = false;
        }
        let vote = std::mem::take(&mut self.vote_click);
        if matches!(m.view.phase, Phase::Won(_)) {
            let current = m.view.players[m.local].roster.hero();
            if self.input.switch_to().is_some() {
                self.input = Command::default();
            }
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
    }
    fn online_frame<const N: usize>(
        &mut self,
        m: &mut sync::Simulation<N>,
        assets: &Assets,
        dt: f32,
    ) -> Result<(), &'static str> {
        let room = self.room.as_ref().ok_or("NO ROOM")?;
        // Recover a slow client's clock gently. Never skip or invent inputs.
        let rate = m.speed();
        let before = m.view.frame;
        self.elapsed = (self.elapsed + dt * 60. * rate).min(7.);
        if m.waiting() {
            m.reconcile(assets)?;
        }
        while self.elapsed + 1e-5 >= 1. {
            if m.waiting() {
                self.elapsed = 1.;
                break;
            }
            room.input(m.submit(self.input)?)?;
            self.elapsed -= 1.;
            self.input = self.input.hold();
        }
        m.reconcile(assets)?;
        if m.waiting() && before == m.view.frame {
            m.stalled_for += dt;
        } else {
            m.stalled_for = 0.;
        }
        Ok(())
    }
    fn draw_match<const N: usize>(
        &mut self,
        m: &mut sync::Simulation<N>,
        scene: &mut Scene,
        assets: &Assets,
        angle: f32,
    ) {
        self.camera.angle = angle;
        self.free_camera
            .place_match(&mut self.camera, self.size, &m.view, m.local);
        self.camera.paint(&mut m.view, &mut m.boards, assets, scene);
        // Use the rendered simulation tick, independent of local frame rate or lobby wait.
        self.weather.apply(scene, m.view.frame as f32 / 60.);
    }
}
impl sfx::Bus {
    fn match_sound<const N: usize>(
        &mut self,
        m: &sync::Simulation<N>,
        online: bool,
        observer: Option<(V, V)>,
        angle: f32,
        sound: &mut susuki::sound::Sound,
    ) {
        let listener = if let Some((at, _)) = observer {
            sfx::Listener::Camera(at)
        } else {
            sfx::Listener::Hero(m.local, online.then_some(&m.view))
        };
        self.duel(
            if online { &m.confirmed } else { &m.view },
            listener,
            angle,
            sound,
        );
    }
}
impl Play for Game {
    #[cfg(all(feature = "playgama", target_arch = "wasm32"))]
    fn paused(&self) -> bool {
        // Freeze scene time (weather, animation and cinematics) too. A room
        // still needs to exchange ticks, even when local input is suppressed.
        crate::browser::paused() && !self.options().online
    }
    fn text_input(&mut self, key: app::TextKey<'_>) -> bool {
        self.edit_code(key)
    }
    fn has_menu(&self) -> bool {
        self.solo.hero == 0
    }
    fn has_sound(&self) -> bool {
        self.solo.hero == 0
    }
    fn sound(&mut self, _scene: &Scene, sound: &mut susuki::sound::Sound, angle: f32) {
        let preview = self.audition.pending.take();
        let playing = self.in_match() || (self.room.is_none() && !self.solo.roster.picking);
        let sample = self.settings.mix(
            sound,
            self.music,
            self.reel.is_some(),
            preview.is_some(),
            playing,
        );
        if self.reel.is_some() {
            return;
        }
        if sample {
            let hero = self.options().hero.unwrap_or(self.solo.roster.cursor);
            self.audio.audition(sound, hero, Q);
        }
        if self.settings.open && !self.options().online {
            return;
        }
        let online = !self.preview && !self.room.as_ref().is_some_and(|r| r.offline);
        if let Some(m) = &self.four {
            self.audio
                .match_sound(m, online, self.observer, angle, sound);
        } else if let Some(m) = &self.three {
            self.audio
                .match_sound(m, online, self.observer, angle, sound);
        } else if let Some(m) = &self.battle {
            self.audio
                .match_sound(m, online, self.observer, angle, sound);
        } else if self.room.is_none() {
            if !self.solo.roster.picking {
                self.audio.practice(&self.solo, sound);
            } else if let Some((hero, slot)) = preview {
                self.audio.audition(sound, hero, slot);
            }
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
        if let Some((hero, _)) = self.local_match() {
            hero == Bekonto
        } else {
            self.room.is_none() && self.solo.hero_digits()
        }
    }
    fn update(&mut self, scene: &mut Scene, assets: &Assets, k: &Keys, angle: f32, dt: f32) {
        #[cfg(all(feature = "playgama", target_arch = "wasm32"))]
        let neutral = Keys::default();
        #[cfg(all(feature = "playgama", target_arch = "wasm32"))]
        let k = if crate::browser::paused() {
            &neutral
        } else {
            k
        };
        if let Some(r) = &mut self.reel {
            r.tick(scene, assets, dt);
            return;
        }
        // Freeze local play in the menu. A network client must continue
        // sending neutral ticks and reconciling its peer at the normal rate.
        let mut keys = *k;
        if self.settings.open {
            let ctx = self.options();
            keys = Keys::default();
            if k.hero.choose != 0 && ctx.hero.is_some() {
                keys.hero.choose = k.hero.choose;
                self.settings.close();
            } else if (k.hero.online == 3 && ctx.room) || (k.hero.online == 2 && ctx.hosting) {
                keys.hero.online = k.hero.online;
                self.settings.close();
            } else if !ctx.online {
                return;
            }
        }
        if let Some(h) = self.settings.pending_hero.take() {
            keys = Keys::default();
            if self.options().hero.is_some() {
                keys.hero.choose = h as u8 + 1;
            }
        }
        if self.settings.block_mouse {
            // A slider release, Done or a portrait click isn't a basic attack.
            self.settings.block_mouse = k.hero.attack_held || k.hero.guard_held;
            keys.primary = false;
            // click_at is a fresh press, never the held menu button. The
            // skill bar may still consume it on the first frame of a match.
            keys.hero.attack_held = false;
            keys.hero.guard_held = false;
        }
        #[cfg(all(feature = "playgama", target_arch = "wasm32"))]
        if let (Some([px, py]), Some(([x, y], [w, h]))) = (keys.hero.click_at, self.play_menu()) {
            if (px - x).abs() < w * 0.5 && (y..y + h).contains(&py) {
                keys.primary = false;
                keys.hero.click_at = None;
                keys.hero.attack_held = false;
                self.settings.block_mouse = true;
            }
        }
        let k = &keys;
        #[cfg(target_arch = "wasm32")]
        self.browser_input(scene);
        #[cfg(all(feature = "playgama", target_arch = "wasm32"))]
        if self.action == 3 && self.room.is_none() {
            self.action = 0;
            self.leave(scene);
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
            if self.solo.hero == 0 && self.solo.roster.picking {
                if k.hero.harmony {
                    self.twin = !self.twin;
                    return;
                }
                if self.twin && k.hero.selector {
                    // Zero backs out to the arena tab without silently
                    // starting practice with a previously selected hero.
                    self.twin = false;
                    self.solo.roster.queued = None;
                    return;
                }
                if self.twin {
                    if k.hero.spar {
                        self.cycle_bot();
                        return;
                    }
                    if let Some(hero) = self.solo.roster.choose(k) {
                        let mut room = Room::new(hero, 0);
                        room.siege = true;
                        room.offline = true;
                        self.room = Some(room);
                        let opponent = self.bot_hero;
                        if let Err(note) = self.enter(scene, assets, opponent) {
                            self.room.as_mut().unwrap().error = Some(note);
                        }
                    }
                    return;
                }
            }
            if self.solo.hero == 0 && !self.solo.scripted {
                if self.solo.roster.picking {
                    self.free_camera = Default::default();
                }
                self.camera.angle = angle;
                self.camera.tilt = self.solo.tilt;
                self.free_camera
                    .place(&mut self.camera, self.size, &self.solo, false, 0);
                if k.hero.reset {
                    self.free_camera = Default::default();
                    self.camera.center = HOME;
                }
                self.solo.free_center = Some(self.camera.center);
                self.solo.picture_width = self.size[0];
                self.solo.picture_height = self.size[1];
            }
            self.solo.update(scene, assets, k, angle, dt);
            if !self.solo.roster.picking {
                self.weather.apply(scene, scene.time);
            }
            return;
        }
        if let Err(s) = self.play_frame(scene, assets, k, angle, dt) {
            self.failed(scene, s);
        }
    }
    fn auto(&mut self, scene: &mut Scene, assets: &Assets, angle: f32, dt: f32) {
        if let Some(r) = &mut self.reel {
            r.tick(scene, assets, dt);
            return;
        }
        if let Some(m) = self.four.as_mut().filter(|_| self.preview) {
            let frame = m.view.frame;
            let controls = std::array::from_fn(|i| {
                if let Some(map) = &m.view.siege {
                    if let Some(slot) = map.progress[i].bot_pick(m.view.players[i].roster.hero()) {
                        return Command::learn(slot);
                    }
                }
                let mut c = Command {
                    buttons: LOCK,
                    ..Default::default()
                };
                if (frame + 19 * i as u32) % 54 == 3 {
                    c.buttons |= 1 << L;
                }
                if (frame + 45 * i as u32) % 242 == 71 {
                    c.buttons |= 1 << E;
                }
                if (frame + 35 * i as u32) % 311 == 94 {
                    c.buttons |= 1 << C;
                }
                c
            });
            m.view.step(&mut m.boards, assets, controls);
            self.camera.angle = angle;
            self.camera.fit(&m.view, self.size, dt, frame == 0);
            self.camera.paint(&mut m.view, &mut m.boards, assets, scene);
            return;
        }
        if self.preview {
            let m = self.battle.as_mut().unwrap();
            let t = m.view.frame;
            if let Some(map) = &m.view.siege {
                // Match the interactive bot menu. Keep the clock and the
                // two combatants still while the soundtrack keeps playing.
                if self.solo.demo == "siege-menu" && self.settings.open {
                    return;
                }
                let mut controls = if self.push_preview {
                    // A repeatable, short capture that exercises each tower,
                    // the core burst and the end screen using real combat.
                    if matches!(m.view.phase, Phase::Won(_)) {
                        [Command::default(); 2]
                    } else {
                        [map.bot(&m.view, 0), Command::default()]
                    }
                } else {
                    std::array::from_fn(|i| map.bot(&m.view, i))
                };
                if self.solo.demo == "siege-skills" {
                    controls[0] = Command::default();
                }
                if self.solo.demo == "siege-switch"
                    && (240..240 + HEROES.len() as u32 * 180).contains(&t)
                    && (t - 240).is_multiple_of(180)
                {
                    let mut keys = Keys::default();
                    keys.hero.choose = ((t - 240) / 180 + 1) as u8;
                    controls[0] = Command::from_keys(&keys, 0., None, None, false);
                }
                m.view.step(&mut m.boards, assets, controls);
                if self.solo.demo == "siege-menu" && m.view.frame == 600 {
                    self.settings.open = true;
                }
                self.camera.angle = angle;
                if let Some((at, span)) = self.observer {
                    self.camera.viewport = self.size;
                    self.camera.center = at;
                    self.camera.zoom = (self.size[0] / span[0]).min(self.size[1] / span[1]);
                } else {
                    self.camera.fit(&m.view, self.size, dt, t == 0);
                }
                self.camera.paint(&mut m.view, &mut m.boards, assets, scene);
                return;
            }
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
            self.solo.auto(scene, assets, angle, dt);
            if self.solo.demo == "soundcheck" {
                self.solo.roster.cursor = self.audition.check(self.solo.frames);
            }
        }
    }
    fn done(&self) -> bool {
        if let Some(r) = &self.reel {
            return r.frame >= reel::FRAMES;
        }
        if matches!(self.solo.demo.as_str(), "music" | "audio") {
            return false;
        }
        if self.solo.demo == "soundcheck" {
            return self.solo.frames >= hud::Audition::check_frames();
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
        if let Some(m) = self.four.as_ref().filter(|_| self.preview) {
            let d = &m.view;
            println!(
                "4 player frame {} hp {:?} phase {:?}",
                d.frame,
                d.players.each_ref().map(|f| f.roster.a.hp),
                d.phase
            );
            return d.frame > 0;
        }
        if self.preview {
            let d = &self.battle.as_ref().unwrap().view;
            if let Some(map) = d.siege.as_ref() {
                println!("Twin Gates / {:.2}s / wave {} / {:.0} vs {:.0} core HP / {} towers standing / {} units",
                    map.time as f32/60.,map.wave,map.posts[siege::CORE].hp,
                    map.posts[siege::CORE+siege::PER_SIDE].hp,
                    map.posts.iter().filter(|p|p.alive() && !p.core()).count(),
                    map.units.iter().filter(|u|u.alive()).count());
            }
            println!(
                "duel frame {} hp {:?} phase {:?}",
                d.frame,
                d.players.each_ref().map(|f| f.roster.a.hp),
                d.phase
            );
            return d.frame > 0;
        }
        if self.solo.demo == "soundcheck" {
            let count = hud::Audition::check_frames();
            println!("Menu skill sounds / {} of {count} frames", self.solo.frames);
            if !cut && self.solo.frames < count {
                // Susuki's default benchmark ends at 3000, midway through the roster.
                println!("Partial preview. Use --frames {count} for the full selection.");
            }
            return self.solo.frames > 0;
        }
        self.room.is_some()
            || matches!(self.solo.demo.as_str(), "music" | "audio")
            || (self.twin && self.solo.roster.picking)
            || self.solo.report(cut)
    }
    fn focus(&self) -> V {
        if self.in_match() {
            self.camera.center
        } else {
            self.solo.focus()
        }
    }
    fn camera(&self) -> Option<(V, f32)> {
        if self.in_match() {
            Some((self.camera.center, self.camera.angle))
        } else {
            self.solo.camera()
        }
    }
    fn tilt(&self) -> Option<f32> {
        if self.in_match() {
            Some(self.camera.tilt)
        } else {
            self.solo.tilt()
        }
    }
    fn toggle_view(&mut self) {
        if self.settings.open {
            return;
        }
        if self.in_match() {
            self.camera.tilt = if self.twin {
                if self.camera.tilt > 37. {
                    30.
                } else {
                    43.
                }
            } else if self.camera.tilt > 28. {
                22.
            } else {
                TILT
            }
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
        let local = if let Some(m) = &self.four {
            self.camera.lights(&m.view, frame);
            m.local
        } else if let Some(m) = &self.three {
            self.camera.lights(&m.view, frame);
            m.local
        } else if let Some(m) = &self.battle {
            self.camera.lights(&m.view, frame);
            m.local
        } else {
            return self.solo.frame(frame);
        };
        if self.hud {
            frame.globals.shadow[1] = -1. - (local & 1) as f32;
        }
    }
    fn ui(&mut self, ui: &mut Ui, input: &UiInput) -> app::Ask {
        #[cfg(all(feature = "playgama", target_arch = "wasm32"))]
        let inactive = UiInput::default();
        #[cfg(all(feature = "playgama", target_arch = "wasm32"))]
        let input = {
            let ctx = self.options();
            let editing = self
                .room
                .as_ref()
                .and_then(|r| r.party.as_ref())
                .is_some_and(|p| p.edit.is_some());
            crate::browser::frame(
                self.in_match() || (!ctx.room && !ctx.picker),
                ctx.online,
                self.settings.open,
                editing,
            );
            if crate::browser::paused() {
                &inactive
            } else {
                input
            }
        };
        self.size = ui.size;
        if self.snare || self.observer.is_some() {
            return app::Ask::Nothing;
        }
        if let Some(r) = &mut self.reel {
            r.size = ui.size;
            r.graphics(ui);
            return app::Ask::Nothing;
        }
        let raw = input;
        let was_open = self.settings.open;
        let passive = UiInput {
            dt: raw.dt,
            ..Default::default()
        };
        let input = if was_open || raw.back { &passive } else { raw };
        // Apply pointer motion on the next update, before projecting actors,
        // so hit testing and rendering always use the same camera.
        let live = |phase| matches!(phase, Phase::Ready(_) | Phase::Live(_));
        let playing = self.local_match().is_some_and(|(_, phase)| live(phase))
            || (self.room.is_none() && !self.solo.roster.picking);
        self.free_camera.input = if playing && !self.preview && !self.tactical {
            *input
        } else {
            UiInput::default()
        };
        if let Some(mut m) = self.three.take() {
            self.group_ui(ui, input, &mut m);
            self.kill_feed(ui, &m);
            self.three = Some(m);
        } else if let Some(mut m) = self.four.take() {
            self.group_ui(ui, input, &mut m);
            self.kill_feed(ui, &m);
            self.four = Some(m);
        } else if self.battle.is_some() {
            self.battle_ui(ui, input);
            self.kill_feed(ui, self.battle.as_ref().unwrap());
        } else if self.room.is_some() {
            self.room_ui(ui, input)
        } else {
            if self.solo.hero == 0 && self.solo.roster.picking {
                self.solo.picture_height = ui.size[1];
                self.solo.picture_width = ui.size[0];
                self.solo.pick_map(
                    ui,
                    input,
                    Some((&mut self.twin, self.bot_hero, &mut self.audition)),
                );
            } else {
                self.solo.ui(ui, input);
            }
            if self.solo.hero == 0
                && (self.solo.roster.picking || (!self.solo.scripted && self.solo.display_keys))
            {
                self.entry_ui(ui, input);
            }
        }
        if self.has_menu() {
            let ctx = self.options();
            let clicked = ctx.picker && !was_open && self.settings.launcher(ui, input);
            #[cfg(all(feature = "playgama", target_arch = "wasm32"))]
            let clicked = clicked
                || (!was_open
                    && playing
                    && self.play_menu().is_some_and(|([x, y], size)| {
                        interface::button(ui, input, x, y, size, interface::COOL, "P  MENU")
                    }));
            if self.settings.update(raw, clicked) {
                self.input = Command::default();
                self.action = 0;
                self.solo.roster.queued = None;
                self.vote_click = false;
                self.tactical = false;
            }
            if self.settings.open {
                let input = if was_open { raw } else { &passive };
                match self.settings.panel(ui, input, ctx) {
                    settings::Action::Quit => return app::Ask::Quit,
                    settings::Action::Lobby => self.action = 2,
                    settings::Action::Leave => self.action = 3,
                    settings::Action::None => {}
                }
            }
        }
        app::Ask::Nothing
    }
    fn status(&self) -> String {
        if self.reel.is_some() {
            return "TRAILER   /   SPACE SKIP   M MUTE".into();
        }
        if let Some(p) = self.room.as_ref().and_then(|r| r.party.as_ref()) {
            if let Some(s) = p.roster {
                return format!("{}   /   P{}   /   F9 LEAVE", s.mode(), p.id + 1);
            }
            return "PRIVATE LOBBY   /   F9 BACK".into();
        }
        if self.twin && self.room.is_some() {
            "TWIN GATES   /   TWO LANES   /   F9 EXIT".into()
        } else if self.room.is_some() {
            "1V1   /   F9 LEAVE ROOM".into()
        } else {
            self.solo.status()
        }
    }
}

// Network fixtures go through the public controller, including Ctrl+key.
// A learning command deliberately has no combat button in Command::keys.
#[cfg(test)]
fn learn_input(slot: usize) -> Keys {
    let mut keys = Keys {
        sprint: true,
        ..Default::default()
    };
    match slot {
        B => keys.skills[2] = true,
        C => keys.hero.giant = true,
        Q => keys.skills[0] = true,
        E => keys.skills[1] = true,
        R => keys.secondary = true,
        SHIFT => keys.hero.dash = true,
        JUMP => keys.hero.jump = true,
        _ => panic!("invalid learning input"),
    }
    keys
}

#[cfg(test)]
mod camera_tests;
#[cfg(test)]
mod lobby_tests;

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
        play_over_network(false)
    }

    #[test]
    #[ignore = "Uses internet relay"]
    fn two_process_twin_gates() {
        play_over_network(true)
    }

    fn play_over_network(siege: bool) {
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
            let link = Link::join(s.trim(), room.hero as u8, relay).unwrap();
            assert_eq!(link.siege, siege);
            room.siege = link.siege;
            room.link = Some(link);
        } else {
            room.siege = siege;
            let link = if siege {
                Link::host_siege(room.hero as u8, relay)
            } else {
                Link::host(room.hero as u8, relay)
            }
            .unwrap();
            let Notice::Invite(code) = link.from_net.recv_timeout(Duration::from_secs(30)).unwrap()
            else {
                panic!("no room")
            };
            let mut p = Process::new(std::env::current_exe().unwrap())
                .env("ARENA_CHILD", "yes")
                .args([
                    "--exact",
                    if siege {
                        "roster::duel::session::wire_tests::two_process_twin_gates"
                    } else {
                        "roster::duel::session::wire_tests::two_process_duel"
                    },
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
        let end: u32 = if siege { 1410 } else { 564 };
        assert_eq!(game.battle.as_ref().unwrap().view.siege.is_some(), siege);
        let mut digest = None;
        let mut won = None;
        let mut after = None;
        let mut stalled = false;
        let mut waiting = 0;
        let mut hitch = Duration::ZERO;
        let mut selection = 0;
        let mut verified_swap = false;
        let mut verified_restore = false;
        let mut live_menu = false;
        let mut overlay = Ui::default();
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
                } else if !siege && won.is_none() && n > end {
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
            // Input still traverses Cursor, Command, the live link and both
            // rollback windows. The guest starts as an active opponent. For
            // the long version it then holds position so the host can siege.
            if siege && won.is_none() {
                let d = &game.battle.as_ref().unwrap().view;
                let c = if !guest || n <= end {
                    d.siege.as_ref().unwrap().bot(d, side)
                } else {
                    Command::default()
                };
                k = c.learn_slot().map_or_else(|| c.keys(), learn_input);
                k.mv = screen_to_world(k.mv, -angle);
                game.aim = Cursor {
                    heading: c.aim_from(d.players[side].position),
                    point: (c.buttons & AIM != 0)
                        .then(|| add(HOME, c.point.map(|v| v as f32 / POINT_SCALE))),
                    lock: c.buttons & LOCK != 0,
                };
            }
            if selection == 0 && n >= 181 {
                k.hero.choose = if guest { 1 } else { 6 };
                selection = 1;
            } else if selection == 1 && n >= 260 {
                // The grab victim and Kumbaba casting Flurry are both locked
                // into the sequence. Send the one-shot swap only when legal.
                let d = &game.battle.as_ref().unwrap().view;
                if d.captured(side) || d.players[side].ward.flurry_active() {
                    if n == 260 {
                        println!("side {side} waiting for grab or Flurry to end");
                    }
                } else if !game.settings.open {
                    k.hero.choose = if guest { 4 } else { 2 };
                    selection = 2;
                }
            }
            // The guest opens audio settings for half a second. Neither
            // peer should pause the clock or lose the connection.
            if guest && game.settings.open != (285..315).contains(&n) {
                overlay.clear(game.size);
                game.ui(
                    &mut overlay,
                    &UiInput {
                        back: true,
                        ..Default::default()
                    },
                );
                live_menu |= game.settings.open;
            }
            if tick == 190 && guest {
                game.toggle_view();
                game.size = [470., 266.];
            }
            if mixed && guest && !stalled && n >= 323 {
                stalled = true;
                hitch = Duration::from_millis(570);
                std::thread::sleep(hitch);
            }
            game.update(&mut scene, art(), &k, angle, 1. / hz as f32);
            assert!(
                game.battle.is_some(),
                "network error: {:?}",
                game.room.as_ref().and_then(|r| r.error)
            );
            if game.battle.as_ref().unwrap().waiting() {
                waiting += 1;
            }
            slowest = slowest.max(before.elapsed());
            let m = game.battle.as_ref().unwrap();
            let confirmed_heroes = m.confirmed.players.each_ref().map(|p| p.roster.hero());
            verified_swap |= confirmed_heroes == [StarBoy, Kumbaba];
            verified_restore |= verified_swap && confirmed_heroes == [Scorch, Colossus];
            if m.confirmed.frame >= end + 8 {
                digest.get_or_insert_with(|| m.digest_at(end).unwrap());
                if !full {
                    break;
                }
                if won.is_some()
                    && m.confirmed.round == if siege { 2 } else { 1 }
                    && m.confirmed.score == [0, 0]
                {
                    let at = *after.get_or_insert(n);
                    if n >= at + 18 {
                        break;
                    }
                }
            }
            tick += 1;
            assert!(
                start.elapsed()
                    < Duration::from_secs(match (siege, full) {
                        (true, true) => 570,
                        (true, false) => 55,
                        (false, true) => 120,
                        _ => 28,
                    })
            );
            let deadline = Duration::from_secs_f64(tick as f64 / hz as f64) + hitch;
            if let Some(wait) = deadline.checked_sub(start.elapsed()) {
                std::thread::sleep(wait)
            }
        }
        let m = game.battle.as_ref().unwrap();
        assert!(
            verified_swap && verified_restore,
            "side {side} swap {verified_swap} restore {verified_restore} final {:?}",
            m.confirmed.players.each_ref().map(|f| f.roster.hero())
        );
        assert!(live_menu || !guest);
        println!("live roster switched, restored and confirmed by side {side}");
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
        } else if siege {
            let map = m.confirmed.siege.as_ref().unwrap();
            println!(
                "wave {} CS {:?} XP {:?} skills {:?}",
                map.wave,
                map.kills,
                map.progress.map(|p| p.xp),
                map.progress.map(|p| p.learned)
            );
            assert!(map.progress.iter().all(|p| p.learned != 0));
            assert!(map.wave >= 2 && map.kills[0] + map.kills[1] > 0);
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
    fn hovering_skills_is_quiet_and_clicking_never_selects_a_card() {
        let (mut game, mut scene) = start_game();
        let mut ui = Ui::default();
        for [w, h, row] in [
            [320., 180., 138.],
            [368., 206., 161.],
            [426., 240., 187.],
            [504., 284., 217.],
            [480., 350., 252.],
            [414., 736., 352.],
            [586., 320., 241.],
            [800., 450., 333.],
            [1920., 1080., 674.],
        ] {
            for twin in [false, true] {
                game.twin = twin;
                let mut heard = 0;
                for hero in HEROES {
                    game.solo.roster.cursor = hero;
                    let count = if hero == Kumbaba { 9 } else { 8 };
                    for i in 0..count {
                        let x = (w * 0.5_f32).floor()
                            + (w / 10.).min(60.).floor() * (i as f32 - (count - 1) as f32 * 0.5);
                        let mut pointer = UiInput {
                            pointer: Some([x, row]),
                            moved: true,
                            dt: 0.23,
                            ..Default::default()
                        };
                        ui.clear([w, h]);
                        game.ui(&mut ui, &pointer);
                        assert!(game.audition.pending.is_none());
                        pointer.click = true;
                        pointer.dt = 1. / 120.;
                        ui.clear([w, h]);
                        game.ui(&mut ui, &pointer);
                        assert_eq!(
                            game.audition.pending.take(),
                            Some((hero, i)),
                            "{w} x {h} button {x},{row}"
                        );
                        heard += 1;
                        // Repeated clicks within a few milliseconds cannot stack voices.
                        ui.clear([w, h]);
                        game.ui(&mut ui, &pointer);
                        assert!(game.audition.pending.is_none());
                        assert!(game.solo.roster.queued.is_none());
                        game.update(&mut scene, art(), &Keys::default(), 0., 1. / 60.);
                        assert!(game.room.is_none() && game.solo.roster.picking);
                        assert_eq!(game.twin, twin);
                    }
                }
                assert_eq!(heard, HEROES.len() * 8 + 1);
            }
        }
    }

    #[test]
    fn zero_from_twin_gates_chooses_the_arena_tab_without_starting_practice() {
        let (mut game, mut scene) = start_game();
        game.twin = true;
        let mut k = Keys::default();
        k.hero.selector = true;
        game.update(&mut scene, art(), &k, 0., 1. / 60.);
        assert!(!game.twin && game.solo.roster.picking && game.room.is_none());
    }

    #[test]
    fn soundcheck_walks_the_entire_menu_once() {
        let mut preview = hud::Audition::default();
        let mut seen = [[false; 9]; HEROES.len()];
        for frame in 1..=hud::Audition::check_frames() {
            let hero = preview.check(frame);
            if let Some((h, slot)) = preview.pending.take() {
                assert_eq!(h, hero);
                assert!(!seen[h as usize][slot]);
                seen[h as usize][slot] = true;
            }
        }
        for hero in HEROES {
            assert!(seen[hero as usize][..8].iter().all(|&x| x));
            assert_eq!(seen[hero as usize][8], hero == Kumbaba);
        }
    }

    #[test]
    fn offline_opponent_can_be_selected_before_choosing_the_player() {
        let (mut g, mut scene) = start_game();
        let mut ui = Ui::default();
        g.twin = true;
        g.solo.roster.cursor = Scorch;
        let mut k = Keys::default();
        k.hero.spar = true;
        for rival in [Bekonto, StarBoy, Elder, Kumbaba, Scorch, Abaraku, Colossus] {
            g.update(&mut scene, art(), &k, 0., 1. / 60.);
            assert_eq!(g.bot_hero, rival);
            assert!(g.room.is_none());
        }
        // The narrow and wide layouts keep the same routing.
        for (size, pointer) in [([800., 450.], [257., 432.]), ([416., 234.], [157., 220.])] {
            ui.clear(size);
            g.ui(
                &mut ui,
                &UiInput {
                    pointer: Some(pointer),
                    click: true,
                    moved: true,
                    ..Default::default()
                },
            );
        }
        assert_eq!(g.bot_hero, StarBoy);
        let mut select = Keys::default();
        select.hero.number = 1;
        g.update(&mut scene, art(), &select, 0., 1. / 60.);
        assert_eq!(
            g.battle
                .as_ref()
                .unwrap()
                .view
                .players
                .each_ref()
                .map(|p| p.roster.hero()),
            [Kumbaba, StarBoy]
        );
        assert!(g
            .room
            .as_ref()
            .is_some_and(|r| r.offline && r.link.is_none()));
    }

    #[test]
    fn audio_menu_pauses_bot_play_and_a_held_portrait_click_never_shoots() {
        let (mut game, mut scene) = start_game();
        game.twin = true;
        let mut keys = Keys::default();
        keys.hero.number = 1;
        game.update(&mut scene, art(), &keys, 0., 1. / 60.);
        for _ in 0..READY + 12 {
            game.update(&mut scene, art(), &Keys::default(), 0., 1. / 60.);
        }
        let mut ui = Ui::default();
        ui.clear([800., 450.]);
        let back = UiInput {
            back: true,
            ..Default::default()
        };
        game.ui(&mut ui, &back);
        assert!(game.settings.open);
        assert_eq!(game.options().hero, Some(Kumbaba));
        let frozen = game.battle.as_ref().unwrap().view.signature();
        keys.hero.attack_held = true;
        keys.primary = true;
        keys.skills[0] = true;
        for _ in 0..65 {
            game.update(&mut scene, art(), &keys, 0., 1. / 60.);
            ui.clear([800., 450.]);
            game.ui(
                &mut ui,
                &UiInput {
                    right: true,
                    held: true,
                    ..Default::default()
                },
            );
            assert_eq!(frozen, game.battle.as_ref().unwrap().view.signature());
        }
        // Bekonto is the fifth portrait. Include a mouse-down between
        // render ticks and wait before releasing it.
        let [x, y, w, h] = ui
            .quads
            .iter()
            .rev()
            .find(|q| q.uv[0] == Bekonto as usize as f32 * 144. && q.uv[2..] == [40., 40.])
            .unwrap()
            .rect;
        ui.clear([800., 450.]);
        game.ui(
            &mut ui,
            &UiInput {
                pointer: Some([x + w * 0.5, y + h * 0.5]),
                held: true,
                click: true,
                ..Default::default()
            },
        );
        assert!(!game.settings.open);
        assert_eq!(game.settings.pending_hero, Some(Bekonto));
        keys.skills = [false; 3];
        for _ in 0..32 {
            game.update(&mut scene, art(), &keys, 0., 1. / 60.);
            assert!(game.hero_digits());
            let player = &game.battle.as_ref().unwrap().view.players[0];
            assert_eq!(player.roster.hero(), Bekonto);
            assert_eq!(player.action_counts(), [0; 8]);
        }
        game.update(&mut scene, art(), &Keys::default(), 0., 1. / 60.);
        assert!(!game.settings.block_mouse);
        game.ui(&mut ui, &back);
        let mut switch = Keys::default();
        switch.hero.choose = 6;
        game.update(&mut scene, art(), &switch, 0., 1. / 60.);
        assert_eq!(game.options().hero, Some(StarBoy));
        assert!(!game.settings.open);
        assert!(!game.hero_digits());
    }

    #[test]
    fn audio_button_and_escape_do_not_select_a_hero_or_exit_the_game() {
        let (mut game, mut scene) = start_game();
        let mut ui = Ui::default();
        assert!(game.has_menu());
        for size in [
            [320., 180.],
            [410., 720.],
            [480., 345.],
            [802., 452.],
            [1920., 1080.],
        ] {
            let cursor = game.solo.roster.cursor;
            ui.clear(size);
            let click = UiInput {
                click: true,
                pointer: Some([size[0] - 37., if size[0] < 510. { 12. } else { 22. }]),
                ..Default::default()
            };
            assert!(game.ui(&mut ui, &click) == app::Ask::Nothing);
            assert!(game.settings.open);
            let mut k = Keys::default();
            k.hero.number = 3;
            k.hero.online = 1;
            k.hero.trailer = true;
            game.update(&mut scene, art(), &k, 0., 1. / 60.);
            assert!(game.room.is_none() && game.reel.is_none() && game.solo.roster.picking);
            ui.clear(size);
            game.ui(
                &mut ui,
                &UiInput {
                    left: true,
                    ..Default::default()
                },
            );
            assert_eq!(game.solo.roster.cursor, cursor);
            assert!(
                game.ui(
                    &mut ui,
                    &UiInput {
                        back: true,
                        ..Default::default()
                    }
                ) == app::Ask::Nothing
            );
            assert!(!game.settings.open);
            game.update(&mut scene, art(), &Keys::default(), 0., 1. / 60.);
            assert!(game.solo.roster.picking);
        }
    }

    #[test]
    fn opening_the_tactical_map_preserves_live_play_and_ability_inputs() {
        let (mut game, mut scene) = start_game();
        game.twin = true;
        let mut keys = Keys::default();
        keys.hero.number = 1;
        game.update(&mut scene, art(), &keys, 0., 1. / 60.);
        for _ in 0..READY + 4 {
            game.update(&mut scene, art(), &Keys::default(), 0., 1. / 60.);
        }
        let mut ui = Ui::default();
        let mut reference = game.battle.as_ref().unwrap().view.clone();
        assert_eq!(reference.players[1].roster.hero(), Colossus);
        let (_, mut boards) = Duel::new(art(), [Kumbaba, Colossus]).unwrap();
        for n in 0..72 {
            let mut k = Keys {
                mv: [0., -1.],
                primary: n == 63,
                ..Default::default()
            };
            k.hero.practice_cover = matches!(n, 0 | 35 | 51);
            let ai = reference.siege.as_ref().unwrap().bot(&reference, 1);
            let cmd = Command::from_keys(&k, 0., None, None, false);
            reference.step(&mut boards, art(), [cmd, ai]);
            game.update(&mut scene, art(), &k, 0., 1. / 60.);
            assert_eq!(game.tactical, matches!(n,0..=34|51..=62));
            assert_eq!(
                game.battle.as_ref().unwrap().view.signature(),
                reference.signature(),
                "tick {n}"
            );
            if n == 12 {
                for size in [[320., 180.], [512., 288.], [802., 452.], [1280., 720.]] {
                    ui.clear(size);
                    game.ui(&mut ui, &UiInput::default());
                }
            }
        }
    }

    #[test]
    fn tab_or_click_selects_local_twin_gates_and_leaving_restores_practice() {
        let (mut g, mut scene) = start_game();
        let objects = scene.objects.len();
        let mut ui = Ui::default();
        assert!(!g.twin);
        let mut tab = Keys::default();
        tab.hero.harmony = true;
        g.update(&mut scene, art(), &tab, 0., 1. / 60.);
        assert!(g.twin && g.room.is_none());
        for (x, wanted) in [(306., false), (490., true)] {
            ui.clear([802., 452.]);
            g.ui(
                &mut ui,
                &UiInput {
                    pointer: Some([x, 82.]),
                    click: true,
                    moved: true,
                    ..Default::default()
                },
            );
            assert_eq!(g.twin, wanted);
        }
        let mut choose = Keys::default();
        choose.hero.number = 5;
        g.update(&mut scene, art(), &choose, 0., 1. / 60.);
        let r = g.room.as_ref().unwrap();
        assert!(r.offline && r.link.is_none() && r.siege);
        assert!(g.hero_digits());
        assert_eq!(
            g.battle.as_ref().unwrap().view.players[0].roster.hero(),
            Bekonto
        );
        let mut travel = Keys {
            mv: [0., -1.],
            ..Default::default()
        };
        for _ in 0..READY + 64 {
            g.update(&mut scene, art(), &travel, 0., 1. / 60.);
        }
        let d = &g.battle.as_ref().unwrap().view;
        assert!(d.players[0].position[1] < HOME[1] - 45.);
        assert!(d.players[1].position[1] < HOME[1] - 45.);
        assert_eq!(d.siege.as_ref().unwrap().wave, 1);
        travel.hero.online = 3;
        g.update(&mut scene, art(), &travel, 0., 1. / 60.);
        assert!(g.twin && g.room.is_none() && g.battle.is_none() && g.solo.roster.picking);
        assert_eq!(scene.objects.len(), objects);
        // A click on a portrait enters the selected map, not a second menu.
        ui.clear([802., 452.]);
        g.ui(
            &mut ui,
            &UiInput {
                pointer: Some([82., 203.]),
                click: true,
                moved: true,
                ..Default::default()
            },
        );
        g.update(&mut scene, art(), &Keys::default(), 0., 1. / 60.);
        assert_eq!(
            g.battle.as_ref().unwrap().view.players[0].roster.hero(),
            Kumbaba
        );
        g.update(&mut scene, art(), &travel, 0., 1. / 60.);
        g.update(&mut scene, art(), &tab, 0., 1. / 60.);
        assert!(!g.twin);
        g.update(&mut scene, art(), &choose, 0., 1. / 60.);
        assert!(g.room.is_none() && g.battle.is_none() && !g.solo.roster.picking);
        assert_eq!(g.solo.roster.hero(), Bekonto);
        assert_eq!(g.solo.roster.a.foes.len(), 2);
    }

    #[test]
    fn skill_icons_and_control_shortcuts_buy_one_point_and_never_cast_on_purchase() {
        for (h, size, point) in [
            (Scorch, [800., 450.], [375., 404.]),
            (Kumbaba, [480., 270.], [200., 238.]),
        ] {
            let (mut g, mut scene) = start_game();
            let mut r = Room::new(h, 0);
            r.siege = true;
            r.offline = true;
            g.room = Some(r);
            g.enter(&mut scene, art(), Colossus).unwrap();
            g.battle.as_mut().unwrap().view.phase = Phase::Live(LIMIT);
            g.size = size;
            assert_eq!(hud::BarLayout::new(h, size).slot(point), Some(Q));
            let mut click = Keys {
                primary: true,
                ..Default::default()
            };
            click.hero.attack_held = true;
            click.hero.click_at = Some(point);
            for _ in 0..15 {
                g.update(&mut scene, art(), &click, 0., 1. / 60.);
                click.primary = false;
                click.hero.click_at = None;
            }
            let d = &mut g.battle.as_mut().unwrap().view;
            assert_eq!(d.players[0].action_counts(), [0; 8]);
            let p = &mut d.siege.as_mut().unwrap().progress[0];
            assert!(p.has(Q));
            assert_eq!(p.points(), 0);
            p.gain(15, 400);
            let request = Keys {
                secondary: true,
                sprint: true,
                ..Default::default()
            };
            g.update(&mut scene, art(), &request, 0., 1. / 60.);
            let d = &g.battle.as_ref().unwrap().view;
            assert!(d.siege.as_ref().unwrap().progress[0].has(R));
            assert_eq!(d.players[0].action_counts(), [0; 8]);
        }
    }

    #[test]
    fn rematch_centers_every_portrait_and_labels_the_clickable_elder_with_seven() {
        let (mut g, mut scene) = start_game();
        g.room = Some(Room::new(Scorch, 0));
        g.enter(&mut scene, art(), Colossus).unwrap();
        g.battle.as_mut().unwrap().view.phase = Phase::Won(0);
        let mut ui = Ui::default();
        let mut digit = Ui::default();
        digit.text(0., 0., 1., [255; 4], "7");
        for size in [[320., 180.], [440., 270.], [800., 450.]] {
            g.rematch = None;
            ui.clear(size);
            g.ui(&mut ui, &UiInput::default());
            let [panel, _, width, _] = ui
                .quads
                .iter()
                .rev()
                .find(|q| q.colour == interface::INK && q.rect[3] > 120.)
                .unwrap()
                .rect;
            let cards = HEROES.map(|hero| {
                ui.quads
                    .iter()
                    .rev()
                    .find(|q| q.uv[0] == hero as usize as f32 * 144. && q.uv[2..] == [40., 40.])
                    .unwrap()
                    .rect
            });
            let [x, y, w, h] = cards[Elder as usize];
            let left = cards[0][0] - panel;
            let right = panel + width - x - w;
            assert!(left > 0. && right > 0. && (right - left).abs() <= 1.);
            assert!(cards
                .windows(2)
                .all(|pair| pair[0][0] + pair[0][2] < pair[1][0]));
            let labels: Vec<_> = ui
                .quads
                .iter()
                .filter(|q| (x..x + w).contains(&q.rect[0]) && q.rect[1] == y + h + 4.)
                .map(|q| q.uv)
                .collect();
            assert_eq!(labels, [digit.quads[0].uv]);
            ui.clear(size);
            g.ui(
                &mut ui,
                &UiInput {
                    pointer: Some([x + w * 0.5, y + h * 0.5]),
                    click: true,
                    ..Default::default()
                },
            );
            assert_eq!(g.rematch, Some(Elder));
        }
    }

    #[test]
    fn held_branch_wall_fires_nine_spears_in_the_same_time_at_different_frame_rates() {
        for fps in [30, 60, 120] {
            let (mut g, mut scene) = start_game();
            let mut room = Room::new(Elder, 0);
            room.siege = true;
            room.offline = true;
            g.room = Some(room);
            g.enter(&mut scene, art(), Colossus).unwrap();
            let d = &mut g.battle.as_mut().unwrap().view;
            d.phase = Phase::Live(LIMIT);
            assert!(d.siege.as_mut().unwrap().progress[0].learn(B));
            let mut k = Keys::default();
            k.skills[2] = true;
            let dt = 1. / fps as f32;
            for _ in 0..fps * 3 / 2 {
                g.update(&mut scene, art(), &k, 0., dt);
                k.skills[2] = false;
            }
            let r = &g.battle.as_ref().unwrap().view.players[0].roster;
            assert_eq!(r.grove.branches(), 9);
            assert_eq!(r.grove.spears, 0);
            // Hold the real RMB action. At 30 Hz the second local step uses
            // Command::hold(), at 120 Hz two samples merge before each step.
            k.skills[2] = true;
            k.hero.guard_held = true;
            for _ in 0..fps * 51 / 10 {
                g.update(&mut scene, art(), &k, 0., dt);
                k.skills[2] = false;
            }
            let d = &g.battle.as_ref().unwrap().view;
            let r = &d.players[0].roster;
            assert_eq!(d.frame, 90 + 306);
            assert_eq!(r.grove.spears, 9, "{fps} FPS");
            assert_eq!(r.grove.branches(), 0);
            assert_eq!(r.a.uses[Q], 0);
            assert_eq!(r.a.uses[B], 1);
        }
    }

    #[test]
    fn learning_little_treant_needs_a_fresh_press_to_summon() {
        let (mut g, mut scene) = start_game();
        let mut room = Room::new(Elder, 0);
        room.siege = true;
        room.offline = true;
        g.room = Some(room);
        g.enter(&mut scene, art(), Colossus).unwrap();
        g.battle.as_mut().unwrap().view.phase = Phase::Live(LIMIT);
        let mut k = Keys {
            sprint: true,
            ..Default::default()
        };
        k.skills[0] = true;
        for t in 0..36 {
            g.update(&mut scene, art(), &k, 0., 1. / 60.);
            k.skills[0] = false;
            if t == 2 {
                k.sprint = false;
            }
        }
        let d = &g.battle.as_ref().unwrap().view;
        assert!(d.siege.as_ref().unwrap().progress[0].has(Q));
        assert_eq!(d.players[0].action_counts()[Q], 0);
        g.update(&mut scene, art(), &Keys::default(), 0., 1. / 60.);
        k.skills[0] = true;
        for _ in 0..49 {
            g.update(&mut scene, art(), &k, 0., 1. / 60.);
            k.skills[0] = false;
        }
        let d = &g.battle.as_ref().unwrap().view;
        assert_eq!(d.players[0].roster.grove.spears, 0);
        assert!(d.players[0].roster.grove.pet(elder::SAPLING).is_some());
        assert!(d.players[0].roster.a.cd[Q] > 9.);
    }

    #[test]
    fn hovering_the_tower_roof_yields_a_world_target_at_any_rotation() {
        for team in 0..2 {
            let (mut g, mut scene) = start_game();
            let mut r = Room::new(Scorch, team);
            r.siege = true;
            g.room = Some(r);
            g.enter(&mut scene, art(), Kumbaba).unwrap();
            let mut ui = Ui::default();
            for (angle, tilt, size) in [
                (0., 40f32, [802., 452.]),
                (1.42, 32., [560., 315.]),
                (-0.88, 52., [1350., 760.]),
            ] {
                let m = g.battle.as_mut().unwrap();
                let id = siege::PER_SIDE * (1 - team);
                let tower = m.view.siege.as_ref().unwrap().posts[id].p;
                let start = add(tower, [siege::sign(team) * 134., 12.]);
                let mut spawn = [siege::base(0), siege::base(1)];
                spawn[team] = start;
                m.view.stage(spawn);
                m.view.phase = Phase::Live(LIMIT);
                g.camera.angle = angle;
                g.camera.tilt = tilt;
                g.camera.fit(&m.view, size, 1. / 60., true);
                ui.clear(size);
                ui.view.center = app::whole(g.camera.center);
                ui.view.angle = angle;
                ui.view.squash = tilt.to_radians().sin();
                ui.view.rise = tilt.to_radians().cos() * susuki::scene::SLICE_THICK;
                ui.zoom = g.camera.zoom;
                let screen = ui.over(tower, 95. / susuki::scene::SLICE_THICK);
                ui.zoom = 1.;
                g.ui(
                    &mut ui,
                    &UiInput {
                        pointer: Some(screen),
                        click: true,
                        moved: true,
                        ..Default::default()
                    },
                );
                assert!(!g.aim.lock);
                assert_eq!(g.aim.point, Some(tower));
                let mut commands = [Command::default(); 2];
                commands[team] = Command::from_keys(
                    &Keys::default(),
                    angle,
                    g.aim.heading,
                    g.aim.point,
                    g.aim.lock,
                );
                let m = g.battle.as_mut().unwrap();
                m.view.step(&mut m.boards, art(), commands);
                assert_eq!(
                    m.view.siege.as_ref().unwrap().selected[team],
                    Some(siege::Target::Post(id))
                );
            }
        }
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
