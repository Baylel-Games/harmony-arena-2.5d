//! Both sets of scenery use the same ten collision meshes and device state.
//! Only game start chooses the art set. A restart or hero change keeps it.
use super::*;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(in super::super) enum Environment {
    Grove,
    Archive,
}

const GROVE: [&str; COUNT] = [
    "Maple Approach",
    "Amber Crossing",
    "The Wishing Well",
    "Wardens' Walk",
    "Autumn Court",
    "Lantern Pools",
    "The Bound Garden",
    "Hall of Offerings",
    "The Chain Stair",
    "The High Belfry",
];

impl Environment {
    pub(in super::super) fn scene(scene: &str) -> (Self, String) {
        if scene == "echo-archive" {
            return (Self::Archive, layouts::PLANS[WHISTLE].scene.to_owned());
        }
        if let Some(s) = scene.strip_prefix("echo-archive-") {
            return (Self::Archive, format!("echo-{s}"));
        }
        (Self::Grove, scene.to_owned())
    }
    pub(in super::super) fn place(self, map: &Layout) -> &'static str {
        match self {
            Self::Grove => GROVE[map.stage],
            Self::Archive => map.place,
        }
    }
    pub(in super::super) fn name(self) -> &'static str {
        match self {
            Self::Grove => "THE WEEPING GROVE",
            Self::Archive => "THE OLD ROAD",
        }
    }
    pub(in super::super) fn chapter(self, stage: usize) -> &'static str {
        if self == Self::Archive && stage >= MARSH {
            "FINAL ASCENT"
        } else {
            self.name()
        }
    }
}
