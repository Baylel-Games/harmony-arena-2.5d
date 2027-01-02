//! Production entry points and deterministic, non-interactive bench scenes.
//! Only --bench/--script runs the input demonstrator. The desktop
//! shortcuts open a landing with normal controls.
use super::*;

// A single environmental one-shot. It is intentionally separate from Varek's
// bell attack and Knell's A/B cues, and uses the same effects bus as combat.
pub(super) fn temple_bell() -> &'static susuki::sound::Clip {
    static BELL: std::sync::OnceLock<susuki::sound::Clip> = std::sync::OnceLock::new();
    BELL.get_or_init(|| {
        include_bytes!("../../../../../../assets/audio/grove-bell.pcm")
            .chunks_exact(2)
            .map(|pair| i16::from_le_bytes([pair[0], pair[1]]) as f32 / 32768.)
            .collect::<Vec<_>>()
            .into()
    })
}

impl Run {
    pub(super) fn take_bell(&mut self) -> Option<(f32, f32)> {
        if !self.pending_bell
            || self.pause
            || self.tab
            || self.state != Screen::Fight
            || self.round_time < 0.26
        {
            return None;
        }
        self.pending_bell = false;
        let depth = self.stage as f32 / road::KNELL as f32;
        Some((0.092 + 0.244 * depth, 0.82 + 0.12 * depth))
    }

    pub(super) fn prepare_demo(&mut self, scene: &mut Scene, assets: &Assets) {
        let bench = self.bench.clone();
        let Some(label) = bench.strip_prefix("echo-") else {
            return;
        };
        let (mode, hero) = label.split_once('-').unwrap_or((label, ""));
        let wanted = ROSTER
            .iter()
            .position(|h| h.name().replace([' ', '\''], "").eq_ignore_ascii_case(hero));
        if let Some(i) = wanted {
            self.roster_idx = i;
            self.load_actor(scene, assets);
        }
        match mode {
            "gallery" | "guide" => {
                self.transition(Screen::Gallery);
                if let Ok(index @ 1..=8) = hero.parse::<usize>() {
                    self.choice = index - 1;
                }
            }
            "menu" => {}
            "run" => self.begin(scene, assets),
            s if s.starts_with("map") || s.starts_with("gate") || s.starts_with("route") => {
                let t = s
                    .trim_start_matches("map")
                    .trim_start_matches("gate")
                    .trim_start_matches("route");
                self.stage = t
                    .parse::<usize>()
                    .ok()
                    .filter(|n| (1..=road::COUNT).contains(n))
                    .map_or(road::STITCH, |n| n - 1);
                self.start_room = Some(self.stage);
                self.enter(scene, assets, self.hero().hp());
                if mode.starts_with("map") || mode.starts_with("route") {
                    self.overview = true;
                } else {
                    self.monsters.clear();
                    self.wave = self.room().waves.len();
                    self.kills = self.room().count() as u32;
                    self.f.position = road::at(720., 245.);
                    self.f.roster.a.p = self.f.position;
                    self.transition(Screen::Clear);
                }
                self.center = self.road_focus();
            }
            "offer" | "ranks" | "first" | "spring" | "win" | "lose" | "pause" | "details" => {
                let mode = mode.to_owned();
                self.stage = match mode.as_str() {
                    "first" => 0,
                    "ranks" => 2,
                    "details" | "win" => road::KNELL,
                    _ => road::DANCER,
                };
                self.build = Build::default();
                if mode == "ranks" {
                    self.build.skills.rank[L] = 1;
                    self.build.take(Reward::Echo(Gift::Blade));
                } else if mode != "first" {
                    self.build.skills.rank = [1, 2, 1, 0, 0, 0, 0, 0];
                    if self.stage == road::KNELL {
                        self.build.take(Reward::Special(B));
                        for g in [Gift::Blade, Gift::Storm, Gift::Storm, Gift::Ward] {
                            self.build.take(Reward::Echo(g));
                        }
                    }
                }
                self.enter(scene, assets, self.hero().hp());
                self.monsters.clear();
                self.feedback.clear();
                let cleared = self.stage
                    + usize::from(!matches!(mode.as_str(), "details" | "pause" | "lose"));
                self.kills = ROOMS[..cleared].iter().map(|r| r.count() as u32).sum();
                self.drops = self.kills / 10;
                self.collected = self.drops;
                self.elapsed = 5. * self.kills as f32;
                if mode != "offer" {
                    self.f.roster.a.hp = if mode == "first" {
                        self.hero().hp() - 18.
                    } else {
                        133.
                    };
                }
                match mode.as_str() {
                    "win" => self.transition(Screen::Victory),
                    "lose" => self.transition(Screen::Defeat),
                    "pause" | "details" => {
                        self.wave = 0;
                        self.spawn_wave();
                        self.pause = mode == "pause";
                    }
                    "first" | "ranks" | "offer" => self.offer(),
                    _ => {
                        self.f.position = add(WELL, [70., 45.]);
                        self.f.roster.a.p = self.f.position;
                        self.transition(Screen::Spring);
                    }
                }
            }
            _ => {
                if let Ok(room @ 1..=10) = mode.trim_start_matches("run").parse::<usize>() {
                    self.stage = room - 1;
                    self.kills = ROOMS[..self.stage].iter().map(|r| r.count() as u32).sum();
                    self.drops = self.kills / 10;
                    self.collected = self.drops;
                    self.enter(scene, assets, self.hero().hp());
                }
            }
        }
    }
    pub(super) fn pilot(&mut self) -> Keys {
        let mut k = Keys::default();
        self.autosteps += 1;
        if self.bench.starts_with("echo-details") {
            k.hero.tab_held = true;
        }
        if self.bench.starts_with("echo-route") {
            if let Some(mv) = self.route_opening() {
                k.mv = mv;
                return k;
            }
        } else if !self.bench.starts_with("echo-run") {
            return k;
        }
        let p = self.f.position;
        match self.state {
            Screen::Offer if self.time > 0.47 => {
                let mut best = 0;
                let mut score = 0;
                for (i, &gift) in self.offers.iter().enumerate() {
                    let rank = match gift {
                        Reward::Special(_) => 13,
                        Reward::Rank(L | B | C) => 10,
                        Reward::Rank(_) => 7,
                        Reward::Echo(gift) => match gift {
                            Gift::Feast if self.f.roster.a.hp < self.max_hp() * 0.64 => 11,
                            Gift::Blade => 10,
                            Gift::Storm => 9,
                            Gift::Ward => 8,
                            Gift::Heart => 7,
                            Gift::Thorn => 6,
                            Gift::Ash => 5,
                            Gift::Mail => 4,
                            _ => 2,
                        },
                    };
                    if rank > score {
                        score = rank;
                        best = i;
                    }
                }
                self.intent = Some(Action::Take(best));
            }
            Screen::Spring => {
                k.mv = towards(p, WELL);
                k.hero.interact = dist(p, WELL) < 99.;
            }
            Screen::Clear if road::has_gate(self.stage) => {
                let map = road::get(self.stage).unwrap();
                k.mv = towards(p, map.waypoint(p, road::GATE, RADIUS));
            }
            Screen::Fight => {
                if let Some((id, m)) = self
                    .monsters
                    .iter()
                    .enumerate()
                    .filter(|(_, m)| m.targetable())
                    .min_by(|a, b| dist(a.1.p, p).total_cmp(&dist(b.1.p, p)))
                {
                    let to = m.p;
                    let d = towards(p, to);
                    let ranged =
                        matches!(self.hero(), Abaraku | Bekonto | StarBoy | Scorch | Elder);
                    let goal = if ranged { 225. } else { 58. };
                    let mut mov = if dist(p, to) > goal { d } else { O };
                    if let Some(map) =
                        road::get(self.stage).filter(|m| m.trace(p, to, RADIUS) != to)
                    {
                        mov = towards(p, map.waypoint(p, to, RADIUS));
                    }
                    let mut jump = false;
                    for o in &self.monsters {
                        if let Some(c) = o.cast {
                            let n = towards(c.from, c.to);
                            let delta = dot(side(n), sub(p, c.from));
                            let side_step = mul(side(n), if delta < 0. { -1. } else { 1. });
                            match c.act {
                                Charge | Clap if near_segment(c.from, c.to, p) < 72. => {
                                    mov = side_step
                                }
                                Seal if c.age > 1.19 && near_segment(c.from, c.to, p) < 70. => {
                                    mov = if n == O { d } else { side_step }
                                }
                                Dive | Palm if dist(p, c.to) < 112. => {
                                    mov = if dist(p, c.to) < 1. {
                                        side(d)
                                    } else {
                                        towards(c.to, p)
                                    }
                                }
                                _ => {}
                            }
                        }
                    }
                    for h in &self.danger {
                        if let Hazard::Wave {
                            p: at,
                            r,
                            speed,
                            wait,
                            ..
                        } = h.what
                        {
                            let delta = (dist(p, at) - r) * speed.signum();
                            jump |= wait <= 0. && delta > 34. && delta < 71.;
                        }
                    }
                    k.mv = mov;
                    self.f.combat.target = Some(id);
                    self.f.combat.aim = Some(d);
                    self.f.combat.skills.ground = Some(to);
                    k.primary = self.autosteps % 13 == 0;
                    k.hero.attack_held = true;
                    k.hero.jump = jump;
                    if self.autosteps % 155 == 29 {
                        k.skills[0] = true;
                    }
                    if self.autosteps % 183 == 45 {
                        k.skills[1] = true;
                    }
                    if self.autosteps % 249 == 90 {
                        k.skills[2] = true;
                    }
                    if self.autosteps % 228 == 87 {
                        k.hero.giant = true;
                    }
                }
            }
            _ => {}
        }
        k
    }
    // Repeatable inputs for the room captures and the live trigger tests.
    // Only steer the opening. The run simulation handles every hit,
    // pickup, cooldown and camera event just as it does for a player.
    fn route_opening(&self) -> Option<V> {
        use mechanics::*;
        use road::*;
        if self.state != Screen::Fight {
            return None;
        }
        let p = self.f.position;
        let t = self.round_time;
        let next = match self.stage {
            // A and B bracket the link. Walk away from the locked strip
            // before the third bell, then let the ordinary combat pilot play.
            KNELL if t < 9. && !self.monsters[0].broken => {
                let boss = &self.monsters[0];
                if boss.attacks == 0 {
                    return Some(O);
                }
                let to = match boss.cast {
                    Some(c) if c.act == Seal && c.age < 1.2 => add(boss.link, [0., -106.]),
                    Some(c) if c.act == Seal => add(boss.link, [-163., -91.]),
                    _ => add(boss.link, [0., 101.]),
                };
                if dist(p, to) < 5. {
                    return Some(O);
                }
                to
            }
            MARSH if t < 1.65 && self.devices.tailwind == 0. => REEDS[0],
            MARSH if t < 2.4 => at(484., 381.),
            LOOM if t < 0.6 => return Some(O),
            LOOM if p[0] < at(856., 620.)[0] && t < 3. && self.devices.rift_wait == 0. => {
                at(875., 622.)
            }
            LOOM if t < 3.6 && self.devices.rift_wait == 0. => GATES[1],
            CLOISTER if t < 2.1 && self.devices.seal_wait[0] == 0. => SEALS[0],
            BASTION if t < 1.0 => at(729., 560.),
            BASTION if t < 2.4 && !self.devices.plates[1].warning() => SPIKES[1],
            BASTION if t < 2.55 => at(855., 408.),
            WHISTLE if t < 0.92 => return Some(O),
            WHISTLE if t < 3.1 && self.devices.tailwind == 0. => WINDS[0],
            WHISTLE if t < 2.6 => at(424., 334.),
            HOLLOW if t < 3.6 && self.devices.rift_wait == 0. => RIFTS[0],
            WATCH if t < 1.6 && !self.devices.plates[1].warning() => GRATES[1],
            WATCH if t < 1.66 => at(856., 457.),
            DANCER if t < 2.7 && !self.devices.rung.iter().any(|&b| b) => {
                if self.monsters[0]
                    .cast
                    .is_some_and(|c| c.act == Clap && c.progress() > 0.29)
                {
                    HOME
                } else {
                    return Some(O);
                }
            }
            _ => return None,
        };
        Some(towards(p, next))
    }
    fn summary(&self) -> String {
        format!("{}  |  {:02}/10  {}  |  {:?}  |  {:0.1}/{:0.1} HP  |  {} defeated, {} drops, {} collected  |  {:0.2}s",
            self.hero().name(),self.stage+1,self.room().title,self.state,self.f.roster.a.hp,self.max_hp(),self.kills,self.drops,self.collected,self.elapsed)
    }
}
impl Play for Run {
    #[cfg(not(target_arch = "wasm32"))]
    fn cursor_png(&self) -> Option<(&'static [u8], [u16; 2])> {
        Some((
            include_bytes!(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/art/web/menu/realm-pointer.png"
            )),
            [2, 2],
        ))
    }
    fn hero_controls(&self) -> bool {
        true
    }
    fn hero_digits(&self) -> bool {
        true
    }
    fn has_menu(&self) -> bool {
        true
    }
    fn hud_scale(&self, window: V, _picture_scale: f32) -> Option<f32> {
        // Keep lettering on the window grid at any native arena zoom.
        // Capture runs leave the HUD inside the saved gameplay frames.
        (!self.scripted).then(|| (window[0] / 960.).min(window[1] / 540.))
    }
    fn has_sound(&self) -> bool {
        true
    }
    fn update(&mut self, scene: &mut Scene, assets: &Assets, keys: &Keys, angle: f32, dt: f32) {
        self.frame_step(scene, assets, keys, angle, dt);
    }
    fn auto(&mut self, scene: &mut Scene, assets: &Assets, _angle: f32, dt: f32) {
        let k = self.pilot();
        self.frame_step(scene, assets, &k, 0., dt);
    }
    fn done(&self) -> bool {
        self.quit
            || self.bench.starts_with("echo-run")
                && matches!(self.state, Screen::Victory | Screen::Defeat)
                && self.time > 2.
    }
    fn report(&self, _cut: bool) -> bool {
        println!("{}", self.summary());
        self.f.position.iter().all(|n| n.is_finite())
    }
    fn focus(&self) -> V {
        self.center
    }
    fn camera(&self) -> Option<(V, f32)> {
        Some((self.center, self.f.angle))
    }
    fn tilt(&self) -> Option<f32> {
        Some(TILT)
    }
    fn frame(&mut self, frame: &mut Frame) {
        self.lighting(frame);
    }
    fn has_pass(&self) -> bool {
        self.trial.active()
    }
    fn pass(
        &mut self,
        stage: susuki::render::Stage,
        encoder: &mut wgpu::CommandEncoder,
        views: &susuki::render::Views,
    ) {
        self.trial.draw(stage, encoder, views);
    }
    fn sound(&mut self, _scene: &Scene, sound: &mut susuki::sound::Sound, _angle: f32) {
        self.settings.mix(
            sound,
            !self.scripted,
            false,
            false,
            !matches!(self.state, Screen::Select | Screen::Gallery),
        );
        if !self.pause && !self.tab {
            if let Some((gain, speed)) = self.take_bell() {
                sound.play(temple_bell(), gain, 0., speed);
            }
            if matches!(
                self.state,
                Screen::Fight | Screen::Clear | Screen::Down | Screen::Spring
            ) {
                self.audio.practice(&mut self.f, sound);
            }
            for (cue, g, p, r) in self.feedback.drain(..) {
                self.audio.event(sound, cue, g, p, r);
            }
        }
    }
    fn ui(&mut self, ui: &mut Ui, input: &susuki::ui::UiInput) -> app::Ask {
        self.panels(ui, input);
        if self.quit {
            app::Ask::Quit
        } else {
            app::Ask::Nothing
        }
    }
    fn status(&self) -> String {
        if self.pause {
            return "PAUSED".into();
        }
        match self.state {
            Screen::Select => "CHOOSE YOUR HERO".into(),
            Screen::Gallery => format!("BESTIARY  /  {}", BESTIARY[self.choice].name()),
            Screen::Offer => self.offer_title().into(),
            Screen::Victory => format!("VICTORY  /  {}", self.environment.name()),
            Screen::Defeat => "RUN OVER".into(),
            Screen::Spring | Screen::Blessing => "HEALING FOUNTAIN".into(),
            _ => format!(
                "{}  /  {:02}  {}",
                self.hero().name(),
                self.stage + 1,
                self.room().title
            ),
        }
    }
    fn stats(&self) -> String {
        self.summary()
    }
}
