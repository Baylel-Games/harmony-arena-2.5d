//! Portrait edit. The acting, cues and sound remain frame-locked to the
//! wide shot. Portraits sit above the actors, leaving the full lane below.
use super::*;

fn layout(ui: &mut Ui, first: usize, origin: V, scale: V) {
    for q in &mut ui.quads[first..] {
        let [x, y, w, h] = q.rect;
        let x0 = (origin[0] + x * scale[0]).round();
        let y0 = (origin[1] + y * scale[1]).round();
        q.rect = [
            x0,
            y0,
            (origin[0] + (x + w) * scale[0]).round() - x0,
            (origin[1] + (y + h) * scale[1]).round() - y0,
        ];
    }
}
fn logo(ui: &mut Ui, f: f32, end: bool) {
    let start = ui.quads.len();
    brand(ui, f, end);
    let scale = if end { 0.725 } else { 0.82 };
    layout(
        ui,
        start,
        [270. - 480. * scale, 480. - 270. * scale],
        [scale; 2],
    );
}
fn floating(ui: &mut Ui, t: f32, color: Tint) {
    for i in 0..98 {
        let seed = ((i * 43 + 51) % 191) as f32 / 191.;
        let u = (seed + t * (0.14 + seed * 0.13)).fract();
        let x = (i * 127 % 589) as f32 - 36. + u * 67.;
        let y = 988. - u * 1025.;
        let sz = if i % 9 == 0 { 3. } else { 1. };
        let alpha = (193. * (u * PI).sin()) as u8;
        ui.rect(
            x,
            y,
            sz,
            sz,
            rgba(if i % 4 == 0 { CREAM } else { color }, alpha),
        );
        if i % 7 == 3 {
            ui.rect(x - 1., y + sz, 1., 9., rgba(color, alpha / 2));
        }
    }
}
fn card(ui: &mut Ui, h: Hero, f: f32) {
    let out = smooth((f - 52.) / 18.);
    let start = ui.quads.len();
    let dy = -(460. * out + 73. * (1. - smooth(f / 11.)));
    let color = h.color().map(|n| (n as f32 * 0.9 + 25.) as u8);
    let zoom = 4.88 - 0.44 * smooth(f / 69.);
    let x = 72. - 270. / zoom;
    let y = match h {
        StarBoy => 15.,
        Scorch => 37.,
        Kumbaba => 32.,
        _ => 31.,
    };
    ui.image(
        [0., 0., 540., 365.],
        [h as u8 as f32 * 144. + x, y, 540. / zoom, 365. / zoom],
        [255; 4],
    );
    ui.fade([0., 0., 540., 82.], DARK, 0.65, 0., true);
    ui.fade([0., 148., 540., 210.], DARK, 0., 1., true);
    ui.rect(0., 358., 540., 8., DARK);
    for i in 0..135 {
        let x = i as f32 * 4.;
        let y = 400. - (x - 270.) * 0.091;
        ui.rect(x, 365., 4., y - 365., DARK);
        ui.rect(x, y, 4., 6., DARK);
        ui.rect(x, y + 3., 4., 2., rgba(color, 255));
        ui.rect(x, y + 14., 4., 1., rgba(color, 163));
    }
    let width = if h == Scorch { 334. } else { 415. };
    let text_x = 270. + 72. * (1. - smooth(f / 13.));
    display(
        ui,
        h.name(),
        text_x,
        245.,
        width,
        66.,
        CREAM,
        (f - 12.) / 23.,
    );
    let name = ultimate(h);
    let len = width.min(355.) * smooth(f / 13.);
    ui.rect(270. - len / 2., 328., len, 2., rgba(color, 195));
    let delta = (name.len() as f32 * 15. + 38.) / 2.;
    ui.image(
        [270. - delta, 342., 32., 32.],
        [h as u8 as f32 * 144. + 64., 200., 32., 32.],
        rgba(color, 255),
    );
    caption(ui, name, 292., 351., 2., 3., rgba(color, 255));
    layout(ui, start, [0., dy], [1., 1.]);
    floating(ui, f / 60., color);
}
fn closing(ui: &mut Ui, f: f32) {
    ui.rect(0., 0., 540., 960., DARK);
    for (i, h) in [Scorch, Colossus, Kumbaba, Bekonto, Abaraku, StarBoy]
        .into_iter()
        .enumerate()
    {
        let x = (i % 3) as f32 * 180.;
        let y = if i < 3 { 0. } else { 565. };
        let dir = if i < 3 { 1. } else { -1. };
        let enter = smooth((f - i as f32 * 1.35) / 14.);
        let follow = smooth(f / 170.);
        let z = 2.86 + 0.19 * follow;
        let h0 = y - dir * 67. * (1. - enter);
        let dx = if h == StarBoy { -1. } else { 0. };
        let source_y = if h == StarBoy { 1. } else { 19. };
        ui.alpha = enter;
        ui.image(
            [x + 2., h0, 176., 395.],
            [
                h as u8 as f32 * 144. + 72. - 88. / z + dx + dir * 6. * (1. - follow),
                source_y,
                176. / z,
                395. / z,
            ],
            [255; 4],
        );
        ui.rect(
            x + 2.,
            h0 + if i < 3 { 0. } else { 391. },
            176.,
            4.,
            rgba(h.color(), 220),
        );
    }
    ui.alpha = 1.;
    ui.rect(0., 0., 540., 960., rgba([2, 4, 12], 89));
    ui.fade([0., 177., 540., 218.], DARK, 0., 1., true);
    ui.fade([0., 565., 540., 217.], DARK, 1., 0., true);
    ui.fade([0., 0., 540., 132.], DARK, 0.61, 0., true);
    ui.fade([0., 829., 540., 131.], DARK, 0., 0.80, true);
    floating(ui, f / 60., BRASS);
    if f > 5. {
        logo(ui, f - 5., true);
    }
    ui.rect(
        0.,
        0.,
        540.,
        960.,
        rgba([2, 4, 11], (255. * smooth((f - 159.) / 20.)) as u8),
    );
}

pub(super) fn graphics(reel: &Reel, ui: &mut Ui) {
    let first = ui.quads.len();
    let f = reel.relative() as f32;
    let hero = reel.fight.players[0].roster.hero();
    if reel.impact > 0.38 && reel.frame.abs_diff(reel.last_beat) < 6 {
        ui.rect(
            0.,
            0.,
            540.,
            960.,
            rgba(CREAM, (reel.impact.powi(3) * 50.) as u8),
        );
    }
    match reel.cut {
        0 => {
            if f > 48. {
                ui.rect(
                    0.,
                    0.,
                    540.,
                    960.,
                    rgba([2, 5, 14], (177. * smooth((f - 48.) / 10.)) as u8),
                );
                logo(ui, f - 48., false);
            }
            floating(ui, f / 60., BRASS);
            if f < 13. {
                ui.rect(
                    0.,
                    0.,
                    540.,
                    960.,
                    rgba([3, 5, 12], (255. * (1. - smooth(f / 13.))) as u8),
                );
            }
        }
        1..=6 if f < 70. => card(ui, hero, f),
        10 => closing(ui, f),
        _ => {}
    }
    let swipe = ui.quads.len();
    if (1..=6).contains(&reel.cut) {
        curtain(ui, f, hero.color());
    }
    if reel.cut < 6 {
        let to = CUTS[reel.cut + 1].0;
        if reel.frame <= to {
            curtain(
                ui,
                reel.frame as f32 - to as f32,
                blocking::cast(reel.cut + 1).0[0].color(),
            );
        }
    }
    layout(ui, swipe, [0., 0.], [540. / 960., 960. / 540.]);
    if (7..=10).contains(&reel.cut) && f < 8. {
        ui.rect(
            0.,
            0.,
            540.,
            960.,
            rgba(CREAM, (215. * (1. - smooth(f / 8.))) as u8),
        );
    }
    let [w, h] = ui.size;
    let k = (w / 542.).min(h / 962.);
    let dx = (w - 540. * k) * 0.5;
    let dy = (h - 960. * k) * 0.5;
    layout(ui, first, [dx, dy], [k, k]);
    ui.rect(0., 0., w, dy, DARK);
    ui.rect(0., h - dy, w, dy, DARK);
    ui.rect(0., 0., dx, h, DARK);
    ui.rect(w - dx, 0., dx, h, DARK);
}
