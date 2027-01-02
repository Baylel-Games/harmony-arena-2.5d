//! Offline campaign. The hero, combat clock, effects and controls are AFOR's;
//! only the other side of the contact exchange, the run and its UI live here.
use super::*;
use content::*;
use sfx::Fx as Cue;
use susuki::{scene::Light, ui::Colour};
use Kind::*;
mod actors;
mod contact;
mod content;
mod demo;
mod light;
mod mechanics;
mod paint;
mod panel;
mod road;
use road::Environment;
#[cfg(test)]
mod tests;

pub(crate) const TITLE: &str = "AFOR RogueLike   /   Echo Legion";
pub(crate) const GUIDE: &str = concat!(
    "AFOR RogueLike / Echo Legion\n",
    "Choose a hero with 1-9 or B and press Enter to start.\n",
    "Move with WASD, aim with the mouse and attack with LMB or RMB.\n",
    "Skills C Q E R, dash Shift, jump Space. Press G to drink at the fountain.\n",
    "Pick a reward with 1-3. Skills reach rank II. Choose a special after room 5.\n",
    "Hold Tab for run details. Esc pauses the game. M toggles sound.\n",
    "Choose rooms with 1-9 or 0 on the landing. F toggles the full map.\n",
    "The Weeping Grove: --scene echo-first-whistle or --scene echo-violet-shadow.\n",
    "Original environments: --scene echo-archive.\n",
    "Benchmark scenes: --bench --scene echo-1 through echo-10, echo-guide, echo-run."
);
const EDGE: f32 = 480.;
const SLOTS: usize = 12;
const TARGET_COUNT: usize = SLOTS * 3;
const _: () = assert!(TARGET_COUNT < MAX_TARGETS);
const WELL: V = [1000., 969.];
const AQUA: Tint = [85, 255, 190];
const DANGER: Tint = [255, 85, 69];
const ORANGE: Tint = [255, 173, 56];
const ABOVE: f32 = 18.;
const BELL_SPAN: f32 = 39.;

pub(crate) fn setup_run(args: &Args, assets: &Assets) -> Result<Setup, String> {
    let (mut scene, mut f) = crate::setup(assets, args)?;
    f.world = meadow::court_bounds_at(vec![], [], EDGE);
    f.scripted = false;
    f.demo.clear();
    f.display_keys = true;
    f.angle = 0.;
    f.tilt = TILT;
    let run = Run::new(args, assets, &mut scene, f)?;
    let scenery = road::shader(run.environment);
    let base_shade =
        include_str!("../../../ghoul/light.wgsl").replace("fn shade(", "fn court_shade(");
    let floor = include_str!("../../../arena.wgsl")
        .replace("  let world = court_position(p);",
            "  let world = court_position(p);\n  if (g.game_fx.z >= 1. && g.game_fx.z <= 10.) { return road_colour(world); }")
        .replace(
            "let pad=select(length(vec2<f32>(v.x-180.,u.y+26.)),100.,duel);",
            "let pad=100.;",
        )
        .replace("  return colour;", "  return echo_floor(world, colour);");
    let shader = [
        include_str!("../../../siege.wgsl"),
        &scenery,
        &floor,
        include_str!("floor.wgsl"),
        include_str!("../../../field_light.wgsl"),
        "const gh_courtyard = false;\n",
        &base_shade,
    ]
    .concat();
    let lighting = boran::Trial::shader(shader);
    Ok(Setup {
        tilt: TILT,
        scale: 2.,
        play: Some(Box::new(run)),
        lighting: Some(lighting),
        ..Setup::new(scene)
    })
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Screen {
    Select,
    Landing,
    Fight,
    Clear,
    Spring,
    Blessing,
    Offer,
    Down,
    Defeat,
    Victory,
    Gallery,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Act {
    Charge,
    Arrows,
    Thread,
    Slam,
    Dive,
    Kindle,
    Fire,
    Clap,
    Palm,
    Seal,
}
use Act::*;
#[derive(Clone, Copy, Debug)]
struct Cast {
    act: Act,
    from: V,
    to: V,
    age: f32,
    span: f32,
    second: bool,
}
impl Cast {
    fn new(act: Act, from: V, to: V, span: f32, second: bool) -> Self {
        Self {
            act,
            from,
            to,
            age: 0.,
            span,
            second,
        }
    }
    fn progress(self) -> f32 {
        sat(self.age / self.span)
    }
}
#[derive(Clone)]
struct Actor {
    kind: Kind,
    elite: bool,
    p: V,
    yaw: f32,
    hp: f32,
    cap: f32,
    spawn: f32,
    delay: f32,
    cast: Option<Cast>,
    last: Option<Cast>,
    strike_age: f32,
    move_cycle: f32,
    walking: bool,
    stagger: f32,
    rest: f32,
    flight: V,
    fly: f32,
    launch: f32,
    launch_z: f32,
    thrown: Group,
    hit: f32,
    death: f32,
    dead_once: bool,
    spent: bool,
    reviving: [Option<usize>; 2],
    attacks: u32,
    phase2: bool,
    broken: bool,
    link: V,
    guard: f32,
    cc_gate: f32,
    carried: bool,
    zig: f32,
    clipped: bool,
    detour: Option<V>,
    steer_in: f32,
}
impl Actor {
    fn new(kind: Kind, p: V, hp: f32, elite: bool, delay: f32) -> Self {
        Self {
            kind,
            p,
            hp,
            cap: hp,
            elite,
            yaw: facing(towards(p, HOME)),
            spawn: 0.68,
            delay,
            cast: None,
            last: None,
            strike_age: 10.,
            move_cycle: 0.,
            walking: false,
            stagger: 0.,
            rest: 0.,
            flight: O,
            fly: 0.,
            launch: 0.,
            launch_z: 0.,
            thrown: Group::Single,
            hit: 0.,
            death: 0.,
            dead_once: false,
            spent: false,
            reviving: [None; 2],
            attacks: 0,
            phase2: false,
            broken: false,
            link: p,
            guard: 0.,
            cc_gate: 0.,
            carried: false,
            zig: 1.,
            clipped: false,
            detour: None,
            steer_in: 0.,
        }
    }
    fn alive(&self) -> bool {
        self.hp > 0.
    }
    fn targetable(&self) -> bool {
        self.alive() && self.spawn <= 0.
    }
    fn begin(&mut self, c: Cast) {
        self.walking = false;
        self.cast = Some(c);
        self.strike_age = 10.;
    }
    fn finish(&mut self, c: Cast, recovery: f32) {
        self.last = Some(c);
        self.cast = None;
        self.strike_age = 0.;
        self.rest = recovery;
        self.delay = 0.45;
        self.reviving = [None; 2];
    }
    fn stun(&mut self, duration: f32) {
        self.stagger = self.stagger.max(duration);
        if self.last.is_some_and(|c| c.act == Charge) {
            self.last = None;
        }
        self.walking = false;
        self.cast = None;
        self.reviving = [None; 2];
        self.delay = 0.35;
    }
    // The flight path passes over water and gaps. Keep p on the last
    // safe bank so an interrupted dive always has a place to land.
    fn body(&self) -> V {
        if let Some(c) = self.cast.filter(|c| c.act == Dive) {
            mix(c.from, c.to, smooth((c.progress() - 0.71) / 0.29))
        } else {
            self.p
        }
    }
    fn lift(&self) -> f32 {
        if let Some(c) = self.cast.filter(|c| c.act == Dive) {
            let u = c.progress();
            return 82. * smooth(u * 1.6) * (1. - smooth((u - 0.71) / 0.29));
        }
        0.
    }
}
#[derive(Clone, Copy)]
enum Hazard {
    Bolt {
        p: V,
        d: V,
        from: V,
        ttl: f32,
        single: bool,
    },
    Thread {
        a: V,
        b: V,
        ttl: f32,
        again: bool,
    },
    Wave {
        p: V,
        r: f32,
        speed: f32,
        wait: f32,
        again: bool,
        spent: bool,
        bell: bool,
    },
}
#[derive(Clone, Copy)]
struct Danger {
    owner: usize,
    what: Hazard,
}
struct Orb {
    p: V,
    age: f32,
}
#[derive(Clone, Copy)]
enum FlashShape {
    Burst,
    Beam(V),
    BrokenChain { bell: V, right: bool },
    Toll,
}
struct Flash {
    p: V,
    col: Tint,
    size: f32,
    time: f32,
    life: f32,
    shape: FlashShape,
}
struct Label {
    p: V,
    z: f32,
    text: String,
    col: Tint,
    ttl: f32,
}
#[derive(Clone, Copy)]
enum Action {
    Visit(usize),
    Begin,
    Take(usize),
    Menu,
    Drink,
}
struct Run {
    f: Box<Field>,
    environment: Environment,
    pending_bell: bool,
    pool: usize,
    trial: boran::Trial,
    state: Screen,
    clock: f32,
    elapsed: f32,
    time: f32,
    round_time: f32,
    acc: f32,
    stage: usize,
    wave: usize,
    roster_idx: usize,
    choice: usize,
    pause: bool,
    pause_idx: usize,
    blocked: bool,
    intent: Option<Action>,
    quit: bool,
    size: V,
    center: V,
    zoom: f32,
    overview: bool,
    start_room: Option<usize>,
    devices: mechanics::Devices,
    pointer: Option<V>,
    hover: Option<usize>,
    tab: bool,
    monsters: Vec<Actor>,
    danger: Vec<Danger>,
    orbs: Vec<Orb>,
    pops: Vec<Label>,
    fx: Vec<Flash>,
    seed: u64,
    rng: Rng,
    build: Build,
    offers: [Reward; 3],
    kills: u32,
    drops: u32,
    collected: u32,
    wards: u8,
    hits: u32,
    grace: f32,
    throttle: f32,
    wave_wait: f32,
    feedback: Vec<(Cue, f32, f32, f32)>,
    audio: sfx::Bus,
    settings: settings::Settings,
    scripted: bool,
    bench: String,
    autosteps: u64,
}
fn safe(p: V, margin: f32) -> V {
    add(
        HOME,
        sub(p, HOME).map(|a| a.clamp(-EDGE + margin, EDGE - margin)),
    )
}
fn off() -> Dummy {
    Dummy {
        p: ABSENT,
        hidden: true,
        pass_through: true,
        ..Default::default()
    }
}
impl Run {
    fn new(args: &Args, assets: &Assets, scene: &mut Scene, f: Field) -> Result<Self, String> {
        for k in BESTIARY {
            if assets.def(&format!("echo-{}", k.id())).is_none() {
                return Err(format!("Missing {}", k.id()));
            }
        }
        sfx::Bus::preload();
        let (environment, bench) = Environment::scene(args.scene.as_deref().unwrap_or_default());
        let scripted = args.bench || args.script;
        let seed = if scripted {
            9604173
        } else {
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap_or_default()
                .as_nanos() as u64
                | 1
        };
        let mut run = Self {
            f: Box::new(f),
            environment,
            pending_bell: false,
            pool: 0,
            trial: Default::default(),
            state: Screen::Select,
            clock: 0.,
            elapsed: 0.,
            time: 0.,
            round_time: 0.,
            acc: 0.,
            stage: 0,
            wave: 0,
            roster_idx: 8,
            choice: 0,
            pause: false,
            pause_idx: 0,
            blocked: false,
            intent: None,
            quit: false,
            size: [args.size.0 as f32, args.size.1 as f32],
            center: HOME,
            zoom: 1.,
            overview: false,
            start_room: None,
            devices: Default::default(),
            pointer: None,
            hover: None,
            tab: false,
            monsters: Vec::new(),
            danger: vec![],
            orbs: vec![],
            pops: vec![],
            fx: vec![],
            seed,
            rng: Rng(seed),
            build: Default::default(),
            offers: [Reward::Rank(L), Reward::Rank(B), Reward::Rank(C)],
            kills: 0,
            drops: 0,
            collected: 0,
            wards: 0,
            hits: 0,
            grace: 0.,
            throttle: 0.,
            wave_wait: 0.,
            feedback: vec![],
            audio: Default::default(),
            settings: settings::Settings::new(args),
            scripted,
            bench,
            autosteps: 0,
        };
        if let Some(map) = road::preview(&run.bench) {
            run.visit(map.stage, scene, assets);
        } else {
            run.load_actor(scene, assets);
            if scripted {
                run.prepare_demo(scene, assets);
            }
        }
        run.paint(scene, assets);
        Ok(run)
    }
    fn hero(&self) -> Hero {
        ROSTER[self.roster_idx]
    }
    fn room(&self) -> &'static Room {
        &ROOMS[self.stage]
    }
    fn transition(&mut self, to: Screen) {
        self.state = to;
        self.time = 0.;
        self.tab = false;
        self.blocked = true;
        self.intent = None;
        self.choice = 0;
        self.acc = 0.;
    }
    fn sound_at(&mut self, s: Cue, p: V, gain: f32, pitch: f32) {
        if self.feedback.len() < 24 {
            self.feedback.push((
                s,
                gain,
                ((p[0] - self.f.position[0]) / 497.).clamp(-0.72, 0.72),
                pitch,
            ));
        }
    }
    fn pop(&mut self, p: V, z: f32, text: impl Into<String>, col: Tint) {
        self.pops.push(Label {
            p,
            z,
            text: text.into(),
            col,
            ttl: 0.8,
        });
    }
    fn flash(&mut self, p: V, size: f32, col: Tint, life: f32, shape: FlashShape) {
        self.fx.push(Flash {
            p,
            col,
            size,
            time: 0.,
            life,
            shape,
        });
    }
    fn flare(&mut self, p: V, size: f32, col: Tint, life: f32) {
        self.flash(p, size, col, life, FlashShape::Burst);
    }
    fn beam(&mut self, p: V, other: V, size: f32, col: Tint, life: f32) {
        self.flash(p, size, col, life, FlashShape::Beam(other));
    }
    fn max_hp(&self) -> f32 {
        self.f.roster.a.max_hp()
    }
    fn restore(&mut self, amount: f32) {
        let max_hp = self.max_hp();
        let before = self.f.roster.a.hp;
        self.f.roster.a.hp = (before + amount).min(max_hp);
        let got = (self.f.roster.a.hp - before).round() as i32;
        let p = self.f.position;
        if got > 0 {
            self.pop(p, 94., format!("+{got}"), AQUA);
        }
        self.flare(p, 78., AQUA, 0.5);
        self.sound_at(Cue::FountainSip, p, 0.55, 1.);
    }
    fn load_actor(&mut self, scene: &mut Scene, assets: &Assets) {
        let h = self.hero();
        scene
            .objects
            .truncate(self.pool.max(self.f.hero + 1 + POOL));
        self.f.world = if let Some(map) = road::get(self.stage) {
            map.world()
        } else {
            meadow::court_bounds_at(vec![], [], EDGE)
        };
        self.f.select(scene, assets, h, true);
        self.pool = scene.objects.len();
        self.f.roster.picking = false;
        self.f.roster.a.dueling = true;
        self.f.roster.a.campaign = true;
        self.f.roster.a.boons = self.build.skills;
        self.f.roster.apply_upgrades();
        if h == Kumbaba {
            self.f.ward.boons = self.build.skills;
        }
        if h == Scorch {
            self.f.combat.skills.apply_boons(self.build.skills);
        }
        self.f.roster.a.foes = vec![off(); TARGET_COUNT];
        self.f.combat.fire.targets = vec![ABSENT; TARGET_COUNT];
        self.f.ward.targets = vec![ABSENT; TARGET_COUNT];
        self.f.ward.hidden_targets = HitMask::MAX;
        self.f.ward.hero_targets = 0;
        self.f.input = Keys::default();
        self.f.combat.target = None;
        self.f.frames = 0;
        self.f.yaw = 0.;
        self.f.roster.a.yaw = 0.;
        self.f.angle = 0.;
        self.f.tilt = TILT;
        self.center = HOME;
        self.zoom = 1.;
        self.hover = None;
        self.f.begin_action(scene, assets, &Keys::default());
        self.f.tick(scene, &Keys::default());
    }
    fn reset_world(&mut self) {
        self.overview = false;
        self.devices = Default::default();
        self.monsters.clear();
        self.danger.clear();
        self.fx.clear();
        self.orbs.clear();
        self.pops.clear();
        self.feedback.clear();
        self.pending_bell = false;
        self.grace = 0.;
        self.throttle = 0.;
        self.wave_wait = 0.;
        self.wave = 0;
        self.round_time = 0.;
        self.hover = None;
    }
    // The shortcut gives players a safe view of the selected room until
    // they move or press Play. A campaign never stops at this screen.
    fn visit(&mut self, stage: usize, scene: &mut Scene, assets: &Assets) {
        self.pause = false;
        self.build = Default::default();
        self.start_room = Some(stage);
        self.stage = stage;
        self.place_hero(scene, assets, self.hero().hp());
        self.transition(Screen::Landing);
        self.overview = true;
    }
    fn begin(&mut self, scene: &mut Scene, assets: &Assets) {
        self.kills = 0;
        self.drops = 0;
        self.collected = 0;
        self.hits = 0;
        self.elapsed = 0.;
        self.build = Build::default();
        self.stage = self.start_room.unwrap_or(0);
        self.pause = false;
        self.seed = self.seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        self.rng = Rng(self.seed | 1);
        self.enter(scene, assets, self.hero().hp());
    }
    fn place_hero(&mut self, scene: &mut Scene, assets: &Assets, hp: f32) {
        self.reset_world();
        self.load_actor(scene, assets);
        self.f.roster.a.set_level_bonus(progression::LevelBonus(
            10 * self.build.echoes[Gift::Heart as usize] as u32,
        ));
        self.f.roster.a.hp = hp.min(self.max_hp());
        self.f.position = if let Some(map) = road::get(self.stage) {
            map.entry
        } else {
            add(HOME, [0., 96.])
        };
        self.f.roster.a.p = self.f.position;
        self.f.yaw = PI;
        self.f.roster.a.yaw = PI;
        self.f.court_zoom = 1.;
        self.wards = self.build.echoes[Gift::Ward as usize];
    }
    fn enter(&mut self, scene: &mut Scene, assets: &Assets, hp: f32) {
        self.place_hero(scene, assets, hp);
        self.transition(Screen::Fight);
        if road::get(self.stage).is_some() {
            self.center = self.road_focus()
        }
        self.spawn_wave();
        self.pending_bell = self.environment == Environment::Grove;
        self.sound_at(Cue::Open, HOME, 0.31, 1.);
    }
    fn spawn_wave(&mut self) {
        let room = self.room();
        let group = room.waves[self.wave];
        let rotation = (self.rng.f() - 0.5) * 0.8;
        for (i, &kind) in group.iter().enumerate() {
            let slot = self.monsters.len();
            assert!(slot < SLOTS);
            let theta = if self.wave == 0 {
                (i as f32 - (group.len() - 1) as f32 * 0.5) * 0.96 + rotation * 0.38
            } else {
                rotation + tau_step(i, group.len())
            };
            let p = if let Some(map) = road::get(self.stage) {
                map.spawn(self.wave, i, self.f.position, &self.monsters)
            } else {
                let mut p = if kind.boss() {
                    add(HOME, [0., -142.])
                } else if self.wave == 0 {
                    add(HOME, [theta.sin() * 301., -theta.cos() * 212.])
                } else {
                    safe(
                        add(self.f.position, [theta.sin() * 302., -theta.cos() * 292.]),
                        58.,
                    )
                };
                for j in 0..15 {
                    if dist(p, self.f.position) > 185.
                        && self
                            .monsters
                            .iter()
                            .all(|m| !m.alive() || dist(m.p, p) > 103.)
                    {
                        break;
                    }
                    p = safe(
                        offset(
                            self.f.position,
                            polar(theta + j as f32 * 2.39),
                            284. + self.rng.f() * 71.,
                        ),
                        51.,
                    );
                }
                p
            };
            let elite = room.elite.contains(&slot);
            let hp = (kind.hp() * if kind.boss() { 1. } else { room.life }).round();
            let mut m = Actor::new(kind, p, hp, elite, 0.5 + i as f32 * 0.44);
            m.yaw = facing(towards(p, self.f.position));
            m.zig = if slot % 2 == 0 { 1. } else { -1. };
            if kind == Bell {
                m.link = road::get(self.stage).unwrap().link(p, false);
            }
            self.monsters.push(m);
        }
        self.wave += 1;
        self.wave_wait = 0.;
    }
    fn offer_title(&self) -> &'static str {
        if self.offers.iter().any(|r| matches!(r, Reward::Special(_))) {
            "BELL DANCER'S GIFT"
        } else if self.offers.iter().all(|r| matches!(r, Reward::Rank(_))) {
            "CHOOSE A SKILL"
        } else {
            "CHOOSE A REWARD"
        }
    }
    fn offer(&mut self) {
        self.transition(Screen::Offer);
        self.offers = self.build.options(
            &mut self.rng,
            self.f.roster.a.hp < self.f.roster.a.max_hp() * 0.93,
            self.stage,
        );
    }
    fn act(&mut self, a: Action, scene: &mut Scene, assets: &Assets) {
        match a {
            Action::Visit(i) if road::get(i).is_some() => self.visit(i, scene, assets),
            Action::Begin => self.begin(scene, assets),
            Action::Menu => {
                self.pause = false;
                self.stage = 0;
                self.reset_world();
                self.build = Build::default();
                self.load_actor(scene, assets);
                self.transition(Screen::Select);
            }
            Action::Take(i) if self.state == Screen::Offer && i < 3 => {
                let reward = self.offers[i];
                let mut hp = self.f.roster.a.hp;
                if reward == Reward::Echo(Gift::Feast) {
                    hp += self.max_hp() * 0.28
                }
                if reward == Reward::Echo(Gift::Heart) {
                    hp += self.hero().hp() * 0.1
                }
                self.build.take(reward);
                self.stage += 1;
                self.enter(scene, assets, hp);
            }
            Action::Drink if self.state == Screen::Spring && dist(self.f.position, WELL) < 108. => {
                self.restore(self.max_hp());
                self.flare(WELL, 127., AQUA, 0.73);
                self.beam(WELL, self.f.position, 4.2, AQUA, 0.58);
                self.transition(Screen::Blessing);
            }
            _ => {}
        }
    }
    fn next_wave(&mut self) {
        let any = self.monsters.iter().any(Actor::alive);
        let more = self.wave < self.room().waves.len();
        let phase = self
            .monsters
            .iter()
            .any(|m| m.kind.boss() && m.hp <= m.cap * 0.5);
        if more && (!any || phase) {
            self.wave_wait += STEP;
            if self.wave_wait >= if any { 0.23 } else { 0.68 } {
                self.spawn_wave();
            }
        } else if !any && !more {
            self.danger.clear();
            self.transition(Screen::Clear);
            self.sound_at(Cue::Finish, self.f.position, 0.37, 1.);
        }
    }
    fn hero_tick(&mut self, scene: &mut Scene, k: &Keys) {
        let from = self.f.position;
        self.f.tick(scene, k);
        // Most skills use the native circle sweep. A snap, landing or
        // forced displacement may instead supply an absolute coordinate.
        if let Some(map) = road::get(self.stage) {
            if !map.free(self.f.position, RADIUS - 0.1) {
                let back = if map.free(from, RADIUS - 0.1) {
                    from
                } else {
                    map.entry
                };
                self.f.position = map.slide(back, self.f.position, RADIUS);
                self.f.roster.a.p = self.f.position;
            }
            if matches!(self.state, Screen::Fight | Screen::Clear) {
                self.road_movement(map, from, k);
            }
        }
    }
    fn tick(&mut self, scene: &mut Scene, assets: &Assets, k: &Keys) {
        self.time += STEP;
        for pop in &mut self.pops {
            pop.ttl -= STEP;
        }
        self.pops.retain(|p| p.ttl > 0.);
        for fx in &mut self.fx {
            fx.time += STEP;
        }
        self.fx.retain(|p| p.time < p.life);
        match self.state {
            Screen::Select => {
                self.f.tick(scene, &Keys::default());
                self.f.yaw = 0.28 + 0.38 * (self.clock * 0.59).sin();
                self.f.roster.a.yaw = self.f.yaw;
            }
            Screen::Landing => self.hero_tick(scene, &Keys::default()),
            Screen::Fight => {
                self.elapsed += STEP;
                self.round_time += STEP;
                dec(&mut self.grace);
                dec(&mut self.throttle);
                self.bind_targets();
                self.hero_tick(scene, k);
                self.f.roster.a.advance_upgrades();
                self.resolve_contacts();
                self.advance_actors();
                if matches!(self.stage, road::WATCH | road::BASTION) {
                    self.advance_plates();
                }
                self.advance_dangers();
                self.collect_orbs(false);
                if self.f.roster.a.hp <= 0. {
                    self.f
                        .roster
                        .check_impact(self.f.position, self.f.roster.height());
                    self.transition(Screen::Down);
                    self.sound_at(Cue::Down, self.f.position, 0.55, 0.92);
                } else {
                    self.next_wave();
                }
            }
            Screen::Clear | Screen::Spring | Screen::Blessing => {
                self.bind_targets();
                self.hero_tick(scene, k);
                self.f.roster.a.advance_upgrades();
                self.collect_orbs(true);
                for m in &mut self.monsters {
                    if !m.alive() {
                        m.death += STEP;
                    }
                }
                if self.state == Screen::Blessing && self.time > 0.82 {
                    self.offer();
                }
                if self.state == Screen::Clear && self.time > 1.45 {
                    if self.stage == road::KNELL {
                        self.transition(Screen::Victory);
                        self.sound_at(Cue::HolyVerdict, HOME, 0.58, 0.9);
                    } else if road::has_gate(self.stage) {
                        if dist(self.f.position, road::GATE) < 73. {
                            self.offer();
                        }
                    } else {
                        self.overview = false;
                        self.transition(Screen::Spring);
                        self.flare(WELL, 160., AQUA, 0.9);
                    }
                }
            }
            Screen::Down => {
                self.hero_tick(scene, &Keys::default());
                if self.time > 1.3 {
                    self.transition(Screen::Defeat);
                }
            }
            _ => {}
        }
        self.f.frames += 1;
        let _ = assets;
    }
    fn fountain(&self) -> bool {
        matches!(self.state, Screen::Spring | Screen::Blessing)
    }
    fn point(&mut self, p: V, raw: bool) {
        let mut ui = Ui::default();
        ui.clear(self.size);
        ui.view.center = app::whole(self.center);
        ui.view.angle = self.f.angle;
        (ui.view.squash, ui.view.rise) = app::tilted(TILT);
        ui.zoom = self.zoom;
        let pos = self.f.position;
        let choose = self
            .monsters
            .iter()
            .enumerate()
            .filter(|(_, m)| m.targetable())
            .filter_map(|(i, m)| {
                let center = ui.over(
                    m.p,
                    (m.kind.height() * 0.48 + m.lift() + self.f.roster.a.foes[i].z)
                        / susuki::scene::SLICE_THICK,
                );
                let delta = sub(center, p);
                let wide = m.kind.radius().max(23.) + 6.;
                let score = (delta[0] / wide).hypot(delta[1] / (m.kind.height() * 0.45));
                (score <= self.zoom * 1.31).then_some((i, score))
            })
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(i, _)| i);
        self.hover = choose;
        let needle = self
            .danger
            .iter()
            .filter_map(|d| {
                if let Hazard::Thread { a, b, .. } = d.what {
                    Some((d.owner, [a, b]))
                } else {
                    None
                }
            })
            .flat_map(|(id, ends)| {
                ends.into_iter()
                    .enumerate()
                    .map(move |(j, at)| (SLOTS + 2 * id + j, at))
            })
            .filter(|(id, _)| !self.f.roster.a.foes[*id].hidden)
            .filter_map(|(id, at)| {
                let delta = dist(ui.over(at, 14. / susuki::scene::SLICE_THICK), p);
                (delta < 16. * self.zoom).then_some((id, delta))
            })
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(id, _)| id);
        let target = needle
            .or(choose)
            .filter(|&i| !raw && !self.f.roster.a.foes[i].hidden);
        let aim = target
            .map(|i| towards(pos, self.f.roster.a.foes[i].p))
            .or_else(|| combat::pointer_aim(&ui, p, pos).map(dir));
        let ground = target
            .map(|i| self.f.roster.a.foes[i].p)
            .unwrap_or_else(|| combat::pointer_ground(&ui, p, pos));
        self.f.combat.target = target;
        self.f.combat.aim = aim;
        self.f.combat.skills.ground = Some(ground);
        self.f.roster.a.unassisted = raw;
    }
    fn frame_step(
        &mut self,
        scene: &mut Scene,
        assets: &Assets,
        input: &Keys,
        angle: f32,
        dt: f32,
    ) {
        if let Some(a) = self.intent.take() {
            self.act(a, scene, assets);
        }
        let mut k = *input;
        if self.state == Screen::Landing && k.mv != O {
            self.begin(scene, assets);
        }
        let index = match (k.hero.number, k.hero.choose) {
            (n, _) if n > 0 => n,
            (_, 11) => 10,
            _ if k.hero.selector && self.state == Screen::Landing => 10,
            (_, n @ 1..=9) => n,
            _ => 0,
        };
        self.tab = !self.pause
            && k.hero.tab_held
            && matches!(
                self.state,
                Screen::Fight
                    | Screen::Clear
                    | Screen::Spring
                    | Screen::Offer
                    | Screen::Defeat
                    | Screen::Victory
            );
        if self.tab {
            self.blocked = true;
        }
        if !self.pause && !self.tab {
            self.clock += dt.min(0.1);
            if self.state == Screen::Landing && (1..=road::COUNT as u8).contains(&index) {
                self.visit((index - 1) as usize, scene, assets);
            } else if self.state == Screen::Select {
                if (1..=10).contains(&index) {
                    self.roster_idx = (index - 1) as usize;
                }
                if self.hero() != self.f.roster.hero() {
                    self.load_actor(scene, assets);
                }
            } else if self.state == Screen::Gallery && (1..=8).contains(&index) {
                self.choice = (index - 1) as usize;
            } else if self.state == Screen::Offer && self.time > 0.16 && (1..=3).contains(&index) {
                self.act(Action::Take((index - 1) as usize), scene, assets);
                k = Keys::default();
            } else if self.state == Screen::Spring && k.hero.interact {
                self.act(Action::Drink, scene, assets);
            }
            if matches!(
                self.state,
                Screen::Fight | Screen::Spring | Screen::Clear | Screen::Blessing
            ) {
                self.f.angle = angle;
                k.hero.choose = 0;
                k.hero.change = false;
                k.hero.selector = false;
                k.hero.reset = false;
                k.hero.practice_cover = false;
                k.hero.spar = false;
                k.hero.camera_preset = false;
                k.hero.online = 0;
                k.hero.interact = false;
                if self.blocked {
                    self.blocked = k.hero.attack_held;
                    k.hero.attack_held = false;
                    k.primary = false;
                    k.hero.click_at = None;
                }
                if let Some(p) = k.hero.dash_at.or(k.hero.click_at).or(self.pointer) {
                    let raw = self.hero() == Boran
                        && (k.hero.dash
                            || self.f.roster.boran.carried().is_some()
                            || self.f.roster.a.z > 0.);
                    self.point(p, raw);
                }
                if self.state != Screen::Fight {
                    k = Keys {
                        mv: if self.state == Screen::Blessing {
                            O
                        } else {
                            k.mv
                        },
                        sprint: k.sprint,
                        ..Default::default()
                    };
                }
                self.f.combat.held = k.hero.attack_held;
                self.f.begin_action(scene, assets, &k);
            }
            if matches!(
                self.state,
                Screen::Offer | Screen::Defeat | Screen::Victory | Screen::Gallery
            ) {
                self.time += dt.min(0.1);
            } else {
                self.acc += dt.min(0.1);
                let keys = self.f.input;
                while self.acc + 1e-7 >= STEP {
                    self.acc -= STEP;
                    self.tick(scene, assets, &keys);
                }
            }
        }
        if road::get(self.stage).is_some()
            && !matches!(self.state, Screen::Select | Screen::Gallery)
            && !self.pause
            && !self.tab
        {
            self.center = mix(
                self.center,
                self.road_focus(),
                1. - (-dt.min(0.1) * 12.).exp(),
            );
        }
        self.paint(scene, assets);
    }
}
fn tau_step(i: usize, count: usize) -> f32 {
    TAU * i as f32 / count as f32
}
