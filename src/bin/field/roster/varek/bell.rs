//! Doom Bell has one moving mark per confirmed first contact. The second
//! chime turns those marks into independent ground positions.
use super::*;

#[derive(Clone, Copy)]
pub(in crate::roster) struct Mark {
    pub(in crate::roster) target: Option<usize>,
    pub(in crate::roster) p: V,
}

#[derive(Clone)]
pub(in crate::roster) struct Chime {
    pub(in crate::roster) f: f32,
    pub(in crate::roster) start: V,
    pub(in crate::roster) axis: V,
    pub(in crate::roster) marks: Vec<Mark>,
}

fn living(t: &Dummy) -> bool {
    t.p != duel::ABSENT && !t.hidden && !t.structure
}

impl Chime {
    pub(super) fn retire(&mut self, slot: usize) {
        // Once locked, the seal belongs to the terrain. Retiring a troop
        // or reusing its slot must never drag that seal to a new body.
        if self.f < BELL_LOCK {
            self.marks.retain(|m| m.target != Some(slot));
        }
    }

    fn follow(&mut self, a: &Arena) {
        self.marks.retain_mut(|m| {
            let Some(t) = m.target.and_then(|i| a.foes.get(i)).filter(|t| living(t)) else {
                return false;
            };
            m.p = t.p;
            if self.f == BELL_LOCK {
                m.target = None;
            }
            true
        });
    }

    // A body may be inside several seals, including a seal behind cover.
    // Select a single clear source and carry that exact origin into combat.
    fn source(&self, p: V, a: &Arena) -> Option<V> {
        self.marks
            .iter()
            .map(|m| m.p)
            .filter(|&q| dist(p, q) <= BELL_RADIUS + 0.001 && a.clear(q, p))
            .min_by(|&x, &y| dist(x, p).total_cmp(&dist(y, p)))
    }
}

impl Hunter {
    pub(super) fn ring(&mut self, a: &mut Arena, c: &mut Cast) {
        let mut marks = Vec::new();
        for i in 0..a.foes.len() {
            let t = a.foes[i];
            let delta = sub(t.p, a.p);
            if !living(&t)
                || t.z > a.z + 70.
                || len(delta) > BELL_REACH + 0.001
                || dot(delta, c.axis) < -0.001
                || !a.clear(a.p, t.p)
            {
                continue;
            }
            self.hit(a, i, Bell, a.p, 20., HitSound::Heavy);
            marks.push(Mark {
                target: Some(i),
                p: t.p,
            });
        }
        c.hit = !marks.is_empty();
        self.bell = Some(Chime {
            f: BELL_HIT,
            start: a.p,
            axis: c.axis,
            marks,
        });
    }

    pub(in crate::roster) fn reject_bell(&mut self, slot: usize) {
        // Duels resolve guard, phase and parry after both actors have ticked.
        // Reject only the provisional mark, never a later, unrelated hit.
        if let Some(b) = self.bell.as_mut().filter(|b| b.f == BELL_HIT) {
            b.retire(slot);
            if let Some(c) = self.cast.as_mut().filter(|c| c.kind == Bell) {
                c.hit = !b.marks.is_empty();
            }
        }
    }

    pub(in crate::roster) fn bell_origin(&self, source: Option<V>) -> Option<V> {
        let bell = self.bell.as_ref()?;
        source.filter(|&p| bell.f == BELL_STRIKE && bell.marks.iter().any(|m| m.p == p))
    }

    pub(super) fn advance_bell(&mut self, a: &mut Arena) {
        let Some(mut bell) = self.bell.take() else {
            return;
        };
        bell.f += DF;
        // Keep the seal and impact effects alive for the same 32 frames after judgment.
        if bell.f > BELL_STRIKE + 32. || a.hp <= 0. {
            return;
        }
        if bell.f <= BELL_LOCK {
            bell.follow(a);
        } else if bell.f == BELL_STRIKE && !bell.marks.is_empty() {
            // Loop by victim, not by seal. A new arrival can be hit and
            // overlapping seals deal the same damage as one clear hit.
            for i in 0..a.foes.len() {
                let t = a.foes[i];
                if living(&t) {
                    if let Some(origin) = bell.source(t.p, a) {
                        self.hit(a, i, Bell, origin, a.value(R), HitSound::Heavy);
                        if a.special(R) {
                            self.marked |= 1 << i;
                            self.mark_time = 4.;
                            a.foes[i].tag("RESONANCE", 4.);
                        }
                    }
                }
            }
        }
        self.bell = Some(bell);
    }
}
