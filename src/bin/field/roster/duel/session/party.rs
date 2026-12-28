use super::*;
use crate::net::lobby::{Action, Code, Event, Lobby, State};
use app::TextKey;

#[derive(Default)]
pub(in crate::roster::duel) struct Party {
    pub network: Option<Lobby>,
    pub id: usize,
    pub roster: Option<State>,
    pub edit: Option<Entry>,
    pub routes: [Option<Route>; crate::net::lobby::MAX_PLAYERS],
    pub message: Option<(&'static str, web_time::Instant)>,
}

#[derive(Default)]
pub(in crate::roster::duel) struct Entry {
    pub value: String,
    pub selected: bool,
    pub warning: Option<&'static str>,
}

impl Entry {
    pub fn display(&self) -> String {
        if self.value.len() > 12 {
            return "DUEL INVITE".into();
        }
        let mut s = String::new();
        for (i, c) in self.value.chars().enumerate() {
            if i == 4 || i == 8 {
                s.push('-');
            }
            s.push(c);
        }
        s
    }
    fn clear(&mut self) {
        self.value.clear();
        self.warning = None;
        self.selected = false;
    }
    fn paste(&mut self, text: &str) {
        let s = text.trim();
        // F7 copies a browser invite link. Accept either that link or the
        // plain lobby code. Only the fragment is used, never the address.
        let s = if s.starts_with("https://") || s.starts_with("http://") {
            s.split_once('#').map_or(s, |(_, code)| code)
        } else {
            s
        };
        // A short lobby code can also start with a prefix like HA39-.
        if s.len() > crate::net::INVITE_PAYLOAD_LEN && crate::net::old_invite(s) {
            self.clear();
            self.warning = Some(crate::net::OLD_INVITE);
            return;
        }
        if [crate::net::PREFIX, crate::net::TWIN_PREFIX]
            .iter()
            .any(|prefix| {
                s.starts_with(prefix) && s.len() == prefix.len() + crate::net::INVITE_PAYLOAD_LEN
            })
            && s.bytes()
                .all(|c| c.is_ascii_alphanumeric() || c == b'-' || c == b'_')
        {
            self.clear();
            self.value.push_str(s);
            return;
        }
        match Code::parse(s) {
            Ok(code) => {
                self.clear();
                self.value = code.display().replace('-', "");
            }
            Err(_) => self.warning = Some("COPY A VALID LOBBY CODE"),
        }
    }
    #[cfg(target_arch = "wasm32")]
    pub fn clipboard(&mut self) {
        crate::browser::request_paste();
    }
    #[cfg(not(target_arch = "wasm32"))]
    pub fn clipboard(&mut self) {
        #[cfg(windows)]
        let text = clipboard_win::get_clipboard_string().ok();
        #[cfg(not(windows))]
        let text = std::env::var("ARENA_INVITE").ok();
        if let Some(text) = text {
            self.paste(&text);
        } else {
            self.warning = Some("CLIPBOARD UNAVAILABLE");
        }
    }
    fn key(&mut self, key: TextKey<'_>) -> u8 {
        match key {
            TextKey::Type(text) => {
                for ch in text.chars().filter(char::is_ascii_alphanumeric) {
                    if self.selected || self.value.len() > 12 {
                        self.clear();
                    }
                    if self.value.len() < 12 {
                        self.warning = None;
                        self.value.push(ch.to_ascii_uppercase());
                    }
                }
            }
            TextKey::Erase => {
                if self.selected || self.value.len() > 12 {
                    self.clear();
                } else {
                    self.value.pop();
                    self.warning = None;
                }
            }
            TextKey::SelectAll => self.selected = true,
            TextKey::Clear => self.clear(),
            TextKey::Paste => self.clipboard(),
            TextKey::Cancel => return 3,
            TextKey::Submit => return 5,
        }
        0
    }
}

impl Room {
    pub fn hosting_match(&self) -> bool {
        self.party
            .as_ref()
            .is_some_and(|p| p.id == 0 && p.roster.is_some_and(|s| s.playing))
    }
    pub fn signal(&mut self, action: Action) {
        let Some(p) = &self.party else {
            return;
        };
        let Some(s) = p.roster else {
            return;
        };
        if matches!(action, Action::Hero(hero) if s.teammate_has(p.id, hero)) {
            self.alert("TEAMMATE ALREADY HAS THIS HERO");
            return;
        }
        let Some(net) = &p.network else {
            return;
        };
        if let Err(e) = net.send(s.generation, action) {
            self.error = Some(e);
        }
    }
    pub(super) fn input(&self, data: Packet) -> Result<(), &'static str> {
        if let Some(p) = &self.party {
            let net = p.network.as_ref().ok_or("NO CONNECTION")?;
            net.send(p.roster.ok_or("NO MATCH")?.generation, Action::Input(data))
        } else {
            self.link.as_ref().ok_or("NO CONNECTION")?.send(data)
        }
    }
    fn join(&mut self) {
        let Some(entry) = self.party.as_mut().and_then(|p| p.edit.as_mut()) else {
            return;
        };
        if entry.value.len() > 12 {
            let code = entry.value.clone();
            if let Err(e) = self.open(&code) {
                self.party.as_mut().unwrap().edit.as_mut().unwrap().warning = Some(e);
            } else {
                self.party = None;
                self.note = "CONNECTING";
            }
            return;
        }
        match Code::parse(&entry.value) {
            Ok(code) => match Lobby::join(self.hero as u8, &code.display(), false) {
                Ok(lobby) => {
                    self.invite = Some(code.display());
                    self.note = "CONNECTING";
                    self.party = Some(Party {
                        network: Some(lobby),
                        id: 1,
                        ..Default::default()
                    });
                }
                Err(e) => entry.warning = Some(e),
            },
            Err(e) => entry.warning = Some(e),
        }
    }
    pub fn alert(&mut self, text: &'static str) {
        if let Some(p) = &mut self.party {
            p.message = Some((text, web_time::Instant::now()));
        }
    }
    pub fn accept(&mut self) {
        let Some(p) = &self.party else {
            return;
        };
        let Some(s) = p.roster else {
            return;
        };
        if p.id == 0 {
            if s.can_start() {
                self.signal(Action::Start);
            } else if !s.lineup_ready() {
                self.alert("WAITING FOR PLAYERS");
            } else {
                self.alert("WAITING FOR READY");
            }
        } else if let Some(member) = s.players[p.id] {
            self.signal(Action::Ready(!member.ready));
        }
    }
}

impl<const N: usize> sync::Simulation<N> {
    fn party_input(
        &mut self,
        seat: usize,
        data: Packet,
        host_lead: i16,
    ) -> Result<(), &'static str> {
        self.receive(seat, data)?;
        if seat == 0 {
            self.pace(host_lead);
        }
        Ok(())
    }
}

impl Game {
    pub(super) fn edit_code(&mut self, key: TextKey<'_>) -> bool {
        if self.settings.open {
            return false;
        }
        if let Some(e) = self
            .room
            .as_mut()
            .and_then(|r| r.party.as_mut())
            .and_then(|p| p.edit.as_mut())
        {
            let action = e.key(key);
            if action != 0 {
                self.action = action;
            }
            return true;
        }
        false
    }

    // An invite link joins its lobby from the menu. A clipboard answer
    // fills the code field on the frame it arrives.
    #[cfg(target_arch = "wasm32")]
    pub(super) fn browser_input(&mut self, scene: &mut Scene) {
        let invite = crate::browser::invite();
        if invite.is_some() && self.room.is_none() {
            self.select_room(scene, 2);
        }
        let Some(e) = self
            .room
            .as_mut()
            .and_then(|r| r.party.as_mut())
            .and_then(|p| p.edit.as_mut())
        else {
            return;
        };
        if let Some(code) = invite {
            e.paste(&code);
            if e.warning.is_none() {
                self.action = 5;
            }
        } else if let Some(text) = crate::browser::take_paste() {
            e.paste(&text);
        }
    }

    pub(super) fn select_room(&mut self, scene: &mut Scene, action: u8) {
        if action == 3 {
            self.leave(scene);
            return;
        }
        if let Some(r) = &mut self.room {
            if r.error.is_none() {
                let edit = r.party.as_mut().and_then(|p| p.edit.as_mut());
                match action {
                    1 if r.invite.is_some() => {
                        r.copy();
                        r.alert(r.note);
                    }
                    2 if edit.is_some() => edit.unwrap().clipboard(),
                    2 if r.hosting_match() => r.signal(Action::Return),
                    5 => r.join(),
                    _ => {}
                }
                return;
            }
            self.leave(scene);
        }
        let hero = if self.solo.roster.picking {
            self.solo.roster.cursor
        } else {
            self.solo.roster.hero()
        };
        let mut room = Room::new(hero, usize::from(action == 2));
        room.siege = self.twin && self.solo.roster.picking && room.side == 0;
        if !HEROES.contains(&hero) {
            room.error = Some("CHOOSE A ROSTER HERO FOR ONLINE PLAY");
        } else if self.solo.hero != 0 {
            room.error = Some("USE THE ARENA MAP");
        } else if action == 2 {
            room.party = Some(Party {
                id: 1,
                edit: Some(Entry::default()),
                ..Default::default()
            });
        } else if action == 1 {
            room.note = "CREATING LOBBY";
            match Lobby::host(hero as u8, room.siege, false) {
                Ok(net) => {
                    room.party = Some(Party {
                        network: Some(net),
                        ..Default::default()
                    })
                }
                Err(e) => room.error = Some(e),
            }
        } else {
            return;
        }
        self.room = Some(room);
    }

    pub(super) fn lobby_keys(&mut self, k: &Keys) {
        let Some(room) = &mut self.room else {
            return;
        };
        let Some(p) = &room.party else {
            return;
        };
        let Some(s) = p.roster else {
            return;
        };
        if s.playing || room.error.is_some() {
            return;
        }
        if p.id == 0 && k.hero.harmony && s.count() > 4 {
            room.alert("ARENA HOLDS UP TO FOUR PLAYERS");
        } else if p.id == 0 && k.hero.harmony {
            room.signal(Action::Rules {
                siege: !s.siege,
                four: s.four,
            });
        } else if (1..=HEROES.len() as u8).contains(&k.hero.choose) {
            room.signal(Action::Hero(k.hero.choose - 1));
        }
    }

    fn set_roster(
        &mut self,
        scene: &mut Scene,
        assets: &Assets,
        s: State,
        id: usize,
    ) -> Result<(), &'static str> {
        let r = self.room.as_mut().ok_or("NO ROOM")?;
        let p = r.party.as_mut().ok_or("NO LOBBY")?;
        let old = p.roster;
        let local = s.seat(id);
        p.id = id;
        p.roster = Some(s);
        for (member, route) in s.players.iter().zip(&mut p.routes) {
            if member.is_none() {
                *route = None;
            }
        }
        let previous_hero = r.hero;
        r.hero = HEROES[s.players[id].ok_or("UNKNOWN PLAYER")?.hero as usize];
        r.siege = s.siege;
        self.twin = s.siege;
        r.side = local;
        r.note = "LOBBY";
        if !s.playing {
            if let Some(previous) = old.filter(|b| b.playing) {
                r.alert(if s.count() == previous.count() {
                    "BACK IN LOBBY"
                } else {
                    "PLAYER LEFT THE MATCH"
                });
                self.clear_battle(scene);
            } else if previous_hero != r.hero
                && old.is_none_or(|b| b.generation != s.generation)
                && s.teammate_has(id, previous_hero as u8)
            {
                r.alert("TEAMMATE HAS YOUR PICK  /  CHOOSE AGAIN");
            } else if old.is_some_and(|b| b.generation != s.generation) {
                r.alert("LOBBY CHANGED  /  READY AGAIN");
            }
            return Ok(());
        }
        if old.is_some_and(|b| b.playing && b.generation == s.generation) {
            return Ok(());
        }
        if self.in_match() {
            return Err("ROOM OCCUPIED");
        }
        let order = s.order();
        let hero = |seat: usize| {
            let member = s.players[order[seat]].ok_or("MISSING PLAYER")?;
            HEROES
                .get(member.hero as usize)
                .copied()
                .ok_or("UNKNOWN HERO")
        };
        match s.count() {
            2 if !s.four => self.enter(scene, assets, hero(1 - local)?)?,
            3 if s.four && !s.siege => {
                let heroes = [hero(0)?, hero(1)?, hero(2)?];
                self.three = Some(self.enter_group(scene, assets, heroes, local)?);
            }
            4 if s.four => {
                let heroes = [hero(0)?, hero(1)?, hero(2)?, hero(3)?];
                self.four = Some(self.enter_group(scene, assets, heroes, local)?);
            }
            6 if s.siege && s.four => {
                let heroes = [hero(0)?, hero(1)?, hero(2)?, hero(3)?, hero(4)?, hero(5)?];
                self.six = Some(self.enter_group(scene, assets, heroes, local)?);
            }
            _ => return Err("INVALID LINEUP"),
        }
        Ok(())
    }

    pub(super) fn poll_party(
        &mut self,
        scene: &mut Scene,
        assets: &Assets,
    ) -> Result<(), &'static str> {
        while let Some(r) = &mut self.room {
            let Some(p) = &mut r.party else {
                break;
            };
            let Some(net) = &p.network else {
                break;
            };
            if let Some(e) = r.error {
                return Err(e);
            }
            match net.events.try_recv() {
                Ok(Event::Code(code)) => {
                    r.invite = Some(code);
                    r.issued = Some(web_time::Instant::now());
                }
                Ok(Event::Roster(s, id)) => self.set_roster(scene, assets, s, id)?,
                Ok(Event::Route(id, path)) => {
                    p.routes[id] = Some(path);
                    r.route = p.routes.iter().flatten().copied().max_by_key(|r| r.ms);
                }
                Ok(Event::Error(e)) => return Err(e),
                Ok(Event::Input(generation, seat, data, host_lead)) => {
                    if p.roster
                        .is_some_and(|s| s.playing && s.generation == generation)
                    {
                        if let Some(m) = &mut self.six {
                            m.party_input(seat, data, host_lead)?;
                        } else if let Some(m) = &mut self.four {
                            m.party_input(seat, data, host_lead)?;
                        } else if let Some(m) = &mut self.three {
                            m.party_input(seat, data, host_lead)?;
                        } else if let Some(m) = &mut self.battle {
                            m.party_input(seat, data, host_lead)?;
                        }
                    }
                }
                Err(TryRecvError::Empty) => break,
                Err(TryRecvError::Disconnected) => return Err("CONNECTION CLOSED"),
            }
        }
        Ok(())
    }

    pub(super) fn enter_group<const N: usize>(
        &mut self,
        scene: &mut Scene,
        assets: &Assets,
        heroes: [Hero; N],
        local: usize,
    ) -> Result<Box<sync::Simulation<N>>, &'static str> {
        let mut m = Box::new(
            sync::Simulation::on_map(assets, heroes, local, self.twin)
                .map_err(|_| "CANNOT LOAD HEROES")?,
        );
        self.prepare(scene, assets, &mut m);
        Ok(m)
    }

    pub(super) fn prepare<const N: usize>(
        &mut self,
        scene: &mut Scene,
        assets: &Assets,
        m: &mut sync::Simulation<N>,
    ) {
        if self.twin && !self.preview {
            self.camera.tilt = 40.;
        }
        self.camera.viewer = Some(m.local);
        self.camera.ids = self
            .room
            .as_ref()
            .and_then(|r| r.party.as_ref()?.roster)
            .map_or_else(|| std::array::from_fn(|i| i), |s| s.order());
        self.saved = Some(Box::new(std::mem::replace(scene, meadow::arena().scene)));
        self.free_camera = Default::default();
        if self.preview {
            self.camera.fit(&m.view, self.size, 0., true);
        } else {
            self.free_camera.place(
                &mut self.camera,
                self.size,
                &m.view.players[m.local],
                self.twin,
                m.view.round,
            );
        }
        self.camera.paint(&mut m.view, &mut m.boards, assets, scene);
        self.input = Command::default();
        self.aim = Cursor::default();
        self.elapsed = 0.;
        self.hud = true;
        self.tactical = false;
        self.rematch = None;
        self.vote_click = false;
        self.audio = sfx::Bus::default();
        self.settings.block_mouse = true;
    }
    pub(super) fn clear_battle(&mut self, scene: &mut Scene) {
        self.battle = None;
        self.three = None;
        self.four = None;
        self.six = None;
        if let Some(old) = self.saved.take() {
            *scene = *old;
        }
        self.tactical = false;
        self.free_camera = Default::default();
        self.camera.viewer = None;
        self.camera.tilt = self.solo.tilt;
        self.audio = sfx::Bus::default();
        self.settings.block_mouse = true;
    }
    pub(super) fn failed(&mut self, scene: &mut Scene, reason: &'static str) {
        self.clear_battle(scene);
        if let Some(r) = &mut self.room {
            r.link = None;
            r.route = None;
            if let Some(p) = &mut r.party {
                p.network = None;
                p.roster = None;
                if p.id != 0 {
                    r.error = None;
                    let draft = r.invite.as_deref().unwrap_or("").replace('-', "");
                    p.edit = Some(Entry {
                        value: draft,
                        selected: true,
                        warning: Some(reason),
                    });
                } else {
                    r.error = Some(reason);
                }
            } else {
                r.error = Some(reason);
            }
            r.invite = None;
        }
    }
}

impl Game {
    pub(super) fn preview_lobby(
        &mut self,
        stage: &str,
        scene: &mut Scene,
        assets: &Assets,
    ) -> Result<(), String> {
        if !matches!(
            stage,
            "online"
                | "lobby"
                | "lobby-guest"
                | "lobby-twin"
                | "lobby-duel"
                | "join"
                | "join-key"
                | "ffa"
                | "ffa-results"
                | "twins"
                | "twins-east"
                | "twins-plan"
                | "twins-results"
        ) {
            return Ok(());
        }
        let mut r = Room::new(Scorch, 0);
        let mut party = Party::default();
        if stage.starts_with("join") {
            party.edit = Some(Entry {
                value: if stage == "join-key" {
                    "HX7P3RZ".into()
                } else {
                    String::new()
                },
                ..Default::default()
            });
            r.party = Some(party);
            self.room = Some(r);
            return Ok(());
        }
        let siege = stage.starts_with("twins") || stage == "lobby-twin";
        let mut state = State::new(Scorch as u8, siege);
        state.four = stage != "lobby-duel";
        state.playing = stage.starts_with("ffa") || stage.starts_with("twins");
        if stage != "online" {
            for (i, h) in [Abaraku, StarBoy, Bekonto]
                .into_iter()
                .enumerate()
                .take(state.capacity() - 1)
            {
                if stage == "lobby" && i == 2 {
                    continue;
                }
                state.players[i + 1] = Some(crate::net::lobby::Member {
                    hero: h as u8,
                    ready: state.playing || i != 1 || stage == "lobby-twin",
                });
            }
        }
        let me = match stage {
            "lobby-guest" => 2,
            "twins-east" => 3,
            _ => 0,
        };
        r.invite = Some("HX7P-3RZ9-GMKS".into());
        r.party = Some(party);
        self.room = Some(r);
        self.preview = state.playing;
        self.set_roster(scene, assets, state, me)
            .map_err(str::to_string)?;
        if let Some(m) = &mut self.four {
            self.tactical = stage == "twins-plan";
            if siege {
                self.camera.tilt = 40.;
            }
            m.view.phase = Phase::Live(LIMIT);
            let center = if siege {
                siege::at(0., siege::ROAD)
            } else {
                HOME
            };
            m.view.stage(
                [[-116., -63.], [102., -70.], [-107., 80.], [107., 74.]].map(|v| add(center, v)),
            );
            if stage.ends_with("results") {
                m.view.score = [2, 0, 1, 1];
                m.view.phase = Phase::Won(0);
                m.view.votes = [false, true, false, true];
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::{art, start};

    #[test]
    fn six_player_lobby_starts_from_the_last_seat_and_returns_after_a_disconnect() {
        let args = app::parse_with(DIRS, std::iter::empty(), HELP).unwrap();
        let (mut scene, field) = start();
        let mut game = Game::new(field, art(), &args, &mut scene).unwrap();
        game.preview_lobby("lobby-twin", &mut scene, art()).unwrap();
        let mut s = game
            .room
            .as_ref()
            .unwrap()
            .party
            .as_ref()
            .unwrap()
            .roster
            .unwrap();
        let last = *HEROES.last().unwrap();
        assert!(s.can_start());
        for (seat, hero) in [(4, Varek), (5, last)] {
            s.players[seat] = Some(crate::net::lobby::Member {
                hero: hero as u8,
                ready: true,
            });
            assert_eq!(s.can_start(), seat == 5);
            game.set_roster(&mut scene, art(), s, seat).unwrap();
            let mut ui = Ui::default();
            for size in [[320., 180.], [480., 270.], [640., 360.], [800., 450.]] {
                ui.clear(size);
                game.ui(&mut ui, &UiInput::default());
                for q in &ui.quads {
                    let [x, y, w, h] = q.rect;
                    assert!(
                        x >= 0. && y >= 0. && x + w <= size[0] && y + h <= size[1],
                        "lobby overflow at {size:?} for {:?}",
                        q.rect
                    );
                }
            }
        }
        s.playing = true;
        s.generation += 1;
        game.set_roster(&mut scene, art(), s, 5).unwrap();
        assert!(game.in_match());
        let mut m = game.six.take().unwrap();
        assert_eq!(m.local, 5);
        assert_eq!(m.view.players[5].roster.hero(), last);
        let spawns = m.view.players.each_ref().map(|p| p.position);
        for (i, &p) in spawns.iter().enumerate() {
            assert_eq!(p, siege::Battlefield::<6>::spawn_point(i));
            assert!(!spawns[..i].contains(&p));
        }
        m.view.phase = Phase::Live(LIMIT);
        m.view.players[5].roster.a.hp = 0.;
        m.view.step(&mut m.boards, art(), Default::default());
        let map = m.view.siege.as_mut().unwrap();
        assert!(map.down(5));
        assert_eq!(map.team_deaths(1), 1);
        assert_eq!(map.team_deaths(0), 0);
        map.respawn[5] = 1;
        m.view.step(&mut m.boards, art(), Default::default());
        assert_eq!(m.view.players[5].position, spawns[5]);
        assert_eq!(m.view.players[5].roster.a.hp, last.hp());
        game.draw_match(&mut m, &mut scene, art(), 0.);
        game.six = Some(m);
        game.sound(&scene, &mut susuki::sound::Sound::default(), 0.);
        let mut ui = Ui::default();
        for size in [[320., 180.], [800., 450.]] {
            for tactical in [false, true] {
                game.tactical = tactical;
                ui.clear(size);
                game.ui(&mut ui, &UiInput::default());
                assert!(!ui.quads.is_empty());
            }
        }
        s.playing = false;
        s.generation += 1;
        s.players[4] = None;
        game.set_roster(&mut scene, art(), s, 5).unwrap();
        assert!(!game.in_match() && game.saved.is_none());
        assert!(!s.can_start());
    }

    #[test]
    fn stale_duel_invites_explain_the_version_mismatch() {
        let mut entry = Entry::default();
        for prefix in ["HA40-", "TG41-", "HA41-", "TG42-"] {
            let ticket = format!("{prefix}{}", "A".repeat(crate::net::INVITE_PAYLOAD_LEN));
            for value in [ticket.clone(), format!("https://example.com/#{ticket}")] {
                entry.paste(&value);
                assert!(entry.value.is_empty());
                assert_eq!(entry.warning, Some(crate::net::OLD_INVITE));
            }
        }
    }

    #[test]
    fn duel_invites_allow_different_prefix_lengths_on_both_maps() {
        for prefix in [crate::net::PREFIX, crate::net::TWIN_PREFIX] {
            let code = format!("{prefix}{}", "A".repeat(66));
            let mut entry = Entry::default();
            entry.paste(&code);
            assert_eq!(entry.value, code);
            entry.clear();
            entry.paste(&code[..code.len() - 1]);
            assert!(entry.value.is_empty());
            assert!(entry.warning.is_some());
        }
    }
}
