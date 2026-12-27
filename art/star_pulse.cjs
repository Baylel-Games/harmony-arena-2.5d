// node art/star_pulse.cjs (pngjs). Real alpha, for Susuki's additive FX pass.
// Cells 0..11 are Twin Pulse. Its original pixels are shared by the kit.
// The remaining cells are light, orbit, crescent and animated ray layers.
const { PNG } = require('pngjs')
const { mkdirSync, writeFileSync } = require('node:fs')
const { abs, sin, cos, exp, atan2, pow, hypot, max, min, PI } = Math
const dir = 'assets/techniques/sprites'
const side = 128, cycle = 8, beam = 18, count = beam + cycle
const sheet = new PNG({ width: side * count, height: side })
const clamp = x => min(1, max(0, x))
const bell = x => exp(-x*x)
const glow = (x, y, w, h) => bell(x/w) * bell(y/h)

// The lobes are gold at low energy. Only the hottest faces turn blue-white.
function light(hot, gold, red = 0, cold = 0) {
  return [hot + gold + red + .60*cold,
          hot + .72*gold + .37*red + .93*cold,
          .96*hot + .13*gold + .027*red + cold]
}
function pixel(frame, x, y) {
  const d = hypot(x, y), X = abs(x), Y = abs(y)
  if (frame === 0) {
    // Tall and short points with concave sides. Leave the tips pixel sharp.
    const tip = (a,b,l) => clamp(1.3 - a/l - b*(.16 + a*.038)) * clamp(1-a/l)
    const glint = tip(Y,X,36) + tip(X,Y,25)
    const face = clamp(5.2-X-Y*.71)
    const spark = glow(x+y, x-y, 1.35, 18)
    return light(1.2*face + glint + .34*spark,
      .66*bell(d/9) + .27*glint, .36*bell(d/21), .18*spark)
  }
  if (frame === 1) {
    // A skewed kite whose tip faces along the path.
    const u = x < 3 ? (x+21)/24 : (12-x)/9
    const cut = clamp(u * 3.6 - abs(y + .052*x) + .35)
    return light(cut*(y > 0 ? .43 : .92), cut*.61 + glow(x,y,16,4)*.26,
      glow(x,y,18,7)*.15, cut*.16)
  }
  if (frame === 2) {
    const a = atan2(y,x)
    const gaps = clamp(1.5*cos(3*a+.4) + .6*sin(8*a) + .19)
    const edge = bell((d-35-1.6*sin(3*a)) / (1.1 + .6*gaps))*gaps
    return light(edge*.65, edge*.42 + .17*gaps*bell((d-34)/6), .11*bell(d/33))
  }
  if (frame === 3) {
    return light(bell(d/3.3), .61*bell(d/5), .21*bell(d/10))
  }
  if (frame >= 4 + cycle) return solar(frame, x, y, d, atan2(y,x))

  // The head is +x. A full cycle is a roll around the line of flight.
  // Leave the rear half broken so repeated pulses don't read as rods.
  const u = clamp((x+58)/116), t = 2*PI*(frame-4)/cycle
  const taper = pow(u,.72)*clamp((1-u)*30)
  const curl = sin(PI*u)
  const a = 9.6*u - t
  const near = y - curl*(5.2*sin(a) + 1.3*sin(2*a+.6))
  const far = y + curl*(7.5*sin(a+1.1)+2)
  const f = taper * (.5+.5*clamp(2*cos(a))) * bell(near/(.62+u*.88))
  const b = taper * (.6+.4*sin(a)) * bell(far/(.59+u*.76))
  const spine = y - curl*1.35*sin(a+.7)
  const sliver = taper * (.27+.73*clamp(2.4*u-1.1)) * bell(spine/(.46+1.5*u))
  const halo = .26*taper*bell(spine/(3+6*u))
  return light(.89*sliver + .38*f, f*.76 + .61*b + halo + .4*sliver,
    halo + .32*taper*bell(near/3.3), .63*b)
}

// Layer the elements in world space. A charged sun, a waiting satellite and
// a refracted flare have different proportions, orbits and lifetimes.
function solar(frame, x, y, d, a) {
  if (frame === 12) {
    // Chipped edge, hot disc and orange chromosphere.
    const r = 17 + 1.1*sin(6*a+.3) + .7*cos(9*a)
    const rim = bell((d-r)/1.3)
    const fleck = clamp(cos(a*11+sin(7*a))*2-.25)
    const fire = (.44+fleck)*bell((d-r+1.5)/4)
    const glare = .38*bell(d/23)
    return light(1.13*bell(d/13)+rim*.51, glare + fire*.67,
      .27*bell(d/31) + fire*.51, glow(x+6,y+5,9,7)*.54)
  }
  if (frame === 13 || frame === 16) {
    // Broken tilted orbital and a narrow, edge-on pressure wave.
    const squeeze = frame === 13 ? .44 : .235
    const u = atan2(y/squeeze,x), k = hypot(x,y/squeeze)-42
    const dist = k/hypot(cos(u),sin(u)/squeeze)
    const mask = clamp(1.04 + .58*sin(3*u+.3) + .42*cos(5*u+.9))
    const edge = bell(dist/1.26)*mask
    const accent = glow(x-37,y+19*squeeze,3.8,2.4)
    const ring = bell(dist/5)*.24*mask*clamp((59-d)/9)
    return light(.74*edge+accent, .58*edge+ring, ring+.6*accent,
      .41*edge*clamp(-sin(u)))
  }
  if (frame === 14) {
    const veil = bell(d/31)*clamp((63-d)/17)
    return light(.18*bell(d/16), .31*veil, .56*veil)
  }
  if (frame === 15) {
    // A pressure crescent. At zero rotation the foot leads on the right.
    const u = clamp((a+2.55)/2.96)
    const r = 37 + 8*u + 3*sin(3.9*u)
    const tail = pow(u,.84)*clamp((1-u)*7)
    const edge = bell((d-r)/(.74+u*2.9))*tail
    const thread = bell((d-r-7*sin(PI*u))/(.58+.79*u))*tail
    const cool = bell((d-r+11*sin(PI*u))/(.82+u))*tail
    const glow = bell((d-r)/7)*tail
    return light(.94*edge+.41*thread, edge*.72+thread+.32*glow,
      .48*glow,.87*cool)
  }
  if (frame === 17) {
    // The displaced facets of a corona, kept open through the middle.
    const spike = pow(max(0,cos(13*a+.9*sin(7*a))),5)
    const flare = 4*cos(5*a) + 2*sin(a*22) + 9*spike
    const r = 32 + flare
    const fire = bell((d-r)/(2+3.1*spike))*clamp(.86+.91*sin(6*a))
    return light(.6*fire+.42*bell((d-r)/1.3), .72*fire,
      .43*fire+.15*bell((d-28)/15), .29*spike*bell((d-r+8)/4))
  }

  // Successive cells meet at +/- 54 and overlap by 20 texels.
  // The travelling gold and blue threads wrap once every 108 texels.
  const u = (x+54)/108, t = 2*PI*(frame-beam)/cycle
  const edge = clamp((64-abs(x))/20)
  const phase = 2*PI*u-t, ripple = sin(2*phase+.3)
  const wave = 1.25*ripple
  const outer = 9.5*sin(phase) + 1.8*ripple
  const inside = -8.7*sin(phase+.84) + 1.2*cos(3*phase)
  const streak = bell((y-wave)/(2.64+cos(phase)*.55))
  const g = bell((y-outer)/(1.46+.56*sin(phase)))*(.77+.21*cos(phase))
  const b = bell((y-inside)/(1.1+.36*cos(phase)))*(.77+.21*sin(phase))
  const haze = .27*bell((y-wave)/7) + .091*bell(y/16)
  const hot = 1.14*streak+.31*g
  // Premultiply *after* limiting the hot core. This keeps tile joins even.
  return light(hot, g+.49*streak+haze, haze, .2*streak)
    .map((c,k)=>clamp(c + [.28,.69,1][k]*b)*edge)
}

for(let frame=0; frame<count; frame++) {
  for(let y=0; y<side; y++) for(let x=0; x<side; x++) {
    const rgb = pixel(frame,x+.5-side/2,y+.5-side/2)
    const alpha = clamp(max(...rgb))
    if (alpha < .5/255) continue
    const i = (sheet.width*y+frame*side+x)*4
    rgb.forEach((value,k) => sheet.data[i+k] = Math.round(255*clamp(value/alpha)))
    sheet.data[i+3] = Math.round(alpha*255)
  }
}
mkdirSync(dir, {recursive:true})
const file = 'star-pulse.png'
writeFileSync(dir+'/'+file, PNG.sync.write(sheet))
const manifest = {sheets:[{id:'star-pulse', file:'sprites/'+file, frameW:side, frameH:side,
  pivot:[side/2,side/2], additive:true, glow:true, anims:{pulse:{row:0,frames:count}}}]}
writeFileSync(dir+'/sprites.json',JSON.stringify(manifest,null,2)+'\n')
