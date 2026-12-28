// node art/boran/cut.mjs "path/to/the supplied MP3"
// Edit only the supplied recording. No downloaded material, generated notes,
// tempo changes or additional effects. The cut is separate from the SFX mix.
import {execFileSync} from 'node:child_process'
import {writeFileSync} from 'node:fs'
import {fileURLToPath} from 'node:url'

const source = process.argv[2]
if (!source) throw Error('Pass the local MP3 as the first argument')
const local = name => fileURLToPath(new URL('../../out/' + name, import.meta.url))
const rate = 48000, count = 30 * rate
const samples = time => Math.round(rate * time)
const beat = n => samples(n * 60 / 172)
const raw = execFileSync(local('ffmpeg.exe'), [
  '-v', 'error', '-nostdin', '-i', source, '-map', '0:a:0', '-t', '272',
  '-ac', '2', '-ar', String(rate), '-c:a', 'pcm_f32le', '-f', 'f32le', 'pipe:1'
], {windowsHide: true, maxBuffer: 128 * 1024 * 1024})
const pcm = new Float32Array(raw.buffer, raw.byteOffset, raw.byteLength / 4)
const result = new Float32Array(count * 2)

// All positions refer to the same untrimmed 48 kHz decode. Anchor the first
// fill just before its attack. The verse downbeat then falls on beat four.
const fill = samples(43.23275)
const hook = beat(4 + 8 * 4)
const tail = beat(4 + 8 * 4 + 10 * 4)
const outro = 267.5383
if (samples(outro) + count - tail > pcm.length / 2)
  throw Error('Source ends before the expected vocal outro')
result.set(pcm.subarray(2 * fill, 2 * (fill + count)))

// Phase-aligned drum hits share a complementary crossfade. Round absolute
// cue points once so the tempo grid does not drift across the 86 beats.
function splice(at, sourceTime, before, after) {
  const first = at + samples(before), last = at + samples(after)
  const offset = samples(sourceTime) - at
  for (let i = first; i < count; i++) {
    const u = Math.min(1, (i - first) / (last - first))
    const k = u * u * (3 - 2 * u)
    for (let c = 0; c < 2; c++) {
      const j = 2 * i + c
      result[j] += (pcm[j + 2 * offset] - result[j]) * k
    }
  }
}

// Close the last complete verse line with a drum break from this recording.
// The unedited verse starts the next line 2.5 beats before the picture cut.
splice(beat(33.5), 91.197854, -.004, .028)
splice(hook, 89.279229, -.004, .019)
// The final bass accent starts just before the isolated voice and its echo.
// Finish this short join before either section's next transient.
splice(tail, outro, -.0065, -.001)

// Keep the recorded echo at its original level until the last partial bar.
const fade = samples(.84), head = samples(.0012)
let peak = 0
for (let i = 0; i < count; i++) {
  const edge = Math.min(1, i / head, (count - 1 - i) / fade)
  const a = .5 - .5 * Math.cos(Math.PI * edge)
  for (let c = 0; c < 2; c++) {
    const j = i * 2 + c
    result[j] *= a
    peak = Math.max(peak, Math.abs(result[j]))
  }
}
if (!(peak > 0) || !Number.isFinite(peak)) throw Error('Invalid source level')

// Single stereo gain leaves two dB of peak headroom before the final mix.
const gain = 10 ** (-2 / 20) / peak
const wav = Buffer.alloc(44 + 4 * count)
wav.write('RIFF', 0)
wav.writeUInt32LE(wav.length - 8, 4)
wav.write('WAVEfmt ', 8)
wav.writeUInt32LE(16, 16)
wav.writeUInt16LE(1, 20)
wav.writeUInt16LE(2, 22)
wav.writeUInt32LE(rate, 24)
wav.writeUInt32LE(4 * rate, 28)
wav.writeUInt16LE(4, 32)
wav.writeUInt16LE(16, 34)
wav.write('data', 36)
wav.writeUInt32LE(wav.length - 44, 40)
for (let i = 0; i < result.length; i++)
  wav.writeInt16LE(Math.round(32767 * result[i] * gain), 44 + 2 * i)
writeFileSync(local('boran/track.wav'), wav)
console.log('Stereo 48 kHz PCM16, 30 s. First 60 fps frames at or after each beat:',
  [beat(4), hook, tail].map(i => Math.ceil(i * 60 / rate)))
