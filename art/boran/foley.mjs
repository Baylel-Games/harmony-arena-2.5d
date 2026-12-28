// node art/boran/foley.mjs out/boran/cues.json out/boran/foley.wav
// Dry contacts begin on the named 60 Hz frame. All reflection paths are
// causal and bounded, including the last roll of thunder.
import {readFileSync, writeFileSync} from 'node:fs'

const [input, output] = process.argv.slice(2)
if (!input || !output) throw Error('Expected a cue sheet and a WAV output path')
const events = JSON.parse(readFileSync(input, 'utf8').replace(/^\uFEFF/, ''))
if (!Array.isArray(events)) throw Error('Expected a JSON array of cues')
const rate = 48000, frames = 30 * rate, size = 2.5 * rate
const {abs, cos, exp, max, min, PI, sin, sqrt, tanh} = Math
const tau = PI * 2
const left = new Float32Array(frames), right = new Float32Array(frames)
const clamp = (x, a, b) => min(b, max(a, x))
const samples = s => Math.round(s * rate)

// Each cue has its own noise source. Changing one contact's gain or moving an
// unrelated cue leaves every other take identical.
function random(seed) {
  let state = seed | 1
  return () => {
    state ^= state << 13
    state ^= state >>> 17
    state ^= state << 5
    return (state >>> 0) / 4294967296
  }
}

// Constant-peak two-pole resonator. Compensate for bandwidth when exciting
// one with noise, so changing a cavity's size preserves its perceived weight.
function band(hz, q, white = true) {
  const w = tau * hz / rate, a = sin(w) / (2 * q)
  const k = a / (1 + a), b = white ? sqrt(k) : k
  const c = 2 * cos(w) / (1 + a), d = (a - 1) / (1 + a)
  let z1 = 0, z2 = 0
  return x => {
    const y = b * x + z1
    z1 = z2 + c * y
    z2 = d * y - b * x
    return y
  }
}

// Gusts drift across a shared low pressure bed. The independent, much
// quieter top end is wind slipping through the walls on either side.
function air() {
  const rand = random(0xb04a11)
  const pressure = band(58, .86), gust = band(177, .91)
  const l = band(401, .74), r = band(460, .76)
  const highL = band(1340, .84), highR = band(1150, .96)
  let from = .45, to = .75, start = 0, span = samples(1.7)
  for (let i = 0; i < frames; i++) {
    if (i - start >= span) {
      start = i
      span = samples(.9 + 2.8 * rand())
      from = to
      to = .22 + .76 * rand()
    }
    const f = (i - start) / span
    const wind = (from + (to - from) * f * f * (3 - 2 * f)) * min(1, i / 8400, (frames - 1 - i) / 9600)
    const bed = .006 * pressure(rand() - .5) + .011 * gust(rand() - .5)
    const a = rand() - .5, b = rand() - .5
    left[i]  = wind * (bed + .008 * l(a) + .0021 * highL(a))
    right[i] = wind * (bed + .008 * r(b) + .0021 * highR(b))
  }
}

// Short-term levels are measured before applying the performer's gain.
// Contact textures vary from step to step without random loudness jumps.
const levels = {
  step: .103, scrape: .069, takeoff: .121, swoosh: .090, slam: .231,
  thunder: .20, growl: .112, chain: .068, crackle: .086,
}

function render({cue, frame, gain = 1, pan = 0}, index) {
  if (!Object.hasOwn(levels, cue) || !Number.isInteger(frame) || frame < 0 || frame >= 1800 ||
      !Number.isFinite(gain) || gain < 0 || gain > 1.5 || !Number.isFinite(pan) || abs(pan) > 1)
    throw Error('Invalid cue at index ' + index)
  if (!gain) return
  const rand = random(Math.imul(frame + 71, 0x9e3779b1) ^ Math.imul(cue.charCodeAt(1), 0x45d9f3b))
  const range = (a, b) => a + (b - a) * rand()
  const noise = () => rand() + rand() + rand() - 1.5
  const mono = new Float32Array(size)
  const scale = range(.92, 1.08)
  let end = 0

  function layer(start, length, amp, fn) {
    const at = samples(start), n = min(samples(length), size - at)
    end = max(end, at + n)
    const fade = min(n / 4, samples(.018))
    for (let j = 0; j < n; j++) {
      const t = j / rate
      mono[at + j] += amp * fn(t, j / n) * min(1, (n - j - 1) / fade)
    }
  }

  function dust(at, hz, q, amp, attack, decay, length = decay * 5) {
    const body = band(hz * scale, q)
    layer(at, length, amp, t => body(noise()) * (1 - exp(-t / attack)) * exp(-t / decay))
  }

  // The hard leading edge, then compression of the pad and a short,
  // irregular low-frequency response from the stone under it.
  function weight(at, strength, heavy) {
    dust(at, 1380, .86, .65 * strength, .00019, .013)
    dust(at, 385, .94, .94 * strength, .0004, .024)
    dust(at, heavy ? 92 : 137, 1.2, 1.4 * strength, .0011, heavy ? .12 : .055)
    dust(at, heavy ? 49 : 73, 1.62, 1.55 * strength, .003, heavy ? .24 : .071)
    const f = (heavy ? 42 : 61) * scale
    layer(at, heavy ? .47 : .21, strength, t => {
      const bend = 1 - exp(-65 * t)
      return sin(tau * (f * t + .94 * bend)) * (1 - exp(-750 * t)) * exp(-(heavy ? 10 : 24) * t)
    })
  }

  // A pair of links collides in several places. Small mismatches between
  // links and fast damping above 5 kHz keep the ring short and uneven.
  function links(at, amp, count) {
    const metal = range(1280, 1740)
    for (let i = 0; i < count; i++) {
      const a = amp * range(.64, 1.) * (1 - .63 * i / count)
      dust(at, 5310, .95, .75 * a, .00009, .004)
      const pitch = metal * range(.87, 1.18)
      for (const ratio of [1., 1.69, 2.42, 3.78, 4.93]) {
        const w = tau * pitch * ratio * range(.96, 1.04)
        const decay = range(.023, .056) / sqrt(ratio)
        layer(at, decay * 5, a * range(.17, .41) / sqrt(ratio),
          t => sin(w * t) * (1 - exp(-7800 * t)) * exp(-t / decay))
      }
      at += range(.008, .041)
    }
  }

  function grit(at, span, count, amp) {
    for (let j = 0; j < count; j++) {
      const f = rand() ** 1.6
      const a = amp * range(.26, .92) * (1 - .66 * f)
      const hz = range(590, 4900)
      dust(at + span * f, hz, range(.72, 2.1), a, .00024, range(.002, .009))
    }
  }

  function sweep(at, span, amp) {
    const low = band(126, .88), mid = band(421, .87), tip = band(1890, .7)
    layer(at, span, amp, (t, u) => {
      const a = noise(), v = sin(PI * u)
      const pressure = exp(-65 * (u - .38) ** 2)
      return v * v * ((1.38 - u) * low(a) + .83 * mid(a) + .51 * tip(a) * pressure)
    })
  }

  switch (cue) {
    case 'step':
      weight(0, 1., false)
      grit(.003, .079, 9, .19)
      links(range(.034, .055), .41, 3)
      break
    case 'scrape':
      dust(0, 298, .7, .65, .006, .15)
      dust(0, 1060, .85, .37, .007, .138)
      for (let i = 0; i < 7; i++) {
        const at = .016 + i * .043 + rand() * .025
        dust(at, range(840, 1780), 1.17, range(.34, .76), .004, .019)
        grit(at, .038, 8, .26)
      }
      break
    case 'takeoff':
      weight(0, .91, false)
      grit(.006, .16, 23, .42)
      sweep(.016, .39, .87)
      links(.083, .32, 4)
      break
    case 'swoosh':
      sweep(0, .49, 1.)
      sweep(.043, .30, .58)
      break
    case 'slam':
      weight(0, 1.3, true)
      dust(0, 2300, .68, 1.4, .00014, .028)
      dust(.012, 270, .85, 1.4, .002, .17)
      dust(.021, 48, 1.4, 1.6, .025, .48, 1.95)
      grit(.005, .55, 62, .68)
      // Fragments land at different times and bounce progressively lower.
      for (let i = 0; i < 13; i++) {
        const hz = range(384, 2180)
        let at = range(.056, .44), delay = range(.034, .19), a = range(.25, .75)
        for (let j = 0; j < 3; j++) {
          dust(at, hz, 2.6, a, .00032, .021)
          dust(at, hz * 2.58, 1.17, .68 * a, .0001, .007)
          at += delay
          delay *= .58
          a *= .47
        }
      }
      break
    case 'thunder':
      dust(0, 3100, .86, 1.25, .00021, .033)
      dust(0, 685, .95, 1.65, .00051, .071)
      dust(0, 193, .68, 1.6, .002, .17)
      dust(.018, 62, 1.18, 1.7, .008, .39)
      // Delayed sections of the same lightning channel arrive from farther
      // away, progressively losing their high-frequency content.
      for (let i = 0; i < 17; i++) {
        const age = i / 17, at = .016 + 1.41 * age ** 1.7 + rand() * .02
        const a = (1 - .81 * age) * range(.64, 1.21)
        dust(at, range(69, 175), .95, a, .009 + age * .054, .28, min(1.37, 2.20 - at))
        dust(at, 1290 / (1 + 6 * age), .72, a * .74, .001 + age * .015, .097)
      }
      break
    case 'growl': {
      // A rough exhalation drives paired, irregular throat pulses. The
      // chest and mouth filter the same air as the constriction relaxes.
      const chest = band(107, 1.41, false), throat = band(316, 3.7, false)
      const mouth = band(744, 4.1, false), rasp = band(1690, 3.43, false)
      const air = band(840, .91), breath = band(326, .81)
      let phase = 0, alternate = false, period = 1, force = 1
      layer(0, .91, 1., (t, u) => {
        const effort = (1 - exp(-45 * t)) * (1 - u ** 1.65)
        const speed = scale * (28 + 29 * effort + 7 * sin(7.5 * u))
        phase += speed * period / rate
        if (phase >= 1.) {
          phase--
          period = range(.86, 1.14)
          force = range(.76, 1.22) * (alternate ? .61 : 1.)
          alternate = !alternate
        }
        const source = force * (1 - 22 * phase) * exp(-18 * phase)
        const n = noise()
        const folds = tanh(4.6 * source + (.042 + .42 * abs(source)) * n)
        const body = 1.32 * chest(folds) + 1.47 * throat(folds)
        const voice = (.34 + .98 * effort) * mouth(folds) + .78 * rasp(folds)
        const catchBreath = 1 - .44 * exp(-460 * (u - .27) ** 2) - .59 * exp(-216 * (u - .65) ** 2)
        return effort * catchBreath * (body + voice + .069 * air(n)) + .039 * breath(n) * sin(PI * u)
      })
      dust(.035, 510, 1.54, .109, .022, .094)
      dust(.38, 810, 1.76, .079, .032, .089)
      break
    }
    case 'chain':
      links(0, 1., 5)
      links(.149, .63, 4)
      break
    case 'crackle':
      dust(0, 3860, .92, .74, .00005, .016)
      dust(0, 1040, .87, .62, .00041, .049)
      for (let i = 0; i < 29; i++) {
        const at = .31 * rand() ** 1.8
        dust(at, range(1310, 7140), range(.76, 2.1), range(.2, 1.2) * (1 - 2 * at),
          .00006, range(.00061, .0049))
      }
      break
  }

  // Short, unequal stone-wall reflections. No feedback and no pre-echo.
  const paths = [[0, 1., pan]]
  const space = cue === 'thunder' ? .34 : cue === 'slam' ? .24 : .15
  for (const [ms, side] of [[17, -.66], [32, .78], [61, -.9], [97, .51], [149, -.51], [218, .92]]) {
    const level = space * exp(-ms / 134)
    const direction = clamp(pan + side * (1 - abs(pan)), -1, 1)
    paths.push([samples(ms * range(.00089, .00112)), level, direction])
  }
  const level = levels[cue] * gain / max(.00001, measure(mono, null, end).rms)
  const start = frame * (rate / 60)
  for (const [delay, amount, direction] of paths) {
    const offset = start + delay
    const n = min(end, frames - offset, size - delay)
    const a = level * amount * sqrt(1 - direction), b = level * amount * sqrt(1 + direction)
    let reflection = 0
    for (let i = 0; i < n; i++) {
      const x = delay ? (reflection += .38 * (mono[i] - reflection)) : mono[i]
      left[offset + i] += x * a
      right[offset + i] += x * b
    }
  }
}

function measure(a, b, count) {
  let energy = 0, peak = 0
  const block = samples(.03)
  for (let i = 0; i < count; i += block) {
    let sum = 0
    for (let j = i; j < min(i + block, count); j++) {
      const x = a[j], y = b ? b[j] : x
      sum += (x * x + y * y) * .5
      peak = max(peak, abs(x), abs(y))
    }
    energy = max(energy, sum)
  }
  return {rms: sqrt(energy / block), peak}
}

air()
events.forEach(render)

// Reject subsonic drift before measuring the mix. Keep the two channels
// linked and cap makeup gain, so an empty cue sheet stays at wind level.
for (const track of [left, right]) {
  let dc = 0
  for (let i = 0; i < frames; i++) {
    dc += .00236 * (track[i] - dc)
    track[i] = (track[i] - dc) * min(1, (frames - 1 - i) / 480)
  }
}
const {rms, peak} = measure(left, right, frames)
const gain = min(1.65, .246 / rms, 1.18 / peak)
const wav = Buffer.alloc(44 + 4 * frames)
wav.write('RIFF', 0)
wav.writeUInt32LE(wav.length - 8, 4)
wav.write('WAVEfmt ', 8)
wav.writeUInt32LE(16, 16)
wav.writeUInt16LE(1, 20)
wav.writeUInt16LE(2, 22)
wav.writeUInt32LE(rate, 24)
wav.writeUInt32LE(rate * 4, 28)
wav.writeUInt16LE(4, 32)
wav.writeUInt16LE(16, 34)
wav.write('data', 36)
wav.writeUInt32LE(frames * 4, 40)
const dither = random(0x13483)
function pcm(x) {
  const level = abs(x) * gain
  const limited = level < .66 ? level : .66 + .234 * tanh((level - .66) / .234)
  return Math.round(Math.sign(x) * limited * 32767 + dither() - dither())
}
for (let i = 0; i < frames; i++) {
  wav.writeInt16LE(pcm(left[i]), 44 + 4 * i)
  wav.writeInt16LE(pcm(right[i]), 46 + 4 * i)
}
writeFileSync(output, wav)
console.log('Boran foley — ' + events.length + ' cues, 30 s, 48 kHz stereo PCM16')
