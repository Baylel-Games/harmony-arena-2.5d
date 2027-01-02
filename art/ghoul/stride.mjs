// Build independent legs and claw swings from the same 3D slabs as the
// standing attacks. Long fingers reach the floor, so a waist cut alone
// would trade the punching hands for the running hands.
import {readFileSync as read} from 'node:fs'
import {inflateSync} from 'node:zlib'
import {sculpt} from '../volume.mjs'

const root = 'assets/ghoul/'
function volume({w,h,count,paints}, frame, layers) {
  // art/volume.mjs writes one unfiltered RGBA IDAT with Z along the row.
  const path = root + paints[0].frames[frame]
  const sheet = read(path)
  const data = inflateSync(sheet.subarray(41, sheet.length - 16))
  const row = w * count * 4 + 1
  const cells = new Uint32Array(w*h*layers)
  if (data.length !== row*h) throw Error('Unexpected slab dimensions ' + path)
  for (let y=0; y<h; y++) {
    if (data[y*row]) throw Error('Unexpected slab filter ' + path)
    for (let z=0; z<layers; z++) for (let x=0; x<w; x++) {
      cells[(z*h+y)*w+x] = data.readUInt32BE(y*row+1+4*(z*w+x)) >>> 8
    }
  }
  return cells
}

// Follow the connected surfaces down from the thighs and forearms.
// Independent seeds also resolve poses where a finger touches a knee.
function lowerBody(cells, w, h, depth) {
  const plane = w*h
  const part = new Uint8Array(plane*depth)
  const queue = []
  for (let i=part.length-plane; i<part.length; i++) {
    if (!cells[i]) continue
    const radius = Math.hypot(i%w-w/2+.5, Math.floor(i/w)%h-h/2+.5)
    if (radius > 20 && radius < 26) continue
    part[i] = radius <= 20 ? 1 : 2
    queue.push(i)
  }
  for (let j=0; j<queue.length; j++) {
    const i = queue[j]
    for (const n of [i-1,i+1,i-w,i+w,i-plane,i+plane]) {
      if (part[n] === 0 && cells[n]) {
        part[n] = part[i]
        queue.push(n)
      }
    }
  }
  return part
}

export function ghoulStride(objects, tracks) {
  for (const clip of ['run','walk','left','right']) {
    const gait = clip === 'run' || clip === 'walk'
    const source = objects.find(o=>o.id === 'gh-'+clip)
    const id = gait ? 'gh-legs-'+clip : source.id+'-upper'
    const {w,h} = source
    // Overlap four slices so the hip stays covered through turns.
    const depth = gait ? 21 : 17
    const count = gait ? depth : source.count
    const frames = source.paints[0].frames.map((_, f) => {
      const col = volume(source, f, count)
      const part = lowerBody(col,w,h,depth)
      let legs = 0
      for (let i=0; i<part.length; i++) {
        const leg = part[i] === 1
        if (leg) legs++
        if (leg !== gait) col[i] = 0
      }
      if (legs < (gait ? 2400 : 2100) || legs > (gait ? 3600 : 2820)) {
        throw Error('Check limb separation for '+id+' frame '+f+' ('+legs+' cells)')
      }
      const path = 'sheets/'+id+'-'+f+'.png'
      sculpt(w,h,count,{col,size:{w,h,count}}).png(root+path)
      return path
    })
    objects.push({...source,id,count,paints:[{...source.paints[0],frames}]})
    tracks[id] = tracks[source.id]
  }
}
