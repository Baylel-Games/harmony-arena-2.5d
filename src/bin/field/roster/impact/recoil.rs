//! Directional upper-body reaction, evaluated on top of the current stack.
//! Keeps attacks, a separate running gait and held animations in phase.
use super::*;
use std::sync::LazyLock;
use susuki::scene::SLICE_THICK;

type Curves = [[[f32; 4]; 17]; 8];
static CURVES: LazyLock<Curves> = LazyLock::new(|| {
    serde_json::from_str(include_str!("../../../../../assets/roster/recoil.json"))
        .expect("baked recoil tracks")
});

#[derive(Clone, Copy)]
pub(super) struct Recoil {
    pub age: f32,
    pub span: f32,
    pub strength: f32,
    along: V,
    track: usize,
}

impl Recoil {
    pub fn from_hit(yaw: f32, along: V, damage: f32, heavy: bool) -> Self {
        let front = polar(yaw);
        let x = dot(along, side(front));
        let y = dot(along, front);
        let track = if y.abs() >= x.abs() {
            usize::from(y > 0.)
        } else {
            2 + usize::from(x > 0.)
        };
        Self {
            age: 0.,
            span: if heavy { 0.30 } else { 0.183 },
            strength: if heavy {
                0.40 + 0.12 * sat(damage / 50.)
            } else {
                0.14 + 0.15 * sat(damage / 12.)
            },
            along,
            track: track + usize::from(heavy) * 4,
        }
    }

    pub fn draw(&self, a: &Arena, o: &mut Object, tilt: f32) -> Option<Object> {
        let motion = &CURVES[self.track];
        // Show the compression immediately, even for an impact on substep 2.
        let u = sat((self.age + 0.018) / (self.span + 0.018));
        let sample = 16. * u;
        let i = (sample as usize).min(15);
        let [bend, twist, turn, drop]: [f32; 4] = std::array::from_fn(|j| {
            motion[i][j] + (motion[i + 1][j] - motion[i][j]) * (sample - i as f32)
        });
        let force = self.strength;
        let left = mul(side(self.along), -1.);
        let lean = add(mul(self.along, bend), mul(left, 0.65 * twist));
        let front = polar(o.turn);
        // Keep the planted half under the body. Run-and-gun already supplies
        // a separate lower stack, so in that case we reuse its exact seam.
        let split = o.layer_range[0] == 0;
        let hips = if split {
            let z = if a.hero == Colossus { 45. } else { 33. };
            (z / SLICE_THICK).round() as u16
        } else if o.tilt_at > 0. {
            // Scorch's moving torso includes a long sash below the belt.
            o.tilt_at.round() as u16
        } else {
            o.layer_range[0]
        };
        let legs = split.then(|| {
            let mut l = o.clone();
            l.layer_range[1] = hips + 2;
            l
        });
        o.layer_range[0] = hips.saturating_sub(1);
        o.tilt_at = hips as f32;
        o.roll += force * dot(lean, side(front));
        o.pitch += force * dot(lean, front);
        o.turn += turn * force * 0.90;
        o.alt -= drop * force * 6. * o.scale * tilt.to_radians().cos();
        // Pull the torso slightly into the belt on the hardest impacts.
        o.alt -= bend.abs() * force * 2.5 * o.scale;
        if split {
            o.alt = o.alt.max(0.);
        }
        legs
    }
}
