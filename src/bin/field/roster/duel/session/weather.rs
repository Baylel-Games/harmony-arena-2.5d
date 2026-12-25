use super::{Args, Scene};

// Fifteen seconds per transition. Keep the darkest sky at the original court
// lighting and leave long clear stretches between showers.
const STAGES: [[f32; 3]; 6] = [
    // daylight, rain, mist
    [0.795, 0., 0.],
    [0.765, 0.55, 0.],
    [0.71, 0., 0.22],
    [0.60, 0., 0.],
    [0.65, 0., 0.],
    [0.75, 0., 0.],
];

fn conditions(seconds: f32) -> [f32; 3] {
    let stage = seconds / 15.;
    let i = stage as usize % STAGES.len();
    let from = STAGES[i];
    let to = STAGES[(i + 1) % STAGES.len()];
    let t = stage.fract();
    let blend = t * t * (3. - 2. * t);
    std::array::from_fn(|k| from[k] + (to[k] - from[k]) * blend)
}

pub(super) struct Cycle {
    day: Option<f32>,
    rain: Option<f32>,
    fog: Option<f32>,
}

impl Cycle {
    pub(super) fn new(args: &Args) -> Self {
        Self {
            day: args.day,
            rain: args.rain,
            fog: args.fog,
        }
    }

    pub(super) fn apply(&self, scene: &mut Scene, seconds: f32) {
        let [day, rain, fog] = conditions(seconds);
        scene.day = Some(self.day.unwrap_or(day));
        scene.weather.rain = self.rain.unwrap_or(rain);
        scene.weather.fog = self.fog.unwrap_or(fog);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn showers_give_way_to_mist_then_clear_skies_without_jumps() {
        assert_eq!(conditions(0.), conditions(90.));
        assert_eq!(conditions(15.), [0.765, 0.55, 0.]);
        assert_eq!(conditions(30.), [0.71, 0., 0.22]);
        assert_eq!(conditions(45.), [0.60, 0., 0.]);
        let mut last = conditions(0.);
        for tick in 1..=90 * 60 {
            let next = conditions(tick as f32 / 60.);
            for (a, b) in next.into_iter().zip(last) {
                assert!((a - b).abs() < 0.001);
            }
            last = next;
        }
    }
}
