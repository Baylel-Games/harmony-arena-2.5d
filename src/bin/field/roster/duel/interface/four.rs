use super::super::session::Cursor;
use super::*;
use lobby::TINT;

fn aim<const N: usize>(
    ui: &mut Ui,
    input: &UiInput,
    view: &camera::View,
    d: &mut Contest<N>,
    local: usize,
    cursor: &mut Cursor,
    show: bool,
) {
    // The projected chest is used only for the mouse. The authoritative
    // command carries an opponent's ground point in the shared world.
    let mut marks = [ABSENT; MAX_TARGETS];
    let mut feet = [ABSENT; MAX_TARGETS];
    let bodies = d.snapshot();
    for (j, b) in bodies.iter().enumerate() {
        let Some(slot) = enemy_slot(local, j, d.siege.is_some()) else {
            continue;
        };
        if !b.alive || b.hidden {
            continue;
        }
        let elevation = b.z + 42. * (b.scale - 1.).max(0.);
        marks[slot] = add(
            b.p,
            screen_to_world([0., -elevation / view.tilt.to_radians().tan()], view.angle),
        );
        feet[slot] = b.p;
    }
    let me = &mut d.players[local];
    me.roster.hover = input.pointer;
    me.combat
        .pointer_at(ui, input, me.position, marks, me.roster.tracking_shot());
    let target = me.combat.target.filter(|&slot| feet[slot] != ABSENT);
    cursor.heading = me.combat.aim;
    cursor.ground = me.combat.skills.ground;
    cursor.over_self = me.combat.over_self;
    cursor.point = me.combat.skills.ground;
    if free_storm_cursor(&me.roster) {
        cursor.lock = false;
        me.combat.target = None;
        return;
    }
    cursor.lock = target.is_some();
    if let Some(slot) = target {
        cursor.point = Some(feet[slot]);
        cursor.heading = Some(towards(me.position, feet[slot]));
        if show {
            me.combat.highlight(ui, marks);
        }
    } else if let Some(map) = &d.siege {
        if let Some(p) = map.hover(ui, input.pointer, local) {
            cursor.over_self = me.combat.direct_self;
            cursor.point = Some(p);
            cursor.heading = Some(towards(me.position, p));
        }
    }
}

fn arena_hud<const N: usize>(
    ui: &mut Ui,
    d: &Contest<N>,
    local: usize,
    ids: [usize; N],
    net: &str,
) {
    let [w, h] = ui.size;
    let tiny = w < 445. || h < 270.;
    let tight = w < 564. || h < 303.;
    let gap = if tight { 6. } else { 12. };
    let bw = if tiny {
        93.
    } else if tight {
        121.
    } else {
        158.
    };
    let bh = if tiny {
        14.
    } else if tight {
        17.
    } else {
        22.
    };
    let lx = w - gap - bw;
    let mut row = gap;
    for (i, p) in d.players.iter().enumerate() {
        if i == local {
            continue;
        }
        let hero = p.roster.hero();
        let a = &p.roster.a;
        let alive = a.hp > 0.;
        let c = if !alive { COOL } else { TINT[ids[i]] };
        ui.rect(lx, row, bw, bh, INK);
        ui.rect(lx, row, 2., bh, c);
        let mut start = lx + 6.;
        if !tight {
            hero.portrait(ui, [start - 2., row + 1., bh - 2., bh - 2.]);
            start += bh;
        }
        let status = if !alive {
            "OUT".into()
        } else if tiny {
            d.score[i].to_string()
        } else {
            format!("{}  /  2", d.score[i])
        };
        let name = format!("P{} {}", ids[i] + 1, hero.name());
        let space = lx + bw - width(&status, 1.) - start - 8.;
        let scale = (space / width(&name, 1.)).min(1.);
        ui.label(start, row + if tiny { 1. } else { 3. }, scale, c, &name);
        ui.label(
            lx + bw - width(&status, 1.) - 4.,
            row + if tiny { 1. } else { 3. },
            1.,
            if alive { GOLDEN } else { COOL },
            &status,
        );
        let y = row + bh - if tiny { 4. } else { 7. };
        let span = lx + bw - start - 4.;
        ui.bar(
            start,
            y,
            span,
            if tiny { 2. } else { 4. },
            a.hp / hero.hp(),
            c,
            [59, 72, 93, 255],
        );
        if a.total_shield() > 0. {
            ui.rect(start, y - 1., span * p.roster.shield_fraction(), 1., BONE);
        }
        row += bh + 1.;
    }
    let seconds = match d.phase {
        Phase::Live(t) => t.div_ceil(60),
        Phase::Ready(_) => 75,
        _ => 0,
    };
    let score = if tiny {
        format!("{}S", seconds)
    } else {
        format!("R{}   {}S", d.round, seconds)
    };
    let tx = if tiny { lx - 24. } else { (w * 0.5).round() };
    let ty = if w < 307. { 54. } else { gap };
    let size = if tight { 1. } else { 2. };
    let ww = width(&score, size) + 12.;
    ui.rect(tx - ww * 0.5, ty, ww, 8. + 7. * size, INK);
    label(ui, tx, ty + 4., size, BONE, &score);
    let status = if d.players[local].roster.a.hp <= 0. {
        "OUT".to_string()
    } else if tiny {
        format!("P{} {}", ids[local] + 1, d.score[local])
    } else {
        format!("P{}  /  YOU  {} OF 2", ids[local] + 1, d.score[local])
    };
    let status_width = width(&status, 1.) + 8.;
    ui.rect(
        tx - status_width * 0.5,
        ty + 10. + 7. * size,
        status_width,
        13.,
        INK,
    );
    label(ui, tx, ty + 13. + 7. * size, 1., TINT[ids[local]], &status);
    if !tight && !net.is_empty() {
        label(ui, lx + bw * 0.5, row + 3., 1., COOL, net);
    }
    let alive = d.players.iter().filter(|f| f.roster.a.hp > 0.).count();
    if d.players[local].roster.a.hp <= 0. && matches!(d.phase, Phase::Live(_)) {
        let x = (w * 0.5).round();
        let y = if tiny { h - 59. } else { h - 85. };
        ui.rect(x - 92., y, 184., 16., INK);
        label(
            ui,
            x,
            y + 4.,
            1.,
            GOLDEN,
            &format!("SPECTATING   /   {alive} ALIVE"),
        );
    }
    let mut occupied = Vec::<(V, f32)>::new();
    for (i, f) in d.players.iter().enumerate() {
        if f.roster.a.hp <= 0. || f.ward.phasing() || (i != local && f.ward.concealed()) {
            continue;
        }
        let a = &f.roster.a;
        let [px, py] = ui.over(
            f.position,
            (a.z + a.scale * 98.) / susuki::scene::SLICE_THICK,
        );
        let c = TINT[ids[i]];
        let span = if tight { 30. } else { 42. };
        let cc = d.control(i);
        let text = if cc.freeze > 0. {
            "FROZEN".into()
        } else if cc.stun > 0. {
            "STUNNED".into()
        } else if cc.net > 0. {
            "ROOTED".into()
        } else if i == local {
            "YOU".into()
        } else {
            format!("P{}", ids[i] + 1)
        };
        let half = (width(&text, 1.) + 6.).max(span + 2.) * 0.5;
        if px < -half || px > w + half {
            continue;
        }
        let px = px.clamp(half, (w - half).max(half));
        let top = if px + half > lx - 2. {
            row + if tight || net.is_empty() { 14. } else { 27. }
        } else if px < if w < 400. { 134. } else { 193. } {
            gap + if tight { 51. } else { 61. }
        } else {
            gap + 46.
        };
        let mut y = (py - 3.).max(top);
        // Keep nearby players' names readable in a pile-up. The ground
        // markers stay anchored to the actual body positions.
        for _ in 0..3 {
            if occupied
                .iter()
                .all(|&(q, r)| (px - q[0]).abs() > half + r + 2. || (y - q[1]).abs() > 15.)
            {
                break;
            }
            y += 16.;
        }
        occupied.push(([px, y], half));
        ui.rect(px - half, y - 13., half * 2., 16., INK);
        label(
            ui,
            px,
            y - 11.,
            1.,
            if cc.held() { GOLDEN } else { c },
            &text,
        );
        ui.bar(
            px - span * 0.5,
            y - 2.,
            span,
            4.,
            a.hp / a.hero.hp(),
            c,
            [66, 75, 95, 255],
        );
        if a.total_shield() > 0. {
            ui.rect(
                px - span * 0.5,
                y - 3.,
                span * f.roster.shield_fraction(),
                1.,
                BONE,
            );
        }
        let hit = d.labels[i];
        let age = d.frame.saturating_sub(hit.at);
        if hit.at != 0 && age < 32 {
            let msg = if !hit.hint.is_empty() {
                hit.hint.to_owned()
            } else if hit.hp > 0. {
                format!("-{}", hit.hp.ceil() as u32)
            } else {
                "BLOCK".into()
            };
            let y = (y - 24. - age as f32 * 0.43).max(3.);
            label(ui, px, y + 1., 1., INK, &msg);
            label(ui, px, y, 1., if i == local { ROSE } else { BONE }, &msg);
        }
    }
}

impl Game {
    pub(in crate::roster::duel) fn group_ui<const N: usize>(
        &mut self,
        ui: &mut Ui,
        input: &UiInput,
        m: &mut sync::Simulation<N>,
    ) {
        let ids = std::array::from_fn(|seat| self.camera.ids[seat]);
        let waiting = m.stalled_for > 0.1;
        let local = m.local;
        let d = &mut m.view;
        let saved = ui.zoom;
        ui.zoom *= self.camera.zoom;
        let [w, h] = ui.size;
        let x = (w * 0.5).floor();
        let y = (h * 0.5).floor();
        let host = self.room.as_ref().is_some_and(|r| r.quick_humans.is_none() && r.hosting_match());
        let active = matches!(d.phase, Phase::Live(_) | Phase::Ready(_));
        if !self.preview && active {
            aim(
                ui,
                input,
                &self.camera,
                d,
                local,
                &mut self.aim,
                self.hud && !self.tactical,
            );
        }
        if self.hud && active {
            let net = self
                .room
                .as_ref()
                .and_then(|r| r.route)
                .map_or_else(String::new, |path| network_label(path).0);
            let players = d.players.each_ref().map(Box::as_ref);
            if !self.tactical {
                for (i, p) in players.iter().enumerate() {
                    p.summon_bars(ui, enemy_slot(local, i, d.siege.is_some()).is_none());
                }
            }
            if let Some(map) = &d.siege {
                let view = siege::TeamView {
                    players,
                    local,
                    ids,
                };
                if self.tactical {
                    map.tactics(ui, view);
                } else {
                    map.hud(ui, view, d.frame, d.labels, &net);
                    players[local].kit_ui(ui, Some((map.progress[local], map.time)));
                }
            } else {
                players[local].roster_ui(ui);
                arena_hud(ui, d, local, ids, &net);
                if w > 610. && !crate::realm::wide(ui.size) {
                    ui.label(w - 78., h - 20., 1., COOL, "F9  LEAVE");
                }
            }
            if !self.tactical && w > 610. && !crate::realm::wide(ui.size) {
                ui.label(17., h - 20., 1., COOL, "ESC  MENU");
                if host && w > 730. {
                    ui.label(88., h - 20., 1., BONE, "F8 LOBBY");
                }
            }
        }
        ui.zoom = saved;
        let siege = d.siege.is_some();
        let winner = |n: u8| {
            if siege {
                n as usize == local & 1
            } else {
                n as usize == local
            }
        };
        let (title, hint) = match d.phase {
            _ if waiting => ("SYNCING".into(), "WAITING FOR PLAYERS"),
            Phase::Ready(t) if siege => (
                format!("TWIN GATES  {}V{}  {}", N / 2, N / 2, t.div_ceil(60)),
                if local & 1 == 0 {
                    "WEST TEAM  /  BREAK THE EAST CORE"
                } else {
                    "EAST TEAM  /  BREAK THE WEST CORE"
                },
            ),
            Phase::Ready(t) => (
                format!("ROUND {}   {}", d.round, t.div_ceil(60)),
                "FREE FOR ALL  /  WIN TWO ROUNDS",
            ),
            Phase::Live(_) => return,
            Phase::Finish(_, n) if siege => (
                if n == DRAW {
                    "BOTH CORES DOWN"
                } else if winner(n) {
                    "ENEMY CORE DOWN"
                } else {
                    "CORE LOST"
                }
                .into(),
                "",
            ),
            Phase::Finish(_, n) => (
                if n as usize >= N {
                    "DRAW".into()
                } else if winner(n) {
                    "ROUND WON".into()
                } else {
                    format!("P{} WINS ROUND", ids[n as usize] + 1)
                },
                "",
            ),
            Phase::Won(n) => {
                let draw = if siege { n == DRAW } else { n as usize >= N };
                let title = if draw {
                    "DRAW"
                } else if winner(n) {
                    "VICTORY"
                } else {
                    "DEFEAT"
                };
                let colour = if draw {
                    BONE
                } else if winner(n) {
                    GOLDEN
                } else {
                    ROSE
                };
                if w >= 500. && h >= 300. {
                    let ready = d.votes[local];
                    let selected = if ready { d.next_heroes[local] } else {
                        self.rematch.filter(|&hero| !d.teammate_has(local, hero))
                            .unwrap_or(d.players[local].roster.hero())
                    };
                    let votes = d.votes.iter().filter(|&&vote| vote).count();
                    let hint = if ready { format!("REMATCH CONFIRMED    {votes}/{N}") }
                        else { format!("CHOOSE YOUR FIGHTER    {votes}/{N}") };
                    let summary = if let Some(map) = &d.siege {
                        let side = local & 1;
                        format!("{}V{}    {} K   {} D   /   {} CS", N / 2, N / 2,
                            map.team_kills(side), map.team_deaths(side), map.kills[local])
                    } else {
                        ids.iter().zip(d.score).map(|(id, score)| format!("P{} {score}", id + 1))
                            .collect::<Vec<_>>().join("    ")
                    };
                    let response = results::screen(ui, input, title, &HEROES, selected, ready,
                        host, &hint, &summary, None, HEROES.map(|hero| d.teammate_has(local, hero)));
                    if let Some(hero) = response.pick { self.rematch = Some(hero); }
                    if response.vote { self.vote_click = true; }
                    if response.action != 0 { self.action = response.action; }
                    return;
                }
                let tight = h < 265. || w < 420.;
                let ww = (w - 10.).min(401.);
                let hh = if tight { 159. } else { 205. };
                let top = (y - hh * 0.5).floor();
                let left = x - ww * 0.5;
                ui.dim(0.65);
                ui.rect(left, top, ww, hh, INK);
                ui.frame(left, top, ww, hh, [78, 91, 113, 255]);
                ui.rect(left, top, ww, 2., colour);
                label(ui, x, top + 10., 2., colour, title);
                let result = if let Some(map) = &d.siege {
                    let side = local & 1;
                    format!(
                        "{}V{}    {} K   {} D   /   {} CS",
                        N / 2,
                        N / 2,
                        map.team_kills(side),
                        map.team_deaths(side),
                        map.kills[local]
                    )
                } else {
                    ids.iter()
                        .zip(d.score)
                        .map(|(id, score)| format!("P{} {score}", id + 1))
                        .collect::<Vec<_>>()
                        .join("    ")
                };
                label(ui, x, top + 33., 1., BONE, &result);
                let votes = d.votes.iter().filter(|&&v| v).count();
                let ready = d.votes[local];
                let selected = if ready {
                    d.next_heroes[local]
                } else {
                    self.rematch
                        .filter(|&hero| !d.teammate_has(local, hero))
                        .unwrap_or(d.players[local].roster.hero())
                };
                label(
                    ui,
                    x,
                    top + if tight { 50. } else { 59. },
                    1.,
                    COOL,
                    &format!("REMATCH  {votes}/{N}   /   {}", selected.name()),
                );
                let row = top + if tight { 65. } else { 79. };
                let passive = UiInput::default();
                if let Some(pick) = lobby::choose_hero(
                    ui,
                    if ready { &passive } else { input },
                    [left + 10., row, ww - 20., if tight { 26. } else { 36. }],
                    selected,
                    |hero| d.teammate_has(local, hero),
                ) {
                    self.rematch = Some(HEROES[pick as usize]);
                }
                let by = top + hh - if tight { 32. } else { 39. };
                if host && button(ui, input, x, by - 26., [124., 20.], CYAN, "F8  LOBBY") {
                    self.action = 2;
                }
                if !host {
                    label(ui, x, by - 18., 1., CYAN, "F1-F6 / 7-9 / N  CHOOSE A HERO");
                }
                if ready {
                    label(ui, x - 44., by + 6., 1., CYAN, "READY");
                } else if button(
                    ui,
                    input,
                    x - 44.,
                    by,
                    [146., 20.],
                    GOLDEN,
                    "BACKSPACE  REMATCH",
                ) {
                    self.vote_click = true;
                }
                if button(ui, input, x + 77., by, [84., 20.], COOL, "F9  LEAVE") {
                    self.action = 3;
                }
                return;
            }
        };
        if w >= 500. && h >= 300. {
            results::banner(ui, &title, hint, matches!(d.phase, Phase::Ready(_)));
            return;
        }
        let size = if width(&title, 2.) < w - 24. { 2. } else { 1. };
        let bw = width(&title, size).max(width(hint, 1.)) + 32.;
        ui.rect(x - bw * 0.5, y - 22., bw, 45., INK);
        ui.rect(x - bw * 0.5, y - 22., bw, 2., GOLDEN);
        label(
            ui,
            x,
            y - if hint.is_empty() { 7. } else { 13. },
            size,
            BONE,
            &title,
        );
        label(ui, x, y + 8., 1., GOLDEN, hint);
    }
}
