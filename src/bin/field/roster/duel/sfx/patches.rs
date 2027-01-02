//! Performance patches. First column is the tail limit in milliseconds.
//! Each layer has alternative recordings, level %, playback rate %, delay ms.
//! Do the small edits once and submit ONE complete voice to Susuki so its
//! polyphony cap can't drop a layer during a crowded lane fight.
use super::stems::{Stem, N};
use super::{Clip, OnceLock, Sound};
use crate::roster::master::GRASP_DELAY_MS;
use Stem::*;

struct Layer(&'static [Stem], u16, u16, u16);
struct Patch(u32, &'static [Layer]);
macro_rules! cues {
    ($($cue:ident $ms:literal { $([$($stem:ident),+] $level:literal $rate:literal $delay:expr;)+ })+) => {
        #[derive(Clone,Copy,Debug,PartialEq,Eq)]
        #[repr(usize)]
        pub(in crate::roster::duel) enum Fx { $($cue),+ }
        const ALL: &[Fx] = &[$(Fx::$cue),+];
        fn patch(cue: Fx) -> Patch {
            match cue {
                $(Fx::$cue => Patch($ms, &[$(Layer(&[$($stem),+], $level, $rate, $delay)),+])),+
            }
        }
    };
}

cues! {
    // Liora. Short cloth and air transients leave room for the next beat.
    WandFlick 310 { [WindBlade] 47 171 0; [LightAir] 34 173 26; }
    RoseCrescent 880 { [SteelSweep,ClothSurge] 39 140 0; [WindBlade] 63 113 170; }
    WindLink 680 { [Cord] 41 129 0; [Pluck] 39 164 35; [Shimmer] 33 159 82; }
    WindSphere 1170 { [Halo] 42 137 0; [LightAir] 54 94 10; }
    Updraft 810 { [LightAir] 45 135 0; [Soar] 53 103 125; }
    Tempest 2200 { [Pull] 36 132 0; [WindBlade] 57 79 332; [Soar] 42 78 520; }
    Jete 790 { [HeelSoft] 38 129 0; [Soar] 44 126 25; [Shimmer] 24 154 159; }
    Pirouette 361 { [ClothSurge] 40 153 0; [LightAir] 43 169 47; }

    // Master Ghoul. Keep the low voice and delayed impacts from the
    // original cast, with a different close-up attack on each take.
    RakeLeft 630 { [Hook,Fist,Glove] 48 137 0; [ClothSurge,Scuff] 23 106 11; }
    RakeRight 630 { [Uppercut,Hook,Knock] 47 142 0; [Sheaf,ClothSurge] 24 118 16; }
    RakeHit 450 { [Knuckle,Smack,Body] 48 94 0; [Tooth,BiteSteel] 30 88 17; }
    FrostboneCall 1220 { [Shade,Phase] 37 108 0; [Icicle,Crystal] 26 86 340; }
    BlackGrasp 1720 { [Phase,Pull] 36 122 0; [Boulder,Dirt] 29 112 GRASP_DELAY_MS; }
    FrostboneHunt 590 { [Nick,Whip] 41 96 0; [IceTick,Plate] 23 114 83; }
    FrostboneHit 830 { [Thud,Body,Knock] 44 91 0; [IcePunch,IceElbow] 32 102 3; }
    GhoulPounce 520 { [ClothSurge,Whip] 41 126 0; [Knuckle,Smack] 30 112 220; }
    GraveSwarm 1680 { [Dirt,Scuff] 39 96 125; [Rubble,StoneRoll] 28 116 285; }
    VoidboneBlast 395 { [Knuckle,Smack] 45 131 0; [Violet,Negative] 28 143 7; }
    ShadowIn 1240 { [Shade,Negative] 41 93 0; [VacuumSeal,Pull] 20 101 172; }
    ShadowOut 850 { [Dirt,Scuff] 46 101 0; [Phase,Shade] 28 116 96; }
    GhoulJump 560 { [Scuff,HeelSoft] 44 108 0; [ClothSurge,Leather] 30 124 31; }
    GhoulLand 640 { [Thud,Body] 41 92 0; [Dirt,Leather] 26 102 5; }
    DeathWail 2400 { [Shade,Negative] 32 90 0; [PressureDrop,Bass] 24 94 350; }
    GhoulStep 330 { [HeelSoft,Dirt,Boot] 54 89 0; [Scuff,Leather] 24 94 23; }

    // Varek. The crack, seal and glass break use independent release cues,
    // so getting interrupted before contact also cuts the right sound.
    ChainDraw 316 { [Cord,ClothSurge] 43 122 0; [Ratchet] 25 139 5; [DrawSteel] 18 115 19; }
    ChainReverse 334 { [ReverseCut,ClothSurge] 46 117 0; [Ratchet] 27 119 9; }
    ChainArc 415 { [SteelSweep,Arc] 44 108 0; [Cord] 44 125 15; [Ratchet] 22 103 58; }
    WhipUncoil 287 { [Cord,SteelSweep] 49 121 0; [Ratchet] 33 134 9; [ClothSurge] 31 130 40; }
    WhipOrbit 403 { [WindBlade,Soar] 51 115 0; [Arc,SteelSweep] 41 125 36; [Ratchet] 25 128 66; }
    ChainVault 262 { [RopeSnap,Cord] 54 151 0; [SteelSweep] 35 159 3; [Latch] 30 157 69; }
    VaultRush 259 { [Soar,WindBlade] 54 135 0; [ClothSurge] 41 146 12; [ReverseCut] 27 168 60; }
    // Airborne Space. The short unspooling sound ends before contact.
    // Only the confirmed rebound mixes steel, body impact and lift.
    VaultCast 120 { [Cord] 46 185 0; [Ratchet,Latch] 28 174 0; }
    VaultLash 164 { [Whip,BladeShort] 64 198 0; [Nick] 31 170 0; [RopeSnap] 38 163 0; }
    VaultRise 365 { [BiteSteel] 35 133 0; [Knuckle,Knock] 59 123 0; [Soar,LightAir] 58 166 4; [SteelSong] 17 166 16; }
    StakeDraw 350 { [DrawSteel,Nick] 31 144 0; [Leather] 20 154 12; }
    HolySeal 462 { [Halo,Shimmer] 49 117 0; [Answer] 19 120 18; }
    WaterFan 376 { [Vial,Crystal] 47 128 0; [Leather] 25 137 11; [Vial] 28 152 58; }
    ChainHit 374 { [BiteSteel,BladeCatch] 54 128 0; [Knuckle,Knock] 58 104 5; }
    FlailHit 561 { [Thud,Knock] 59 96 0; [Clunk] 35 93 3; [SteelSong] 34 134 16; }
    StakeRush 300 { [ClothSurge] 53 131 0; [WindBlade] 52 117 18; [Cord] 21 146 65; }
    StakeDrive 574 { [Knock,Thud] 56 94 0; [Splinters] 28 115 8; [BladeCatch] 29 128 11; }
    HunterTurn 503 { [Soar,ClothSurge] 38 134 0; [Cord] 23 139 22; }
    HunterLand 436 { [Scuff,Heel] 42 110 0; [Ratchet] 19 123 26; }
    HolyVerdict 1310 { [Halo,Afterglow] 38 104 0; [Splinters] 29 117 5; [Shimmer] 20 95 39; }
    FlaskBreak 1230 { [Shatter,Crystal] 27 121 0; [Vial] 25 123 4; [FireWhirl] 33 135 23; }
    HolyWave 980 { [FireSwing,WindBlade] 38 115 0; [Crystal] 26 118 7; }
    BellDraw 384 { [Ratchet,DrawSteel] 37 92 0; [Tension] 29 113 12; [ClothSurge] 19 95 26; }
    BellSweep 361 { [Arc,SteelSweep] 49 103 0; [RopeSnap] 33 104 66; [Whip] 48 110 75; }
    BellMark 1080 { [Plate,Latch] 22 97 0; [Shimmer] 13 119 23; }
    BellLock 1550 { [Lock,Clunk] 23 89 0; [Halo] 21 112 19; }
    BellJudgment 1430 { [Thud,Body] 46 81 0; [Bass] 31 102 6; [Afterglow] 44 108 7; [Shimmer] 26 92 31; }
    Scald 240 { [Spit,Cinders] 32 123 0; [Vial] 12 103 12; }
    ChainSnap 357 { [Whip,BladeShort] 64 122 0; [Nick] 29 131 7; }
    ReverseSnap 415 { [Whip,BladeShort] 59 141 0; [Knuckle] 27 143 37; }
    ArcSnap 690 { [Whip,SteelSweep] 48 109 0; [WindBlade] 32 99 24; }
    // Saya. Boot leather and a scarf snap on the attack, bright brass
    // for the parry and a separate, low impact on a successful launch.
    Talon 337 { [Glove,Hook,Fist] 64 148 0; [ClothSurge,Scuff] 46 159 3; [SteelSong] 18 174 19; }
    FeatherFan 431 { [Flyby,Whip] 71 145 0; [Pluck,Nick] 46 150 0; [Sheaf] 38 151 38; }
    LowSweep 502 { [Arc,FireWhirl] 57 142 0; [Scuff,Leather] 50 108 3; [ClothSurge] 44 131 68; }
    Backflip 519 { [Uppercut,Hook] 55 146 0; [Soar,LightAir] 49 173 5; [Cord] 29 120 33; }
    LastSecond 358 { [Latch,BladeCatch] 54 138 0; [Halo,Edge] 47 171 0; }
    BicycleKick 784 { [Whip,ClothSurge] 53 130 0; [DrawSteel,Edge] 37 121 8; [Soar] 36 135 88; }
    Scissors 343 { [Scuff,Leather] 52 144 0; [Flyby,Soar] 66 181 0; [SteelSong] 22 161 22; }
    SpreadWings 478 { [Sunwing,LightAir] 49 150 0; [ClothSurge,Sheaf] 60 136 3; [HeelSoft] 28 156 28; }
    BootHit 349 { [Jab,Smack,Knuckle] 67 131 0; [Heel,Boot] 36 144 4; [Body] 32 114 9; }
    VolleyHit 715 { [Uppercut,Knock] 80 98 0; [Thud,Bass] 63 97 1; [SteelSong] 36 107 4; [Soar] 32 175 40; }
    WingChime 540 { [Nick,Pluck] 52 149 0; [Shimmer,Halo] 48 167 0; [ClothSurge] 41 143 7; }

    // Twin Gates fountain.
    FountainSip 778 { [Bubble] 68 115 0; [Welling] 52 149 0; [Facet] 28 136 64; [Bubble] 29 143 182; }

    // Elder. A pod opens at the hand, then bark and soil answer on hit.
    BriarCast 416 { [LeafSpray] 82 128 0; [Sheaf,Cord,GrassNorth,GrassSouth] 34 137 6; [BloomSnap] 36 142 47; }
    BarkWall 1180 { [RootRise] 78 145 0; [GrassEast,GrassWest] 42 110 64; [RootCrack] 33 131 216; [LeafSpray] 46 86 415; }
    PlantBud 518 { [LeafSpray] 66 128 0; [Dirt,GrassWest] 51 84 14; [BloomSnap] 46 101 81; }
    SaplingRise 906 { [Dirt,GrassEast] 51 101 0; [RootRise] 62 174 95; [RootCrack] 35 156 229; [LeafSpray] 49 116 315; }
    SpearCast 528 { [VineLash] 72 135 0; [LeafSpray] 41 143 14; [Whip,Cord] 42 121 18; }
    VineCast 930 { [VineLash] 83 92 0; [LeafSpray] 61 85 36; [RootCrack] 26 170 130; }
    ForestCall 2110 { [RootRise] 90 83 0; [Boulder,Granite] 49 76 41; [VineLash] 48 73 253; [RootCrack] 59 98 483; [LeafSpray] 56 68 798; }
    LeafLaunch 676 { [LeafSpray] 86 106 0; [GrassNorth,GrassEast] 57 113 8; [Cord,Sheaf] 38 85 29; }
    RootRush 623 { [VineLash] 62 134 0; [GrassEast,GrassWest] 55 92 0; [RootCrack] 48 134 12; }
    SeedStrike 390 { [BloomSnap] 76 116 0; [Thud,Body,Dirt] 52 128 4; [LeafSpray] 29 153 38; }
    RootStrike 680 { [RootCrack] 69 102 0; [BloomSnap] 62 79 11; [Granite,Boulder] 42 128 19; }
    BloomBite 355 { [BloomSnap] 86 102 0; [Tooth,Thud] 43 114 8; }
    Burrow 865 { [Dirt,Rubble] 50 86 0; [RootRise] 66 112 6; [VineLash] 56 98 95; }
    GroveStep 378 { [GrassNorth,GrassEast,GrassSouth,GrassWest] 84 113 0; [Dirt,HeelSoft] 47 102 8; }
    // Kumbaba · singing steel over a short spray of dry grains. The
    // flurry sweeps are triggered separately at each apparition.
    Cut 392 { [DrawSteel,ReverseCut,Arc,Sickle] 79 133 0; [Edge,SteelSong] 57 143 0; [Grit,Grains,Dust] 32 162 25; }
    Backslash 423 { [BladeShort,BladeWide,BladeLong,Arc] 72 117 0; [Riposte,Nick] 59 119 11; [SandRun,Dust] 29 159 32; }
    SabreEnd 636 { [BladeWide,BladeLong,Sickle,SteelSweep] 81 102 0; [SteelSong,Edge] 67 96 5; [SandBreak,Grains] 48 131 38; }
    Guard 931 { [Parry] 70 93 0; [Dust,Grains] 54 114 32; [SandSurge] 53 176 7; }
    Sandwhirl 973 { [SandRun,SandBreak] 72 126 0; [SandSurge] 58 147 36; [Grit,Grains] 52 142 0; [Riposte,Nick] 33 132 60; }
    Eruption 1480 { [Grit,SandPop,Thud,Dust] 46 126 0; [SandBreak,SandFall] 63 126 33; [SandSurge] 53 104 0; [Boulder,RockSlide] 65 112 284; }
    MirageStep 1230 { [Mirage] 57 162 0; [Shade,Phase] 43 136 70; [SandSurge] 68 118 0; [Dust,Grains] 32 173 18; }
    Flurry 837 { [DrawSteel,ReverseCut,BladeShort,Arc] 48 104 0; [SteelSong,Edge] 47 83 0; [SandSurge] 63 171 78; }
    ShadeArc 279 { [Riposte,Nick,SteelSong,Edge] 58 166 0; [SteelSweep,Sickle,Arc,ReverseCut] 75 172 0; }
    LastArc 1000 { [SteelSweep,WindBlade,BladeWide,BladeLong] 68 136 0; [Edge,SteelSong] 60 88 0; [Parry] 47 73 60; [Body,SandBreak,Uppercut,Bass] 56 118 68; }
    Rush 573 { [SandRun,WindBlade,Sickle,SteelSweep] 67 143 0; [SandPop,Whip,ReverseCut] 51 115 0; [Grains,Grit] 41 143 52; }
    Cyclone 615 { [Arc,ReverseCut,Sickle] 74 119 0; [Grains,Dust] 54 162 44; [Edge,Riposte] 49 136 7; }
    AirBlades 930 { [SteelSweep,WindBlade] 72 161 0; [FourCuts] 58 206 57; [SwordStorm] 38 172 46; [Grains] 51 161 149; }
    DustLeap 430 { [Dust,Grains,SandPop,Grit] 68 131 13; [Dirt,HeelSoft] 57 117 0; }
    SteelHit 345 { [BiteSteel,Pierce] 73 127 0; [Riposte,Nick] 54 134 0; [Smack,Knuckle] 47 114 5; [Grit,Dust] 26 148 11; }
    Cleave 695 { [BiteSteel,BladeCatch] 76 86 0; [Edge,SteelSong] 67 109 0; [Grains,SandFall] 49 130 18; [Body,Uppercut] 43 114 2; }
    DuneHit 691 { [SandBreak,SandRun] 72 146 0; [Grit,Grains] 57 132 10; [Boulder,Body] 54 151 0; }

    // Scorch · launch is a sweep, contact is ignition, flame and sparks.
    Orb 403 { [FireSwipe,FireSwing,FireWhirl,FireSwipe] 81 143 0; [Scorching,FlameStep] 42 178 0; [Embers,Crackle,Spit,Coals] 37 158 19; }
    OrbEnd 517 { [FireSwing,FireWhirl,FireSwipe] 78 117 0; [Furnace,Backdraft] 61 151 0; [Coals,Spit,Embers] 46 132 35; }
    Triple 655 { [FireSwipe,FireSwing] 67 146 0; [FireWhirl] 58 163 66; [FireSwing,FireSwipe] 55 152 125; [Crackle,Embers] 46 126 36; }
    Giant 1010 { [Furnace] 62 88 0; [FireSwipe,FireWhirl] 76 85 0; [FireFront] 45 126 89; [Spit,Crackle] 44 82 43; }
    Bombard 968 { [FlameStep,FireWhirl] 63 108 0; [LavaRush] 59 134 94; [Embers,Coals] 42 113 12; }
    Wave 1360 { [LavaRush] 72 106 0; [RockSlide] 42 135 113; [FireFront] 64 121 8; [Coals,Crackle] 46 82 190; }
    Inferno 1160 { [FireSwing,FireSwipe] 45 82 0; [Collapse] 65 130 23; [Roar] 43 98 0; [Embers,Spit] 44 94 98; }
    FlameDash 555 { [FireWhirl,FireSwing,FireSwipe] 80 121 0; [FlameStep,Scorching] 55 172 0; [Spit,Coals] 32 112 22; }
    Lift 582 { [FireSwing,FireWhirl] 68 152 12; [Landing,SandPop] 35 143 0; [Embers,Spit] 45 135 105; }
    Rocket 1160 { [FireFront] 65 132 0; [Furnace,Backdraft] 57 124 34; [Embers,Crackle] 52 93 4; }
    Detonate 1510 { [LavaBurst] 66 101 0; [Conflagration] 68 96 4; [Roar] 42 80 23; [Embers,Coals] 51 77 171; }
    FireRain 677 { [Ignite,IgniteLong] 72 122 0; [FireSwing,FireSwipe] 56 116 0; [Embers,Crackle,Coals] 52 118 46; }
    Fizzle 456 { [Roar] 68 171 0; [Spit,Embers,Crackle,Coals] 65 124 6; [FlareOut] 51 174 0; }
    ScorchedStone 842 { [FireFront,Backdraft] 70 154 0; [Rubble,RockSlide] 49 164 5; [FlareOut] 60 136 15; [Embers,Crackle,Coals,Spit] 69 103 47; }
    BurnTick 226 { [Embers,Coals] 61 163 0; [Crackle,Spit] 45 172 9; }
    Burn 490 { [Ignite,IgniteLong] 78 122 0; [FireSwipe,FireWhirl,FireSwing] 71 129 0; [Roar] 45 147 17; [Embers,Crackle,Coals,Spit] 61 126 41; }
    Blast 1070 { [Conflagration] 75 110 0; [FireSwing,FireWhirl] 71 92 0; [Roar] 57 87 30; [Embers,Coals,Spit,Crackle] 59 93 76; }
    LavaHit 994 { [IgniteLong,Ignite] 77 94 0; [FireFront] 70 142 0; [RockSlide,Boulder] 49 157 39; [Crackle,Embers] 64 93 114; }

    // Abar'aku · bend pitch inward. Gravity peaks at the end of the
    // warning ring. Vortex follows the actual portal, including early pops.
    Ray 435 { [VoidLance] 61 91 0; [Negative,Violet,Voltage,Discharge] 45 93 0; [Plasma,BlackRay] 51 129 9; [Orbit] 29 105 13; }
    CollapseOrb 919 { [VacuumSeal] 63 157 0; [VoidBoom,Plasma] 75 104 50; [Negative,Violet] 45 94 0; }
    Gravity 763 { [Suction] 86 137 0; [Wormhole] 62 194 0; [PressureDrop] 73 97 308; [Orbit] 37 97 111; }
    Vortex 500 { [Orbit] 78 94 0; [MassField] 43 131 0; [CrushField] 37 93 0; }
    VortexEnd 530 { [Suction] 60 187 0; [PressureDrop] 65 97 206; [Phase,Shade] 42 114 12; }
    Barrier 1290 { [Mass] 64 138 0; [Horizon] 58 132 16; [Static,Voltage] 47 93 21; }
    Absorb 413 { [PressureDrop] 59 141 0; [Phase,Shade] 52 159 0; [Static,Plasma] 42 138 8; }
    Mirror 980 { [Shade,Phase] 69 84 0; [Wormhole] 56 167 0; [VoidLance] 40 127 124; }
    Eclipse 2380 { [MassField] 72 111 0; [VoidBoom,Mass] 59 78 0; [Horizon] 56 86 85; [Rupture] 50 136 615; }
    RiftStep 564 { [Phase,Shade] 54 154 0; [VacuumSeal] 72 176 7; [Violet,Negative] 41 136 0; }
    Levitate 718 { [Pull,Phase,Shade] 54 144 4; [Wormhole] 65 210 0; [Vacuum,Static] 34 125 29; }
    DeathRay 1540 { [BlackRay,Plasma] 62 116 0; [NullRay] 69 133 16; [Horizon] 49 109 129; }
    Spark 354 { [Plasma,ArcFlash,Negative,BlackRay] 51 146 0; [Static] 35 135 0; [PressureDrop] 51 158 5; }
    Implode 1028 { [VoidBoom,Slam] 72 103 0; [Plasma,Voltage] 56 106 0; [VacuumSeal] 64 135 0; }

    // Colossus · weight under every swing, then brittle ice fracturing.
    Punch 459 { [Fist,Hook,Glove,Knock] 73 104 0; [IceFist,IceElbow] 51 115 12; [Cube,IcePunch] 34 134 45; }
    IceHook 496 { [Uppercut,Hammer,Knock,Glove] 66 105 0; [IceElbow,IceFist] 64 103 12; [IceTick,Cube] 41 112 45; }
    HammerEnd 733 { [FrostStomp,IceFist] 73 82 0; [Hammer,Door,Glove,Uppercut] 57 95 39; [Splinters,Crystal] 56 127 61; }
    Tackle 950 { [RockSlide,IceLaunch] 59 150 0; [Hook,Fist] 61 85 0; [Avalanche] 52 169 4; [Snow,Splinters] 39 134 9; }
    Glacier 1230 { [IceLaunch] 75 137 0; [Icicle,Crystal] 53 105 58; [IceFist,IceElbow] 49 105 0; }
    Block 1190 { [Frozen,Crystal] 51 146 9; [Split] 63 172 0; [FrostStomp] 68 87 313; [Snowfall] 39 132 382; }
    Blizzard 1680 { [Gale] 44 136 0; [Frost,Frozen] 47 115 0; [Avalanche] 60 147 0; [Snowfall] 33 91 308; }
    Fault 1240 { [Split] 70 140 0; [IceShelf] 62 147 8; [Frost,Splinters] 41 169 4; }
    Roll 860 { [RockSlide,Boulder] 68 158 0; [Snow,Frozen] 48 148 0; [IceElbow,IceFist] 48 131 15; }
    Leap 604 { [Hook,Fist] 58 123 6; [Cube,Snow,Splinters] 50 128 35; [FrostStomp] 62 139 0; }
    Skyfall 928 { [IceLaunch,RockSlide] 53 150 0; [IcePunch,Icicle] 46 123 24; [Avalanche] 64 187 8; }
    ChargeIce 832 { [Frozen,Frost] 66 144 0; [Snowfall] 58 145 22; }
    IceLand 1220 { [Earthquake,Boulder] 64 137 0; [FrostStomp] 77 84 0; [Crystal,Splinters] 57 106 54; [Snowfall] 37 97 91; }
    FaultRip 1930 { [Fissure] 76 117 0; [Crystal,Sleet] 47 121 14; [IceShelf] 61 116 6; [Earthquake] 44 122 236; }
    FrostHit 448 { [IceElbow,IceFist,FrostStomp,IceElbow] 78 107 0; [IcePunch,Icicle,Crystal,Cube] 54 126 4; [Body,Bass] 33 110 0; }
    IceBreak 735 { [IcePunch,Cube] 56 112 0; [Splinters,Crystal] 71 113 22; [Snowfall] 49 121 51; }
    Rime 504 { [Snow,IceTick,Sleet,Snow] 51 148 0; [Frozen,Crystal] 52 159 0; [Snowfall] 47 142 44; }
    Crush 1000 { [IceFist,FrostStomp,IceElbow] 78 80 0; [IceShelf] 50 147 0; [Splinters,Crystal] 64 114 40; [Snowfall] 38 122 103; }

    // Bekonto · a short twang on release. The bolt keeps the tip it
    // left with, including when a new one is loaded during flight.
    Bolt 358 { [Trigger,Release] 74 108 0; [Bowstring,Pluck] 32 155 0; [Dart,Whip] 48 158 14; [Flint] 28 223 42; }
    VenomBolt 403 { [Release,Trigger] 67 119 0; [Bowstring,Pluck] 31 159 0; [Venom] 52 152 29; [Acid] 34 154 73; }
    FrostBolt 417 { [Trigger,Release] 69 113 0; [Bowstring,Pluck] 30 158 0; [IceTick,IcePunch] 47 128 22; [Icicle,Crystal] 43 161 48; }
    Impale 660 { [Spring,String] 63 81 0; [Bowstring,Pluck] 41 112 0; [Pierce,Whip] 68 112 16; [Flyby] 23 130 31; }
    Hounds 1002 { [Bark,Answer] 74 93 0; [Answer,Bark] 49 113 288; [Cord,Landing] 42 99 18; [Bark] 33 131 528; }
    CastNet 869 { [Net] 69 168 17; [RopeSnap] 62 114 334; [Release,Trigger] 55 95 0; [Cord] 37 109 27; }
    ArmTrap 842 { [Lock,Ratchet] 61 165 0; [Jaws,Trap] 80 103 257; [Cord,Spring] 41 146 24; }
    Sky 1240 { [Soar,ClothSurge] 72 126 0; [Tumble,Hook] 48 96 0; [Fletching] 46 154 196; [Sheaf] 38 112 299; }
    Dodge 525 { [Tumble,Quiver,Leather,Scuff] 65 131 0; [ClothSurge,Soar] 48 199 1; [Sheaf] 37 165 129; }
    Hop 496 { [Whip,Cord,SandPop] 52 119 28; [Latch,Landing] 54 147 0; [Sheaf,Quiver] 41 137 62; }
    LoadVenom 443 { [Vial] 63 118 0; [Acid] 68 108 53; [LatchSmall,Click] 44 114 92; }
    LoadFrost 465 { [IceTick,Click] 72 105 0; [Icicle,Crystal] 65 125 46; [Release] 30 134 104; }
    LoadBlast 477 { [LatchSmall,Click] 70 113 0; [Flint,SparkJet] 42 171 72; [Barb] 49 122 28; }
    Nock 522 { [Tension,Lock] 61 174 0; [Latch,Cord] 42 129 0; [Sheaf] 32 133 48; }
    Salvo 607 { [Fletching,Pierce,WindBlade,SteelSweep] 71 169 0; [Bowstring,Pluck] 29 145 12; [Flyby] 18 143 37; [Sheaf] 43 136 5; }
    Reel 1070 { [Ratchet] 68 153 0; [Cinch,Lock] 60 110 637; [Sheaf] 36 146 248; }
    Snag 709 { [Cinch,Trap] 62 99 104; [Net,Cord] 60 177 0; [Clunk,Thud] 58 129 136; }
    Snap 480 { [Trap,Lock] 63 139 0; [Jaws] 68 111 21; }
    Clamp 365 { [Jaws,Trap] 77 91 0; [Clunk,Knuckle] 66 103 3; [LatchSmall,Click] 40 122 22; }
    Bite 350 { [Tooth,Jab,Knuckle] 70 98 0; [Grit,Smack,Cord] 44 130 15; [Bark,Answer] 26 165 16; }
    Shaft 327 { [ArrowHit,Thud] 74 142 0; [Barb,Tooth] 50 128 8; }
    Broadhead 670 { [ArrowHit] 62 93 0; [Thud,Bass] 59 89 0; [Barb,Jaws] 46 121 18; }
    BlastTip 470 { [ArrowHit,Thud] 63 136 0; [Ignite,IgniteLong] 60 158 12; [FlareOut,Flint] 47 169 30; }
    FrostTip 406 { [ArrowHit,Thud] 66 133 0; [IceTick,Cube] 61 122 2; [Crystal,Icicle] 46 151 14; }
    FreezeTip 864 { [ArrowHit,Thud] 61 123 0; [IceTick,Cube] 57 116 4; [Split,Frozen] 62 171 12; [Crystal,Splinters] 61 127 43; }
    VenomTip 408 { [ArrowHit,Thud] 62 144 0; [Venom] 58 127 11; [Acid] 54 123 28; }
    PoisonTick 216 { [Acid] 55 175 0; [Venom] 30 184 5; }

    // Star Boy · smooth, descending light on release, low pop on contact.
    // Keep the volley short enough for alternating hands at 259 ms.
    Twin 246 { [Photon,PhotonHigh,PhotonSoft,PhotonShort] 65 106 0; [LightAir] 45 189 0; [Aura] 38 149 4; [Halo,Shimmer] 25 153 2; [Sunwing] 18 193 0; }
    Satellite 211 { [PhotonShort,PhotonHigh,PhotonSoft,Photon] 45 131 0; [LightAir] 40 195 0; [Aura] 24 177 2; }
    Cannon 1170 { [BeamTail] 71 116 0; [Photon,PhotonHigh] 54 74 0; [SkyBlast,Thunder] 43 114 4; [Aurora] 43 157 7; }
    LightKick 819 { [PhotonSoft,PhotonHigh] 61 95 0; [LightAir] 59 131 0; [LightPop,LightArc] 62 93 198; }
    Path 1130 { [Sunwing] 63 137 0; [LightAir] 48 147 0; [Aurora] 58 176 114; }
    Barrage 945 { [PhotonHigh,PhotonSoft] 53 121 0; [Aurora] 56 135 0; [Halo,Shimmer] 38 139 79; }
    Divine 2070 { [Zenith] 52 131 0; [SolarRise] 39 171 0; [SunBeam] 37 114 8; [Aurora] 54 156 313; }
    Flicker 418 { [LightAir] 65 179 0; [FlashArc,Zap] 41 151 0; [PhotonHigh,PhotonShort] 38 139 0; }
    StarLeap 673 { [Sunwing] 49 174 0; [Radiant,RadiantHigh] 58 134 0; [Shimmer,Halo] 37 148 43; }
    ChargeLight 620 { [Charging] 36 127 0; [Halo,Shimmer] 40 151 0; [LightAir] 48 109 1; }
    StarReady 424 { [Radiant,RadiantHigh] 56 144 0; [Afterglow] 21 138 8; [Shimmer,Halo] 25 160 12; }
    Judgment 1820 { [SkyBlast] 71 91 0; [Pillar] 58 161 0; [BeamTail] 62 93 10; [Bloom] 43 133 26; }
    Glint 193 { [LightPop,LightArc] 69 103 0; [LightHeart] 17 162 0; [Shimmer,Halo] 23 142 0; }
    StarStrike 896 { [BeamTail] 59 134 0; [LightArc,LightPop] 56 85 0; [Thunder,Bass] 45 119 0; [Afterglow] 33 158 41; }

    // The selector has no simulation to supply delayed follow-ups.
    FlurryPreview 1720 { [SteelSong,Edge] 47 83 0; [SandSurge] 63 171 78; [FourCuts] 72 286 339; [SteelSweep] 68 136 1160; [Parry] 47 73 1220; }
    GravityPreview 1430 { [Suction] 86 137 0; [Wormhole] 62 194 0; [PressureDrop] 73 97 308; [Orbit] 54 90 167; [VacuumSeal] 63 189 898; }

    // Held actions continue under the attack layer in crossfaded windows.
    // The sample offsets advance independently of the cast counter.
    RollingRock 500 { [StoneRoll] 77 130 0; [Split] 47 108 0; [SandAir] 23 122 0; }
    SnowWind 500 { [Gale] 71 110 0; [Sleet] 32 102 0; }
    GranularWind 500 { [SandAir] 72 128 0; [Grains] 48 99 0; }
    SustainedJet 500 { [JetFire] 83 105 0; [FireFront] 45 93 0; [Embers,Coals] 43 107 0; }
    RayBody 500 { [NullRay] 68 113 0; [MassField] 62 146 0; [Orbit] 37 132 0; }
    HighWind 500 { [Gale] 65 139 0; [ClothSurge] 44 96 0; }
    Lens 500 { [Aura] 57 126 0; [Charging] 35 99 0; [SolarRise] 30 106 0; }

    // Shared responses and map sounds stay lower than nearby hero attacks.
    EmberStep 276 { [Heel,Granite,Boot,HeelSoft] 77 106 0; [Embers,Spit,Coals,Crackle] 27 159 32; [Scuff,Leather] 12 135 0; }
    VoidStep 303 { [HeelSoft,Boot,Heel,Granite] 69 98 0; [Negative,Phase,Shade,Static] 23 146 42; }
    GleamStep 256 { [Boot,Granite,HeelSoft,Heel] 65 118 0; [Halo,Shimmer] 22 189 16; }
    SandStep 274 { [HeelSoft,Dirt,Heel,Boot] 69 126 0; [Grains,SandRun,Grit,Dust] 35 159 0; }
    LeatherStep 247 { [HeelSoft,Dirt,Heel,Boot] 63 120 0; [Scuff,Leather,Grains,Grit] 17 148 9; }
    ArmouredStep 341 { [Granite,Heel,Boot,HeelSoft] 66 86 0; [Plate,Sabatons] 42 103 12; [FrostStomp,IceElbow] 30 134 23; }
    EarthStep 255 { [Dirt,HeelSoft,Boot,Granite] 60 102 0; [Leather,Scuff,Dust,Grains] 47 133 6; }
    GrassWind 4260 { [GrassNorth,GrassSouth,GrassWest,GrassEast] 57 104 0; [GrassEast,GrassWest,GrassNorth,GrassSouth] 34 88 168; }
    RushingWater 2230 { [Ripple,Rill,Gurgle,Creek] 58 100 0; [Rill,Gurgle,Creek,Ripple] 34 86 78; }
    Open 994 { [SteelSweep,Sickle] 62 126 0; [Parry,Prism] 55 95 330; [Hook,Body] 45 87 129; }
    Finish 1666 { [Thunder,VoidBoom] 58 79 0; [Shatter,Starlight] 60 117 126; [Mass,Body] 46 94 0; }
    Evade 371 { [Whip,Arc,SandPop] 68 144 0; [Cord,DrawSteel] 51 142 44; }
    Parried 640 { [Parry,Shield] 69 114 0; [BiteSteel,Spring] 66 138 10; }
    Wall 750 { [Crystal,Icicle] 69 127 0; [Knuckle,Body] 69 114 0; }
    Deploy 1013 { [Crank,Lock] 60 121 0; [Shield,Parry] 54 83 234; }
    CreepArrow 262 { [Twang,String,LatchSmall,Click] 69 150 0; [Dart,Whip,Cord,BladeShort] 64 169 12; }
    Creep 271 { [Shield,Thud,Knuckle,Smack] 64 144 0; [Dart,Whip,Cord] 41 163 0; }
    Sentry 770 { [LatchSmall,Click,BladeCatch,Lock] 59 92 0; [Parry] 78 164 11; [Shield,Twang] 44 131 162; }
    Turret 714 { [Crank,Spring] 55 126 0; [SolarBolt,Plasma] 58 91 45; [Body,Bass] 45 105 0; }
    SiegeHit 572 { [Mortar,Clunk,Trap] 58 123 0; [Cube,BiteSteel,Shield] 58 118 48; }
    Masonry 675 { [Mortar,Clunk,Rubble,Knock] 69 151 0; [Boulder,Granite,RockSlide,Thud] 35 125 70; [Granite,Plate] 45 169 118; }
    Quartz 743 { [CutQuartz,Facet,IceTick,Glare] 73 107 0; [Gems,Crystal,Icicle,Reflex] 47 128 27; [Cube,BiteSteel] 44 117 85; }
    SealBreak 1434 { [Lock,Crank] 51 86 0; [Prism,Starlight] 72 102 241; [Shatter,Splinters] 39 150 451; }
    TowerDown 2016 { [Rubble] 74 105 0; [Shatter,Splinters] 52 146 99; [Boulder,RockSlide] 42 129 176; }
    CoreAlarm 1183 { [Parry] 78 71 0; [Crank,Ratchet] 53 130 45; [Glare,Prismatic] 56 93 305; }
    CoreDown 2380 { [Shatter] 74 86 0; [Rubble,Thunder] 60 108 181; [Mass,Earthquake] 60 89 128; }
    Down 941 { [Body,Thud] 59 83 0; [Dust,SandFall] 57 90 45; [Shield,Parry] 33 65 0; }
    Return 1139 { [Prism,Starlight] 60 104 66; [Phase,Pull] 52 94 0; }
}

const TAKES: usize = 4;
pub(super) const HOP: u32 = 15;
impl Fx {
    fn sustained(self) -> bool {
        matches!(
            self,
            Self::RollingRock
                | Self::SnowWind
                | Self::GranularWind
                | Self::SustainedJet
                | Self::RayBody
                | Self::Vortex
                | Self::HighWind
                | Self::Lens
        )
    }
}
const RATE: usize = susuki::sound::RATE as usize;
fn samples<const COUNT: usize>(mut bytes: &[u8]) -> [Clip; COUNT] {
    let clips = std::array::from_fn(|_| {
        let n = u32::from_le_bytes(bytes[..4].try_into().unwrap()) as usize;
        let (raw, next) = bytes[4..].split_at(n);
        bytes = next;
        let (samples, tail) = raw.as_chunks::<2>();
        assert!(tail.is_empty());
        samples
            .iter()
            .map(|p| i16::from_le_bytes(*p) as f32 / 32768.)
            .collect()
    });
    assert!(bytes.is_empty());
    clips
}

fn stems() -> &'static [Clip; N] {
    static BANK: OnceLock<[Clip; N]> = OnceLock::new();
    BANK.get_or_init(|| samples(include_bytes!("../../../../../../assets/audio/field.pcm")))
}

// The same dry performances as the previews. Keep accents separate from
// the four variable foley takes and combine them into a single game voice.
fn hunter_layer(fx: Fx) -> Option<(&'static Clip, f32)> {
    static BANK: OnceLock<[Clip; 14]> = OnceLock::new();
    static BELLS: OnceLock<[Clip; 2]> = OnceLock::new();
    use Fx::*;
    if matches!(fx, BellMark | BellLock) {
        let bells = BELLS.get_or_init(|| {
            samples(include_bytes!(
                "../../../../../../assets/audio/varek-bell.pcm"
            ))
        });
        return Some((&bells[usize::from(fx == BellLock)], 0.96));
    }
    let (i, level) = match fx {
        ChainDraw | ChainReverse | ChainArc | WhipUncoil | BellDraw => (0, 0.48),
        BellSweep => (3, 0.63),
        BellJudgment => (5, 0.72),
        ChainSnap => (1, 0.79),
        ReverseSnap => (2, 0.85),
        ArcSnap => (3, 0.91),
        HolySeal => (4, 0.54),
        HolyVerdict => (5, 0.88),
        WaterFan => (6, 0.71),
        FlaskBreak => (7, 0.79),
        HolyWave => (8, 0.83),
        StakeDraw => (9, 0.76),
        StakeDrive => (10, 0.71),
        HunterTurn => (11, 0.72),
        HunterLand => (12, 0.77),
        Scald => (13, 0.53),
        _ => return None,
    };
    let samples =
        BANK.get_or_init(|| samples(include_bytes!("../../../../../../assets/audio/varek.pcm")));
    Some((&samples[i], level))
}

// Indices follow art/ghoul/sound.mjs. The match bank also runs on the web,
// where the separate desktop practice scene isn't built.
fn ghoul_layer(fx: Fx) -> Option<(&'static Clip, f32)> {
    static BANK: OnceLock<[Clip; 19]> = OnceLock::new();
    use Fx::*;
    let (i, level) = match fx {
        RakeLeft => (0, 0.94),
        RakeRight => (1, 0.94),
        RakeHit => (2, 0.81),
        FrostboneCall => (3, 0.92),
        BlackGrasp => (7, 0.84),
        FrostboneHunt => (5, 0.91),
        FrostboneHit => (6, 0.90),
        GhoulPounce => (12, 0.76),
        GraveSwarm => (8, 0.74),
        VoidboneBlast => (9, 0.88),
        ShadowIn => (10, 0.96),
        ShadowOut => (11, 0.91),
        GhoulJump => (12, 0.84),
        GhoulLand => (13, 0.82),
        DeathWail => (14, 0.96),
        GhoulStep => (16, 0.85),
        _ => return None,
    };
    let bank = BANK.get_or_init(|| {
        let mut clips: [Clip; 19] = samples(include_bytes!("../../../../../../assets/ghoul/sound.pcm"));
        // Compress only the lead-in. Leave the grip, scream and spacing of
        // the four pressure waves at their recorded pitch and speed.
        for (index, before, after) in [(7, 460, usize::from(GRASP_DELAY_MS)), (14, 600, 350)] {
            let from = RATE * before / 1000;
            let to = RATE * after / 1000;
            let original = &clips[index];
            let intro = (0..to).map(|i| {
                let t = i as f32 * from as f32 / to as f32;
                let k = t as usize;
                original[k] + (original[k + 1] - original[k]) * t.fract()
            });
            clips[index] = intro.chain(original[from..].iter().copied()).collect();
        }
        clips
    });
    Some((&bank[i], level))
}

pub(super) fn preload() {
    let _ = stems();
    let _ = hunter_layer(Fx::ChainDraw);
    let _ = hunter_layer(Fx::BellMark);
    let _ = ghoul_layer(Fx::RakeLeft);
}

fn edit(fx: Fx, take: usize) -> Clip {
    let Patch(span, layers) = patch(fx);
    let mut out = vec![0f32; span as usize * RATE / 1000];
    let mut used = 0;
    for (i, &Layer(choices, level, speed, delay)) in layers.iter().enumerate() {
        let lane = (take + 3 * i) % TAKES;
        let which = if i == 0 { take } else { [1, 3, 2, 0][lane] + i };
        let src = &stems()[choices[which % choices.len()] as usize];
        let speed = speed as f32 * [1., 0.972, 1.038, 0.986][lane] / 100.;
        let amp = level as f32 * [1., 0.92, 1.04, 0.96][lane] / 100.;
        let start = (delay as usize + if i == 0 { 0 } else { lane * 3 }) * RATE / 1000;
        // A held sound uses non-identical windows from long recordings.
        // Leave the attack and the very end out of every window.
        let skip = if fx.sustained() {
            let spare = src
                .len()
                .saturating_sub((out.len() as f32 * speed).ceil() as usize + 1);
            spare * (2 * lane + 1) / (2 * TAKES)
        } else {
            0
        };
        for (j, dst) in out.iter_mut().skip(start).enumerate() {
            let t = j as f32 * speed + skip as f32;
            let at = t as usize;
            if at + 1 >= src.len() {
                break;
            }
            *dst += (src[at] + (src[at + 1] - src[at]) * (t - at as f32)) * amp;
            used = used.max(start + j + 1);
        }
    }
    if let Some((source, level)) = hunter_layer(fx).or_else(|| ghoul_layer(fx)) {
        for (dst, sample) in out.iter_mut().zip(source.iter()) {
            *dst += sample * level;
        }
        used = used.max(source.len().min(out.len()));
    }
    out.truncate(used);
    if fx.sustained() {
        // Equal-power window. The two overlapping halves meet at 50%
        // power each, without retriggering a sampled attack.
        let half = RATE * HOP as usize / 60;
        debug_assert_eq!(used, half * 2);
        for (i, s) in out.iter_mut().enumerate() {
            let t = i.min(used - 1 - i) as f32 / half as f32;
            *s *= t.sqrt();
        }
    } else {
        // Outdoor gusts fade in and out behind footsteps, without a click.
        if fx == Fx::GrassWind {
            let fade = RATE * 9 / 10;
            for (i, v) in out.iter_mut().enumerate() {
                let t = (i.min(used - 1 - i) as f32 / fade as f32).min(1.);
                *v *= t * t * (3. - 2. * t);
            }
        }
        // Taper only the last 15% (at most 105 ms) of one-shots.
        let fade = (RATE * 105 / 1000).min(used * 15 / 100);
        for (i, v) in out.iter_mut().rev().take(fade).enumerate() {
            let a = i as f32 / fade as f32;
            *v *= a * a * (3. - 2. * a);
        }
    }
    let peak = out.iter().map(|v| v.abs()).fold(0., f32::max);
    if peak > 0.88 {
        for v in &mut out {
            *v *= 0.88 / peak;
        }
    }
    out.into()
}
fn clip(fx: Fx, take: usize) -> &'static Clip {
    static BANK: [[OnceLock<Clip>; TAKES]; ALL.len()] =
        [const { [const { OnceLock::new() }; TAKES] }; ALL.len()];
    BANK[fx as usize][take].get_or_init(|| edit(fx, take))
}

/// This state belongs to the audio output, never to the rollback snapshots.
/// Shuffle groups of four without a repeat across a group boundary.
pub(super) struct Mixer {
    seed: u32,
    bag: [u8; ALL.len()],
    last: [u8; ALL.len()],
}
impl Default for Mixer {
    fn default() -> Self {
        Self {
            seed: 0x582bf987,
            bag: [0; ALL.len()],
            last: [255; ALL.len()],
        }
    }
}
impl Mixer {
    fn draw(&mut self, fx: Fx) -> usize {
        let i = fx as usize;
        self.seed ^= self.seed << 13;
        self.seed ^= self.seed >> 17;
        self.seed ^= self.seed << 5;
        if self.bag[i] == 0 {
            self.bag[i] = 15;
        }
        let mut n = (self.seed & 3) as u8;
        while self.bag[i] & (1 << n) == 0 || self.last[i] == n {
            n = (n + 1) & 3;
        }
        self.bag[i] &= !(1 << n);
        self.last[i] = n;
        n as usize
    }
    pub(super) fn play(&mut self, sound: &Sound, fx: Fx, gain: f32, pan: f32, rate: f32) {
        if gain < 0.004 {
            return;
        }
        let n = self.draw(fx);
        if fx.sustained()
            || matches!(
                fx,
                Fx::GhoulPounce
                    | Fx::DeathWail
                    | Fx::GraveSwarm
                    | Fx::FrostboneCall
                    | Fx::BlackGrasp
            )
        {
            // Fixed playback duration keeps the crossfade exact. Changes
            // in timbre and tuning are already printed into each layer.
            // Ghoul's timed follow-ups must also stay on animation beats.
            sound.play(clip(fx, n), gain, pan, 1.);
            return;
        }
        let weight = (self.seed >> 10 & 255) as f32 / 255.;
        let pitch = (self.seed >> 20 & 255) as f32 / 255.;
        sound.play(
            clip(fx, n),
            gain * (0.953 + 0.078 * weight),
            pan,
            rate * (0.97 + 0.06 * pitch),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn black_grasp_warns_immediately_and_both_impacts_match_the_root() {
        let Patch(_, layers) = patch(Fx::BlackGrasp);
        assert_eq!(layers[0].3, 0);
        assert_eq!(layers[1].3, GRASP_DELAY_MS);
        let raw: [Clip; 19] = samples(include_bytes!("../../../../../../assets/ghoul/sound.pcm"));
        let (grip, _) = ghoul_layer(Fx::BlackGrasp).unwrap();
        let impact = RATE * usize::from(GRASP_DELAY_MS) / 1000;
        // The unedited grip starts at 460 ms in the recorded take.
        assert!(grip[impact..] == raw[7][RATE * 460 / 1000..]);
    }

    #[test]
    fn fast_attacks_have_a_clear_lead_in_every_take() {
        use Fx::*;
        fn energy(x: &[f32]) -> f32 {
            x.iter().map(|s| s * s).sum::<f32>() / x.len() as f32
        }
        // Some sustained layers deliberately swell. These one-shots should
        // instead be audible with the visual, including a point-blank pop.
        let ms = RATE / 1000;
        for fx in [
            RakeLeft,
            RakeRight,
            RakeHit,
            FrostboneHit,
            Cut,
            Backslash,
            Orb,
            OrbEnd,
            Ray,
            Punch,
            IceHook,
            Bolt,
            VenomBolt,
            FrostBolt,
            Twin,
            CollapseOrb,
            Sandwhirl,
            Eruption,
            Flurry,
            LastArc,
            ShadeArc,
            SabreEnd,
            HammerEnd,
            SteelHit,
            Cleave,
            DuneHit,
            Burn,
            Blast,
            LavaHit,
            FireRain,
            Fizzle,
            ScorchedStone,
            Spark,
            Implode,
            FrostHit,
            Crush,
            IceBreak,
            Bite,
            Clamp,
            Shaft,
            Broadhead,
            BlastTip,
            VenomTip,
            FrostTip,
            FreezeTip,
            Glint,
            StarStrike,
            Talon,
            BootHit,
            VaultCast,
            VaultLash,
            VaultRise,
        ] {
            for i in 0..TAKES {
                let c = clip(fx, i);
                let peak = c
                    .windows(RATE / 20)
                    .step_by(RATE / 80)
                    .map(energy)
                    .fold(0., f32::max);
                let first = c
                    .chunks_exact(ms)
                    .position(|w| energy(w) > peak * 0.12_f32.powi(2));
                assert!(
                    first.is_some_and(|t| t < 50),
                    "{fx:?} take {i}: {first:?} ms"
                );
            }
        }
    }

    #[test]
    fn every_action_has_distinct_layered_takes_and_no_immediate_repeat() {
        let mut player = Mixer::default();
        for &fx in ALL {
            let Patch(_, layers) = patch(fx);
            assert!(layers.len() >= 2);
            let mut last = None;
            for _ in 0..24 {
                let mut used = 0;
                for _ in 0..4 {
                    let v = player.draw(fx);
                    assert_ne!(last, Some(v));
                    used |= 1 << v;
                    last = Some(v);
                }
                assert_eq!(used, 15);
            }
            for n in 0..TAKES {
                let cl = clip(fx, n);
                assert!(cl.len() > 5000 && cl.last() == Some(&0.), "{fx:?} take {n}");
                assert!(cl.iter().all(|v| v.abs() < 0.89));
                assert!(
                    cl.iter().take(7000).any(|s| s.abs() > 0.008),
                    "late {fx:?} take {n}"
                );
                assert!(cl.iter().any(|s| s.abs() > 0.09), "low {fx:?} take {n}");
                for other in 0..n {
                    assert_ne!(cl.as_ref(), clip(fx, other).as_ref());
                }
            }
        }
    }
}
