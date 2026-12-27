"""Edit Sound one-shots into the mono 44.1 kHz game bank.

The bank and generated Rust index ship in the repo. For a re-edit, run
python art/audio/trim.py path/to/sources with the project's 48 kHz WAV
takes and NumPy installed. The game never needs the source reels or NumPy.
"""
from pathlib import Path
import struct
import sys
import wave

import numpy as np

ROOT = Path(__file__).resolve().parents[2]
# Explicit edit decision list, in seconds. Some tails and leading attacks
# have separate entries so a release can follow the actual simulation.
CUTS = {
    "scorch": {
        "SparkJet": (4.024, 5.13),
        "Furnace": (6.034, 7.07), "LavaRush": (9.987, 11.07),
        "LavaBurst": (10.893, 13.08), "FlameStep": (16., 16.83),
        "Cinders": (20.36, 21.13),
    },
    "kumbaba": {
        "DrawSteel": (.201, .56), "ReverseCut": (2.375, 2.73),
        "Parry": (3.987, 4.88), "Sickle": (10.04, 10.77),
        "SwordStorm": (14.69, 15.92), "Arc": (18.28, 18.83),
        "SteelSweep": (19.03, 19.84), "BiteSteel": (19.989, 20.68),
    },
    "dunes": {
        "SandPop": (.076, .5), "Grains": (2.278, 3.7),
        "Dust": (6.117, 7.34), "SandBreak": (10.107, 11.68),
        "SandRun": (14.069, 15.), "Mirage": (16.255, 18.95),
        "WindBlade": (20.072, 20.87), "Grit": (2.64, 3.11),
        "SandFall": (10.76, 11.43),
    },
    "colossus": {
        "Fist": (.014, .704), "Hook": (2.017, 2.776),
        "Boulder": (5.983, 8.035), "IceLaunch": (10.274, 12.134),
        "Earthquake": (16.17, 18.12), "Knuckle": (20.071, 20.38),
        "Frost": (22.027, 23.2), "RockSlide": (6.399, 7.94),
    },
    "shards": {
        "Crystal": (0, .884), "IcePunch": (1.985, 2.628),
        "Icicle": (5.984, 6.871), "Frozen": (8.011, 9.593),
        "Sleet": (9.934, 11.87), "Cube": (14.024, 14.43),
        "Split": (16.063, 18.409), "Fissure": (19.985, 22.25),
        "Splinters": (17.246, 18.219), "Snow": (10.48, 11.736),
    },
    "abaraku": {
        "Violet": (0, .518),
        "Pull": (6.003, 6.955), "Mass": (8.019, 10.175),
        "Shade": (10.292, 10.833), "Phase": (16.647, 17.15),
        "Plasma": (19.989, 21.134), "Static": (20.196, 20.927),
    },
    "rift": {
        "Discharge": (.013, .563), "BlackRay": (3.981, 5.27),
        "Collapse": (8.133, 9.647), "NullRay": (12.09, 14.253),
        "VoidBoom": (19.984, 21.466),
    },
    "bekonto": {
        "Spring": (0, .548), "Latch": (2.105, 2.385),
        "Bark": (5.983, 6.44), "Answer": (6.48, 6.974),
        "Lock": (8.039, 8.688), "Clunk": (8.934, 9.706),
        "Ratchet": (16.116, 17.72), "Thud": (19.984, 20.54),
    },
    "quiver": {
        "String": (0, .306), "Cord": (2.111, 2.534),
        "Net": (6.072, 7.519), "Tension": (10.272, 11.736),
        "Cinch": (11.532, 11.984), "Pierce": (14.208, 14.775),
        "Tooth": (18.008, 18.307), "Trap": (22.477, 23.062),
    },
    "falcon": {
        "ClothSurge": (.217, 1.653), "Tumble": (3.102, 3.55),
        "Quiver": (6.053, 6.468), "Soar": (9.058, 10.394),
        "Fletching": (18.404, 19.49), "RopeSnap": (21.158, 21.52),
    },
    "zenith": {
        "Sunwing": (.081, 1.41), "Zap": (3.113, 3.49),
        "Zenith": (6.303, 9.02), "FlashArc": (12.166, 12.491),
        "SkyBlast": (15.045, 15.817), "Pillar": (18.019, 21.655),
    },
    "starboy": {
        "Charging": (18.312, 19.953),
        "Prism": (20.215, 20.982),
    },
    "flare": {
        "Scorching": (.126, .768), "SolarBolt": (14.171, 15.215),
        "Starlight": (18.645, 19.809), "Thunder": (19.872, 21.063),
    },
    "foley": {
        "Body": (0, .548), "Jab": (2.022, 2.33), "Smack": (5.971, 6.382),
        "Whip": (10.02, 10.49), "Landing": (13.971, 14.776),
        "Bass": (21.967, 22.78),
    },
    "daybreak": {
        "Refraction": (0., .973),
        "Reflex": (7.977, 8.788), "Sunspot": (11.98, 13.116),
    },
    "lucent": {
        "Facet": (0., .376), "Gems": (1.979, 2.357),
        "CutQuartz": (3.951, 4.601), "Glare": (5.983, 6.431),
        "Prismatic": (11.989, 12.64),
    },
    "singularity": {
        "ArcFlash": (1.986, 3.054), "Vacuum": (4.144, 5.401),
        "Voltage": (10.068, 11.419), "Negative": (14.015, 14.409),
        "MassField": (14.401, 16.806), "CrushField": (16.72, 18.996),
        "Rupture": (20.012, 22.661), "Slam": (20.826, 22.51),
    },
    "steps": {
        "Heel": (.011, .285), "Granite": (4.009, 4.31),
        "Boot": (8., 8.243), "HeelSoft": (10.02, 10.317),
        "Dirt": (14.024, 14.326), "Leather": (18.239, 18.51),
        "Scuff": (18.581, 18.891), "Plate": (19.987, 20.385),
        "Sabatons": (21.966, 22.388),
    },
    "courtyard": {
        "GrassNorth": (.55, 5.41), "GrassEast": (6.6, 11.46),
        "GrassSouth": (12.07, 16.93), "GrassWest": (21.79, 26.65),
    },
    "river": {
        "Ripple": (1.14, 3.499), "Rill": (3.681, 6.05),
        "Gurgle": (6.912, 9.289), "Creek": (20.693, 23.41),
    },
    # Stationary portions of four continuous Foley recordings. The game
    # crossfades short windows from different offsets while skills are held.
    "elements": {
        "StoneRoll": (.21, 5.31), "Gale": (8.37, 13.47),
        "JetFire": (16.25, 21.35), "SandAir": (25.64, 30.74),
    },
    "alchemy": {
        "Vial": (0., .41), "Venom": (2.12, 2.71),
        "LatchSmall": (9.978, 10.36), "Click": (13.951, 14.29),
        "IceTick": (18.012, 18.54), "Flint": (21.996, 23.45),
    },
    "bulwark": {
        "Glove": (0., .51), "Knock": (1.983, 2.52),
        "Uppercut": (3.98, 4.52), "Hammer": (5.99, 6.93),
        "Door": (9.971, 11.57), "Twang": (13.983, 14.93),
        "BladeShort": (16.01, 16.55), "BladeWide": (18., 18.72),
        "BladeLong": (20.008, 20.62), "BladeCatch": (21.986, 22.56),
    },
    "siege": {
        "Crank": (0, .877), "Mortar": (1.985, 2.906),
        "Rubble": (5.98, 8.014), "Dart": (13.991, 14.423),
        "Shield": (17.991, 18.38), "Shatter": (19.985, 21.938),
    },
    "photon": {
        "Photon": (.052, .57), "PhotonHigh": (2.065, 2.54),
        "PhotonSoft": (4.05, 4.55), "PhotonShort": (6.064, 6.46),
        "LightPop": (8.087, 8.53), "LightArc": (10.062, 10.51),
        "SunBeam": (12.108, 13.88), "BeamTail": (12.265, 13.36),
    },
    "sunfire": {
        "Halo": (.335, 1.53), "Shimmer": (4.386, 5.79),
        "SolarRise": (6.64, 10.03), "Bloom": (12.046, 14.98),
        "Afterglow": (12.66, 14.59),
    },
    "combustion": {
        "Ignite": (.036, .514), "IgniteLong": (2.037, 2.61),
        "FlareOut": (12.17, 12.98), "Conflagration": (14.024, 15.85),
    },
    "wildfire": {
        "Embers": (.552, 1.55), "Spit": (1.654, 2.52),
        "Crackle": (2.533, 3.8), "Coals": (4.2, 5.44),
        "FireSwipe": (6.19, 6.79), "FireSwing": (6.847, 7.5),
        "FireWhirl": (8.404, 9.018), "Backdraft": (10.33, 11.57),
        "FireFront": (14.045, 15.48), "Roar": (14.51, 17.56),
    },
    "eventhorizon": {
        "Wormhole": (.205, 1.77), "Suction": (3.565, 4.006),
        "PressureDrop": (4., 4.4), "Orbit": (6.062, 11.717),
        "Horizon": (11.682, 13.064), "VoidLance": (14.069, 14.84),
        "VacuumSeal": (16.185, 17.14),
    },
    "scimitar": {
        "Edge": (.146, .73), "Riposte": (2.08, 2.56),
        "SteelSong": (4.13, 4.79), "Nick": (6.079, 6.48),
        "FourCuts": (10.198, 12.031), "SandSurge": (15.117, 16.56),
    },
    "permafrost": {
        "IceFist": (.014, .64), "IceElbow": (1.995, 2.48),
        "IceShelf": (4.006, 6.733), "FrostStomp": (11.99, 12.53),
        "Avalanche": (13.954, 16.35), "Snowfall": (15.44, 17.53),
    },
    "arbalest": {
        "Trigger": (0., .238), "Release": (1.993, 2.21),
        "ArrowHit": (6.005, 6.49), "Jaws": (10.005, 10.386),
        "Barb": (13.949, 14.326), "Acid": (17.623, 17.996),
    },
    "tension": {
        "Bowstring": (0., .49), "Pluck": (2.311, 2.65),
        "Flyby": (6.067, 6.409), "Sheaf": (10., 10.62),
    },
    "lumina": {
        "Radiant": (.135, .943), "LightHeart": (.231, .729),
        "RadiantHigh": (4.132, 4.93), "LightAir": (6.439, 7.24),
        "Aurora": (10.616, 14.812), "Aura": (11.105, 13.622),
    },
    # Elder one-shots. Keep growth, impact and travel separate so a
    # missed bite or a cancelled descent never plays a hit by itself.
    "roots": {"RootRise": (.24, 1.78), "RootCrack": (.265, .75)},
    "vine": {"VineLash": (.133, .89)},
    "snap": {"BloomSnap": (.236, .599)},
    "leaves": {"LeafSpray": (.035, .699)},
    # These two cuts from the original water reel play at the fountain.
    "nayra": {
        "Bubble": (2.015, 2.67), "Welling": (10.383, 11.07),
    },
}


RATE = 44100


# Keep air and sparks audible over the bass of the ignition. The deepest
# part of the ice shelf and the arrow target is already supplied by the hit.
FILTERS = {
    "Embers": (850, 13000), "Spit": (950, 13000), "Crackle": (740, 12800),
    "Coals": (560, 12800), "FireSwipe": (145, 15000), "FireSwing": (145, 15000),
    "FireWhirl": (145, 15000), "Backdraft": (110, 15000), "Roar": (115, 15000),
    "IceShelf": (64, 13000), "ArrowHit": (135, 9600), "Orbit": (58, 5100),
    "Suction": (74, 10500), "SunBeam": (62, 9400), "BeamTail": (68, 8400),
    "Bloom": (91, 6800), "Afterglow": (91, 6300), "SolarRise": (91, 6850),
    "Halo": (72, 6400), "Shimmer": (72, 6800), "VoidLance": (73, 7400),
    "Edge": (74, 10600), "SteelSong": (74, 10900), "Nick": (74, 9900),
    "Riposte": (74, 10400), "FourCuts": (74, 8100),
    "RingSpray": (110, 10800), "WetWhip": (225, 12100),
    "Bubble": (98, 9000), "SeaSlap": (82, 11900),
    "SurfCrash": (53, 11400), "SurfCrest": (53, 11400),
    "FoamSkim": (165, 12100),
}

# Shape the light recording with a brief pitched core. The projectile
# falls in pitch as it recedes. Contact answers with a much lower pop
# beneath a rising overtone. Print the result to one ordinary PCM voice.
LIGHT = {
    # start Hz, end Hz, sweep time, decay time, level
    "Photon": (1510, 417, .024, .077, 1.15), "PhotonHigh": (1630, 445, .024, .071, 1.08),
    "PhotonSoft": (1490, 398, .027, .073, 1.11), "PhotonShort": (1570, 444, .022, .079, 1.18),
    "LightPop": (329, 112, .013, .041, 3.7), "LightArc": (359, 128, .011, .044, 3.5),
}


def edit(data, fs, bounds, name):
    a, b = [round(fs * t) for t in bounds]
    x = data[a:b]
    # Pad the transform so the transient and the tail do not bleed together.
    pad = round(fs * .075)
    spec = np.fft.rfft(np.pad(x, (pad, pad)))
    hz = np.fft.rfftfreq(len(x) + 2 * pad, 1 / fs)
    low, high = FILTERS.get(name, (33., 10800. if name in LIGHT else 20400.))
    spec *= (hz / np.hypot(hz, low)) ** 2
    spec *= np.clip((high - hz) / 1700., 0, 1)
    x = np.fft.irfft(spec, len(x) + 2 * pad)[pad:-pad]
    x = np.interp(np.arange(round(len(x) * RATE / fs)) * fs / RATE,
                  np.arange(len(x)), x)
    if name in LIGHT:
        # Preserve the airy leading edge, but tuck it behind the body so
        # sustained rapid fire doesn't turn into a stream of sharp hisses.
        start, end, sweep, decay, gain = LIGHT[name]
        level = np.sqrt(np.mean(x[:RATE // 12] ** 2))
        x *= .53 if name.startswith("Photon") else .33
        t = np.arange(len(x)) / RATE
        phase = 2 * np.pi * (end * t + (start - end) * sweep * (1 - np.exp(-t / sweep)))
        body = gain * (np.sin(phase) + .22 * np.sin(2.01 * phase))
        if name.startswith("Photon"):
            body += .64 * np.sin(phase * .5)
        body *= (1 - np.exp(-t / .004)) * np.exp(-t / decay)
        sheen = 2 * np.pi * (2. * end if name.startswith("Photon") else 1130.) * t
        glow = np.sin(sheen + 2.6 * np.exp(-t * 110)) + .3 * np.sin(1.502 * sheen)
        glow *= (1 - np.exp(-t / .02)) * np.exp(-t / .073)
        x += (body + .66 * glow) * level
    if name in ("Embers", "Spit", "Crackle", "Coals", "Roar", "Snowfall"):
        x *= np.exp(-np.arange(len(x)) / (RATE * .34))
    fade = min(round(.05 * RATE), len(x) // 5)
    x[:76] *= np.linspace(0, 1, 76)
    x[-fade:] *= np.linspace(1, 0, fade) ** 2
    # Match the loudest 60 ms, without destroying the crest of a short hit.
    t = round(.06 * RATE)
    energy = np.cumsum(x * x)
    strongest = np.sqrt(np.max(energy[t:] - energy[:-t]) / t)
    assert strongest > 1e-4
    x *= min(.187 / strongest, 1.06 / max(abs(x)))
    x = .9 * np.tanh(x / .9)
    return np.round(x * 32767).astype('<i2').tobytes()


def build(path):
    names = []
    output = bytearray()
    for reel, selections in CUTS.items():
        with wave.open(str(path / (reel + ".wav")), "rb") as w:
            assert w.getsampwidth() == 2 and w.getnchannels() == 2
            data = np.frombuffer(w.readframes(w.getnframes()), '<i2')
            mono = data.reshape(-1, 2).mean(axis=1) / 32768
            for name, bounds in selections.items():
                assert name not in names
                raw = edit(mono, w.getframerate(), bounds, name)
                output.extend(struct.pack('<I', len(raw)))
                output.extend(raw)
                names.append(name)
    (ROOT / 'assets/audio/field.pcm').write_bytes(output)
    index = ROOT / 'src/bin/field/roster/duel/sfx/stems.rs'
    code = ['// Indexed by art/audio/trim.py. The order follows field.pcm.',
            '#[derive(Clone, Copy, PartialEq, Eq, Debug)]', '#[repr(usize)]',
            'pub(super) enum Stem {']
    code.extend('    ' + name + ',' for name in names)
    code.extend(['}', f'pub(super) const N: usize = {len(names)};', ''])
    index.write_text('\n'.join(code), encoding='utf-8', newline='\n')
    print(f'{len(names)} cuts, {len(output)/2/RATE:.2f} seconds, {len(output)} bytes')


if __name__ == '__main__':
    build(Path(sys.argv[1]))
