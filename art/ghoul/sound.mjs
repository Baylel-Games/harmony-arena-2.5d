// node art/ghoul/sound.mjs [path/to/music-18s-b2913a1dc4d8.wav]
// Re-cut the original 18s Sound effects reel and AFOR's nonmusical foley
// as independent mono cues. Only the resulting sound.pcm ships in-game.
import {readFileSync as read, writeFileSync as write} from 'node:fs'
import {fileURLToPath} from 'node:url'

const repo = fileURLToPath(new URL('../../', import.meta.url))
const data = read(process.argv[2] || repo + '../afor-design/master-ghoul/audio/music-18s-b2913a1dc4d8.wav')
const rate = 44100
const reel = Float32Array.from({length: (data.length-44)/4}, (_,i) =>
  (data.readInt16LE(44+4*i) + data.readInt16LE(46+4*i))/65536)
if (reel.length !== 18*48000 || data.readUInt32LE(24) !== 48000) throw Error('Expected the 18s 48 kHz stereo ghoul reel')
const pcm = read(repo+'assets/audio/field.pcm')
const names = read(repo+'src/bin/field/roster/duel/sfx/stems.rs','utf8')
  .match(/^    [A-Za-z0-9]+,/gm).map(x=>x.trim().slice(0,-1))
const stems = {}
let head = 0
for (const name of names) {
  const n = pcm.readUInt32LE(head)/2
  head += 4
  stems[name] = Float32Array.from({length:n}, (_,i)=>pcm.readInt16LE(head+i*2)/32768)
  head += 2*n
}
if (head !== pcm.length) throw Error('Mismatched AFOR stem index')

const at = seconds => Math.round(seconds*rate)
const cuts = []
let mix
// Length-prefixed mono signed 16-bit samples, like the existing AFOR bank.
function cue(name, seconds, layer) {
  mix = new Float64Array(at(seconds))
  layer()
  const buf = Buffer.alloc(4+mix.length*2)
  buf.writeUInt32LE(mix.length*2)
  let peak = 0
  for (let i=0; i<mix.length; i++) {
    const fade = Math.min(1, i/at(.002), (mix.length-1-i)/at(.042))
    const x = mix[i]*fade
    const v = Math.abs(x)<.46 ? x : Math.sign(x)*(.46+.38*Math.tanh((Math.abs(x)-.46)/.38))
    peak = Math.max(peak,Math.abs(v))
    buf.writeInt16LE(Math.round(v*32767),4+2*i)
  }
  if (!(peak>.02 && peak<.85)) throw Error('Invalid level for '+name)
  cuts.push(buf)
  console.log(name, seconds, peak.toFixed(3))
}

// Match the loudest 45ms slice of each layer. Negative speed reverses
// isolated air movements. The dry hit is always a separate gameplay cue.
function play(source,when,db,speed=1,opts={}) {
  const {hp=44,lp=14500,fadeIn=.003,fadeOut=.06,limit=9} = opts
  const stock = typeof source==='string'
  const clip = stock ? stems[source] : reel.subarray(Math.round(source[0]*48000),Math.round(source[1]*48000))
  const step = Math.abs(speed)*(stock ? 1 : 48000/rate)
  const start = at(when)
  const n = Math.min(at(limit),Math.floor((clip.length-2)/step),mix.length-start)
  const wave = new Float32Array(n)
  let a=0,b=0,c=0,d=0,sum=0,top=0
  const h=1-Math.exp(-2*Math.PI*hp/rate),l=1-Math.exp(-2*Math.PI*lp/rate)
  const width=Math.min(n,at(.045))
  for (let i=0;i<n;i++) {
    const z=speed<0?clip.length-2-i*step:i*step,k=Math.floor(z)
    const x=clip[k]+(clip[k+1]-clip[k])*(z-k)
    a+=h*(x-a)
    b+=h*(x-a-b)
    c+=l*(x-a-b-c)
    d+=l*(c-d)
    wave[i]=d*Math.sin(Math.PI*.5*Math.min(1,i/(rate*fadeIn),(n-1-i)/(rate*fadeOut)))
    sum+=wave[i]**2-(i>=width?wave[i-width]**2:0)
    top=Math.max(sum,top)
  }
  const gain=10**(db/20)/Math.sqrt(top/width)
  for (let i=0;i<n;i++) mix[start+i]+=wave[i]*gain
}

const breath=[.17,2.38], skitter=[7.09,9.12], rush=[15.75,16.98]
function grunt(t,db,speed) {
  play([14.03,14.95],t,db,.562*speed,{hp:74,lp:2460,fadeIn:.095,limit:1.04/speed,fadeOut:.21})
  play([.31,1.22],t,db-3,.886*speed,{lp:1010,hp:36,fadeIn:.069,fadeOut:.32})
}
function stomp(t,db) {
  play('Granite',t,db-2,.68,{lp:4800})
  play('FrostStomp',t+.013,db,.81,{hp:89,lp:5600,limit:.36})
  play('Body',t+.021,db-1,.64,{hp:32,lp:698,limit:.42})
  play('Sabatons',t+.058,db-12,.68,{hp:275,lp:5200})
}

// Order mirrors Cue in src/bin/field/ghoul/sound.rs.
for (const left of [true,false]) {
  cue(left?'SwipeLeft':'SwipeRight',.63,()=>{
    play(rush,0,-25,4.14)
    play(left?'Fist':'Hook',.006,-19,left?.93:.83)
    play(left?[2.43,3.47]:[3.48,4.52],left?.183:.131,-19,left?1.04:.88,{lp:5300})
  })
}
cue('Impact',.45,()=>{
  play('Knuckle',0,-17,.83)
  play('Body',.012,-16,.80)
  play('Tooth',.045,-22,1.05)
})
cue('Summon',1.22,()=>{
  play('Suction',0,-22,1.81,{limit:.34})
  play('PressureDrop',.34,-17,.73)
  play('Split',.34,-23,1.36,{limit:.63})
  play('IceShelf',.34,-22,1.28,{lp:4350})
  grunt(.373,-23,1.19)
  stomp(.53,-22)
})
cue('Recall',.91,()=>{
  play([16.44,17.4],0,-19,1.81)
  play('PressureDrop',.35,-20,.87)
  stomp(.366,-19)
  play('Boulder',.39,-27,.87,{fadeOut:.24})
})
cue('Command',.59,()=>{
  play('Whip',.035,-19,.89)
  play('Plate',.12,-22,1.05)
  play([.25,.78],.073,-25,1.41)
})
cue('Punch',.83,()=>{
  play('Uppercut',0,-15,.81,{hp:36})
  play('PressureDrop',.018,-15,.66,{hp:31,lp:555})
  play('IceElbow',.003,-16,.78)
  play('Knuckle',.016,-19,.86)
  play('IcePunch',.041,-24,.74)
  play('IceShelf',.052,-21,1.12,{lp:1450,fadeOut:.36})
})
cue('Root',1.93,()=>{
  play('Dirt',0,-22,.94)
  play('Split',0,-21,1.29,{limit:.45})
  play(rush,0,-23,2.73)
  play('Rubble',.45,-17,1.32,{limit:1.03})
  play('Knuckle',.451,-17,.71)
  play('PressureDrop',.46,-17,.71)
  play('Jaws',.51,-21,.74)
  play(breath,.5,-23,1.74,{hp:217,limit:1.1,fadeOut:.18})
  play('Tooth',1.55,-22,.68)
  play('Dirt',1.56,-23,1.01)
})
cue('Swarm',2.2,()=>{
  play('Scuff',0,-23,.94)
  play('Hook',.07,-20,.75)
  play([16.1,17.31],.07,-23,1.52)
  for (let i=0;i<10;i++) {
    play(i%2?'Dirt':'HeelSoft',.56+i*.018,-30,1.33+i*.065)
    play(i%3?'Tooth':'Knuckle',.57+i*.018,-33,1.63+i*.041)
  }
  for(let i=0;i<3;i++)play(skitter,.575+.067*i,-24,1.24+.19*i)
  play([16.47,17.31],1.61,-26,1.52,{lp:990})
})
cue('Blast',.395,()=>{
  play([9.502,10.02],0,-21,1.27)
  play('Knuckle',.012,-26,1.27)
})
cue('ShadowIn',1.24,()=>{
  play([16.53,17.41],0,-18,1.82,{lp:5200})
  play('PressureDrop',.24,-18,.92)
  play(breath,.24,-20,1.86,{hp:92,lp:1270})
  play([16.1,16.94],.27,-23,-.83,{hp:320,lp:3900})
})
cue('ShadowOut',.85,()=>{
  play('Fist',0,-20,1.16)
  play('Dirt',.14,-18,.91)
  play([.27,1.36],.14,-24,1.33)
})
cue('Jump',.56,()=>{
  play('Scuff',0,-23,1.31)
  play('Fist',.035,-22,1.27)
  play('Leather',.095,-27,1.15)
})
cue('Land',.64,()=>{
  play('Dirt',0,-18,.84)
  play('Body',.013,-20,.87,{lp:1950})
  play('Scuff',.035,-25,1.12)
  play('HeelSoft',.083,-24,.89)
})
cue('Scream',2.65,()=>{
  play([11.53,12.237],0,-21,1.18,{hp:113,fadeOut:.023})
  play(breath,0,-24,-3.68,{hp:115,lp:1800,fadeIn:.21})
  play('Tooth',.46,-24,.72)
  play([12.195,15.46],.567,-18,1.355,{lp:9200})
  play([12.202,14.31],.564,-18,.81,{limit:1.686,fadeOut:.15,lp:1840})
  play([12.212,14.099],.599,-26,1.13,{limit:1.651,fadeOut:.22,lp:3600})
  for(const t of [.6,1.01,1.42,1.83])play('PressureDrop',t,-24,.96)
  play('Jaws',2.25,-23,.67)
  play([.39,1.31],2.273,-25,1.41)
})
cue('Idle',2.53,()=>{
  play(breath,0,-23,.94)
  play(breath,.014,-30,-.85,{hp:270,lp:3350,fadeIn:.36,fadeOut:.32})
})
cue('Step',.33,()=>{
  play('HeelSoft',0,-27,.92)
  play('Leather',.027,-34,1.17)
})
cue('Stomp',.46,()=>stomp(0,-24))
// Low air moving beneath the casts. The practice scene overlaps these
// five-second breaths by 700 ms so the tail does not snap to silence.
cue('Aura',5,()=>{
  play(breath,0,-38,.44,{hp:64,lp:1200,fadeIn:.65,fadeOut:.85})
  play([.22,2.1],.27,-43,-.41,{hp:105,lp:2150,fadeIn:.93,fadeOut:.8})
  play(rush,1.82,-48,.42,{hp:130,lp:490,fadeIn:.77,fadeOut:.96})
})
write(repo+'assets/ghoul/sound.pcm',Buffer.concat(cuts))
