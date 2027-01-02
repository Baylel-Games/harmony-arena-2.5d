use super::*;

// Team colours are relative to the viewer, including on the east team.
pub(super) fn outline(i: usize, local: usize) -> Colour {
    if i & 1 == local & 1 {
        [64, 158, 255, 255]
    } else {
        [255, 66, 75, 255]
    }
}

// The closest free position is either the anchor itself or flush with one
// or two previous frames. Only consider positions of visible fighters.
fn place([x, y, w, h]: [f32; 4], size: f32, anchor: V, taken: &[V]) -> V {
    let step = size + 4.;
    let rim = step / 2. + 1.;
    let lo = [x + rim, y + rim];
    let hi = [x + w - rim, y + h - rim];
    let center = [anchor[0].clamp(lo[0], hi[0]), anchor[1].clamp(lo[1], hi[1])];
    let free = |p: V| {
        taken
            .iter()
            .all(|q| (p[0] - q[0]).abs() >= step || (p[1] - q[1]).abs() >= step)
    };
    if free(center) {
        return center;
    }
    let axis = |k: usize| {
        std::iter::once(center[k])
            .chain(taken.iter().flat_map(move |p| [p[k] - step, p[k] + step]))
            .filter(move |&v| v >= lo[k] && v <= hi[k])
    };
    let mut best = center;
    let mut score = f32::INFINITY;
    for cx in axis(0) {
        for cy in axis(1) {
            let p = [cx, cy];
            let d = sub(p, anchor);
            let cost = d[0] * d[0] + d[1] * d[1];
            if cost < score && free(p) {
                best = p;
                score = cost;
            }
        }
    }
    best
}

pub(super) fn draw<const N: usize>(
    ui: &mut Ui,
    area: [f32; 4],
    players: [&Field; N],
    local: usize,
    visible: &[bool; N],
    loc: impl Fn(V) -> V,
) {
    let size = if area[2] >= 110. { 10. } else { 8. };
    let mut centers = [O; N];
    let mut ids = [0; N];
    let mut count = 0;
    // Place the local fighter first, then allies. Enemies coming into view
    // can't shift friendly markers. Draw all stems underneath all portraits.
    let order = std::iter::once(local)
        .chain((0..N).filter(|&i| i != local && i & 1 == local & 1))
        .chain((0..N).filter(|&i| i & 1 != local & 1));
    for i in order.filter(|&i| visible[i]) {
        let p = loc(players[i].position);
        let q = place(area, size, p, &centers[..count]);
        centers[count] = q;
        ids[count] = i;
        count += 1;
        if dist(p, q) > size * 0.5 {
            ui.line(p, q, 2., r::DARK);
            ui.line(p, q, 1., outline(i, local));
        }
    }
    for j in (0..count).rev() {
        let i = ids[j];
        let [cx, cy] = centers[j];
        let x = cx - size * 0.5;
        let y = cy - size * 0.5;
        r::plate(ui, x - 2., y - 2., size + 4., size + 4., r::DARK);
        r::plate(ui, x - 1., y - 1., size + 2., size + 2., outline(i, local));
        r::map_portrait(ui, players[i].roster.hero() as usize, x, y, size);
        if i == local {
            // A gold pointer identifies the player without changing team colour.
            ui.rect(cx - 4., y + size - 1., 8., 1., r::DARK);
            ui.rect(cx - 3., y + size, 6., 1., r::DARK);
            ui.rect(cx - 3., y + size - 1., 6., 1., r::GOLD);
            ui.rect(cx - 2., y + size, 4., 1., r::GOLD);
            ui.rect(cx - 1., y + size + 1., 2., 1., r::PAPER);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn six_stacked_fighters_fit_at_center_and_edges_of_each_minimap() {
        for (w, h, size) in [
            (95.0_f32, 43.0_f32, 8.),
            (124., 55., 10.),
            (126., 57., 10.),
            (158., 72., 10.),
        ] {
            let area = [8., 8., w, h];
            let step = size + 4.;
            let rim = step * 0.5 + 1.;
            for x in [8., 8. + (w / 2.).floor(), 8. + w] {
                for y in [8., 8. + (h / 2.).floor(), 8. + h] {
                    let mut taken = Vec::new();
                    for _ in 0..6 {
                        let p = place(area, size, [x, y], &taken);
                        assert!((8. + rim..=8. + w - rim).contains(&p[0]));
                        assert!((8. + rim..=8. + h - rim).contains(&p[1]));
                        for q in &taken {
                            assert!((p[0] - q[0]).abs() >= step || (p[1] - q[1]).abs() >= step);
                        }
                        taken.push(p);
                    }
                }
            }
        }
    }
}
