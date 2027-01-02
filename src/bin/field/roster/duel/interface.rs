use super::*;
mod four;
use crate::roster::hud::crown;
mod lobby;
use susuki::ui::{width, Colour};

pub(super) const INK: Colour = [9, 14, 25, 244];
pub(super) const GOLDEN: Colour = [252, 195, 112, 255];
pub(super) const BONE: Colour = [251, 240, 217, 255];
pub(super) const COOL: Colour = [157, 185, 208, 255];
pub(super) const CYAN: Colour = [103, 234, 216, 255];
pub(super) const ROSE: Colour = [255, 133, 110, 255];

// Keep the raw ground cursor during the second jump and the throw.
// Neither move should be retargeted to a hovered hero, minion or tower.
fn free_storm_cursor(r: &Roster) -> bool {
    if r.hero() == Boran {
        return r.height() > 0. || r.boran.carried().is_some();
    }
    let _ = r;
    false
}

fn network_label(route: crate::net::Route) -> (String, Colour) {
    let path = if route.direct {
        "DIRECT".to_owned()
    } else if route.region.is_empty() {
        "RELAY".to_owned()
    } else {
        format!("RELAY {}", route.region)
    };
    let ms = match route.ms {
        0 => "<1 MS".into(),
        t if t >= 1000 => format!("{t}MS"),
        t => format!("{t} MS"),
    };
    let color = match route.ms {
        0..60 => CYAN,
        60..120 => GOLDEN,
        _ => ROSE,
    };
    (format!("{path} {ms}"), color)
}

pub(super) fn label(ui: &mut Ui, x: f32, y: f32, size: f32, c: Colour, name: &str) {
    ui.text(
        (x - width(name, size) * 0.5).round(),
        y.round(),
        size,
        c,
        name,
    );
}
pub(super) fn button(
    ui: &mut Ui,
    input: &UiInput,
    x: f32,
    y: f32,
    size: V,
    c: Colour,
    name: &str,
) -> bool {
    let [w, h] = size;
    let hover = input
        .pointer
        .is_some_and(|p| (p[0] - x).abs() < w * 0.5 && (y..y + h).contains(&p[1]));
    let l = (x - w * 0.5).round();
    if crate::realm::wide(ui.size) && h>=18. {
        use crate::realm as r;
        r::plate(ui,l,y,w,h,if hover {c} else {r::PANEL});
        r::frame(ui,l,y,w,h,if hover {r::PAPER} else {c});
        let sz=((w-8.)/r::measure(name,10.,false)*10.).floor().min(9.);
        r::body(ui,x,y+h*0.5,sz,if hover {r::INK} else {c},name,0);
        return input.click && hover;
    }
    ui.rect(l, y, w, h, if hover { c } else { INK });
    ui.frame(
        l,
        y,
        w,
        h,
        if hover { BONE } else { [c[0], c[1], c[2], 164] },
    );
    label(
        ui,
        x,
        y + (h - 7.) * 0.5,
        1.,
        if hover { INK } else { c },
        name,
    );
    input.click && hover
}
impl Game {
    pub(super) fn entry_ui(&mut self, ui: &mut Ui, input: &UiInput) {
        if cfg!(target_arch = "wasm32") { return; }
        let [w, h] = ui.size;
        let x = (w * 0.5).floor();
        if self.solo.roster.picking {
            let trailer = w >= 488.;
            let n = 4. + trailer as u8 as f32 + if self.twin { 2. } else { 0. };
            let bw = ((w - 10.) / n).floor().min(143.) - 4.;
            let bh = if h < 315. { 15. } else { 21. };
            let y = h - bh - if h < 315. { 5. } else { 9. };
            let tight = bw < 102.;
            let dx = bw + 4.;
            let first = x - (n - 1.) * dx * 0.5;
            if button(
                ui,
                input,
                first,
                y,
                [bw, bh],
                GOLDEN,
                if self.twin {
                    "1V1 BOT"
                } else if self.opponent().is_some() {
                    if bw >= 88. {
                        "1-9/N/B/L BOT"
                    } else {
                        "ENTER BOT"
                    }
                } else if bw >= 52. {
                    "PRACTICE"
                } else {
                    "1-9/N/B/L TRAIN"
                },
            ) {
                self.solo.roster.queued = Some(self.solo.roster.cursor);
            }
            let text = match self.opponent() {
                Some(rival) if tight => format!("Y {}", rival.name()),
                Some(rival) => format!("Y  BOT  {}", rival.name()),
                None => "Y  BOT OFF".to_owned(),
            };
            let short = self.opponent().map(|h| {
                if h == Boran && width("Y STORM", 1.) + 6. <= bw {
                    "Y STORM".to_owned()
                } else {
                    format!("Y {}", h.shortcut())
                }
            });
            let bot_label = if width(&text, 1.) + 6. <= bw {
                &text
            } else {
                short.as_deref().unwrap_or("Y BOT")
            };
            if button(ui, input, first + dx, y, [bw, bh], ROSE, bot_label) {
                self.cycle_bot();
            }
            let mut host = first + dx * 2.;
            if self.twin {
                for (action, label, compact) in [
                    (session::BOTS_2V2, "2V2 BOTS", "2V2"),
                    (session::BOTS_3V3, "3V3 BOTS", "3V3"),
                ] {
                    let text = if width(label, 1.) + 6. <= bw { label } else { compact };
                    if button(ui, input, host, y, [bw, bh], GOLDEN, text) {
                        self.action = action;
                    }
                    host += dx;
                }
            }
            if button(
                ui,
                input,
                host,
                y,
                [bw, bh],
                CYAN,
                if tight { "F7 HOST" } else { "F7  CREATE LOBBY" },
            ) {
                self.action = 1;
            }
            if button(
                ui,
                input,
                host + dx,
                y,
                [bw, bh],
                CYAN,
                if tight { "F8 JOIN" } else { "F8  JOIN CODE" },
            ) {
                self.action = 2;
            }
            if trailer
                && button(
                    ui,
                    input,
                    host + 2. * dx,
                    y,
                    [bw, bh],
                    BONE,
                    if tight { "F10 REEL" } else { "F10  TRAILER" },
                )
            {
                self.action = 4;
            }
        } else if w > 390. {
            let y = if h < 295. || w < 490. { 38. } else { 67. };
            let dx = if h < 295. || w < 490. { 6. } else { 12. };
            let l = w - dx - 127.;
            ui.rect(l, y, 127., 15., INK);
            label(ui, l + 63., y + 4., 1., CYAN, "F7 HOST   F8 JOIN");
            if h >= 295. && w >= 490. {
                ui.rect(l, y + 18., 127., 15., INK);
                label(ui, l + 63., y + 22., 1., BONE, "MMB PAN   F CENTER");
            }
        }
    }
    pub(super) fn room_ui(&mut self, ui: &mut Ui, input: &UiInput) {
        if self.room.as_ref().is_some_and(|r| r.quick_humans.is_some()) { return; }
        if self.room.as_ref().is_some_and(|r| r.party.is_some()) {
            self.lobby_ui(ui, input);
            return;
        }
        let r = self.room.as_ref().unwrap();
        let [w, h] = ui.size;
        let x = (w * 0.5).floor();
        let y = (h * 0.5).floor();
        let ww = (w - 22.).min(360.);
        let hue = r.hero.color();
        let accent = [hue[0], hue[1], hue[2], 255];
        ui.rect(0., 0., w, h, [3, 8, 18, 202]);
        ui.rect(x - ww / 2., y - 91., ww, 182., INK);
        ui.frame(x - ww / 2., y - 91., ww, 182., [76, 91, 113, 255]);
        ui.rect(x - ww / 2., y - 91., ww, 2., accent);
        label(
            ui,
            x,
            y - 77.,
            1.,
            GOLDEN,
            if r.siege {
                "TWIN GATES   /   ONLINE  1V1"
            } else {
                "AFOR   /   ONLINE  1V1"
            },
        );
        r.hero.portrait(ui, [x - 21., y - 62., 42., 42.]);
        label(ui, x, y - 15., 1., accent, r.hero.name());
        let title = r.error.unwrap_or(r.note);
        label(
            ui,
            x,
            y + 1.,
            if width(title, 2.) < ww - 19. { 2. } else { 1. },
            if r.error.is_some() { ROSE } else { BONE },
            title,
        );
        let hint = if r.error.is_some() {
            "F9 TO RETURN AND TRY AGAIN"
        } else if r.invite.is_some() {
            "PASTE TO A FRIEND   /   VALID FOR 10 MIN"
        } else if r.side == 1 {
            "LOOKING FOR THE HOST"
        } else {
            "CONTACTING RELAY"
        };
        label(ui, x, y + 26., 1., COOL, hint);
        if r.invite.is_some() {
            let seconds =
                600u64.saturating_sub(r.issued.map(|t| t.elapsed().as_secs()).unwrap_or(0));
            label(
                ui,
                x,
                y + 41.,
                1.,
                CYAN,
                &format!(
                    "WAITING FOR RIVAL   {:02}:{:02}",
                    seconds / 60,
                    seconds % 60
                ),
            );
            if button(
                ui,
                input,
                x - 64.,
                y + 58.,
                [122., 22.],
                CYAN,
                "F7 COPY AGAIN",
            ) {
                self.action = 1
            }
        }
        let bx = if r.invite.is_some() { x + 64. } else { x };
        if button(ui, input, bx, y + 58., [122., 22.], GOLDEN, "F9 BACK") {
            self.action = 3
        }
    }
    pub(super) fn battle_ui(&mut self, ui: &mut Ui, input: &UiInput) {
        let choices = self.available_heroes();
        let m = self.battle.as_mut().unwrap();
        let local = m.local;
        let waiting = m.stalled_for > 0.1;
        let d = &mut m.view;
        let (me, them) = d.players.split_at_mut(1);
        let (me, them) = if local == 0 {
            (&mut me[0], &them[0])
        } else {
            (&mut them[0], &me[0])
        };
        let saved = ui.zoom;
        ui.zoom *= self.camera.zoom;
        let [w, h] = ui.size;
        let enemy = &them.roster.a;
        let hidden = them.ward.concealed()
            || them.ward.phasing()
            || d.siege.as_ref().is_some_and(|s| s.down(1 - local));
        let elevation = enemy.z + 42. * (enemy.scale - 1.).max(0.);
        let chest = (elevation + 42.) / susuki::scene::SLICE_THICK;
        let over = ui.over(enemy.p, chest);
        let mut marks = [enemy.p, ABSENT];
        // Move the hover plane to match jumping opponents without changing
        // the ground reticle used for area spells.
        if elevation > 0. {
            let v = screen_to_world(
                [0., -elevation / self.camera.tilt.to_radians().tan()],
                self.camera.angle,
            );
            marks[0] = add(marks[0], v)
        }
        if !self.preview {
            me.roster.hover = input.pointer;
            if self.aim.lock {
                me.combat.target = Some(0)
            }
            me.combat
                .pointer_at(ui, input, me.position, marks, me.roster.tracking_shot());
            // The previous hover selected this opponent. Keep the 1v1
            // reticle within the same small margin as Saya's dive press.
            if self.aim.lock
                && !hidden
                && d.siege.is_none()
                && matches!(d.phase, Phase::Live(_))
                && me.roster.hero() == Saya
                && me.roster.height() > 0.
                && !me.roster.a.tumbling()
                && me.roster.swallow.held_target().is_none()
            {
                me.combat.target = input
                    .pointer
                    .and_then(|p| combat::pointer_hit(p, over, ui.zoom, true))
                    .map(|_| 0);
            }
            self.aim.heading = me.combat.aim;
            self.aim.ground = me.combat.skills.ground;
            self.aim.over_self = me.combat.over_self;
            self.aim.point = me.combat.skills.ground;
            let free = free_storm_cursor(&me.roster);
            self.aim.lock = me.combat.target == Some(0) && !hidden && !free;
            if hidden || free {
                me.combat.target = None
            }
            if let Some(map) = &d.siege {
                if !self.aim.lock && !free {
                    if let Some(p) = map.hover(ui, input.pointer, local) {
                        self.aim.over_self = me.combat.direct_self;
                        self.aim.point = Some(p);
                        self.aim.heading = Some(towards(me.position, p));
                    }
                }
            }
        }
        let x = (w * 0.5).round();
        let y = (h * 0.5).round();
        if self.hud
            && !(d.siege.is_some() && matches!(d.phase, Phase::Finish(..) | Phase::Won(_)))
            && !(crown::wide(ui) && matches!(d.phase, Phase::Won(_)))
        {
            if !self.tactical {
                me.summon_bars(ui, true);
                them.summon_bars(ui, false);
            }
            if let Some(map) = &d.siege {
                let link = if let Some(route) = self.room.as_ref().and_then(|r| r.route) {
                    network_label(route).0
                } else if self.preview {
                    "PREVIEW".to_owned()
                } else {
                    "VS BOT".to_owned()
                };
                let players = if local == 0 {
                    [&**me, &**them]
                } else {
                    [&**them, &**me]
                };
                let view = siege::TeamView {
                    players,
                    local,
                    ids: [0, 1],
                };
                if self.tactical && matches!(d.phase, Phase::Live(_)) {
                    map.tactics(ui, view);
                } else {
                    map.hud(ui, view, d.frame, d.labels, &link);
                    me.kit_ui(ui, Some((map.progress[local], map.time)));
                }
            } else {
                me.roster_ui(ui);
                let tight = h < 295. || w < 490.;
                let l = if tight { 6. } else { 12. };
                let bh = if tight { 36. } else { 46. };
                let bw = if w < 400. { 104. } else { 156. };
                let left = w - l - bw;
                let styled=crown::wide(ui);
                if !styled {
                    let col = enemy.hero.color();
                    let c = [col[0], col[1], col[2], 255];
                    ui.rect(left, l, bw, bh, INK);
                    let portrait = if bw > 140. { bh } else { 0. };
                    if portrait > 0. {
                        enemy
                            .hero
                            .portrait(ui, [w - l - bh + 2., l + 2., bh - 4., bh - 4.]);
                    }
                    let hp = format!("{} HP", enemy.hp.ceil() as u32);
                    let name = enemy.hero.name();
                    let size = ((bw - portrait - 16. - width(&hp, 1.)) / width(name, 1.)).min(1.);
                    ui.text(left + 6., l + 5., size, c, name);
                    ui.text(
                        w - l - portrait - 6. - width(&hp, 1.),
                        l + 5.,
                        1.,
                        BONE,
                        &hp,
                    );
                    ui.bar(
                        left + 5.,
                        l + if tight { 14. } else { 17. },
                        bw - portrait - 10.,
                        if tight { 7. } else { 9. },
                        enemy.hp / enemy.hero.hp(),
                        if enemy.hurt > 0.05 { ROSE } else { c },
                        [65, 79, 99, 245],
                    );
                    if enemy.total_shield() > 0. {
                        ui.rect(
                            left + 5.,
                            l + 15.,
                            (bw - portrait - 10.) * them.roster.shield_fraction(),
                            2.,
                            [232, 204, 255, 255],
                        );
                    }
                }
                let practice = self.room.as_ref().is_some_and(|r| r.wind_trial);
                let (info, color) = if practice {
                    ("PRACTICE BOT".into(), GOLDEN)
                } else if self.preview {
                    ("DUEL PREVIEW".to_string(), COOL)
                } else if self.room.as_ref().is_some_and(|r| r.offline) {
                    ("VS BOT".to_owned(), GOLDEN)
                } else if let Some(route) = self.room.as_ref().and_then(|r| r.route) {
                    network_label(route)
                } else {
                    ("CONNECTING".into(), COOL)
                };
                if styled {
                    crown::rival(ui, &them.roster, &info, color);
                } else {
                    ui.text(left + 6., l + bh - 13., 1., color, &info);
                }
                // A relay can be used briefly while UDP paths are negotiated.
                // Only warn during active play, after the opening countdown.
                let high_ping = color == ROSE && matches!(d.phase, Phase::Live(_));
                if high_ping {
                    let edge = w - l;
                    ui.rect(edge - 66., l + bh + 2., 66., 13., INK);
                    label(ui, edge - 33., l + bh + 5., 1., ROSE, "HIGH PING");
                }
                let seconds = match d.phase {
                    Phase::Live(t) => t.div_ceil(60),
                    Phase::Ready(_) => 75,
                    _ => 0,
                };
                let sy = if w < 421. { l + bh + 3. } else { l };
                if styled {
                    crown::timer(ui, d.round, seconds, [d.score[local], d.score[1-local]]);
                    if practice {
                        let hint = if d.frame==0 { "MOVE OR CAST TO START" } else { "BACKSPACE  RESET" };
                        let span = crate::realm::measure(hint, 7., false) + 12.;
                        crate::realm::plate(ui, x - span * 0.5, 45., span, 14., INK);
                        crate::realm::body(ui, x, 52., 7., GOLDEN, hint, 0);
                    }
                } else {
                    let score = if w < 464. {
                        format!("{} {:02} {}", d.score[local], seconds, d.score[1 - local])
                    } else {
                        format!(
                            "{}  -  {:02}  -  {}",
                            d.score[local],
                            seconds,
                            d.score[1 - local]
                        )
                    };
                    let sw = width(&score, if w < 530. { 1. } else { 2. }) + 18.;
                    let sx = if w < 421. { x } else { (l + 156. + left) / 2. };
                    ui.rect(sx - sw / 2., sy, sw, if w < 530. { 18. } else { 29. }, INK);
                    label(
                        ui,
                        sx,
                        sy + if w < 530. { 5. } else { 7. },
                        if w < 530. { 1. } else { 2. },
                        BONE,
                        &score,
                    );
                    if practice {
                        let hint = if d.frame == 0 {
                            "MOVE OR CAST TO START"
                        } else {
                            "BACKSPACE  RESET"
                        };
                        let top = sy + if w < 530. { 19. } else { 30. };
                        let span = width(hint, 1.) + 12.;
                        ui.rect(sx - span * 0.5, top, span, 15., INK);
                        label(ui, sx, top + 4., 1., GOLDEN, hint);
                    } else if w >= 530. {
                        label(ui, sx, sy + 34., 1., GOLDEN, &format!("ROUND  {}", d.round));
                    }
                }
                if !hidden && me.combat.target == Some(0) {
                    me.combat.highlight(ui, marks);
                }
                if !hidden && enemy.hurt > 0. && !tight {
                    let [px, py] = over;
                    ui.rect(
                        px - 16.,
                        py - 49.,
                        32. * sat(enemy.hp / enemy.hero.hp()),
                        2.,
                        ROSE,
                    );
                }
                // Read the actual timers on the other player's target. A grab
                // alone should not show a stun badge.
                for (p, index, color, status) in [
                    (&**me, local, CYAN, &enemy.foes[0]),
                    (&**them, 1 - local, ROSE, &me.roster.a.foes[0]),
                ] {
                    if (index != local && p.ward.concealed())
                        || p.ward.phasing()
                        || p.roster.knocked_out()
                    {
                        continue;
                    }
                    let a = &p.roster.a;
                    let [px, py] = ui.over(
                        p.position,
                        (a.z + a.scale * 103.) / susuki::scene::SLICE_THICK,
                    );
                    let top = if high_ping && px > w - l - 100. {
                        l + bh + 17.
                    } else if styled && (px < crown::edge(w) || px > w-crown::edge(w)) {
                        69.
                    } else if px < l + 162. || px > left - 6. {
                        l + bh + 3.
                    } else if w < 421. {
                        l + bh + 23.
                    } else if w < 530. {
                        l + 22.
                    } else {
                        l + 45.
                    };
                    let badge = if status.stun > 0. {
                        "STUNNED"
                    } else {
                        "ROOTED"
                    };
                    let badge_half = width(badge, 1.) * 0.5 + 4.;
                    let show_badge = matches!(d.phase, Phase::Live(_))
                        && (status.stun > 0. || status.net > 0.)
                        && a.hp > 0.
                        && (0.0..=w).contains(&px);
                    let top = if show_badge {
                        // On compact screens the score sits below both panels.
                        top.max(if w < 421. { sy + 20. } else { l + bh + 17. })
                    } else {
                        top
                    };
                    let py = py.max(top + if show_badge { 19. } else { 5. }) - if styled { 2. } else { 0. };
                    if styled {
                        crown::pointer(ui, px, py+4., index==local);
                    } else {
                        for i in 0..4 {
                            let n = i as f32;
                            ui.rect(px - 4. + n, py - 5. + n, 9. - n * 2., 1., color);
                        }
                    }
                    let py = py - if styled { 7. } else { 0. };
                    let badge_x = px.clamp(badge_half, (w - badge_half).max(badge_half));
                    if show_badge {
                        ui.rect(badge_x - badge_half, py - 19., badge_half * 2., 12., INK);
                        label(ui, badge_x, py - 17., 1., GOLDEN, badge);
                    }
                    let hit = d.labels[index];
                    let age = d.frame.saturating_sub(hit.at);
                    if matches!(d.phase, Phase::Ready(_)) {
                        let name = if index == local { "YOU" } else { "RIVAL" };
                        let len = width(name, 1.) + 8.;
                        let y = (py - 19.).max(top);
                        ui.rect(px - len * 0.5, y, len, 12., INK);
                        label(ui, px, y + 2., 1., color, name);
                    } else if age < 34 && hit.at != 0 {
                        let (msg, mut tint) = if !hit.hint.is_empty() {
                            (hit.hint.to_owned(), GOLDEN)
                        } else if hit.hp > 0. {
                            (
                                format!("-{}", hit.hp.ceil() as u32),
                                if index == local { ROSE } else { BONE },
                            )
                        } else {
                            (
                                format!("BLOCK {}", hit.absorbed.ceil() as u32),
                                [208, 180, 255, 255],
                            )
                        };
                        tint[3] = (255. * sat((34 - age) as f32 / 10.)) as u8;
                        let sz = if tight || msg.len() > 5 { 1. } else { 2. };
                        let len = width(&msg, sz);
                        let mut cx = px + if index == local { -12. } else { 12. };
                        let mut y = py - 9. - sz * 7. - age as f32 * 0.48;
                        if show_badge {
                            // Reserve the first row for control. In a tight
                            // crop let damage float beside the badge instead.
                            y -= 14.;
                            if top + sz * 7. + 6. > py - 19. {
                                let side = if badge_x < w * 0.5 { 1. } else { -1. };
                                cx = badge_x + side * (badge_half + len * 0.5 + 6.);
                            }
                            y = y.max(top + 2.);
                        }
                        let x = (cx - len / 2.).clamp(3., (w - len - 3.).max(3.));
                        let y = y.max(top);
                        if styled {
                            let cap = if msg.len() > 5 { 9. } else { 16. };
                            let half = crate::realm::measure(&msg, cap, true) * 0.5 + 2.;
                            let left = (cx-half).clamp(0., (w-2.*half).max(0.));
                            crown::impact(ui, left+half, y+cap*0.5, cap, tint, &msg);
                        } else {
                            ui.rect(
                                x.round() - 3.,
                                y.round() - 2.,
                                len + 6.,
                                7. * sz + 5.,
                                [9, 15, 23, (tint[3] as f32 * 0.78) as u8],
                            );
                            ui.label(x.round(), y.round(), sz, tint, &msg);
                        }
                    }
                }
                let status = enemy.foes[0];
                if matches!(d.phase, Phase::Live(_)) && (status.held() || status.slow > 0.) {
                    let cc = if status.freeze > 0. {
                        "FROZEN"
                    } else if status.stun > 0. {
                        "STUNNED"
                    } else if status.net > 0. {
                        "ROOTED"
                    } else {
                        "SLOWED"
                    };
                    let len = width(cc, 1.) + 10.;
                    ui.rect(l, l + bh + 2., len, 13., INK);
                    label(ui, l + len * 0.5, l + bh + 5., 1., ROSE, cc);
                }
                if w > 665. && !crate::realm::wide(ui.size) {
                    ui.label(w - 82., h - 21., 1., COOL, "F9  LEAVE");
                }
            }
        }
        if self.hud
            && !self.tactical
            && !crate::realm::wide(ui.size)
            && w > 610.
            && matches!(d.phase, Phase::Ready(_) | Phase::Live(_))
        {
            ui.label(17., h - 20., 1., COOL, "ESC  MENU");
            if w > 730. && self.room.as_ref().is_some_and(|r| r.quick_humans.is_none() && r.hosting_match()) {
                ui.label(88., h - 20., 1., BONE, "F8 LOBBY");
            } else if w > 750. {
                let keys = if w >= 850. {
                    "F1-F6/7-9/N/B/L  HERO"
                } else {
                    "F1-F6/7-9/N/B/L"
                };
                ui.label(88., h - 20., 1., BONE, keys);
            }
        }
        ui.zoom = saved;
        if let Some(room) = self.room.as_mut().filter(|r| r.await_start) {
            let title = format!("{}  VS  {}", me.roster.hero().name(), enemy.hero.name());
            let size = if w < 390. || width(&title, 2.) + 36. > w { 1. } else { 2. };
            let quick = Self::bot_scene(&self.solo.demo);
            let bw = (width(&title, size) + 32.).max(if quick { 252. } else { 216. });
            let top = (h * 0.21)
                .round()
                .max(if quick && h < 240. { 27. } else { 46. });
            let wide=crate::realm::wide(ui.size);
            let bh=if quick {102.}else{76.};
            if wide {
                use crate::realm as r;
                r::plate(ui,x-bw*0.5-2.,top-2.,bw+4.,bh+5.,r::DARK);
                r::plate(ui,x-bw*0.5,top,bw,bh,r::INK);
                r::frame(ui,x-bw*0.5,top,bw,bh,r::GOLD);
                r::gem(ui,x,top,4.,r::GOLD);
                let sz=((bw-16.)/r::measure(&title,10.,true)*10.).floor().min(12.);
                r::title(ui,x,top+16.,sz,r::PAPER,&title,0);
            } else {
                ui.rect(x - bw * 0.5, top, bw, bh, INK);
                ui.rect(x - bw * 0.5, top, bw, 2., GOLDEN);
                label(ui, x, top + 9., size, BONE, &title);
            }
            if button(
                ui,
                input,
                x,
                top + 30.,
                [bw - 24., 22.],
                CYAN,
                if room.siege {
                    "ENTER   START TWIN GATES"
                } else if quick {
                    "ENTER   START ARENA"
                } else {
                    "ENTER   START DUEL"
                },
            ) || input.accept
            {
                room.await_start = false;
                self.settings.block_mouse = true;
            }
            if quick {
                let half = (bw - 30.) * 0.5;
                let shift = half * 0.5 + 3.;
                if button(
                    ui,
                    input,
                    x - shift,
                    top + 56.,
                    [half, 20.],
                    GOLDEN,
                    if room.siege { "TAB   ARENA" } else { "TAB   TWIN GATES" },
                ) {
                    room.start_choice = Some(session::StartChoice::Map);
                }
                if button(
                    ui,
                    input,
                    x + shift,
                    top + 56.,
                    [half, 20.],
                    BONE,
                    "0   PRACTICE",
                ) {
                    room.start_choice = Some(session::StartChoice::Practice);
                }
            }
            let hint="Y  CHANGE BOT   /   F9  HEROES";
            let by=top + if quick { 85. } else { 60. };
            if wide {crate::realm::body(ui,x,by+3.,8.,crate::realm::BLUE,hint,0);}
            else {label(ui,x,by,1.,COOL,hint);}
            return;
        }
        let (title, sub) = match d.phase {
            _ if waiting => ("SYNCING".into(), "WAITING FOR RIVAL"),
            Phase::Ready(t) if d.siege.is_some() => (
                format!("TWIN GATES   {}", t.div_ceil(60)),
                if w < 440. {
                    "DESTROY THE ENEMY CORE"
                } else {
                    "ESCORT MINIONS   /   BREAK THE ENEMY CORE"
                },
            ),
            Phase::Ready(t) => (
                if w < 610. || h < 315. {
                    format!("ROUND  {}", d.round)
                } else {
                    format!("{}  VS  {}", me.roster.hero().name(), enemy.hero.name())
                },
                if t > 90 {
                    "3"
                } else if t > 30 {
                    "2"
                } else {
                    "1"
                },
            ),
            Phase::Live(_) => return,
            Phase::Finish(_, n) if d.siege.is_some() => (
                if n as usize == local {
                    "ENEMY CORE DOWN"
                } else if n == DRAW {
                    "BOTH CORES DOWN"
                } else {
                    "CORE LOST"
                }
                .to_owned(),
                "",
            ),
            Phase::Finish(_, n) => (
                if n == DRAW {
                    "DRAW"
                } else if n as usize == local {
                    "ROUND WON"
                } else {
                    "ROUND LOST"
                }
                .to_owned(),
                "",
            ),
            Phase::Won(n) => {
                let win = n as usize == local;
                let ready = d.votes[local];
                let tint = if win { GOLDEN } else { ROSE };
                let title = if n == DRAW {
                    "DRAW"
                } else if win {
                    "VICTORY"
                } else {
                    "DEFEAT"
                };
                if w >= 500. && h >= 300. {
                    let offline = self.room.as_ref().is_some_and(|r| r.offline);
                    let selected = if ready { d.next_heroes[local] }
                        else { self.rematch.unwrap_or(me.roster.hero()) };
                    let hint = if ready { "WAITING FOR RIVAL" }
                        else if !offline && d.votes[1 - local] { "RIVAL WANTS A REMATCH" }
                        else { "CHOOSE YOUR FIGHTER" };
                    let summary = d.siege.as_ref().map(|map| {
                        let t = map.time.saturating_sub(FINISH as u32) / 60;
                        let towers = map.posts.iter()
                            .filter(|p| p.team != local && !p.core() && !p.alive()).count();
                        format!("{:02}:{:02}   {}-{} KO   {} CS   {} TOWERS", t / 60, t % 60,
                            map.team_kills(local), map.team_deaths(local), map.kills[local], towers)
                    });
                    let duel = summary.is_none().then_some([
                        (me.roster.hero(), d.score[local], "YOU"),
                        (enemy.hero, d.score[1 - local], if offline { "BOT" } else { "RIVAL" }),
                    ]);
                    let response = results::screen(ui, input, title, choices, selected, ready,
                        false, hint, summary.as_deref().unwrap_or(""), duel, [false; HEROES.len()]);
                    if let Some(hero) = response.pick { self.rematch = Some(hero); }
                    if response.vote { self.vote_click = true; }
                    if response.action != 0 { self.action = response.action; }
                    return;
                }
                let tight = w < 440. || h < 266.;
                let count = choices.len() as f32;
                let preferred = if tight { 39. } else { 48. };
                let ww = (count * preferred + 36.).min(w - 6.);
                let step = ((ww - 36.) / count).floor();
                let card = step - 6.;
                let first = (x - (count * step - 6.) * 0.5).round();
                let extra = if d.siege.is_some() {
                    if tight {
                        17.
                    } else {
                        23.
                    }
                } else {
                    0.
                };
                let hh = if tight { 138. } else { 159. } + extra;
                let top = (y - hh / 2.).round();
                let row = top + if tight { 41. } else { 48. } + extra;
                ui.rect(0., 0., w, h, [3, 7, 14, 145]);
                ui.rect(x - ww / 2., top, ww, hh, INK);
                ui.frame(x - ww / 2., top, ww, hh, [78, 91, 113, 255]);
                ui.rect(x - ww / 2., top, ww, 2., tint);
                label(
                    ui,
                    x,
                    top + 9.,
                    2.,
                    tint,
                    &if d.siege.is_some() {
                        title.to_owned()
                    } else {
                        format!("{title}   {} - {}", d.score[local], d.score[1 - local])
                    },
                );
                let hint = if self.room.as_ref().is_some_and(|r| r.offline) {
                    if d.siege.is_some() {
                        "TWIN GATES   /   PLAY AGAIN"
                    } else {
                        "ARENA VS BOT   /   PLAY AGAIN"
                    }
                } else if ready {
                    "WAITING FOR RIVAL"
                } else if d.votes[1 - local] {
                    "RIVAL WANTS A REMATCH"
                } else {
                    "CHOOSE A HERO TO PLAY AGAIN"
                };
                label(ui, x, top + if tight { 29. } else { 32. }, 1., COOL, hint);
                if let Some(map) = &d.siege {
                    let seconds = map.time.saturating_sub(FINISH as u32) / 60;
                    let structures = map
                        .posts
                        .iter()
                        .filter(|p| p.team != local && !p.core() && !p.alive())
                        .count();
                    let line = format!(
                        "{:02}:{:02}   {}-{} KO   {} CS   {} TOWERS",
                        seconds / 60,
                        seconds % 60,
                        map.team_kills(local),
                        map.team_deaths(local),
                        map.kills[local],
                        structures
                    );
                    let ly = row - extra + if tight { 0. } else { 1. };
                    ui.rect(x - ww / 2. + 8., ly, ww - 16., 14., [20, 34, 48, 248]);
                    label(ui, x, ly + 3., 1., BONE, &line);
                }
                let mut selected = if ready {
                    d.next_heroes[local]
                } else {
                    self.rematch.unwrap_or(me.roster.hero())
                };
                for (i, &hero) in choices.iter().enumerate() {
                    let left = first + i as f32 * step;
                    let hover = !ready
                        && input.pointer.is_some_and(|p| {
                            (left..left + card).contains(&p[0])
                                && (row..row + card + 10.).contains(&p[1])
                        });
                    if hover && input.click {
                        selected = hero;
                        self.rematch = Some(hero);
                    }
                    let active = selected == hero;
                    let edge = if active {
                        GOLDEN
                    } else if hover {
                        CYAN
                    } else {
                        [57, 76, 96, 255]
                    };
                    ui.image(
                        [left, row, card, card],
                        [i as f32 * 144., 232., 40., 40.],
                        [255; 4],
                    );
                    if !active && !hover {
                        ui.rect(left, row, card, card, [6, 13, 26, 100]);
                    }
                    ui.frame(left - 1., row - 1., card + 2., card + 2., edge);
                    label(
                        ui,
                        left + card * 0.5,
                        row + card + 4.,
                        1.,
                        if active { GOLDEN } else { COOL },
                        hero.shortcut(),
                    );
                }
                label(ui, x, row + card + 15., 1., CYAN, selected.name());
                let by = top + hh - 28.;
                if ready {
                    label(ui, x - 44., by + 6., 1., CYAN, "REMATCH CONFIRMED");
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
            results::banner(ui, &title, sub, matches!(d.phase, Phase::Ready(_)));
            return;
        }
        let size = if width(&title, 2.) > w - 40. { 1. } else { 2. };
        let bw = (width(&title, size).max(width(sub, 1.)) + 42.)
            .max(153.)
            .min(w - 10.);
        let yy = if matches!(d.phase, Phase::Ready(_)) {
            (y - h * 0.17).max(86.)
        } else {
            y
        };
        ui.rect(x - bw * 0.5, yy - 25., bw, 50., INK);
        ui.rect(x - bw * 0.5, yy - 25., bw, 2., GOLDEN);
        label(
            ui,
            x,
            yy - if sub.is_empty() { 7. } else { 14. },
            size,
            BONE,
            &title,
        );
        label(ui, x, yy + 7., 1., GOLDEN, sub);
    }
}

pub(super) mod results;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::net::Route;

    #[test]
    fn small_hud_labels_fit_and_warn_without_rounding_a_local_path_to_zero() {
        for (ms, direct, region, text, color) in [
            (0, true, "", "DIRECT <1 MS", CYAN),
            (32, true, "", "DIRECT 32 MS", CYAN),
            (80, false, "EU", "RELAY EU 80 MS", GOLDEN),
            (120, true, "", "DIRECT 120 MS", ROSE),
            (201, false, "EU", "RELAY EU 201 MS", ROSE),
            (9999, false, "AP", "RELAY AP 9999MS", ROSE),
        ] {
            let item = network_label(Route { ms, direct, region });
            assert_eq!(item, (text.to_owned(), color));
            assert!(width(&item.0, 1.) <= 92.);
        }
    }
}
