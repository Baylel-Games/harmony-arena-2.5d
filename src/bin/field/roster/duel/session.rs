use super::*;
use super::{camera::View, sync::Match};
use crate::net::{Link, Notice, Route};
use std::sync::mpsc::TryRecvError;
mod casting;
mod party;
#[cfg(target_arch = "wasm32")]
mod web_menu;
mod weather;
mod scores;
use party::Party;

pub(super) const BOTS_3V3: u8 = 6;
pub(super) const BOTS_2V2: u8 = 7;

#[derive(Default)]
pub(super) struct Cursor {
    // Before hero and lane hover assistance. Ground casts use the displayed cursor.
    pub ground: Option<V>,
    pub over_self: bool,
    pub heading: Option<V>,
    pub point: Option<V>,
    pub lock: bool,
}

fn dive_target(
    ui: &Ui,
    p: V,
    bodies: &[Body],
    local: usize,
    siege: bool,
    prior: Option<usize>,
) -> Option<V> {
    bodies
        .iter()
        .enumerate()
        .filter_map(|(id, b)| {
            let slot = enemy_slot(local, id, siege)?;
            if !b.alive || b.hidden {
                return None;
            }
            let chest = ui.over(b.p, (b.z + 42. * b.scale) / susuki::scene::SLICE_THICK);
            let (margin, score) = combat::pointer_hit(p, chest, ui.zoom, prior == Some(slot))?;
            Some((margin, score, b.p))
        })
        .min_by(|a, b| a.0.cmp(&b.0).then_with(|| a.1.total_cmp(&b.1)))
        .map(|(_, _, feet)| feet)
}

pub(super) enum StartChoice {
    Map,
    Practice,
}
pub(super) struct Room {
    pub hero: Hero,
    pub side: usize,
    pub siege: bool,
    pub offline: bool,
    pub await_start: bool,
    pub wind_trial: bool,
    pub start_choice: Option<StartChoice>,
    pub invite: Option<String>,
    pub note: &'static str,
    pub error: Option<&'static str>,
    pub link: Option<Link>,
    pub party: Option<Party>,
    pub quick_humans: Option<u8>,
    #[cfg(target_arch = "wasm32")]
    pub quick_started: bool,
    #[cfg(target_arch = "wasm32")]
    pub quick_done: bool,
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
            await_start: false,
            wind_trial: false,
            start_choice: None,
            invite: None,
            note: if side == 0 {
                "CREATING ROOM"
            } else {
                "CONNECTING"
            },
            error: None,
            link: None,
            party: None,
            quick_humans: None,
            #[cfg(target_arch = "wasm32")]
            quick_started: false,
            #[cfg(target_arch = "wasm32")]
            quick_done: false,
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
                if cfg!(target_arch = "wasm32") {
                    "SHARE THE INVITE LINK"
                } else {
                    "CODE COPIED"
                }
            } else {
                "PRESS F7 TO COPY"
            };
        }
    }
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
    #[cfg(target_arch = "wasm32")]
    menu_visible: Option<bool>,
    boran_trial: Option<crate::boran::Trial>,
    pub(super) solo: Box<Field>,
    pub(super) room: Option<Room>,
    pub(super) battle: Option<Box<Match>>,
    three: Option<Box<sync::Simulation<3>>>,
    pub(super) four: Option<Box<sync::Simulation<4>>>,
    pub(super) six: Option<Box<sync::Simulation<6>>>,
    pub(super) camera: View,
    free_camera: camera::FreeCamera,
    pub(super) action: u8,
    pub(super) twin: bool,
    pub(super) tactical: bool,
    scores: scores::Scoreboard,
    bot_hero: Hero,
    arena_opponent: Option<Hero>,
    arena_bots: [siege::bot::ArenaBot; 2],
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
    twin_pick: hud::TwinPick,
    pub(super) settings: settings::Settings,
    casting: casting::Casting,
    weather: weather::Cycle,
    music: bool,
}
impl Game {
    // Named playtests open practice or a paused matchup. Normal builds retain
    // the picker and explicit scenes / benchmark runs always win.
    #[cfg(not(target_arch = "wasm32"))]
    fn launch_stage<'a>(args: &'a Args, path: Option<&std::path::Path>) -> &'a str {
        if let Some(stage) = args.scene.as_deref() {
            return stage;
        }
        if args.bench || args.script {
            return "";
        }
        let Some(stem) = path.and_then(std::path::Path::file_stem) else {
            return "";
        };
        for (name, stage) in [
            ("AFOR-Boran", "boran-bot"),
            ("AFOR-StarBoy", "starboy"),
            ("AFOR-Colossus", "colossus-bot"),
            ("AFOR-Saya", "saya-bot"),
            ("AFOR-Saya-V2", "saya-bot"),
        ] {
            if stem.eq_ignore_ascii_case(name) {
                return stage;
            }
        }
        ""
    }

    pub(super) fn bot_scene(stage: &str) -> bool {
        matches!(
            stage,
            "colossus-bot"
                | "saya-bot"
                | "saya-gates"
                | "varek-bot"
                | "varek-gates"
                | "ghoul-bot"
                | "ghoul-gates"
                | "boran-bot"
                | "boran-gates"
                | "boran-grab"
                | "boran-rampage"
                | "boran-brace"
                | "liora-bot"
                | "liora-gates"
        )
    }

    pub(crate) fn new(
        field: Field,
        assets: &Assets,
        args: &Args,
        scene: &mut Scene,
    ) -> Result<Self, String> {
        sfx::Bus::preload();
        let mirage = matches!(args.scene.as_deref(), Some("duel-mirage" | "duel-rival"));
        let snare = snare::target(args);
        #[cfg(not(target_arch = "wasm32"))]
        let stage = Self::launch_stage(args, std::env::current_exe().ok().as_deref());
        #[cfg(target_arch = "wasm32")]
        let stage = args.scene.as_deref().unwrap_or_default();
        let siege = stage == "siege" || stage.starts_with("siege-");
        let twin = siege
            || matches!(
                stage,
                "twin-gates" | "saya-gates" | "varek-gates" | "ghoul-gates" | "boran-gates" | "liora-gates"
            );
        let team_hero = match stage {
            "siege-3v3" => Some(Scorch),
            "siege-3v3-ghoul" => Some(Ghoul),
            "siege-3v3-boran" => Some(Boran),
            "siege-3v3-liora" => Some(WindDancer),
            _ => None,
        };
        let preview = ((Self::bot_scene(stage) || team_hero.is_some())
            && (args.bench || args.script))
            || (args.bench
                && (siege || snare.is_some() || mirage || matches!(stage, "duel" | "rematch")));
        let mut game = Self {
            boran_trial: assets.def("boran-idle").map(|_| Default::default()),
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
            six: None,
            #[cfg(target_arch = "wasm32")]
            menu_visible: None,
            action: 0,
            twin,
            tactical: false,
            scores: Default::default(),
            bot_hero: Colossus,
            arena_opponent: None,
            arena_bots: Default::default(),
            push_preview: preview && stage == "siege-push",
            observer: match stage {
                "siege-map" if preview => Some((HOME, add(mul(siege::HALF, 2.), [675., 750.]))),
                "siege-middle" if preview => Some((HOME, [6870., 3200.])),
                "siege-base" if preview => {
                    Some((siege::at(-siege::SPAWN + 306., -42.), [1224., 695.]))
                }
                "siege-camp" if preview => {
                    Some((siege::at(-siege::CROSS, -siege::CAMP_Y - 42.), [655., 382.]))
                }
                "siege-outer-camp" if preview => {
                    let [x, y] = siege::OUTER_CAMP;
                    Some((siege::at(-x, -y - 42.), [655., 382.]))
                }
                "siege-gate" if preview => Some((siege::at(-siege::OLD_GATE, -65.), [995., 565.])),
                "siege-south" if preview => Some((siege::at(siege::CROSS, 975.), [2670., 1530.])),
                "siege-forest" if preview => {
                    Some((siege::at(-siege::CROSS, -870.), [2690., 1530.]))
                }
                "siege-wave" if preview => Some((siege::at(0., siege::ROAD - 33.), [520., 298.])),
                "siege-reinforcements" if preview => {
                    Some((siege::at(-215., siege::ROAD - 22.), [435., 250.]))
                }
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
            twin_pick: Default::default(),
            settings: settings::Settings::new(args),
            casting: Default::default(),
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
        if game.solo.roster.picking && matches!(stage, "" | "roster") {
            game.solo.roster.cursor = Varek;
        }
        if let Some(hero) = team_hero {
            game.enter_team_bots(scene, assets, hero, BOTS_3V3)
                .map_err(str::to_string)?;
        } else if Self::bot_scene(stage) {
            let hero = Hero::from_scene(stage);
            let arena_rival = if hero == Colossus { Saya } else { Colossus };
            game.arena_opponent = Some(arena_rival);
            game.bot_hero = Scorch;
            let rival = if twin { game.bot_hero } else { arena_rival };
            game.solo.roster.picking = false;
            game.solo.demo = stage.into();
            game.solo.roster.cursor = hero;
            game.enter_offline(scene, assets, hero, rival)
                .map_err(str::to_string)?;
            // A direct launch skips the picker. Let the player take their time
            // before starting the clock, even if the window opens in front.
            game.room.as_mut().unwrap().await_start = !preview;
            if preview && stage == "boran-brace" {
                let view = &mut game.battle.as_mut().unwrap().view;
                view.stage([add(HOME, [-387., -75.]), add(HOME, [312., 38.])]);
                view.phase = Phase::Live(LIMIT);
            } else if preview && stage == "boran-rampage" {
                let view = &mut game.battle.as_mut().unwrap().view;
                view.stage([add(HOME, [-318., 81.]), add(HOME, [38., -9.])]);
                view.phase = Phase::Live(LIMIT);
            } else if preview && stage == "boran-grab" {
                let view = &mut game.battle.as_mut().unwrap().view;
                view.stage([add(HOME, [-143., 94.]), add(HOME, [143., -94.])]);
                view.phase = Phase::Live(LIMIT);
            }
        } else if stage == "starboy" && args.scene.is_none() {
            game.solo.select(scene, assets, StarBoy, true);
        } else if stage == "wind-duel" {
            let mut room = Room::new(WindDancer, 0);
            room.wind_trial = true;
            room.offline = true;
            game.room = Some(room);
            game.enter(scene, assets, StarBoy).map_err(str::to_string)?;
            let m = game.battle.as_mut().unwrap();
            m.confirmed.phase = Phase::Live(LIMIT);
            m.view.phase = m.confirmed.phase;
        } else if args.scene.as_deref() == Some("trailer") {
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
            if stage == "siege-reinforcements" {
                // Preview the real seven-unit formation on the southern road.
                let map = game.battle.as_mut().unwrap().view.siege.as_mut().unwrap();
                for tower in &mut map.posts[siege::PER_SIDE + 3..siege::PER_SIDE + siege::CORE] {
                    tower.hp = 0.;
                }
            }
            if stage == "siege-fountain" {
                let d = &mut game.battle.as_mut().unwrap().view;
                let map = d.siege.as_ref().unwrap();
                let well = map.body(siege::Target::Fountain(0)).unwrap();
                d.stage([add(well, [-74., 45.]), siege::base(1)]);
                d.phase = Phase::Live(LIMIT);
                d.players[0].roster.a.hp *= 0.35;
            }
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
        self.battle.is_some() || self.three.is_some() || self.four.is_some() || self.six.is_some()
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
            .or_else(|| self.six.as_deref().map(hero_and_phase))
    }
    pub(super) fn available_heroes(&self) -> &'static [Hero] {
        &HEROES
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
            taken: HEROES.map(|h| {
                self.four
                    .as_ref()
                    .is_some_and(|m| m.view.teammate_has(m.local, h))
                    || self
                        .six
                        .as_ref()
                        .is_some_and(|m| m.view.teammate_has(m.local, h))
            }),
            picker,
            room: self.room.is_some(),
            online: self.room.as_ref().is_some_and(|r| !r.offline),
            hosting: self.room.as_ref().is_some_and(|r| r.quick_humans.is_none() && r.hosting_match()),
        }
    }

    pub(super) fn opponent(&self) -> Option<Hero> {
        if self.twin {
            Some(self.bot_hero)
        } else {
            self.arena_opponent
        }
    }
    pub(super) fn cycle_bot(&mut self) {
        let next = |hero: Hero| HEROES[(hero as usize + 1) % HEROES.len()];
        if self.twin {
            self.bot_hero = next(self.bot_hero);
        } else {
            // Arena always starts in practice and includes OFF in its cycle.
            self.arena_opponent = match self.arena_opponent {
                None => Some(Colossus),
                Some(hero) => Some(next(hero)).filter(|&h| h != Colossus),
            };
        }
    }
    fn enter_offline(
        &mut self,
        scene: &mut Scene,
        assets: &Assets,
        hero: Hero,
        opponent: Hero,
    ) -> Result<(), &'static str> {
        let mut room = Room::new(hero, 0);
        room.siege = self.twin;
        room.offline = true;
        self.room = Some(room);
        self.arena_bots = Default::default();
        self.enter(scene, assets, opponent)
    }
    fn team_lineup<const N: usize>(hero: Hero, rival: Hero) -> [Hero; N] {
        // Keep both explicit picks, even for a mirror matchup. Fill the
        // other seats from one pass through the roster without repeats.
        let mut pool = HEROES;
        pool.rotate_left((hero as usize + rival as usize) % HEROES.len());
        let mut extras = pool.into_iter().filter(|&h| h != hero && h != rival);
        std::array::from_fn(|i| match i {
            0 => hero,
            1 => rival,
            _ => extras.next().expect("at least six playable heroes"),
        })
    }
    fn enter_team_bots(
        &mut self,
        scene: &mut Scene,
        assets: &Assets,
        hero: Hero,
        action: u8,
    ) -> Result<(), &'static str> {
        let mut room = Room::new(hero, 0);
        room.siege = true;
        room.offline = true;
        self.twin = true;
        self.room = Some(room);
        match action {
            BOTS_2V2 => {
                let heroes = Self::team_lineup(hero, self.bot_hero);
                self.four = Some(self.enter_group(scene, assets, heroes, 0)?);
            }
            BOTS_3V3 => {
                let heroes = Self::team_lineup(hero, self.bot_hero);
                self.six = Some(self.enter_group(scene, assets, heroes, 0)?);
            }
            _ => unreachable!("invalid Twin Gates bot mode"),
        }
        Ok(())
    }
    // Opponents for repeatable two-bot capture scenes only. Interactive
    // picks always respect the BOT badge, including numeric shortcuts.
    pub(in crate::roster) fn rival(hero: Hero) -> Hero {
        match hero {
            Scorch | Abaraku | Bekonto | Boran => Colossus,
            Kumbaba | WindDancer => StarBoy,
            Colossus | StarBoy | Elder | Saya | Varek | Ghoul => Scorch,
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
        #[cfg(target_arch = "wasm32")]
        if self.room.as_ref().is_some_and(|r| r.quick_humans.is_some()) {
            web_menu::quick("left", "");
        }
        self.settings.close();
        self.casting = Default::default();
        self.settings.pending_hero = None;
        self.action = 0;
        // Keep the latest choice when reselecting a bot after a hero swap.
        if self.room.as_ref().is_some_and(|r| r.offline) {
            if let Some((hero, _)) = self.local_match() {
                self.solo.roster.cursor = hero;
            }
        }
        self.room = None;
        self.clear_battle(scene);
        self.solo.input = Keys::default();
        self.solo.combat.held = false;
        self.solo.roster.wait_click = true;
        self.solo.roster.queued = None;
        self.solo.roster.picking = true;
        self.twin_pick = Default::default();
        self.preview = false;
        self.tactical = false;
        self.observer = None;
        self.push_preview = false;
    }
    fn poll(&mut self, scene: &mut Scene, assets: &Assets) -> Result<(), &'static str> {
        self.poll_party(scene, assets)?;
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
        } else if let Some(mut m) = self.six.take() {
            let result = self.group_frame(&mut m, scene, assets, k, angle, dt);
            self.six = Some(m);
            result
        } else if let Some(mut m) = self.battle.take() {
            if self.room.as_ref().is_some_and(|r| r.wind_trial) {
                self.gather(&m, k, angle);
                if k.hero.reset {
                    self.reset_practice(&mut m);
                }
                self.elapsed = (self.elapsed + dt * 60.).min(7.);
                while self.elapsed + 1e-5 >= 1. {
                    if matches!(m.view.phase, Phase::Finish(1, _)) {
                        self.reset_practice(&mut m);
                        break;
                    }
                    if m.view.frame == 0 && self.input.mv == [0, 0]
                        && self.input.buttons & (TAP_MASK | 0x700) == 0
                    {
                        self.elapsed = 0.;
                        break;
                    }
                    let bot = sparring_star(&m.view);
                    m.view.step(&mut m.boards, assets, [self.input, bot]);
                    self.input = self.input.hold();
                    self.elapsed -= 1.;
                }
                self.draw_match(&mut m, scene, assets, angle);
                self.battle = Some(m);
                return Ok(());
            }
            if self.room.as_ref().is_some_and(|r| r.await_start) {
                if k.hero.spar {
                    let current = m.view.players[1].roster.hero();
                    let next = HEROES[(current as usize + 1) % HEROES.len()];
                    if self.twin {
                        self.bot_hero = next;
                    } else {
                        self.arena_opponent = Some(next);
                    }
                    m.view.switch_hero(1, next);
                }
                if let Some(&hero) = self
                    .available_heroes()
                    .get(k.hero.choose.wrapping_sub(1) as usize)
                {
                    m.view.switch_hero(0, hero);
                }
                self.draw_match(&mut m, scene, assets, angle);
                self.battle = Some(m);
                return Ok(());
            }
            let result = self.group_frame(&mut m, scene, assets, k, angle, dt);
            self.battle = Some(m);
            result
        } else {
            self.lobby_keys(k);
            Ok(())
        }
    }
    fn reset_practice(&mut self, m: &mut Match) {
        m.view.clone_from(&m.confirmed);
        self.input = Command::default();
        self.elapsed = 0.;
        self.free_camera = Default::default();
        self.audio = sfx::Bus::default();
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
        if self.room.as_ref().is_some_and(|r| r.offline) {
            self.elapsed = (self.elapsed + dt * 60.).min(7.);
            while self.elapsed + 1e-5 >= 1. {
                let commands = std::array::from_fn(|i| {
                    if i == m.local {
                        self.input
                    } else if let Some(map) = &m.view.siege {
                        map.bot(&m.view, i)
                    } else {
                        self.arena_bots[i].command(&m.view, i)
                    }
                });
                m.view.step(&mut m.boards, assets, commands);
                self.input = self.input.hold();
                self.elapsed -= 1.;
            }
        } else {
            self.online_frame(m, assets, dt)?;
        }
        self.draw_match(m, scene, assets, angle);
        Ok(())
    }
    // The local press arrives before the next UI pass. Resolve it against
    // the picture the player clicked, then send an ordinary world command.
    fn press_view(&self) -> Ui {
        let mut ui = Ui::default();
        ui.clear(self.size);
        ui.view.center = app::whole(self.camera.center);
        ui.view.angle = self.camera.angle;
        (ui.view.squash, ui.view.rise) = app::tilted(self.camera.tilt);
        ui.zoom = self.camera.zoom;
        ui
    }

    fn ice_click(&self, a: &Arena, p: V) -> Option<V> {
        let ui = self.press_view();
        a.ice_wall
            .standing()
            .filter_map(|(slot, at, r)| {
                let center = ui.over(at, 42. / susuki::scene::SLICE_THICK);
                let gap = dist(center, p);
                if gap > r * ui.zoom || a.ice_wall.target(a.p, towards(a.p, at)) != Some(slot) {
                    return None;
                }
                Some((gap, at))
            })
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .map(|(_, at)| at)
    }

    fn dive_click<const N: usize>(
        &self,
        m: &sync::Simulation<N>,
        k: &Keys,
        angle: f32,
        p: V,
    ) -> Command {
        let ui = self.press_view();
        let me = &m.view.players[m.local];
        let map = m.view.siege.as_ref();
        let target = dive_target(
            &ui,
            p,
            &m.view.snapshot(),
            m.local,
            map.is_some(),
            me.combat.target.filter(|_| self.aim.lock),
        );
        let at = target
            .or_else(|| map.and_then(|map| map.hover(&ui, Some(p), m.local)))
            .unwrap_or_else(|| combat::pointer_ground(&ui, p, me.position));
        Command::from_keys(
            k,
            angle,
            Some(towards(me.position, at)),
            Some(at),
            target.is_some(),
        )
    }

    fn gather<const N: usize>(&mut self, m: &sync::Simulation<N>, k: &Keys, angle: f32) {
        let mut keys = *k;
        keys.hero.interact &= m.view.siege.is_some() && matches!(m.view.phase, Phase::Live(_));
        let k = &keys;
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
                .and_then(|p| {
                    let bar = hud::BarLayout::new(me.roster.hero(), self.size);
                    bar.slot(p).or_else(|| bar.upgrade(p, progress))
                });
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
                .filter(|&slot| progress.available_for(me.roster.hero(), slot))
            } else {
                None
            };
            if let Some(slot) = click.or(shortcut) {
                self.casting.cancel();
                // A HUD click, including a disabled icon, consumes the mouse
                // press until release and must never leak an auto attack.
                self.settings.block_mouse |= k.hero.attack_held || k.hero.guard_held;
                let mut cmd = if progress.available_for(me.roster.hero(), slot) {
                    Command::learn(slot)
                } else {
                    Command::default()
                };
                cmd.mv = dir(screen_to_world(k.mv, angle)).map(|d| (d * 127.).round() as i8);
                self.input.merge(cmd);
                return;
            }
        }
        let me = &m.view.players[m.local];
        let map = m.view.siege.as_ref();
        if matches!(m.view.phase, Phase::Ready(_) | Phase::Live(_))
            && !map.is_some_and(|s| s.down(m.local)) && !self.settings.open
        {
            if let Some(p) = self.casting.route(
                &mut keys, &me.roster, &self.settings, map.map(|s| s.progress[m.local]),
            ) {
                self.aim_cast(m, p);
            }
        } else {
            self.casting.cancel();
        }
        let k = &keys;
        // The large map is a local overlay. No camera, command or game
        // clock depends on it. Tapping an ability returns to combat.
        if self.twin && self.hud && matches!(m.view.phase, Phase::Live(_)) {
            if k.hero.practice_cover {
                self.tactical = !self.tactical;
            } else if k.primary
                || k.secondary
                || k.hero.interact
                || k.skills.iter().any(|&v| v)
                || k.hero.giant
                || k.hero.dash
                || k.hero.jump
            {
                self.tactical = false;
            }
        } else {
            self.tactical = false;
        }
        let vote = std::mem::take(&mut self.vote_click);
        if matches!(m.view.phase, Phase::Won(_)) && self.room.as_ref().is_some_and(|r| r.quick_humans.is_some()) {
            self.input = Command::default();
            return;
        }
        if matches!(m.view.phase, Phase::Won(_)) {
            let current = m.view.players[m.local].roster.hero();
            if self.input.switch_to().is_some() {
                self.input = Command::default();
            }
            if !m.view.votes[m.local] && self.input.buttons & VOTE == 0 {
                self.rematch = self
                    .rematch
                    .filter(|&hero| !m.view.teammate_has(m.local, hero));
                if let Some(&hero) = k
                    .hero
                    .choose
                    .checked_sub(1)
                    .and_then(|i| self.available_heroes().get(i as usize))
                    .filter(|&&hero| !m.view.teammate_has(m.local, hero))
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
            let roster = &m.view.players[m.local].roster;
            let air_saya = roster.hero() == Saya
                && matches!(m.view.phase, Phase::Live(_))
                && roster.height() > 0.
                && !roster.a.tumbling()
                && roster.swallow.held_target().is_none();
            if air_saya {
                if let Some(p) = k.hero.click_at.filter(|_| k.primary) {
                    let press = self.dive_click(m, k, angle, p);
                    self.input.merge(press);
                    return;
                }
            }
            let near_ice = roster.hero() == Colossus
                && matches!(m.view.phase, Phase::Live(_))
                && roster.height() <= 0.
                && !roster.a.tumbling()
                && roster.a.ice_wall.standing().next().is_some();
            if near_ice && k.primary {
                if let Some(at) = k.hero.click_at.and_then(|p| self.ice_click(&roster.a, p)) {
                    self.input.merge(Command::from_keys(
                        k,
                        angle,
                        Some(towards(roster.a.p, at)),
                        Some(at),
                        false,
                    ));
                    return;
                }
            }
            let hurl = roster.hero() == Boran && roster.boran.carried().is_some();
            let spring = roster.hero() == Boran && roster.height() > 0.;
            // A buffered Shift can fire as the jump or grab ends. Only an
            // actual recast needs the pointer for its own ground target.
            let recast = (spring && k.hero.jump) || (hurl && (k.skills[1] || k.primary));
            let rampage = roster.hero() == Boran && k.hero.dash && !recast;
            // Use the raw pointer on the displayed frame, before a hover can
            // snap to a hero or a lane target. Only world inputs go on the wire.
            let (heading, point) = if let Some(p) = k.hero.dash_at.filter(|_| rampage) {
                let ui = self.press_view();
                let pos = m.view.players[m.local].position;
                (combat::pointer_aim(&ui, p, pos), Some(combat::pointer_ground(&ui, p, pos)))
            } else {
                (self.aim.heading, self.aim.point)
            };
            let grasp = roster.hero() == Ghoul && k.hero.giant;
            let point = if grasp { self.aim.ground.or(point) } else { point };
            // A live Frostbone's self order is an untargeted RMB press.
            // A delayed packet should still follow the owner after they move.
            let follow = roster.hero() == Ghoul && roster.master.pet.is_some()
                && k.skills[2] && self.aim.over_self && !grasp;
            let mut next = if follow {
                Command::from_keys(k, angle, None, None, false)
            } else {
                Command::from_keys(
                    k, angle, heading, point, self.aim.lock && !hurl && !spring && !rampage && !grasp,
                )
            };
            if self.aim.point.is_some() && recast {
                next.heading = FREE_POINT;
            }
            // E wins over Bell, Whipnado, a basic attack or a jump, even when
            // those taps arrive in separate render frames of the same tick.
            let taps = (self.input.buttons | next.buttons) & (VOTE | TAP_MASK);
            let lower: u16 = (1 << R) | (1 << B) | (1 << L) | (1 << JUMP);
            let toss = roster.hero() == Varek
                && (taps == 1 << E
                    || (taps & !lower == 1 << E
                        && roster.a.ready(E)
                        && m.view
                            .siege
                            .as_ref()
                            .is_none_or(|map| map.progress[m.local].has(E))));
            if toss && next.buttons & (LOCK | AIM | (1 << E)) == (AIM | (1 << E)) {
                // This is a ground placement, not a directional attack.
                // Do not snap an unlocked throw to a nearby lane target.
                next.heading = FREE_POINT;
            }
            // Keep the pressed target if a second render frame arrives
            // before the pending press reaches the simulation.
            let keep_primary = (air_saya || near_ice)
                && self.input.buttons & (VOTE | 1 << L) == 1 << L
                && next.buttons & (VOTE | TAP_MASK) == 0;
            let throw_buttons = (1 << E) | (1 << L);
            let keep_toss = (toss && next.buttons & (1 << E) == 0)
                || (hurl && self.input.buttons & throw_buttons != 0
                    && next.buttons & throw_buttons == 0);
            let keep_bell = roster.hero() == Varek
                && self.input.buttons & (VOTE | TAP_MASK) == 1 << R
                && next.buttons & (VOTE | TAP_MASK) == 0;
            let keep_ghoul = roster.hero() == Ghoul
                && self.input.buttons & ((1 << B) | (1 << Q) | (1 << E) | (1 << C)) != 0
                && next.buttons & (VOTE | TAP_MASK) == 0;
            let keep_spring = spring
                && self.input.buttons & (VOTE | 1 << JUMP) == 1 << JUMP
                && next.buttons & (VOTE | 1 << JUMP) == 0;
            let keep_rampage = roster.hero() == Boran && !recast
                && self.input.buttons & (VOTE | 1 << SHIFT) == 1 << SHIFT
                && next.buttons & (VOTE | 1 << SHIFT) == 0;
            let keep_confirmed = next.buttons & (VOTE | TAP_MASK) == 0
                && self.input.buttons & VOTE == 0
                && (C..=SHIFT).any(|i| self.input.buttons & (1 << i) != 0
                    && self.settings.cast_mode(roster.hero(), i) != CastMode::Quick);
            if keep_confirmed || keep_primary || keep_toss || keep_bell || keep_spring || keep_ghoul || keep_rampage {
                next.point = self.input.point;
                next.heading = self.input.heading;
                next.buttons = (next.buttons & !(AIM | LOCK)) | (self.input.buttons & (AIM | LOCK));
            }
            self.input.merge(next);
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
// Local arena sparring. Use Star Boy's actual inputs, including his
// movement penalty while firing, Flicker charges and cannon windup.
fn sparring_star(duel: &Duel) -> Command {
    let t = duel.frame;
    let p = duel.players[1].position;
    let q = duel.players[0].position;
    let gap = dist(p, q);
    let aim = towards(p, q);
    let strafe = if (t / 104).is_multiple_of(2) { 1. } else { -1. };
    let radial = ((gap - 355.) / 90.).clamp(-1.6, 1.6);
    let edge = sub(HOME, p).map(|x| x.signum() * sat((x.abs() - 540.) / 110.) * 3.);
    let mut k = Keys::default();
    k.mv = dir(add(offset(mul(aim, radial), side(aim), strafe), edge));
    if gap < 170. && t.is_multiple_of(39) {
        k.hero.dash = true;
    } else if (134..191).contains(&(t % 310)) {
        k.hero.guard_held = true;
    } else if t > 26 && gap < 740. {
        k.hero.attack_held = true;
        k.skills[1] = t % 720 == 285;
    }
    Command::from_keys(&k, 0., Some(aim), Some(q), true)
}

impl sfx::Bus {
    fn match_sound<const N: usize>(
        &mut self,
        m: &mut sync::Simulation<N>,
        online: bool,
        observer: Option<(V, V)>,
        angle: f32,
        sound: &mut susuki::sound::Sound,
    ) {
        // Drain pose cues from the simulation that actually advances. Online,
        // reconciliation replaces the predicted view with a fresh clone.
        let (duel, predicted) = if online {
            (&mut m.confirmed, Some(&m.view))
        } else {
            (&mut m.view, None)
        };
        let listener = if let Some((at, _)) = observer {
            sfx::Listener::Camera(at)
        } else {
            sfx::Listener::Hero(m.local, predicted)
        };
        self.duel(duel, listener, angle, sound);
    }
}
impl Game {
    fn field_lighting(&mut self, frame: &mut Frame) {
        if let Some(r) = &self.reel {
            r.light(frame);
            return;
        }
        let local = if let Some(m) = &self.six {
            self.camera.lights(&m.view, frame);
            m.local
        } else if let Some(m) = &self.four {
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
            frame.globals.game_fx[0] = -1. - (local & 1) as f32;
        }
    }
}
impl Play for Game {
    #[cfg(not(target_arch = "wasm32"))]
    fn cursor_png(&self) -> Option<(&'static [u8], [u16; 2])> {
        Some((include_bytes!(concat!(env!("CARGO_MANIFEST_DIR"), "/art/web/menu/realm-pointer.png")), [2, 2]))
    }
    fn text_input(&mut self, key: app::TextKey<'_>) -> bool {
        (matches!(key, app::TextKey::Cancel) && self.casting.cancel()) || self.edit_code(key)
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
        if let Some(m) = &mut self.six {
            self.audio
                .match_sound(m, online, self.observer, angle, sound);
        } else if let Some(m) = &mut self.four {
            self.audio
                .match_sound(m, online, self.observer, angle, sound);
        } else if let Some(m) = &mut self.three {
            self.audio
                .match_sound(m, online, self.observer, angle, sound);
        } else if let Some(m) = &mut self.battle {
            self.audio
                .match_sound(m, online, self.observer, angle, sound);
        } else if self.room.is_none() {
            if !self.solo.roster.picking {
                self.audio.practice(&mut self.solo, sound);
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
        if let Some(r) = &mut self.reel {
            r.tick(scene, assets, dt);
            return;
        }
        // Freeze local play in the menu. A network client must continue
        // sending neutral ticks and reconciling its peer at the normal rate.
        let mut keys = *k;
        self.casting.suppress_held(&mut keys);
        #[cfg(not(target_arch = "wasm32"))]
        self.score_input(&mut keys);
        if self.settings.open {
            self.casting.cancel();
            let ctx = self.options();
            keys = Keys::default();
            if (1..=self.available_heroes().len() as u8).contains(&k.hero.choose)
                && ctx.hero.is_some()
                && !ctx
                    .taken
                    .get(k.hero.choose as usize - 1)
                    .copied()
                    .unwrap_or(false)
            {
                keys.hero.choose = k.hero.choose;
                self.settings.close();
            } else if (k.hero.online == 3 && !ctx.picker) || (k.hero.online == 2 && ctx.hosting) {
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
        if let Some(room) = self.room.as_mut().filter(|r| r.offline && r.await_start) {
            match room.start_choice.take() {
                Some(StartChoice::Map) => keys.hero.tab = true,
                Some(StartChoice::Practice) => keys.hero.selector = true,
                None => {}
            }
        }
        #[cfg(target_arch = "wasm32")]
        {
            if self.quick_input(scene) { return; }
            // Browser public matches enter only via a queue assignment.
            keys.hero.online = if keys.hero.online == 3 { 3 } else { 0 };
            if self.web_picker() {
                keys = Keys::default();
                if self.menu_input() {
                    return;
                }
            }
        }
        let k = &keys;
        let action = std::mem::take(&mut self.action).max(k.hero.online);
        #[cfg(target_arch = "wasm32")]
        let action = if matches!(action, 1 | 2 | 5) { 0 } else { action };
        let action = if self.room.as_ref().is_some_and(|r| r.quick_humans.is_some()) && action != 3 {
            0
        } else { action };
        if (k.hero.trailer || action == 4) && self.room.is_none() && self.solo.hero == 0 {
            if let Ok(reel) = reel::Reel::new(assets, self.size) {
                self.saved = Some(Box::new(std::mem::replace(scene, meadow::arena().scene)));
                self.reel = Some(Box::new(reel));
            }
            return;
        }
        if matches!(action, BOTS_2V2 | BOTS_3V3)
            && self.room.is_none()
            && self.solo.roster.picking
            && self.twin
        {
            let hero = self.solo.roster.cursor;
            self.solo.roster.queued = None;
            if !HEROES.contains(&hero) {
                return;
            }
            if let Err(note) = self.enter_team_bots(scene, assets, hero, action) {
                self.failed(scene, note);
            }
            return;
        }
        if action == 3 && self.room.is_none() {
            if self.has_menu() && !self.solo.roster.picking {
                // Practice has no room. End even an uninterruptible attack
                // before the picker starts accepting hero selections again.
                let hero = self.solo.roster.hero();
                self.solo.select(scene, assets, hero, true);
                self.solo.roster.cursor = hero;
                self.leave(scene);
            }
            return;
        }
        if action != 0 {
            self.select_room(scene, action);
            return;
        }
        // A fresh fight on another map must get its own world, XP and bot.
        // Leave the normal picker and all live matches on their usual keys.
        if (k.hero.selector || k.hero.tab)
            && Self::bot_scene(&self.solo.demo)
            && self
                .room
                .as_ref()
                .is_some_and(|r| r.offline && r.await_start)
        {
            if let Some((hero, _)) = self.local_match() {
                self.leave(scene);
                if k.hero.selector {
                    self.twin = false;
                    self.arena_opponent = None;
                    self.solo.select(scene, assets, hero, true);
                    self.solo.roster.wait_click = k.hero.attack_held;
                } else {
                    self.twin = !self.twin;
                    let rival = self.opponent().unwrap_or(Colossus);
                    match self.enter_offline(scene, assets, hero, rival) {
                        Ok(()) => self.room.as_mut().unwrap().await_start = true,
                        Err(note) => self.failed(scene, note),
                    }
                }
                return;
            }
        }
        if self.room.is_none() {
            if self.solo.hero == 0 && self.solo.roster.picking {
                if k.hero.tab {
                    self.twin = !self.twin;
                    self.solo.roster.queued = None;
                    return;
                }
                if self.opponent().is_some() && k.hero.selector {
                    // Return to the practice picker without starting it.
                    self.twin = false;
                    self.arena_opponent = None;
                    self.solo.roster.queued = None;
                    return;
                }
                if k.hero.spar {
                    self.cycle_bot();
                    return;
                }
                if let Some(opponent) = self.opponent() {
                    let heroes = self.available_heroes();
                    if let Some(hero) = self.solo.roster.choose(k).filter(|h| heroes.contains(h)) {
                        if let Err(note) = self.enter_offline(scene, assets, hero, opponent) {
                            self.room.as_mut().unwrap().error = Some(note);
                        }
                    }
                    return;
                }
            }
            if self.solo.hero == 0 && !self.solo.scripted {
                self.practice_cast(&mut keys);
                let k = &keys;
                if self.solo.roster.hero() == Boran && k.hero.dash {
                    if let Some(p) = k.hero.dash_at {
                        let mut ui = self.press_view();
                        ui.view.center = app::whole(self.solo.focus());
                        ui.zoom = self.solo.court_zoom;
                        let pos = self.solo.position;
                        self.solo.combat.aim = combat::pointer_aim(&ui, p, pos);
                        self.solo.combat.skills.ground = Some(combat::pointer_ground(&ui, p, pos));
                    }
                }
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
            self.solo.update(scene, assets, &keys, angle, dt);
            if !self.solo.roster.picking {
                self.weather.apply(scene, scene.time);
            }
            return;
        }
        if let Err(s) = self.play_frame(scene, assets, k, angle, dt) {
            #[cfg(target_arch = "wasm32")]
            if self.room.as_ref().is_some_and(|r| r.quick_humans.is_some()) {
                web_menu::quick("error", s);
                self.leave(scene);
                return;
            }
            self.failed(scene, s);
        }
        #[cfg(target_arch = "wasm32")]
        self.quick_progress();
    }
    fn auto(&mut self, scene: &mut Scene, assets: &Assets, angle: f32, dt: f32) {
        if let Some(r) = &mut self.reel {
            r.tick(scene, assets, dt);
            return;
        }
        if let Some(m) = self.six.as_mut().filter(|_| self.preview) {
            let map = m.view.siege.as_ref().unwrap();
            let commands = std::array::from_fn(|i| map.bot(&m.view, i));
            m.view.step(&mut m.boards, assets, commands);
            self.camera.angle = angle;
            self.camera.fit(&m.view, self.size, dt, m.view.frame == 1);
            self.camera.paint(&mut m.view, &mut m.boards, assets, scene);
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
                if self.solo.demo == "siege-fountain" {
                    let mut keys = Keys::default();
                    keys.hero.interact = t == 90;
                    controls[0] = Command::from_keys(&keys, 0., None, None, false);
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
                if self.solo.demo == "boran-brace" {
                    // Play both jump ranges and a full Storm through live
                    // commands, leaving room for the opposing ice combo.
                    let p = m.view.players[i].position;
                    let q = m.view.players[1 - i].position;
                    let mut keys = Keys::default();
                    let mut aim = q;
                    if i == 0 {
                        keys.hero.jump = matches!(t, 18 | 101 | 128 | 552 | 580);
                        if t < 66 || (97..128).contains(&t) {
                            keys.mv = towards(p, q);
                        }
                        keys.secondary = t == 223;
                        keys.hero.attack_held = (327..398).contains(&t);
                        keys.hero.giant = matches!(t, 427 | 677);
                        if t == 427 {
                            aim = add(p, [-485., 92.]);
                        } else if t == 677 {
                            aim = add(p, [-410., -100.]);
                        }
                        keys.skills[0] = t == 765;
                        keys.hero.dash = t == 874;
                        if (957..1000).contains(&t) {
                            keys.mv = towards(p, q);
                        }
                    } else {
                        keys.hero.attack_held = (158..222).contains(&t);
                        keys.primary = t == 158;
                        if (162..202).contains(&t) && dist(p, q) > 85. {
                            keys.mv = towards(p, q);
                        }
                    }
                    return Command::free_point(&keys, aim);
                }
                if self.solo.demo == "boran-rampage" {
                    let p = m.view.players[i].position;
                    let q = m.view.players[1 - i].position;
                    let mut keys = Keys::default();
                    if (i == 0 && t <= 34)
                        || ((91..146).contains(&t) && dist(p, q) > 152.)
                        || ((225..250).contains(&t) && dist(p, q) > 109.)
                    {
                        keys.mv = towards(p, q);
                    }
                    // Enter from the gallop with WASD. After the throw,
                    // charge from standing using only the cursor in Storm.
                    keys.hero.dash = i == 0 && matches!(t, 34 | 587);
                    keys.hero.attack_held = i == 0 && (146..217).contains(&t);
                    keys.skills[1] = i == 0 && t == 254;
                    keys.primary = i == 0 && t == 302;
                    keys.skills[0] = i == 0 && t == 381;
                    keys.secondary = i == 0 && t == 467;
                    let aim = if i == 0 && (302..338).contains(&t) {
                        add(p, [-292., -128.])
                    } else {
                        q
                    };
                    return Command::free_point(&keys, aim);
                }
                if self.solo.demo == "boran-grab" {
                    // Skip the countdown, play both E presses through real
                    // inputs and close the distance again after the landing.
                    let p = m.view.players[i].position;
                    let q = m.view.players[1 - i].position;
                    let mut keys = Keys::default();
                    if (t < 55 || t >= 178) && dist(p, q) > 110. {
                        keys.mv = towards(p, q);
                    }
                    if i == 0 && (69..119).contains(&t) {
                        keys.mv = [0.8, -0.6];
                    }
                    keys.skills[1] = i == 0 && matches!(t, 55 | 119);
                    let aim = if i == 0 && t >= 119 {
                        add(p, [320., 76.])
                    } else {
                        q
                    };
                    return Command::free_point(&keys, aim);
                }
                // In the automated capture only, start with a clean exchange
                // so the roar and the first absorbed punch are easy to see.
                if self.solo.demo == "boran-bot"
                    && matches!(m.view.phase, Phase::Live(_))
                    && t < READY as u32 + 240
                {
                    let n = t - READY as u32;
                    let p = m.view.players[i].position;
                    let q = m.view.players[1 - i].position;
                    let mut keys = Keys::default();
                    if dist(p, q) > if i == 0 { 125. } else { 65. } {
                        keys.mv = towards(p, q);
                    }
                    keys.skills[0] = i == 0 && n == 43;
                    keys.hero.attack_held = if i == 0 {
                        (125..202).contains(&n)
                    } else {
                        (85..151).contains(&n)
                    };
                    keys.skills[2] = i == 0 && n == 211;
                    return Command::free_point(&keys, q);
                }
                if Self::bot_scene(&self.solo.demo) {
                    return self.arena_bots[i].command(&m.view, i);
                }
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
        if self.preview && self.solo.demo == "boran-brace" {
            return self.battle.as_ref().unwrap().view.frame >= 1140;
        }
        if self.preview && self.solo.demo == "boran-rampage" {
            return self.battle.as_ref().unwrap().view.frame >= 678;
        }
        if self.preview && self.solo.demo == "boran-grab" {
            return self.battle.as_ref().unwrap().view.frame >= 270;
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
        if let Some(m) = self.six.as_ref().filter(|_| self.preview) {
            let d = &m.view;
            println!(
                "Twin Gates 3v3 frame {} hp {:?} phase {:?}",
                d.frame,
                d.players.each_ref().map(|f| f.roster.a.hp),
                d.phase
            );
            return d.frame > 0;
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
    fn has_pass(&self) -> bool {
        self.boran_trial
            .as_ref()
            .is_some_and(crate::boran::Trial::active)
    }
    fn pass(
        &mut self,
        stage: susuki::render::Stage,
        encoder: &mut wgpu::CommandEncoder,
        views: &susuki::render::Views,
    ) {
        if let Some(trial) = &mut self.boran_trial {
            trial.draw(stage, encoder, views);
        }
    }
    fn frame(&mut self, frame: &mut Frame) {
        self.field_lighting(frame);
        if let Some(trial) = &mut self.boran_trial {
            let (seats, local): (&[Box<Field>], usize) = if self.reel.is_some() {
                (&[], 0)
            } else if let Some(m) = &self.six {
                (&m.view.players, m.local)
            } else if let Some(m) = &self.four {
                (&m.view.players, m.local)
            } else if let Some(m) = &self.three {
                (&m.view.players, m.local)
            } else if let Some(m) = &self.battle {
                (&m.view.players, m.local)
            } else if !self.solo.roster.picking {
                (std::slice::from_ref(&self.solo), 0)
            } else {
                (&[], 0)
            };
            trial.frame(frame, seats.iter().enumerate().filter_map(|(i,f)| {
                let r = &f.roster;
                (r.hero() == Boran).then(|| ((!r.knocked_out()).then_some(&*r.boran), r.a.time, i == local))
            }));
            for f in seats {
                if f.roster.hero() == Colossus {
                    if let Some(hit) = f.roster.ice.frost_wave {
                        trial.frost(frame.globals, hit);
                    }
                }
            }
        }
    }
    fn ui(&mut self, ui: &mut Ui, input: &UiInput) -> app::Ask {
        self.size = ui.size;
        #[cfg(target_arch = "wasm32")]
        if self.present_menu() {
            return app::Ask::Nothing;
        }
        if self.snare || self.observer.is_some() {
            return app::Ask::Nothing;
        }
        if let Some(r) = &mut self.reel {
            r.size = ui.size;
            r.graphics(ui);
            return app::Ask::Nothing;
        }
        let mut filtered = self.casting.ui_input(*input);
        if filtered.back && self.casting.cancel() {
            filtered.back = false;
        }
        let raw = &filtered;
        let was_open = self.settings.open;
        let passive = UiInput {
            dt: raw.dt,
            ..Default::default()
        };
        let input = if was_open || raw.back { &passive } else { raw };
        // Apply pointer motion on the next update, before projecting actors,
        // so hit testing and rendering always use the same camera.
        // Arena knockouts enter Finish before the next spawn. Twin Gates
        // reserves that phase for its end-of-match core camera.
        let camera_active = self.local_match().is_some_and(|(_, phase)| {
            matches!(phase, Phase::Ready(_) | Phase::Live(_))
                || (!self.twin && matches!(phase, Phase::Finish(..)))
        }) || (self.room.is_none() && !self.solo.roster.picking);
        self.free_camera.input = if camera_active
            && !self.preview
            && !self.tactical
            && !self.room.as_ref().is_some_and(|r| r.await_start)
        {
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
        } else if let Some(mut m) = self.six.take() {
            self.group_ui(ui, input, &mut m);
            self.kill_feed(ui, &m);
            self.six = Some(m);
        } else if self.battle.is_some() {
            self.battle_ui(ui, input);
            self.kill_feed(ui, self.battle.as_ref().unwrap());
        } else if self.room.is_some() {
            self.room_ui(ui, input)
        } else {
            if self.solo.hero == 0 && self.solo.roster.picking {
                self.solo.picture_height = ui.size[1];
                self.solo.picture_width = ui.size[0];
                let opponent = self.opponent();
                self.solo.pick_map(
                    ui,
                    input,
                    Some(hud::MapPicker {
                        twin: &mut self.twin,
                        rival: opponent,
                        audio: &mut self.audition,
                        focus: &mut self.twin_pick,
                    }),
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
        if !was_open && !raw.back && !self.tactical {
            self.casting.draw(ui, input.pointer);
        }
        self.score_ui(ui, was_open || raw.back);
        if self.has_menu() {
            let ctx = self.options();
            let clicked = ctx.picker && !was_open && self.settings.launcher(ui, input);
            if self.settings.update(raw, clicked) {
                self.casting.cancel();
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
        if self.six.is_some() {
            "TWIN GATES   /   3V3 BOTS   /   F9 EXIT".into()
        } else if self.four.is_some() && self.room.as_ref().is_some_and(|r| r.offline) {
            "TWIN GATES   /   2V2 BOTS   /   F9 EXIT".into()
        } else if self.twin && self.room.is_some() {
            "TWIN GATES   /   TWO LANES   /   F9 EXIT".into()
        } else if self.room.as_ref().is_some_and(|r| r.offline) {
            "ARENA VS BOT   /   F9 HEROES".into()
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
mod team_bots_tests;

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
                    ground: None,
                    over_self: false,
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

    // Mix into memory without opening the audio device. Every command gets
    // both a predicted render and a reconciliation on the online path.
    #[test]
    fn silver_storm_plays_each_gesture_once_through_reconciliation() {
        use super::super::kit_tests::{at, game};
        use susuki::sound::{Sound, RATE};

        let (mut g, scene) = start_game();
        g.music = false;
        let path = std::env::temp_dir().join(format!("afor-{}-storm.wav", std::process::id()));
        let mut render = |slot, online: bool, local: usize| {
            let (d, b) = game([Boran, StarBoy], false, [[-85., 0.], O]);
            let attack = at(slot, d.players[1].position);
            g.battle = Some(Box::new(Match::from_contest(d, b, local)));
            g.audio = Default::default();
            g.preview = !online;
            let mut sound = Sound::default();
            sound.record();
            for frame in 0..210 {
                let mut cmds = [Command::default(); 2];
                if frame == 15 {
                    cmds[0] = attack;
                }
                let m = g.battle.as_mut().unwrap();
                if online {
                    let packet = cmds[1 - local].encode(frame, frame, m.confirmed.signature());
                    m.submit(cmds[local]).unwrap();
                    m.reconcile(art()).unwrap();
                    g.sound(&scene, &mut sound, 0.);
                    let m = g.battle.as_mut().unwrap();
                    m.ingest(packet).unwrap();
                    m.reconcile(art()).unwrap();
                } else {
                    m.view.step(&mut m.boards, art(), cmds);
                }
                g.sound(&scene, &mut sound, 0.);
                sound.tick(1. / 60.);
                sound.advance(1. / 60.);
            }
            sound.save(&path).unwrap();
            let wav = std::fs::read(&path).unwrap();
            std::fs::remove_file(&path).unwrap();
            wav[44..]
                .as_chunks::<2>()
                .0
                .iter()
                .map(|&pair| i16::from_le_bytes(pair))
                .collect::<Vec<_>>()
        };

        for slot in [L, B, Q, R, C, SHIFT, JUMP, E] {
            for local in [0, 1] {
                let reference = render(slot, false, local);
                let second = RATE as usize * 2;
                let peak = reference[second / 4..]
                    .iter()
                    .map(|x| x.unsigned_abs())
                    .max()
                    .unwrap();
                assert!((1_000..20_000).contains(&peak), "slot {slot} peak {peak}");
                assert!(reference[second * 3..].iter().all(|&x| x == 0));
                let network = render(slot, true, local);
                assert!(network == reference, "slot {slot}, listener {local}");
            }
        }
    }

    fn start_game() -> (Game, Scene) {
        let args = app::parse_with(DIRS, std::iter::empty(), HELP).unwrap();
        let (mut scene, mut f) = start();
        f.roster.picking = true;
        let g = Game::new(f, art(), &args, &mut scene).unwrap();
        (g, scene)
    }

    #[test]
    fn varek_is_the_initial_pick_and_nine_still_selects_him_after_switching() {
        let (mut game, mut scene) = start_game();
        assert_eq!(game.solo.roster.cursor, Varek);
        let mut ui = Ui::default();
        ui.clear([800., 450.]);
        game.ui(
            &mut ui,
            &UiInput {
                accept: true,
                ..Default::default()
            },
        );
        game.update(&mut scene, art(), &Keys::default(), 0., 1. / 60.);
        assert!(!game.solo.roster.picking);
        assert_eq!(game.solo.roster.hero(), Varek);
        for (digit, hero) in [(7, Elder), (8, Saya), (9, Varek)] {
            let mut k = Keys::default();
            k.hero.choose = digit;
            game.update(&mut scene, art(), &k, 0., 1. / 60.);
            assert_eq!(game.solo.roster.hero(), hero);
        }
        let mut jump = Keys::default();
        jump.hero.jump = true;
        game.update(&mut scene, art(), &jump, 0., 1. / 60.);
        assert!(game.solo.roster.a.z > 0.);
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
            [800., 450., 210.],
            [1920., 1080., 525.],
        ] {
            for twin in [false, true] {
                game.twin = twin;
                let mut heard = 0;
                for hero in HEROES {
                    game.solo.roster.cursor = hero;
                    let count = hero.slots().len();
                    for (i, &slot) in hero.slots().iter().enumerate() {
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
                            Some((hero, slot)),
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
                assert_eq!(heard, HEROES.len() * 8);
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
        let mut seen = [[false; 8]; HEROES.len()];
        for frame in 1..=hud::Audition::check_frames() {
            let hero = preview.check(frame);
            if let Some((h, slot)) = preview.pending.take() {
                assert_eq!(h, hero);
                assert!(!seen[h as usize][slot]);
                seen[h as usize][slot] = true;
            }
        }
        for hero in HEROES {
            for slot in 0..8 {
                assert_eq!(seen[hero as usize][slot], hero.supports_slot(slot));
            }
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
        for rival in HEROES.into_iter().cycle().skip(Colossus as usize + 1).take(HEROES.len()) {
            g.update(&mut scene, art(), &k, 0., 1. / 60.);
            assert_eq!(g.bot_hero, rival);
            assert!(g.room.is_none());
        }
        // The narrow and wide layouts keep the same routing.
        for (size, pointer) in [([800., 450.], [176., 432.]), ([416., 234.], [108., 220.])] {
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
    fn scripted_arena_bot_capture_never_waits_for_a_human() {
        for mode in ["--bench", "--script"] {
            let args = app::parse_with(
                DIRS,
                [mode, "--scene", "saya-bot"].into_iter().map(String::from),
                HELP,
            )
            .unwrap();
            let (mut scene, f) = setup(art(), &args).unwrap();
            let mut g = Game::new(f, art(), &args, &mut scene).unwrap();
            assert!(g.preview && !g.room.as_ref().unwrap().await_start);
            for _ in 0..READY + 75 {
                g.auto(&mut scene, art(), 0., 1. / 60.);
            }
            let d = &g.battle.as_ref().unwrap().view;
            assert!(matches!(d.phase, Phase::Live(_)));
            assert!(d
                .players
                .iter()
                .all(|p| p.action_counts().iter().any(|&count| count > 0)));
        }
    }

    #[test]
    fn quick_launch_waits_for_a_click_and_allows_switching_both_heroes_first() {
        let (mut g, mut scene) = launch_scene("saya-bot");
        let mut k = Keys::default();
        k.hero.spar = true;
        k.hero.choose = StarBoy as u8 + 1;
        g.update(&mut scene, art(), &k, 0., 1. / 60.);
        let d = &g.battle.as_ref().unwrap().view;
        assert_eq!(
            d.players.each_ref().map(|p| p.roster.hero()),
            [StarBoy, Bekonto]
        );
        assert_eq!(d.frame, 0);
        let mut ui = Ui::default();
        ui.clear([800., 450.]);
        g.ui(
            &mut ui,
            &UiInput {
                pointer: Some([400., 136.]),
                click: true,
                ..Default::default()
            },
        );
        let mut held = Keys::default();
        held.hero.attack_held = true;
        for _ in 0..READY + 1 {
            g.update(&mut scene, art(), &held, 0., 1. / 60.);
        }
        let d = &g.battle.as_ref().unwrap().view;
        assert!(matches!(d.phase, Phase::Live(_)));
        assert_eq!(d.players[0].action_counts()[L], 0);
        let mut back = Keys::default();
        back.hero.choose = Saya as u8 + 1;
        g.update(&mut scene, art(), &back, 0., 1. / 60.);
        assert_eq!(g.options().hero, Some(Saya));
        back.hero.online = 3;
        g.update(&mut scene, art(), &back, 0., 1. / 60.);
        assert!(g.solo.roster.picking && g.room.is_none());
        assert_eq!(g.opponent(), Some(Bekonto));
    }

    fn launch_scene(name: &str) -> (Game, Scene) {
        let args =
            app::parse_with(DIRS, ["--scene", name].into_iter().map(String::from), HELP).unwrap();
        let (mut scene, f) = setup(art(), &args).unwrap();
        let g = Game::new(f, art(), &args, &mut scene).unwrap();
        (g, scene)
    }

    #[test]
    fn colossus_arena_waits_for_enter_then_human_q_raises_three_pieces() {
        let (mut g, mut scene) = launch_scene("colossus-bot");
        let mut ui = Ui::default();
        for _ in 0..10 {
            g.update(&mut scene, art(), &Keys::default(), 0., 1. / 60.);
        }
        let d = &g.battle.as_ref().unwrap().view;
        assert_eq!(d.frame, 0);
        assert!(d.siege.is_none() && g.room.as_ref().is_some_and(|r| r.offline && r.await_start));
        assert_eq!(
            d.players.each_ref().map(|p| p.roster.hero()),
            [Colossus, Saya]
        );
        ui.clear([800., 450.]);
        g.ui(
            &mut ui,
            &UiInput {
                accept: true,
                ..Default::default()
            },
        );
        for _ in 0..READY {
            g.update(&mut scene, art(), &Keys::default(), 0., 1. / 60.);
        }
        let d = &g.battle.as_ref().unwrap().view;
        assert!(matches!(d.phase, Phase::Live(_)));
        g.aim.point = Some(d.players[1].position);
        g.aim.heading = Some(towards(d.players[0].position, d.players[1].position));
        for n in 0..30 {
            let mut k = Keys::default();
            k.skills[0] = n == 0;
            g.update(&mut scene, art(), &k, 0., 1. / 60.);
        }
        let p = &g.battle.as_ref().unwrap().view.players[0];
        assert_eq!(p.action_counts()[Q], 1);
        assert_eq!(p.roster.a.ice_wall.standing().count(), 3);
    }

    #[test]
    #[cfg(not(target_arch = "wasm32"))]
    fn star_boy_playtest_opens_manual_practice_with_twin_pulse() {
        let mut args = app::parse_with(DIRS, std::iter::empty(), HELP).unwrap();
        let package = Some(std::path::Path::new("AFOR-StarBoy.exe"));
        let stage = Game::launch_stage(&args, package);
        assert_eq!(stage, "starboy");
        let (mut game, mut scene) = launch_scene(stage);
        assert!(game.room.is_none() && !game.solo.roster.picking && !game.preview);
        let mut keys = Keys::default();
        keys.hero.attack_held = true;
        for _ in 0..40 {
            game.update(&mut scene, art(), &keys, 0., 1. / 60.);
        }
        assert_eq!(game.solo.roster.hero(), StarBoy);
        assert_eq!(game.solo.roster.light.pulses, 3);
        args.bench = true;
        assert_eq!(Game::launch_stage(&args, package), "");
        args.scene = Some("elder".into());
        assert_eq!(Game::launch_stage(&args, package), "elder");
    }

    #[test]
    #[cfg(not(target_arch = "wasm32"))]
    fn packaged_executables_select_only_their_own_offline_defaults() {
        use std::path::Path;
        let mut args = app::parse_with(DIRS, std::iter::empty(), HELP).unwrap();
        let package = Some(Path::new("AFOR-Saya.exe"));
        assert_eq!(
            Game::launch_stage(&args, Some(Path::new("AFOR-Boran.exe"))),
            "boran-bot"
        );
        assert_eq!(Game::launch_stage(&args, package), "saya-bot");
        assert_eq!(
            Game::launch_stage(&args, Some(Path::new("AFOR-Saya-V2.exe"))),
            "saya-bot"
        );
        assert_eq!(
            Game::launch_stage(&args, Some(Path::new("AFOR-Colossus.exe"))),
            "colossus-bot"
        );
        assert_eq!(
            Game::launch_stage(&args, Some(Path::new("Harmony-Arena.exe"))),
            ""
        );
        args.bench = true;
        assert_eq!(Game::launch_stage(&args, package), "");
        args.bench = false;
        args.script = true;
        assert_eq!(Game::launch_stage(&args, package), "");
        args.script = false;
        args.scene = Some("saya-gates".into());
        assert_eq!(Game::launch_stage(&args, package), "saya-gates");
    }

    #[test]
    fn quick_launch_and_settings_ignore_out_of_roster_shortcuts() {
        let (mut g, mut scene) = launch_scene("colossus-bot");
        let mut keys = Keys::default();
        for open in [false, true] {
            g.settings.open = open;
            for digit in [arena_heroes().len() as u8 + 1, u8::MAX] {
                keys.hero.choose = digit;
                g.update(&mut scene, art(), &keys, 0., 1. / 60.);
                assert_eq!(g.settings.open, open);
                assert_eq!(g.options().hero, Some(Colossus));
            }
        }
        keys.hero.choose = 8;
        g.update(&mut scene, art(), &keys, 0., 1. / 60.);
        assert!(!g.settings.open);
        assert_eq!(g.options().hero, Some(Saya));
        g.settings.open = true;
        keys.hero.choose = Ghoul as u8 + 1;
        g.update(&mut scene, art(), &keys, 0., 1. / 60.);
        assert!(!g.settings.open);
        assert_eq!(g.options().hero, Some(Ghoul));
    }

    #[test]
    fn boran_start_panel_routes_real_input_to_the_match_and_practice() {
        // The match clock runs at 60 Hz with two physics steps per tick.
        let tick = 1. / 60.;
        let (mut g, mut scene) = launch_scene("boran-bot");
        let mut ui = Ui::default();
        let mut k = Keys::default();
        k.hero.tab = true;
        g.update(&mut scene, art(), &k, 0., tick);
        assert!(g.twin && g.room.as_ref().unwrap().await_start);
        assert!(g.battle.as_ref().unwrap().view.siege.is_some());
        assert_eq!(g.options().hero, Some(Boran));
        g.update(&mut scene, art(), &k, 0., tick);
        assert!(!g.options().online && !g.twin && !g.preview);
        assert!(g.room.as_ref().unwrap().await_start);
        let d = &g.battle.as_ref().unwrap().view;
        assert_eq!(
            d.players.each_ref().map(|p| p.roster.hero()),
            [Boran, Colossus]
        );
        ui.clear([800., 450.]);
        g.ui(
            &mut ui,
            &UiInput {
                accept: true,
                ..Default::default()
            },
        );
        for _ in 0..READY {
            g.update(&mut scene, art(), &Keys::default(), 0., tick);
        }
        assert!(matches!(
            g.battle.as_ref().unwrap().view.phase,
            Phase::Live(_)
        ));
        let mut cast = Keys::default();
        cast.skills[0] = true;
        g.update(&mut scene, art(), &cast, 0., tick);
        let me = &g.battle.as_ref().unwrap().view.players[0];
        assert_eq!(me.action_counts()[Q], 1);
        g.leave(&mut scene);
        assert_eq!(g.solo.roster.cursor, Boran);

        let (mut g, mut scene) = launch_scene("boran-bot");
        let mut k = Keys::default();
        k.hero.selector = true;
        g.update(&mut scene, art(), &k, 0., tick);
        assert!(g.room.is_none() && g.battle.is_none() && !g.solo.roster.picking);
        assert_eq!(g.solo.roster.hero(), Boran);
        g.update(&mut scene, art(), &cast, 0., tick);
        assert!(g.solo.roster.a.shield >= crate::boran::cry::BASE);
    }

    #[test]
    fn saya_start_panel_switches_maps_and_enters_a_human_practice_session() {
        let (mut g, mut scene) = launch_scene("saya-bot");
        let mut ui = Ui::default();
        for (twin, bot) in [(false, Colossus), (true, Scorch), (false, Colossus)] {
            let d = &g.battle.as_ref().unwrap().view;
            assert_eq!(d.players.each_ref().map(|p| p.roster.hero()), [Saya, bot]);
            assert_eq!(d.siege.is_some(), twin);
            assert!(!g.preview && g.room.as_ref().unwrap().await_start);
            assert_eq!(d.frame, 0);
            let mut k = Keys::default();
            k.hero.tab = true;
            g.update(&mut scene, art(), &k, 0., 1. / 60.);
        }
        let mut k = Keys::default();
        k.hero.spar = true;
        g.update(&mut scene, art(), &k, 0., 1. / 60.);
        assert_eq!(g.opponent(), Some(Abaraku));
        ui.clear([800., 450.]);
        g.ui(
            &mut ui,
            &UiInput {
                pointer: Some([455., 160.]),
                click: true,
                ..Default::default()
            },
        );
        g.update(&mut scene, art(), &Keys::default(), 0., 1. / 60.);
        assert!(g.room.is_none() && g.battle.is_none() && !g.twin);
        assert!(g.saved.is_none() && !g.solo.roster.picking);
        assert_eq!(g.solo.roster.hero(), Saya);
        let mut jump = Keys::default();
        jump.hero.jump = true;
        g.update(&mut scene, art(), &jump, 0., 1. / 60.);
        assert!(g.solo.roster.a.z > 0.);
    }

    #[test]
    fn saya_and_varek_direct_launch_wait_for_enter_and_accept_real_movement_and_q() {
        for (name, hero, twin) in [
            ("saya-bot", Saya, false),
            ("saya-gates", Saya, true),
            ("varek-bot", Varek, false),
            ("varek-gates", Varek, true),
        ] {
            let (mut g, mut scene) = launch_scene(name);
            let mut ui = Ui::default();
            for _ in 0..15 {
                g.update(&mut scene, art(), &Keys::default(), 0., 1. / 60.);
            }
            assert_eq!(g.battle.as_ref().unwrap().view.frame, 0);
            assert!(g
                .room
                .as_ref()
                .is_some_and(|r| r.offline && r.link.is_none()));
            ui.clear([800., 450.]);
            g.ui(
                &mut ui,
                &UiInput {
                    accept: true,
                    ..Default::default()
                },
            );
            for _ in 0..READY {
                g.update(&mut scene, art(), &Keys::default(), 0., 1. / 60.);
            }
            let d = &mut g.battle.as_mut().unwrap().view;
            assert!(matches!(d.phase, Phase::Live(_)) && d.siege.is_some() == twin);
            let start = d.players[0].position;
            if twin {
                assert!(d.siege.as_mut().unwrap().progress[0].learn(Q));
            }
            g.aim.point = Some(add(start, [180., 0.]));
            g.aim.heading = Some([1., 0.]);
            for frame in 0..17 {
                let mut k = Keys {
                    mv: [1., 0.],
                    ..Default::default()
                };
                k.skills[0] = frame == 3;
                g.update(&mut scene, art(), &k, 0., 1. / 60.);
            }
            let player = &g.battle.as_ref().unwrap().view.players[0];
            assert_eq!(player.roster.hero(), hero);
            assert_eq!(player.action_counts()[Q], 1);
            let travel = dist(start, player.position);
            if hero == Saya {
                assert!(player.roster.a.z > 0. && travel > 75.);
            } else {
                assert!(
                    travel > 0.
                        && player
                            .roster
                            .varek
                            .cast
                            .is_some_and(|c| c.kind == varek::Move::Judgment)
                );
            }
        }
    }

    #[test]
    fn saya_bot_scene_is_playable_and_the_opponent_votes_for_a_rematch() {
        let (mut g, mut scene) = launch_scene("saya-bot");
        assert!(!g.preview && !g.twin && !g.options().online);
        assert!(g
            .room
            .as_ref()
            .is_some_and(|r| r.offline && r.link.is_none()));
        let duel = &g.battle.as_ref().unwrap().view;
        assert!(duel.siege.is_none());
        assert_eq!(
            duel.players.each_ref().map(|p| p.roster.hero()),
            [Saya, Colossus]
        );
        let initial = duel.players.each_ref().map(|p| p.position);
        for _ in 0..READY + 3 {
            g.update(&mut scene, art(), &Keys::default(), 0., 1. / 60.);
        }
        assert_eq!(g.battle.as_ref().unwrap().view.frame, 0);
        let mut ui = Ui::default();
        ui.clear([800., 450.]);
        g.ui(
            &mut ui,
            &UiInput {
                accept: true,
                ..Default::default()
            },
        );
        for _ in 0..READY {
            g.update(&mut scene, art(), &Keys::default(), 0., 1. / 60.);
        }
        g.aim.point = Some(initial[1]);
        g.aim.heading = Some([1., 0.]);
        for t in 0..95 {
            let mut k = Keys {
                primary: t == 0,
                mv: [0., 1.],
                ..Default::default()
            };
            k.hero.attack_held = true;
            g.update(&mut scene, art(), &k, 0., 1. / 60.);
        }
        let duel = &mut g.battle.as_mut().unwrap().view;
        assert!(duel.players[0].action_counts()[L] > 0);
        assert!(dist(initial[0], duel.players[0].position) > 5.);
        assert!(dist(initial[1], duel.players[1].position) > 5.);
        assert!(duel.players[1].action_counts().iter().any(|&v| v > 0));
        duel.phase = Phase::Won(0);
        g.update(&mut scene, art(), &Keys::default(), 0., 1. / 60.);
        assert_eq!(g.battle.as_ref().unwrap().view.votes, [false, true]);
        let mut again = Keys::default();
        again.hero.choose = StarBoy as u8 + 1;
        again.hero.reset = true;
        g.update(&mut scene, art(), &again, 0., 1. / 60.);
        let duel = &g.battle.as_ref().unwrap().view;
        assert_eq!(duel.phase, Phase::Ready(READY));
        assert_eq!(
            duel.players.each_ref().map(|p| p.roster.hero()),
            [StarBoy, Colossus]
        );
    }

    #[test]
    fn arena_picker_live_swap_and_rematch_load_boran_without_the_special_launcher() {
        let (mut game, mut scene) = start_game();
        let tick = 1. / 60.;
        let mut pick = Keys::default();
        pick.hero.choose = Boran as u8 + 1;
        game.update(&mut scene, art(), &pick, 0., tick);
        assert_eq!(game.solo.roster.hero(), Boran);
        let mut menu = Keys::default();
        menu.hero.selector = true;
        game.update(&mut scene, art(), &menu, 0., tick);
        assert!(game.solo.roster.picking);
        assert_eq!(game.solo.roster.cursor, Boran);
        game.cycle_bot();
        game.update(&mut scene, art(), &pick, 0., tick);
        let duel = &game.battle.as_ref().unwrap().view;
        assert_eq!(
            duel.players.each_ref().map(|p| p.roster.hero()),
            [Boran, Colossus]
        );
        let mut swap = Keys::default();
        swap.hero.choose = Varek as u8 + 1;
        game.update(&mut scene, art(), &swap, 0., tick);
        assert_eq!(game.options().hero, Some(Varek));
        game.settings.open = true;
        game.update(&mut scene, art(), &pick, 0., tick);
        assert!(!game.settings.open);
        assert_eq!(game.options().hero, Some(Boran));
        let r = &game.battle.as_ref().unwrap().view.players[0].roster;
        let o = r.boran.model(&r.a);
        assert!(o.opacity > 0. && art().defs[o.def].id.starts_with("boran-"));
        game.update(&mut scene, art(), &swap, 0., tick);
        game.battle.as_mut().unwrap().view.phase = Phase::Won(0);
        pick.hero.reset = true;
        game.update(&mut scene, art(), &pick, 0., tick);
        let duel = &game.battle.as_ref().unwrap().view;
        assert_eq!(duel.phase, Phase::Ready(READY));
        assert_eq!(duel.players[0].roster.hero(), Boran);
        game.leave(&mut scene);
        assert_eq!(game.solo.roster.cursor, Boran);
        let mut tab = Keys::default();
        tab.hero.tab = true;
        game.update(&mut scene, art(), &tab, 0., tick);
        assert!(game.twin && game.available_heroes().contains(&Boran));
        assert_eq!(game.solo.roster.cursor, Boran);
        pick.hero.reset = false;
        game.update(&mut scene, art(), &pick, 0., tick);
        assert!(game.battle.as_ref().unwrap().view.siege.is_some());
        assert_eq!(game.options().hero, Some(Boran));
        game.update(&mut scene, art(), &swap, 0., tick);
        assert_eq!(game.options().hero, Some(Varek));
        game.update(&mut scene, art(), &pick, 0., tick);
        assert_eq!(game.options().hero, Some(Boran));
    }

    #[test]
    fn silver_storm_can_join_twin_gates_as_human_or_bot() {
        let (g, _) = launch_scene("boran-gates");
        assert!(g.twin && g.battle.as_ref().unwrap().view.siege.is_some());
        assert_eq!(g.options().hero, Some(Boran));
        assert_eq!(Boran.name(), "SILVER STORM");
        for (hero, rival) in [(Boran, Scorch), (Scorch, Boran)] {
            let (mut game, mut scene) = start_game();
            game.twin = true;
            game.solo.roster.cursor = hero;
            game.bot_hero = rival;
            game.action = BOTS_3V3;
            game.update(&mut scene, art(), &Keys::default(), 0., 1. / 60.);
            let d = &game.six.as_ref().unwrap().view;
            assert!(d.siege.is_some());
            assert_eq!(d.players[0].roster.hero(), hero);
            assert_eq!(d.players[1].roster.hero(), rival);
            let storm = d.players.iter().find(|f| f.roster.hero() == Boran).unwrap();
            let model = storm.roster.boran.model(&storm.roster.a);
            assert!(art().defs[model.def].id.starts_with("boran-"));
        }
    }

    #[test]
    fn arena_bot_is_optional_reselectable_and_independent_from_twin_gates() {
        let (mut g, mut scene) = start_game();
        let mut ui = Ui::default();
        assert_eq!(g.opponent(), None);
        ui.clear([800., 450.]);
        g.ui(
            &mut ui,
            &UiInput {
                pointer: Some([257., 432.]),
                click: true,
                ..Default::default()
            },
        );
        assert_eq!(g.opponent(), Some(Colossus));
        let mut cycle = Keys::default();
        cycle.hero.spar = true;
        for hero in [Bekonto, StarBoy, Elder, Saya] {
            g.update(&mut scene, art(), &cycle, 0., 1. / 60.);
            assert_eq!(g.opponent(), Some(hero));
        }
        let mut pick = Keys::default();
        pick.hero.number = 1;
        g.update(&mut scene, art(), &pick, 0., 1. / 60.);
        let duel = &g.battle.as_ref().unwrap().view;
        assert_eq!(
            duel.players.each_ref().map(|p| p.roster.hero()),
            [Kumbaba, Saya]
        );
        assert!(duel.siege.is_none());
        let mut leave = Keys::default();
        leave.hero.online = 3;
        g.update(&mut scene, art(), &leave, 0., 1. / 60.);
        assert!(g.solo.roster.picking && g.room.is_none() && g.battle.is_none());
        assert_eq!(g.solo.roster.cursor, Kumbaba);
        let mut tab = Keys::default();
        tab.hero.tab = true;
        g.update(&mut scene, art(), &tab, 0., 1. / 60.);
        assert_eq!(g.opponent(), Some(Colossus));
        g.update(&mut scene, art(), &tab, 0., 1. / 60.);
        assert_eq!(g.opponent(), Some(Saya));
        let mut practice = Keys::default();
        practice.hero.selector = true;
        g.update(&mut scene, art(), &practice, 0., 1. / 60.);
        assert!(g.solo.roster.picking && g.opponent().is_none());
        pick.hero.number = 0;
        pick.hero.choose = 8;
        g.update(&mut scene, art(), &pick, 0., 1. / 60.);
        assert!(g.room.is_none() && g.battle.is_none() && !g.solo.roster.picking);
        assert_eq!(g.solo.roster.hero(), Saya);
    }

    fn open_pause_and_click_menu(g: &mut Game, size: V, pointer: V) {
        let mut ui = Ui::default();
        ui.clear(size);
        let back = UiInput { back: true, ..Default::default() };
        assert!(g.ui(&mut ui, &back) == app::Ask::Nothing);
        assert!(g.settings.open);
        ui.clear(size);
        let click = UiInput { click: true, pointer: Some(pointer), ..Default::default() };
        assert!(g.ui(&mut ui, &click) == app::Ask::Nothing);
        assert!(!g.settings.open);
        assert_eq!(g.action, 3);
    }

    #[test]
    fn practice_menu_returns_to_picker_and_can_start_again() {
        let (mut g, mut scene) = start_game();
        let dt = 1. / 60.;
        let mut keys = Keys::default();
        for hero in HEROES {
            keys.hero.number = hero as u8 + 1;
            g.update(&mut scene, art(), &keys, 0., dt);
            assert_eq!(g.options().hero, Some(hero));
            assert!(g.room.is_none());
            open_pause_and_click_menu(&mut g, [320., 180.], [62., 162.]);
            let mut held = Keys::default();
            held.hero.attack_held = true;
            held.primary = true;
            g.update(&mut scene, art(), &held, 0., dt);
            assert!(g.options().picker && g.solo.roster.wait_click);
            assert_eq!(g.solo.roster.cursor, hero);
            g.update(&mut scene, art(), &Keys::default(), 0., dt);
            assert!(g.options().picker && g.solo.roster.queued.is_none());
        }
    }

    #[test]
    fn f9_leaves_live_or_paused_practice_even_during_flurry() {
        for paused in [true, false] {
            let (mut g, mut scene) = start_game();
            let mut keys = Keys::default();
            keys.hero.number = Kumbaba as u8 + 1;
            g.update(&mut scene, art(), &keys, 0., STEP);
            keys = Keys::default();
            keys.secondary = true;
            g.solo.combat.target = Some(1);
            g.update(&mut scene, art(), &keys, 0., STEP);
            assert!(g.solo.ward.flurry_active());
            g.settings.open = paused;
            keys = Keys::default();
            keys.hero.online = 3;
            g.update(&mut scene, art(), &keys, 0., STEP);
            assert!(g.options().picker && !g.settings.open);
            assert!(!g.solo.ward.flurry_active());
            keys = Keys::default();
            keys.hero.number = Ghoul as u8 + 1;
            g.update(&mut scene, art(), &keys, 0., STEP);
            assert_eq!(g.options().hero, Some(Ghoul));
        }
    }

    #[test]
    fn pause_menu_leaves_bot_matches_join_screen_and_results() {
        let (mut g, mut scene) = start_game();
        for (twin, mode) in [(false, 0), (true, 0), (true, BOTS_2V2), (true, BOTS_3V3), (false, 2)] {
            g.twin = twin;
            g.arena_opponent = Some(Scorch);
            let mut keys = Keys::default();
            if mode == 0 {
                keys.hero.number = 1;
            } else {
                g.action = mode;
            }
            g.update(&mut scene, art(), &keys, 0., STEP);
            assert!(g.room.is_some());
            match mode {
                BOTS_2V2 => g.four.as_mut().unwrap().view.phase = Phase::Won(0),
                BOTS_3V3 => g.six.as_mut().unwrap().view.phase = Phase::Live(LIMIT),
                2 => assert!(g.options().online && !g.in_match()),
                _ => assert!(g.battle.is_some()),
            }
            // Click the left footer button in the expanded audio menu. The
            // hero switcher adds 96 pixels to the centered panel's height.
            let y = if g.options().hero.is_some() { 390. } else { 342. };
            open_pause_and_click_menu(&mut g, [800., 450.], [207., y]);
            g.update(&mut scene, art(), &Keys::default(), 0., STEP);
            assert!(g.options().picker && !g.in_match() && g.saved.is_none());
        }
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
        tab.hero.tab = true;
        g.update(&mut scene, art(), &tab, 0., 1. / 60.);
        assert!(g.twin && g.room.is_none());
        for (x, wanted) in [(306., false), (490., true)] {
            ui.clear([802., 452.]);
            g.ui(
                &mut ui,
                &UiInput {
                    pointer: Some([x, 45.]),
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
        // A portrait binds all three bot buttons. Only the chosen button starts play.
        ui.clear([802., 452.]);
        g.ui(
            &mut ui,
            &UiInput {
                pointer: Some([221., 132.]),
                click: true,
                moved: true,
                ..Default::default()
            },
        );
        g.update(&mut scene, art(), &Keys::default(), 0., 1. / 60.);
        assert!(g.room.is_none() && !g.in_match());
        assert_eq!(g.solo.roster.cursor, Kumbaba);
        ui.clear([802., 452.]);
        g.ui(
            &mut ui,
            &UiInput {
                pointer: Some([82., 432.]),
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
    fn varek_whipnado_bell_pursuit_and_vault_can_be_learned_and_cast_over_the_input_stream() {
        for slot in [B, R, SHIFT, JUMP] {
            let (mut game, _) = start_game();
            game.twin = true;
            let mut m = Match::on_map(art(), [Varek, Scorch], 0, true).unwrap();
            m.view.phase = Phase::Live(LIMIT);
            if slot == R {
                let p = &mut m.view.siege.as_mut().unwrap().progress[0];
                p.gain(0, progression::THRESHOLDS[progression::ULT_LEVEL - 1]);
                for learned in [Q, E, B] {
                    assert!(p.learn_for(Varek, learned));
                }
            }
            let mut key = Keys::default();
            key.secondary = slot == R;
            key.skills[2] = slot == B;
            key.hero.guard_held = slot == B;
            key.hero.dash = slot == SHIFT;
            key.hero.jump = slot == JUMP;

            // Ctrl buys a slot without consuming its first cast.
            key.sprint = true;
            game.gather(&m, &key, 0.);
            let purchase = std::mem::take(&mut game.input);
            assert_eq!(purchase.learn_slot(), Some(slot));
            m.view
                .step(&mut m.boards, art(), [purchase, Command::default()]);
            let p = m.view.siege.as_ref().unwrap().progress[0];
            assert!(p.has(slot));
            assert_eq!(p.points(), 0);
            assert_eq!(m.view.players[0].action_counts(), [0; 8]);

            // A new press crosses the same quantised path as a network match.
            key.sprint = false;
            key.mv = [1., 0.];
            game.aim.heading = Some([0., 1.]);
            game.aim.point = Some(add(m.view.players[0].position, [0., 220.]));
            game.gather(&m, &key, 0.);
            if slot == R {
                // A faster render tick may see a new cursor before the cast is sent.
                game.aim.heading = Some([1., 0.]);
                game.aim.point = Some(add(m.view.players[0].position, [220., 0.]));
                game.gather(&m, &Keys::default(), 0.);
            }
            let packet = game.input.encode(2, 1, 0);
            let command = Command::decode(packet, 2).unwrap().0;
            assert_eq!(command.keys().secondary, slot == R);
            assert_eq!(command.keys().skills[2], slot == B);
            assert_eq!(command.keys().hero.dash, slot == SHIFT);
            assert_eq!(command.keys().hero.jump, slot == JUMP);
            let held = command.hold().keys();
            assert!(!held.secondary && !held.skills[2] && !held.hero.dash && !held.hero.jump);
            m.view
                .step(&mut m.boards, art(), [command, Command::default()]);
            let r = &m.view.players[0].roster;
            assert_eq!(r.a.uses[slot], 1);
            if slot == R {
                assert!(command.aim_from(r.a.p).unwrap()[1] > 0.99);
                assert!(r.varek.cast.is_some_and(|c| c.kind == varek::Move::Bell));
                assert_eq!(r.a.total[R], varek::BELL_CD);
            } else if slot == B {
                assert!(r
                    .varek
                    .cast
                    .is_some_and(|c| c.kind == varek::Move::Whipnado));
            } else if slot == SHIFT {
                assert!(r.varek.cast.is_some_and(|c| c.axis[0] > 0.99));
                assert_eq!(r.a.charges[SHIFT], Some(1));
                assert_eq!(r.a.total[SHIFT], 4.5);
            } else if slot == JUMP {
                // The ground jump is free. Only a fresh press in the air starts Vault.
                assert!(r.a.z > 0.);
                for _ in 0..5 {
                    m.view
                        .step(&mut m.boards, art(), [command.hold(), Command::default()]);
                }
                assert_eq!(m.view.players[0].action_counts()[JUMP], 1);
                m.view
                    .step(&mut m.boards, art(), [command, Command::default()]);
                let r = &m.view.players[0].roster;
                assert_eq!(r.a.uses[JUMP], 2);
                assert!(r.varek.cast.is_some_and(|c| c.kind == varek::Move::Vault));
            }
        }
    }

    #[test]
    fn skill_icons_and_control_shortcuts_buy_one_point_and_never_cast_on_purchase() {
        for (h, size, point) in [
            (Scorch, [800., 450.], [375., 404.]),
            (Kumbaba, [480., 270.], [200., 238.]),
            (Varek, [800., 450.], [375., 404.]),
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
            let p = d.siege.as_ref().unwrap().progress[0];
            assert!(p.has(R));
            assert_eq!(p.points(), 2);
            assert_eq!(d.players[0].action_counts(), [0; 8]);
        }
    }

    #[test]
    fn rematch_centers_every_portrait_and_labels_the_clickable_varek_with_nine() {
        let (mut g, mut scene) = start_game();
        g.room = Some(Room::new(Scorch, 0));
        g.enter(&mut scene, art(), Colossus).unwrap();
        g.battle.as_mut().unwrap().view.phase = Phase::Won(0);
        let mut ui = Ui::default();
        for size in [[320., 180.], [440., 270.], [500., 300.], [800., 450.]] {
            let full = size[0] >= 500. && size[1] >= 300.;
            let mut digit = Ui::default();
            if full {
                crate::realm::body(&mut digit, 0., 0., 7., crate::realm::GREY, "9", 0);
            } else {
                digit.text(0., 0., 1., [255; 4], "9");
            }
            g.rematch = None;
            ui.clear(size);
            g.ui(&mut ui, &UiInput::default());
            // The full-size results screen centers its portraits on the entire
            // lower backdrop. Compact layouts still use the inset dialog.
            let background = if full { [6, 7, 24, 255] } else { interface::INK };
            let [panel, _, width, _] = ui
                .quads
                .iter()
                .rev()
                .find(|q| q.colour == background && q.rect[3] > 120.)
                .unwrap()
                .rect;
            if full {
                assert_eq!([panel, width], [0., size[0]]);
            }
            let (stride, tile) = if full { (64., 64.) } else { (144., 40.) };
            let cards = HEROES.map(|hero| {
                ui.quads
                    .iter()
                    .rev()
                    .find(|q| q.uv[0] == hero as usize as f32 * stride && q.uv[2..] == [tile, tile])
                    .unwrap()
                    .rect
            });
            let [x, y, w, h] = cards[Varek as usize];
            let left = cards[0][0] - panel;
            let last = cards.last().unwrap();
            let right = panel + width - last[0] - last[2];
            assert!(left > 0. && right > 0. && (right - left).abs() <= 1.);
            assert!(cards
                .windows(2)
                .all(|pair| pair[0][0] + pair[0][2] < pair[1][0]));
            let labels: Vec<_> = ui
                .quads
                .iter()
                .filter(|q| {
                    if !(x..x + w).contains(&q.rect[0]) { return false; }
                    if full {
                        // Only the foreground glyph, not its offset shadow.
                        q.colour == crate::realm::GREY && (y + h + 5. ..= y + h + 8.).contains(&q.rect[1])
                    } else {
                        q.rect[1] == y + h + 4.
                    }
                })
                .map(|q| q.uv)
                .collect();
            assert_eq!(labels, [digit.quads.last().unwrap().uv]);
            ui.clear(size);
            g.ui(
                &mut ui,
                &UiInput {
                    pointer: Some([x + w * 0.5, y + h * 0.5]),
                    click: true,
                    ..Default::default()
                },
            );
            assert_eq!(g.rematch, Some(Varek));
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
    fn tempest_brace_against_the_practice_bots_charged_cannon() {
        // Start charging early to reach Star Boy's second pip (the first
        // now only shoves). Release at the normal bot frame 191 and fire after
        // its windup. Both Q timings still have a visible sphere at impact.
        for (press, braced) in [(165, false), (193, true)] {
            let (mut d, mut boards) = Duel::new(art(), [WindDancer, StarBoy]).unwrap();
            d.phase = Phase::Live(LIMIT);
            // Isolate the interrupt from kiting and the opening volley. Keep
            // the muzzle in range even as Tempest pushes Star Boy back.
            d.stage([add(HOME, [-90., 0.]), add(HOME, [90., 0.])]);
            d.frame = 110;
            let mut hit = false;
            for frame in 110..225 {
                let mut bot = sparring_star(&d);
                if frame < 134 {
                    let mut windup = Keys::default();
                    windup.hero.guard_held = true;
                    bot = Command::from_keys(&windup, 0., Some([-1., 0.]), Some(HOME), true);
                }
                bot.mv = [0, 0];
                let mut k = Keys::default();
                k.secondary = frame == 134;
                k.skills[0] = frame == press;
                let from = d.players[0].position;
                let to = d.players[1].position;
                let cmd = Command::from_keys(&k, 0., Some(towards(from, to)), Some(to), true);
                let old_hp = d.players[0].roster.a.hp;
                d.step(&mut boards, art(), [cmd, bot]);
                let caster = &d.players[0].roster;
                if old_hp - caster.a.hp > 30. {
                    assert_eq!(old_hp - caster.a.hp, 47.);
                    assert_eq!(caster.tumbling(), !braced);
                    assert_eq!(caster.wind.storm.fraction() > 0., braced);
                    assert_eq!(caster.a.last == "BRACED", braced);
                    hit = true;
                }
            }
            assert!(hit);
            assert_eq!(d.players[0].action_counts()[Q], 1);
            assert_eq!(d.players[0].action_counts()[R], 1);
            assert_eq!(d.players[0].roster.wind.storm.fraction() > 0., braced);
        }
    }

    #[test]
    fn tempest_practice_waits_for_input_kites_fires_and_resets() {
        let mut args = app::parse_with(DIRS, std::iter::empty(), HELP).unwrap();
        args.scene = Some("wind-duel".into());
        let (mut scene, f) = start();
        let mut game = Game::new(f, art(), &args, &mut scene).unwrap();
        let mut ui = Ui::default();
        ui.clear([900., 530.]);
        game.battle_ui(&mut ui, &UiInput::default());
        let tick = |game: &mut Game, scene: &mut Scene, k: Keys| {
            game.update(scene, art(), &k, 0., 1. / 60.);
        };
        tick(&mut game, &mut scene, Keys::default());
        let m = game.battle.as_ref().unwrap();
        assert_eq!(m.view.frame, 0);
        let spawn = m.view.players[1].position;
        tick(
            &mut game,
            &mut scene,
            Keys {
                secondary: true,
                ..Default::default()
            },
        );
        for _ in 0..120 {
            tick(&mut game, &mut scene, Keys::default());
        }
        let m = game.battle.as_ref().unwrap();
        assert_eq!(m.view.players[0].action_counts()[R], 1);
        assert!(m.view.players[1].action_counts()[L] > 0);
        assert!(dist(spawn, m.view.players[1].position) > 40.);
        assert!(m.view.players[1].roster.a.hp < StarBoy.hp());
        let mut k = Keys::default();
        k.hero.reset = true;
        tick(&mut game, &mut scene, k);
        let d = &game.battle.as_ref().unwrap().view;
        assert_eq!(d.frame, 0);
        assert_eq!(d.players[1].position, spawn);
        assert_eq!(d.players[1].roster.a.hp, StarBoy.hp());
        assert!(d.players[0].roster.a.ready(R));
    }

    #[test]
    fn liora_launches_into_practice_arena_and_both_twin_gates_sizes() {
        for stage in ["liora", "liora-bot", "liora-gates", "siege-3v3-liora"] {
            let args = app::parse_with(
                DIRS,
                ["--scene", stage].into_iter().map(String::from),
                HELP,
            ).unwrap();
            let (mut scene, field) = setup(art(), &args).unwrap();
            let game = Game::new(field, art(), &args, &mut scene).unwrap();
            if stage == "liora" {
                assert_eq!(game.solo.roster.hero(), WindDancer);
                assert!(!game.solo.roster.picking);
            } else if stage == "siege-3v3-liora" {
                let view = &game.six.as_ref().unwrap().view;
                assert!(view.siege.is_some());
                assert_eq!(view.players[0].roster.hero(), WindDancer);
            } else {
                let view = &game.battle.as_ref().unwrap().view;
                assert_eq!(view.players[0].roster.hero(), WindDancer);
                assert_eq!(view.siege.is_some(), stage == "liora-gates");
            }
        }
    }

    #[test]
    fn liora_shortcut_opens_practice_and_keeps_her_selected() {
        let (mut g, mut scene) = start_game();
        let mut keys = Keys::default();
        keys.hero.choose = WindDancer as u8 + 1;
        g.update(&mut scene, art(), &keys, 0., 1. / 60.);
        assert_eq!(g.solo.roster.hero(), WindDancer);
        assert!(g.room.is_none() && g.battle.is_none());
        assert_eq!(g.solo.action_counts(), [0; 8]);
        let mut menu = Keys::default();
        menu.hero.selector = true;
        g.update(&mut scene, art(), &menu, 0., 1. / 60.);
        assert_eq!(g.solo.roster.cursor, WindDancer);
    }
    #[test]
    fn menu_actions_and_skipping_a_cinematic_never_open_a_room() {
        let (mut g, mut scene) = start_game();
        let objects = scene.objects.len();
        let mut ui = Ui::default();
        for (x, id) in [(401., 1), (544., 2), (687., 4)] {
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
    fn colossus_click_on_each_block_survives_a_rotated_view_and_two_render_frames() {
        let (mut g, _) = start_game();
        let mut m = Match::new(art(), [Colossus, Scorch], 0).unwrap();
        let foe = add(HOME, [345., 0.]);
        m.view.phase = Phase::Live(LIMIT);
        m.view.stage([HOME, foe]);
        let mut key = Keys::default();
        key.skills[0] = true;
        let q = Command::from_keys(&key, 0., Some([1., 0.]), Some(foe), false);
        for n in 0..87 {
            m.view.step(
                &mut m.boards,
                art(),
                [
                    if n == 0 { q } else { Command::default() },
                    Command::default(),
                ],
            );
        }
        let a = &m.view.players[0].roster.a;
        assert_eq!(a.ice_wall.standing().count(), 3);
        for angle in [0., 1.1, 2.4] {
            g.camera.angle = angle;
            g.camera.tilt = 24.;
            g.camera.zoom = 0.76;
            g.camera.center = HOME;
            let mut ui = Ui::default();
            ui.clear(g.size);
            ui.view.center = app::whole(HOME);
            ui.view.angle = angle;
            (ui.view.squash, ui.view.rise) = app::tilted(24.);
            ui.zoom = g.camera.zoom;
            for (slot, at, _) in a.ice_wall.standing() {
                g.input = Command::default();
                // Hover is stale. Use the actual press, then move the
                // pointer before the next simulation frame.
                g.aim.heading = Some([1., 0.]);
                g.aim.point = Some(foe);
                let mut click = Keys {
                    primary: true,
                    ..Keys::default()
                };
                click.hero.click_at = Some(ui.over(at, 42. / susuki::scene::SLICE_THICK));
                g.gather(&m, &click, angle);
                g.gather(&m, &Keys::default(), angle);
                let cmd = Command::decode(g.input.encode(3, 0, 0), 3).unwrap().0;
                let axis = cmd.aim_from(HOME).unwrap();
                assert_eq!(a.ice_wall.target(HOME, axis), Some(slot), "{angle} {slot}");
                assert!(cmd.keys().primary);
            }
        }
    }

    #[test]
    fn ghoul_self_margin_accepts_near_misses_but_yields_to_enemy_clicks() {
        let mut m = Match::new(art(), [Ghoul, Scorch], 0).unwrap();
        let me = &mut m.view.players[0].combat;
        let mut ui = Ui::default();
        ui.clear([800., 450.]);
        ui.view.center = HOME;
        (ui.view.squash, ui.view.rise) = app::tilted(33.);
        for zoom in [0.8, 1., 1.3] {
            ui.zoom = zoom;
            let chest = ui.over(HOME, 42. / susuki::scene::SLICE_THICK);
            let mut hover = |offset: V, target: V| {
                let input = UiInput {
                    pointer: Some(add(chest, mul(offset, zoom))),
                    moved: true,
                    ..Default::default()
                };
                me.pointer_at(&mut ui, &input, HOME, [target], false);
                (me.over_self, me.direct_self)
            };
            for delta in [[38., 0.], [-38., 0.], [0., -46.], [0., 54.]] {
                assert_eq!(hover(delta, ABSENT), (true, false));
            }
            assert_eq!(hover([38., 0.], add(HOME, [38., 0.])), (false, false));
            assert_eq!(hover([46., 0.], ABSENT), (false, false));
        }
    }

    #[test]
    fn ghoul_self_order_survives_overlap_and_a_later_cursor_move() {
        let (mut g, _) = start_game();
        let mut m = Match::new(art(), [Ghoul, Scorch], 0).unwrap();
        let target = add(HOME, [16., 0.]);
        m.view.phase = Phase::Live(LIMIT);
        m.view.stage([HOME, target]);
        let order = kit_tests::at(B, target);
        kit_tests::play(&mut m.view, &mut m.boards, 0, order, 48);
        let mut ui = Ui::default();
        ui.clear([800., 450.]);
        ui.view.center = HOME;
        ui.view.angle = 0.52;
        (ui.view.squash, ui.view.rise) = app::tilted(33.);
        ui.zoom = 1.3;
        let chest = ui.over(HOME, 42. / susuki::scene::SLICE_THICK);
        let me = &mut m.view.players[0];
        me.combat.pointer_at(&mut ui, &UiInput { pointer: Some(chest), moved: true, ..Default::default() }, HOME, [target], false);
        assert_eq!(me.combat.target, Some(0));
        assert!(me.combat.over_self);
        g.aim.over_self = me.combat.over_self;
        g.aim.lock = true;
        g.aim.point = Some(target);
        g.gather(&m, &order.keys(), 0.);
        g.aim.over_self = false;
        g.gather(&m, &Keys::default(), 0.);
        let cmd = Command::decode(g.input.encode(7, 0, 0), 7).unwrap().0;
        assert_eq!(cmd.buttons & (LOCK | AIM), 0);
        kit_tests::play(&mut m.view, &mut m.boards, 0, cmd, 1);
        assert!(m.view.players[0].roster.master.hunt_ready());
        assert_eq!(m.view.players[0].roster.a.last, "FOLLOW");
    }

    #[test]
    fn ghoul_keeps_the_pressed_target_and_direction_until_the_wire_tick() {
        let (mut g, _) = start_game();
        let mut m = Match::new(art(), [Ghoul, Scorch], 0).unwrap();
        let target = add(HOME, [193., 37.]);
        m.view.phase = Phase::Live(LIMIT);
        m.view.stage([HOME, target]);
        for slot in [B, Q, E, C] {
            let k = kit_tests::at(slot, target).keys();
            g.input = Command::default();
            g.aim.heading = Some(towards(HOME, target));
            g.aim.point = Some(target);
            g.aim.lock = slot != E;
            let floor = add(target, [14., -47.]);
            g.aim.ground = Some(floor);
            g.gather(&m, &k, 0.);
            g.aim.ground = None;
            g.aim.point = Some(add(HOME, [-200., 30.]));
            g.aim.lock = !g.aim.lock;
            g.gather(&m, &Keys::default(), 0.);
            let cmd = Command::decode(g.input.encode(7, 0, 0), 7).unwrap().0;
            assert_ne!(cmd.buttons & (1 << slot), 0);
            assert_eq!(cmd.buttons & LOCK != 0, !matches!(slot, E | C));
            assert_eq!(add(HOME, cmd.point.map(|d| d as f32 / POINT_SCALE)), if slot == C { floor } else { target });
        }
    }

    #[test]
    fn rampage_press_survives_camera_rotation_hover_and_an_extra_render_frame() {
        fn run<const N: usize>(heroes: [Hero; N], siege: bool, angle: f32) {
            let (mut g, _) = start_game();
            let mut m = sync::Simulation::on_map(art(), heroes, 0, siege).unwrap();
            if let Some(map) = &mut m.view.siege {
                map.progress.fill(progression::Progress::complete());
            }
            let center = if siege { siege::at(0., -siege::ROAD) } else { HOME };
            let start = add(center, [-300., 0.]);
            m.view.stage(std::array::from_fn(|i| {
                if i == 0 { start } else { add(center, [-450. + i as f32 * 75., 210.]) }
            }));
            m.view.phase = Phase::Live(LIMIT);
            g.camera.angle = angle;
            g.camera.center = add(start, [65., -95.]);
            g.camera.tilt = 37.;
            g.camera.zoom = 0.85;
            // Stale hover and the walking direction both disagree with the press.
            g.aim.heading = Some([-1., 0.]);
            g.aim.point = Some(m.view.players[1].position);
            g.aim.lock = true;
            let mut keys = Keys::default();
            keys.hero.dash = true;
            keys.mv = [-1., 0.];
            keys.hero.dash_at = Some(g.press_view().over(
                add(start, [235., 0.]),
                42. / susuki::scene::SLICE_THICK,
            ));
            g.gather(&m, &keys, angle);
            g.aim.heading = Some([0., -1.]);
            g.aim.point = Some(add(start, [0., -170.]));
            g.gather(&m, &Keys::default(), angle);
            let cmd = Command::decode(g.input.encode(3, 0, 0), 3).unwrap().0;
            assert!(cmd.keys().hero.dash && cmd.buttons & LOCK == 0);
            assert!(cmd.aim_from(start).unwrap()[0] > 0.999);
            super::super::kit_tests::play(&mut m.view, &mut m.boards, 0, cmd, 65);
            assert!(dist(m.view.players[0].position, add(start, [600., 0.])) < 6.);
            assert_eq!(m.view.players[0].action_counts()[SHIFT], 1);
        }
        run([Boran, Scorch], false, 0.);
        run([Boran, Scorch, Saya, Varek], false, 1.1);
        run([Boran, Scorch, Saya, Varek, Elder, Colossus], true, 2.4);
    }

    #[test]
    fn rampage_buffered_just_before_landing_keeps_the_shift_direction() {
        let (mut g, _) = start_game();
        let mut m = sync::Simulation::on_map(art(), [Boran, Scorch], 0, false).unwrap();
        let start = add(HOME, [-300., 0.]);
        m.view.stage([start, add(HOME, [-300., 225.])]);
        m.view.phase = Phase::Live(LIMIT);
        let mut jump = Keys::default();
        jump.hero.jump = true;
        let cmd = Command::free_point(&jump, HOME);
        super::super::kit_tests::play(&mut m.view, &mut m.boards, 0, cmd, 45);
        assert!(m.view.players[0].roster.height() > 0.);

        g.camera.center = start;
        g.aim.heading = Some([-1., 0.]);
        g.aim.point = Some(add(start, [-100., 0.]));
        let mut keys = Keys::default();
        keys.hero.dash = true;
        keys.hero.dash_at = Some(g.press_view().over(
            add(start, [235., 0.]),
            42. / susuki::scene::SLICE_THICK,
        ));
        g.gather(&m, &keys, 0.);
        g.gather(&m, &Keys::default(), 0.);
        let cmd = Command::decode(g.input.encode(46, 0, 0), 46).unwrap().0;
        assert!(cmd.aim_from(start).unwrap()[0] > 0.999);
        super::super::kit_tests::play(&mut m.view, &mut m.boards, 0, cmd, 80);
        assert_eq!(m.view.players[0].action_counts()[SHIFT], 1);
        assert!(dist(m.view.players[0].position, add(start, [600., 0.])) < 6.);
    }

    #[test]
    fn practice_rampage_uses_shift_pointer_even_between_physics_steps() {
        let (mut g, mut scene) = start_game();
        g.solo.select(&mut scene, art(), Boran, true);
        g.solo.roster.picking = false;
        g.solo.free_center = Some(HOME);
        g.solo.yaw = facing([-1., 0.]);
        let start = g.solo.position;
        let mut ui = g.press_view();
        ui.view.center = app::whole(HOME);
        ui.zoom = g.solo.court_zoom;
        let mut keys = Keys::default();
        keys.mv = [-1., 0.];
        keys.hero.dash = true;
        keys.hero.dash_at = Some(ui.over(add(start, [175., 0.]), 42. / susuki::scene::SLICE_THICK));
        g.update(&mut scene, art(), &keys, 0., 0.);
        g.solo.combat.aim = Some([0., 1.]);
        for _ in 0..27 {
            g.update(&mut scene, art(), &Keys::default(), 0., 1. / 60.);
        }
        let delta = sub(g.solo.position, start);
        assert!(delta[0] > 220. && delta[1].abs() < 3., "{delta:?}");
    }

    #[test]
    fn silver_storm_recasts_preserve_the_pressed_cursor_in_group_packets() {
        fn run<const N: usize>(heroes: [Hero; N], siege: bool, use_mouse: bool) {
            let (mut game, _) = start_game();
            let mut m = sync::Simulation::on_map(art(), heroes, 0, siege).unwrap();
            let origin = if siege { siege::at(0., -siege::ROAD) } else { HOME };
            if let Some(map) = &mut m.view.siege {
                map.progress.fill(progression::Progress::complete());
            }
            let place = std::array::from_fn(|i| {
                if i == 0 { origin }
                else if i == N - 1 { add(origin, [96., 0.]) }
                else { add(origin, [-200. - 80. * i as f32, 0.]) }
            });
            m.view.stage(place);
            m.view.phase = Phase::Live(LIMIT);
            let step = |m: &mut sync::Simulation<N>, cmd: Command| {
                let mut cmds = [Command::default(); N];
                cmds[0] = cmd;
                m.view.step(&mut m.boards, art(), cmds);
            };
            let mut recast = |m: &sync::Simulation<N>, keys: Keys| {
                let at = add(origin, [0., 160.]);
                game.aim = Cursor { ground: None, over_self: false, point: Some(at), heading: Some([-1., 0.]), lock: true };
                game.gather(m, &keys, 0.);
                // A faster render loop can move the cursor before the next network frame.
                game.aim.point = Some(add(origin, [300., 0.]));
                game.gather(m, &Keys::default(), 0.);
                let packet = std::mem::take(&mut game.input).encode(20, 1, 0);
                let cmd = Command::decode(packet, 20).unwrap().0;
                assert!(cmd.unassisted());
                assert!(dist(add(HOME, cmd.point.map(|d| d as f32 / POINT_SCALE)), at) < 0.2);
                cmd
            };
            let mut keys = Keys::default();
            keys.skills[1] = true;
            step(&mut m, Command::free_point(&keys, place[N - 1]));
            for _ in 1..34 {
                step(&mut m, Command::default());
            }
            assert!(m.view.captured(N - 1));
            keys.skills[1] = !use_mouse;
            keys.primary = use_mouse;
            let throw = recast(&m, keys);
            step(&mut m, throw);
            for _ in 1..62 {
                step(&mut m, Command::default());
            }
            assert!(!m.view.captured(N - 1));
            assert_eq!(m.view.players[0].action_counts()[L], 0);
            assert!(m.view.players[N - 1].position[1] > origin[1] + 85.);
            let mut jump = Keys::default();
            jump.hero.jump = true;
            step(&mut m, Command::free_point(&jump, place[N - 1]));
            for _ in 1..27 {
                step(&mut m, Command::default());
            }
            assert!(m.view.players[0].roster.height() > 0.);
            let spring = recast(&m, jump);
            assert!(spring.keys().hero.jump);
        }
        run([Boran, Scorch, Saya, Varek], false, true);
        run([Boran, Scorch, Saya, Varek], true, false);
        run([Boran, Scorch, Saya, Varek, Elder, Colossus], true, true);
    }

    #[test]
    fn varek_ground_toss_preserves_the_pressed_point_and_explicit_lock_on_the_wire() {
        let (mut g, _) = start_game();
        let mut m = Match::new(art(), [Varek, Scorch], 0).unwrap();
        let floor = add(HOME, [110., -8.]);
        m.view.phase = Phase::Live(LIMIT);
        m.view.stage([HOME, add(HOME, [110., 0.])]);
        for lock in [false, true] {
            let mut k = Keys::default();
            k.skills[1] = true;
            g.input = Command::default();
            g.aim.heading = Some([0., 1.]);
            g.aim.point = Some(floor);
            g.aim.lock = lock;
            g.gather(&m, &k, 0.8);
            g.aim.point = Some(add(HOME, [-200., 30.]));
            g.aim.lock = !lock;
            g.gather(&m, &Keys::default(), 0.8);
            let cmd = Command::decode(g.input.encode(7, 0, 0), 7).unwrap().0;
            assert!(cmd.keys().skills[1]);
            assert_eq!(cmd.unassisted(), !lock);
            assert_eq!(cmd.buttons & LOCK != 0, lock);
            assert_eq!(add(HOME, cmd.point.map(|d| d as f32 / POINT_SCALE)), floor);
        }
    }

    #[test]
    fn varek_ground_toss_keeps_free_aim_when_whipnado_or_bell_shares_its_input_tick() {
        let (mut g, _) = start_game();
        g.twin = true;
        let mut m = Match::on_map(art(), [Varek, Scorch], 0, true).unwrap();
        m.view.phase = Phase::Live(LIMIT);
        m.view.siege.as_mut().unwrap().progress[0] = progression::Progress::complete();
        let victim = siege::at(0., -siege::ROAD);
        m.view.stage([add(victim, [-182., 0.]), victim]);
        // Inside the map's soft targeting margin, but no explicit lock.
        let floor = add(victim, [0., 18.]);
        for (split, bell) in [(false, false), (true, false), (false, true), (true, true)] {
            g.input = Command::default();
            g.aim.point = Some(floor);
            g.aim.heading = Some([0., 1.]);
            g.aim.lock = false;
            let mut k = Keys::default();
            k.skills[1] = true;
            k.skills[2] = !split && !bell;
            k.secondary = !split && bell;
            g.gather(&m, &k, 0.);
            if split {
                k.skills[1] = false;
                k.skills[2] = !bell;
                k.secondary = bell;
                g.aim.point = Some(victim);
                g.aim.lock = true;
                g.gather(&m, &k, 0.);
            }
            let cmd = Command::decode(g.input.encode(8, 0, 0), 8).unwrap().0;
            assert!(cmd.keys().skills[1]);
            assert_eq!(cmd.keys().skills[2], !bell);
            assert_eq!(cmd.keys().secondary, bell);
            assert!(cmd.unassisted());
            let mut d = m.view.clone();
            d.step(&mut m.boards, art(), [cmd, Command::default()]);
            let r = &d.players[0].roster;
            assert_eq!(r.a.uses[E], 1);
            assert_eq!(r.a.uses[B], 0);
            assert_eq!(r.a.uses[R], 0);
            assert!(dist(r.varek.water.unwrap().centres[1], floor) < 0.05);
        }
        // An unavailable E must not take over Whipnado's starting direction.
        m.view.players[0].roster.a.cd[E] = 4.;
        let mut both = Keys::default();
        both.skills[1] = true;
        both.skills[2] = true;
        g.input = Command::default();
        g.aim.lock = false;
        g.aim.point = Some(add(victim, [0., 110.]));
        g.gather(&m, &both, 0.);
        assert!(!g.input.unassisted());
        m.view
            .step(&mut m.boards, art(), [g.input, Command::default()]);
        assert_eq!(m.view.players[0].roster.a.uses[B], 1);
    }

    #[test]
    fn saya_air_click_uses_the_pressed_picture_once_and_preserves_free_ground() {
        let (mut g, _) = start_game();
        let mut m = Match::new(art(), [Saya, Scorch], 0).unwrap();
        let foe = add(HOME, [96., 0.]);
        m.view.phase = Phase::Live(LIMIT);
        m.view.stage([HOME, foe]);
        m.view.players[0].roster.a.z = 75.;
        m.view.players[1].roster.a.z = 52.;
        g.camera.angle = 1.1;
        g.camera.tilt = 22.;
        g.camera.zoom = 0.74;
        g.camera.center = HOME;
        let mut ui = Ui::default();
        ui.clear(g.size);
        ui.view.center = app::whole(HOME);
        ui.view.angle = 1.1;
        (ui.view.squash, ui.view.rise) = app::tilted(22.);
        ui.zoom = 0.74;
        let click = |p| Keys {
            primary: true,
            hero: app::HeroKeys {
                click_at: Some(p),
                ..Default::default()
            },
            ..Default::default()
        };
        let at = |cmd: Command| add(HOME, cmd.point.map(|v| v as f32 / POINT_SCALE));
        let floor = add(HOME, [-128., 84.]);
        g.aim.point = Some(floor);
        let chest = ui.over(foe, (52. + 42.) / susuki::scene::SLICE_THICK);
        g.gather(&m, &click(chest), 1.1);
        let press = g.input;
        assert_eq!(at(press), foe);
        assert_eq!(press.lock(0, HOME, &m.view.snapshot(), false), Some(0));
        assert_eq!(Command::decode(press.encode(7, 2, 99), 7).unwrap().0, press);

        // A second render frame can update movement, but cannot move the tap.
        let held = Keys {
            mv: [1., 0.],
            hero: app::HeroKeys {
                attack_held: true,
                ..Default::default()
            },
            ..Default::default()
        };
        g.gather(&m, &held, 1.1);
        assert_eq!(g.input.point, press.point);
        assert_eq!(g.input.heading, press.heading);
        assert!(g.input.keys().primary && g.input.buttons & LOCK != 0);
        assert_ne!(g.input.mv, press.mv);
        g.input = g.input.hold();
        g.gather(&m, &held, 1.1);
        assert!(!g.input.keys().primary);

        g.aim.lock = true;
        g.aim.point = Some(foe);
        m.view.players[0].combat.target = Some(0);
        g.gather(&m, &click(ui.over(floor, 0.)), 1.1);
        assert_eq!(g.input.buttons & LOCK, 0);
        assert!(dist(at(g.input), floor) < 3.);
    }

    #[test]
    fn stake_stun_is_visible_above_the_victim_from_both_seats() {
        check_control_badge(Varek, C, 22, "STUNNED", 48);
    }

    #[test]
    fn forest_root_is_visible_above_the_victim_from_both_seats() {
        check_control_badge(Elder, R, 30, "ROOTED", 80);
    }

    fn check_control_badge(hero: Hero, slot: usize, windup: usize, text: &str, duration: usize) {
        use crate::roster::duel::kit_tests::{at, game, play};

        let (mut g, _) = start_game();
        g.hud = true;
        g.camera.zoom = 1.;
        let (mut d, mut b) = game([hero, Scorch], false, [[-246., 0.], O]);
        play(&mut d, &mut b, 0, at(slot, HOME), windup);
        assert!(d.control(1).held());
        g.battle = Some(Box::new(Match::from_contest(d, b, 0)));

        // Compare the rendered glyphs, not the status in the top-left panel.
        let mut sample = Ui::default();
        sample.text(0., 0., 1., interface::GOLDEN, text);
        let badge = |ui: &Ui| {
            ui.quads.windows(sample.quads.len()).find_map(|row| {
                (row[0].colour == interface::GOLDEN
                    && row.iter().zip(&sample.quads).all(|(a, b)| a.uv == b.uv))
                .then_some(row[0].rect)
            })
        };
        let mut ui = Ui::default();
        ui.view.center = app::whole(HOME);
        (ui.view.squash, ui.view.rise) = app::tilted(33.);
        for seat in 0..2 {
            g.battle.as_mut().unwrap().local = seat;
            for size in [[320., 180.], [800., 450.]] {
                ui.clear(size);
                g.battle_ui(&mut ui, &UiInput::default());
                let [x, y, ..] = badge(&ui).unwrap();
                let center = x + susuki::ui::width(text, 1.) * 0.5;
                assert!((center - size[0] * 0.5).abs() <= 1.);
                assert!(y > 0. && y + 7. < size[1] * 0.5);
            }
        }
        let m = g.battle.as_mut().unwrap();
        play(&mut m.view, &mut m.boards, 0, Command::default(), duration);
        ui.clear([800., 450.]);
        g.battle_ui(&mut ui, &UiInput::default());
        assert!(badge(&ui).is_none());
    }

    #[test]
    fn saya_arena_hover_keeps_a_selected_dive_target_until_the_click() {
        let (mut g, _) = start_game();
        g.hud = false;
        g.camera.center = HOME;
        g.camera.angle = 0.8;
        g.camera.tilt = 33.;
        g.camera.zoom = 0.8;
        let foe = add(HOME, [80., 24.]);
        let mut ui = Ui::default();
        ui.clear(g.size);
        ui.view.center = app::whole(HOME);
        ui.view.angle = g.camera.angle;
        (ui.view.squash, ui.view.rise) = app::tilted(g.camera.tilt);
        ui.zoom = g.camera.zoom;
        let chest = ui.over(foe, (42. + 36.) / susuki::scene::SLICE_THICK);
        let edge = add(chest, [28. * ui.zoom, 4. * ui.zoom]);
        let outside = add(chest, [31. * ui.zoom, 4. * ui.zoom]);
        ui.zoom = 1.;
        let mut hover = |game: &mut Game, p| {
            game.battle_ui(
                &mut ui,
                &UiInput {
                    pointer: Some(p),
                    moved: true,
                    ..Default::default()
                },
            );
            game.aim.lock
        };
        for (hero, height, siege, retain) in [
            (Saya, 70., false, true),
            (Saya, 0., false, false),
            (Scorch, 70., false, false),
            (Saya, 70., true, false),
        ] {
            let mut m = Match::on_map(art(), [Colossus, hero], 1, siege).unwrap();
            m.view.phase = Phase::Live(LIMIT);
            m.view.stage([foe, HOME]);
            m.view.players[0].roster.a.z = 36.;
            m.view.players[1].roster.a.z = height;
            g.battle = Some(Box::new(m));
            g.aim = Cursor::default();
            assert!(!hover(&mut g, edge));
            assert!(hover(&mut g, chest));
            assert_eq!(hover(&mut g, edge), retain);
            if retain {
                let m = g.battle.take().unwrap();
                let click = Keys {
                    primary: true,
                    hero: app::HeroKeys {
                        click_at: Some(edge),
                        ..Default::default()
                    },
                    ..Default::default()
                };
                g.gather(&m, &click, 0.8);
                assert_eq!(g.input.lock(1, HOME, &m.view.snapshot(), false), Some(0));
                g.battle = Some(m);
            }
            assert!(!hover(&mut g, outside));
            assert!(!hover(&mut g, edge));
        }
    }

    #[test]
    fn saya_dive_margin_is_only_for_a_visible_selected_enemy_and_loses_to_direct_hits() {
        let mut ui = Ui::default();
        ui.clear([800., 450.]);
        ui.view.center = HOME;
        ui.view.squash = 1.;
        ui.view.rise = 0.;
        let mut bodies = [Body {
            p: add(HOME, [28., 0.]),
            z: 0.,
            scale: 1.,
            hidden: false,
            alive: true,
            hero: Some(Scorch),
            pass_through: false,
        }; 4];
        bodies[1].p = HOME;
        bodies[3].alive = false;
        let p = add(ui.over(HOME, 0.), [28., 4.]);
        // Both friendly silhouettes are directly under the pointer.
        let pick = |b: &[Body], prior| dive_target(&ui, p, b, 0, true, prior);
        assert_eq!(pick(&bodies, None), None);
        assert_eq!(pick(&bodies, Some(0)), Some(HOME));
        bodies[1].hidden = true;
        assert_eq!(pick(&bodies, Some(0)), None);
        bodies[1].hidden = false;
        bodies[3].alive = true;
        bodies[3].p = add(HOME, [6., 34.]);
        assert_eq!(pick(&bodies, Some(0)), Some(bodies[3].p));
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
