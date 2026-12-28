//! R toggles the two studies. Finish the current support first so the
//! transformation always starts and ends with both feet on the court.
use super::{motion::ease, Body, Clip, Study, World, HOME, V};

const ACTIVE_SCALE: f32 = 1.18;
pub(crate) const STRIKE: f32 = 32. / 60.;
const AWAKEN: f32 = 90. / 60.;
const RELEASE: f32 = 48. / 60.;
// art/boran/motion.mjs stores stance zero in the full transformation,
// then eleven short starts selected from the four-second idle.
const STANCES: usize = 12;
const ENTRY_FRAMES: usize = 9;

#[derive(Default, Debug, Clone, Copy, PartialEq)]
pub(crate) enum Form {
    #[default]
    Base,
    Awaken(f32),
    Charged,
    Release(f32),
}

impl Form {
    pub(crate) fn power(self) -> f32 {
        match self {
            Self::Base => 0.,
            Self::Awaken(t) => ease(t * 60., 27., 43.),
            Self::Charged => 1.,
            Self::Release(t) => 1. - ease(t * 60., 8., 36.),
        }
    }

    pub(crate) fn burst(self) -> Option<f32> {
        if let Self::Awaken(t) = self {
            let since = t - STRIKE;
            if since >= -0.00001 {
                return Some(since.max(0.));
            }
        }
        None
    }

    pub(crate) fn scale(self) -> f32 {
        1. + (ACTIVE_SCALE - 1.) * self.power()
    }

    pub(crate) fn take(self) -> Option<(usize, f32)> {
        match self {
            Self::Awaken(t) => Some((0, t / AWAKEN)),
            Self::Release(t) => Some((1, t / RELEASE)),
            _ => None,
        }
    }

    // One uninterrupted orbit. Keep the camera and both planted feet at
    // the same world location while switching between either set of clips.
    pub(crate) fn film(time: f32) -> (Self, Body, f32, f32) {
        const START: f32 = 0.9;
        const ACTIVE: f32 = START + AWAKEN;
        const END: f32 = ACTIVE + 16.;
        let t = time.rem_euclid(20.);
        let form = if t < START {
            Self::Base
        } else if t < ACTIVE {
            Self::Awaken(t - START)
        } else if t < END {
            Self::Charged
        } else if t < END + RELEASE {
            Self::Release(t - END)
        } else {
            Self::Base
        };
        let (mut b, mut angle, low) = Study::Loop.sample((t - ACTIVE).clamp(0., 16.));
        for (i, p) in b.pos.iter_mut().enumerate() {
            *p = HOME[i] + (*p - HOME[i]) * ACTIVE_SCALE;
        }
        if t < ACTIVE {
            angle = 0.48 - 0.25 * ease(t, 0., 1.43) + 0.47 * ease(t, 1.43, ACTIVE);
            if t < START {
                b.phase = 1. - 0.09 * (std::f32::consts::PI * t / START).sin().powi(2);
            }
        } else if t >= END {
            angle = 0.70 - 0.22 * ease(t, END, 20.);
            if t >= END + RELEASE {
                b.phase = 0.09
                    * (std::f32::consts::PI * (20. - t) / (20. - END - RELEASE))
                        .sin()
                        .powi(2);
            }
        }
        (form, b, angle, low)
    }
}

#[derive(Default, Clone)]
pub(crate) struct Storm {
    pub(crate) form: Form,
    pending: bool,
    stance: usize,
}

impl Storm {
    pub(crate) fn busy(&self) -> bool {
        self.pending || self.form.take().is_some()
    }

    pub(crate) fn take(&self) -> Option<(usize, f32)> {
        let (index, phase) = self.form.take()?;
        let length = if index == 0 { AWAKEN } else { RELEASE };
        let frame = (phase * length * 60.).round() as usize;
        if self.stance != 0 && frame < ENTRY_FRAMES {
            let first = (self.stance - 1) * ENTRY_FRAMES;
            let last = (STANCES - 1) * ENTRY_FRAMES - 1;
            Some((index + 2, (first + frame) as f32 / last as f32))
        } else {
            Some((index, phase))
        }
    }

    pub(crate) fn request(&mut self) {
        if self.form.take().is_none() {
            self.pending = true;
        }
    }

    pub(crate) fn advance(
        &mut self,
        b: &mut Body,
        world: &World,
        direction: V,
        walking: bool,
        dt: f32,
    ) {
        if self.pending {
            if b.pose().0 != Clip::Idle {
                b.stride(world, [0.; 2], false, dt, self.form.scale());
                return;
            }
            self.pending = false;
            self.stance = (b.phase * STANCES as f32).round() as usize % STANCES;
            b.phase = 0.;
            self.form = if self.form == Form::Charged {
                Form::Release(0.)
            } else {
                Form::Awaken(0.)
            };
        }
        self.form = match self.form {
            Form::Awaken(t) if t + dt >= AWAKEN - 0.00001 => Form::Charged,
            Form::Release(t) if t + dt >= RELEASE - 0.00001 => Form::Base,
            Form::Awaken(t) => Form::Awaken(t + dt),
            Form::Release(t) => Form::Release(t + dt),
            form => {
                if form == Form::Charged {
                    b.stride(world, direction, walking, dt, form.scale());
                } else {
                    b.advance(world, direction, walking, dt);
                }
                form
            }
        };
    }
}

#[cfg(test)]
mod tests {
    use super::super::{meadow, STEP};
    use super::*;

    #[test]
    fn cast_uses_nearest_idle_stance_without_extending_the_animation() {
        let world = meadow::court_bounds(Vec::new(), []);
        for start in [Form::Base, Form::Charged] {
            for i in 0..STANCES {
                let mut b = Body::new();
                b.phase = i as f32 / STANCES as f32;
                let mut s = Storm {
                    form: start,
                    ..Storm::default()
                };
                s.request();
                let offset = usize::from(start == Form::Charged);
                let frames = if offset == 0 { 90 } else { 48 };
                for f in 1..=frames {
                    s.advance(&mut b, &world, [0.; 2], false, 1. / 60.);
                    if f == frames {
                        assert!(s.take().is_none());
                        assert_ne!(s.form, start);
                    } else {
                        let (clip, phase) = s.take().unwrap();
                        assert_eq!(clip, offset + if i > 0 && f < ENTRY_FRAMES { 2 } else { 0 });
                        assert!((0. ..=1.).contains(&phase));
                    }
                }
            }
        }
    }

    #[test]
    fn tap_during_gallop_brakes_transforms_and_resumes_input() {
        let world = meadow::court_bounds(Vec::new(), []);
        let mut b = Body::new();
        let mut state = Storm::default();
        for _ in 0..(0.7 / STEP) as usize {
            state.advance(&mut b, &world, [0., 1.], false, STEP);
        }
        assert_eq!(b.pose().0, Clip::Run);
        for (target, walking) in [(Form::Charged, true), (Form::Base, false)] {
            state.request();
            let mut start = None;
            let mut struck = false;
            for _ in 0..(2.7 / STEP) as usize {
                state.advance(&mut b, &world, [0., 1.], walking, STEP);
                if state.form.take().is_some() {
                    state.request();
                    assert_eq!(*start.get_or_insert(b.pos), b.pos);
                    assert_eq!(b.pose().0, Clip::Idle);
                    struck |= state.form.burst().is_some();
                }
            }
            assert!(start.is_some());
            assert_eq!(state.form, target);
            assert_eq!(struck, target == Form::Charged);
            assert_eq!(b.pose().0, if walking { Clip::Walk } else { Clip::Run });
        }
    }

    #[test]
    fn storm_film_has_one_strike_and_closes_at_the_starting_feet() {
        let mut bursts = 0;
        let mut last = false;
        for i in 0..1200 {
            let (f, _, _, _) = Form::film(i as f32 / 60.);
            let active = f.burst().is_some();
            if active && !last {
                bursts += 1;
            }
            last = active;
            assert!((1. ..=1.18).contains(&f.scale()));
        }
        assert_eq!(bursts, 1);
        assert_eq!(Form::film(0.).1.pos, Form::film(19.999).1.pos);
    }
}
