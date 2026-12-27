// Small, self-lit Susuki stacks. The simulation owns the playhead, including
// the collapse of the cross and the separate phases of neighbouring flames.
import {mkdirSync} from 'node:fs'
import {join} from 'node:path'
import {dz, sculpt, swatch} from './volume.mjs'

const {abs, atan2, cos, floor, hypot, max, min, PI, sin} = Math
const tau = PI * 2
const gold = swatch('ed7527 ffab34 ffc951 ffe299 fff5bf fffff0 ffffff')
const blue = swatch('153891 1850c2 166dec 168afb 1daeff 4bdcff 9cffff dbffff fffff8')
const silver = swatch('5c6eaf 90b3ff b8dbff e0f2ff f7ffff')
const ember = swatch('b62c4b fc5562 ffab89 ffdbab fffbdb')
const star = (x,y,r) => min(abs(x)*6 + abs(y), abs(y)*6 + abs(x)) <= r
const wrap = (a, step) => a - step * Math.round(a / step)

function seal(x,y) {
  const r = hypot(x,y), a = atan2(y,x)
  const axis = min(abs(x),abs(y))
  if (star(axis, max(abs(x),abs(y)) - 105, 8)) return gold[6]
  if (axis < .98 && r > 72 && r < 114) return gold[5]
  if (abs(r-105) < .93) return gold[4]
  if (abs(r-105) < 2.45) return gold[0]
  if (abs(r-88) < .81) return gold[2]
  if (abs(r-111) < .78 && abs(wrap(a,tau/12)) < .18) return gold[2]
  if (r > 92 && r < 100 && abs(wrap(a,tau/36))*r < .88) return gold[3]
  return 0
}

function dial(x,y) {
  const r = hypot(x,y), a = wrap(atan2(y,x),PI/2)
  if (star(r-69, 69*(a-.66), 6)) return gold[6]
  if (abs(a)<.66 && abs(r-69)<1.02) return gold[5]
  if (abs(a)<.58 && abs(r-63)<.83) return gold[2]
  return 0
}

// Local +Y is the upper tip of the upright slab. Extend the lower arm
// independently, keeping the small four-point crown concentric.
function cross(X,Y,z,frame) {
  const x = abs(X/1.21), y = (Y-40)/1.33, h = abs(y)
  const r = hypot(x,h), u = min(h,x), v = max(h,x)
  const length = h>x && y<0 ? 112 : 52
  const tip = length - v
  if (frame) {
    const splinter = 4*sin(floor(X/2)*2.34) + 2.5*cos(floor(X/3)*3.25)
    if (r > 9 + (length-4)*(1-frame/5) + splinter) return 0
  }
  if (star(x*.99,y*.82,17)) return gold[6]
  if (x + .79*h < 10.7) return gold[1]
  if (abs(r-19)<.86) return gold[2]
  if (abs(r-15)<.62) return gold[5]
  if (abs(x-h) < 4.1*(1-v/17) && r>8) return gold[4]
  if (tip<0) return 0
  // Split, chisel-shaped finials and a thin suspended gold guard.
  if (star(u,tip-10,6)) return gold[6]
  if (tip>4 && tip<21 && abs(u-(14-abs(tip-11)*.83))<.84) return gold[3]
  if (tip>14 && tip<21 && u>8 && u<14-(tip-14)*.72) return gold[2]
  const edge = tip < 11 ? tip*.91 : tip<15 ? 10-(tip-11)*1.25 : v<14 ? 8.5 : 5
  if (u>edge+1) return tip>19 && v>19 && abs(u-7.4)<.56 ? gold[3] : 0
  return u<1.38 && tip>5 ? gold[6] : u<edge-1.6 ? gold[5] : u<edge ? gold[0] : gold[2]
}

function basin(x,y,z,frame) {
  const t = frame*tau/8, r = hypot(x,y)
  const warp = sin(.23*x+sin(.31*y)) + 1.24*sin(.2*y+.14*x+.78*cos(t))
  const d = 83 - r - warp
  if (d<0) return 0
  if (d<2) return blue[6]
  if (d<4) return blue[4]
  const ripple = .54*sin(.36*r-t+warp*.9) + .4*cos(.39*y+.16*x+t)
  if (ripple>.87) return blue[5]
  return blue[max(0,floor(1.7 + ripple*1.57 + .52*cos(.21*x+t)))]
}

function flame(x,y,z,frame) {
  const t = frame*tau/12, h = z/42
  // A forked curl with a white heart, an azure lip and two detached tips.
  // This is a true volume so the silhouette survives a full camera turn.
  let tone = -1
  for (const sign of [-1,0,1]) {
    const u = h/(sign ? .46+.14*cos(t+sign*2) : .90+.09*cos(t))
    if (u>1) continue
    const a = t-5*u+sign
    const cx = sign*(6.4+3*u) + u*(4.4*sin(a)+2.4*sin(2*a))
    const cy = sign*2.7 + u*(3.3*cos(a))
    const w = (sign ? 3.8 : 9.7)*(1-u**1.3)*(1+.12*sin(2*a))
    const d = hypot(x-cx, y-cy)
    if (d>w) continue
    const rim = (1-d/w)*1.5
    const flick = sin(1.1*x+.74*y+cos(t)+5*h)
    const band = 7.3 - 4.2*u + rim + flick*.63
    tone = max(tone, min(8,floor(band)))
  }
  return blue[tone] || 0
}

// The curling lip points along +Y. Each of the three sheets is aimed at
// its own gameplay contact, starting at the actual airborne fracture.
function wave(x,y,z,frame) {
  const t = frame*tau/8
  const k = (y+89)/178
  const curl = sin(k*11-t)*4 + sin(k*17+2*t)*2
  const width = 2+52*k**.82
  const v = abs(x-curl*(1-k))/width
  const lip = 1-k-.084*v*v
  if (lip<0 || v>1) return 0
  if (lip<.013 || (v>.966 && k>.27)) return blue[7]
  if (lip<.034 || v>.91) return blue[5]
  const ridge = abs(v-.5-.32*cos(3.2*k+t)*sin(2.4*k-t))
  if (ridge<.017 && k>.22) return blue[6]
  const foam = 1.42*sin(x*.31+t+sin(11*k)) + .61*cos(x*.93+2*t+3*k)
  return blue[max(0,min(6,floor(1.9+1.6*k-1.1*v+foam)))]
}

// A narrow section aligned along the actual travel of the mace. Matching
// colours at both ends keep adjacent samples readable as one bent ribbon.
const ribbon = colors => (x,y,z) => {
  const u = abs(x)/16, v = abs(z-3.5*dz)/(3.6*dz)
  if (u*u+v*v>1 || abs(y)>52-2*u*u) return 0
  const d = abs(x+2)
  return colors[d<4 ? 4 : d<7 ? 3 : d<10 ? 2 : d<13 ? 1 : 0]
}

// A hollow cast bell with a hanging clapper, raised relief, two iron
// scrolls and a crown loop. Emissive edges leave the bronze recesses dark.
const bronze=swatch('281b25 562d2a 763d32 ac7851 ed7527 ffab34 ffc951 ffe299 fff5bf fffff0')
const iron=swatch('262537 525064 8a869d d7d5de e9f1fb')
function bell(x,y,z) {
  const ax=abs(x),ay=abs(y),r=hypot(x,y),a=atan2(x,y)
  const shine=.5+.5*cos(a*3+1.86)
  const gleam=shine**8
  const body=(tone)=>bronze[max(0,min(9,floor(tone+1.7*shine+2.7*gleam)))]
  if (z<16.6) {
    if (hypot(r,z-6.1)<5.4) return body(z<3.2?2:z>6.8?5:3)
    if (r<2.1&&z>=6) return body(3)
    return 0
  }
  if (z>59) {
    if (hypot(hypot(x,z-65.4)-6.1,y)<2.57) return body(z>69?6:3)
    if (z<62.4&&r<7.5) return body(5)
    return 0
  }
  if (ax>16&&ay<3.9&&z>27) {
    const scroll=abs(hypot(ax-25.3,z-46)-5.8)
    const wing=abs(ax-24.8-3.1*cos((z-35)*.28))
    const rib=min(scroll,z<42?wing:100,z>47&&z<52?abs(z-50):100)
    if (hypot(rib,ay*.83)<2.27)
      return iron[ay<1?1:z>50||rib<.86?4:2]
  }
  const t=(z-16.6)/42.4
  const cup=13.7+12.6*(1-t)**3-4.9*max(0,(t-.82)/.18)**2
  const band=abs(z-21.1)<2.08||abs(z-51.3)<1.9||abs(z-56)<1.33
  const lip=abs(z-18.2)<1.62
  const ridge=abs(z-24.2)<.84||abs(z-48.4)<.8
  const edge=cup+(band?3.15:lip?1.8:ridge?1.2:0)
  if (z>25&&z<49&&r>cup-1.6&&r<cup+3.1) {
    const v=z-40.8, h=abs(v)
    const arm=min(max(ax-2.0,h-14),max(h-1.9,ax-9.2),ax+h-5,
      abs(ax-8.3)+h-3.1,ax+abs(v+11.5)-3.4,ax+abs(v-6.1)-2.5)
    if (arm<1.6) return arm>.22?bronze[1]:body(arm<-.85?7:5)
    if (ax>10.9&&abs(wrap(a,PI/6))*r<1.2+abs(z-37)*.12&&r<cup+1.42)
      return body(z>34?3:2)
  }
  if(r>edge)return 0
  if(z<55&&r<cup-3.3) return r<1.8?body(1):0
  if(r<cup-1.9&&z<49) return bronze[0]
  if(band||lip||ridge)return body(lip?2:ridge?5:z<20?4:6)
  const relief=abs(wrap(a,PI/4))*r
  if(abs(z-27.4)+relief<2.53)return gold[4]
  if(z>52.5&&relief<1.3)return body(5)
  return body(z<25||z>47?1:1.55+.53*cos(12*a))
}

export function varekEffects(root) {
  mkdirSync(join(root,'sheets'), {recursive:true})
  const objects=[]
  function effect(name,w,h,count,n,colors,sample) {
    const id = 'fx-varek-'+name, frames = []
    for (let frame=0; frame<n; frame++) {
      const file = 'sheets/'+id+(n===1?'':'-'+frame)+'.png'
      const col = new Uint32Array(w*h*count)
      for (let k=0; k<count; k++) for (let j=0; j<h; j++) for (let i=0; i<w; i++) {
        col[(k*h+j)*w+i] = sample(i+.5-w/2, j+.5-h/2, k*dz, frame)
      }
      sculpt(w,h,count,{col,size:{w,h,count}}).png(join(root,file))
      frames.push(file)
    }
    const emissive = colors.map(c=>[c>>16,(c>>8)&255,c&255])
    objects.push({id,w,h,count,indexed:false,view:256,pos:[128,128],
      shadowSlice:0,lightScale:1,loop:1,fps:24,rate:120,solid:0,parts:[],
      paints:[{emissive,blink:[],frames,parts:[]}]})
  }
  effect('sigil',232,232,1,1,gold,seal)
  effect('bell',66,58,50,1,gold,bell)
  effect('dial',150,150,1,1,gold,dial)
  effect('cross',136,224,1,6,gold,cross)
  effect('basin',174,174,1,8,blue,basin)
  effect('flame',32,24,29,12,blue,flame)
  effect('wave',114,178,1,8,blue,wave)
  effect('silver',36,104,8,1,silver,ribbon(silver))
  effect('ember',36,104,8,1,ember,ribbon(ember))
  return objects
}
