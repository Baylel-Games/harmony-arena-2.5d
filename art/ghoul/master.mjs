// Abyssal Ravager, in the unscaled coordinates of the supplied mesh.
// The low mask and long plume move independently of the shoulder girdle.
// All motion is local. Arena provides travel, airborne altitude and spin.
const { sin, cos, abs, PI, max, min } = Math
const tau = PI * 2
function ramp(t, a, b) {
  const x = max(0, min(1, (t - a) / (b - a)))
  return x*x*(3 - 2*x)
}
function turn(x, y, a, b, t) {
  const c = cos(t), s = sin(t)
  return [a + (x-a)*c - (y-b)*s, b + (x-a)*s + (y-b)*c]
}
const seconds = {
  idle:2.5, run:.45, walk:1.1, left:.64, right:.64, call:.76, point:.60,
  grasp:.82, swarm:2.2, sink:.24, rise:.26, jump:.78, scream:2.65, hit:.38,
}
export function master(mesh, clip, u) {
  if (!Object.hasOwn(seconds, clip)) throw Error('Unknown ghoul action: '+clip)
  const t = u*seconds[clip], phase = u*tau
  const p = (a,b,c,d) => ramp(t,a,b)*(1-ramp(t,c,d))
  const run = clip === 'run', gait = run || clip === 'walk'
  const idle = clip === 'idle'
  // Positive X is the creature's left, facing +Y.
  const side = clip === 'left' ? 1 : clip === 'right' ? -1 : 0
  const wind = side ? p(0,.134,.15,.265) : 0
  const rake = side ? p(.137,.268,.369,.584) : 0
  const sweep = ramp(t,.175,.411)
  const grow = side ? p(.111,.253,.34,.525) : 0
  const follow = side ? p(.29,.397,.418,.631) : 0
  const call = clip === 'call' ? p(0,.281,.36,.723) : 0
  const beckon = clip === 'call' ? p(.216,.398,.44,.74) : 0
  const point = clip === 'point' ? p(.034,.19,.365,.581) : 0
  const hammer = clip === 'grasp' ? p(0,.268,.296,.45) : 0
  const slam = clip === 'grasp' ? p(.309,.45,.533,.791) : 0
  const gather = clip === 'grasp' ? p(.49,.61,.64,.82) : 0
  const spin = clip === 'swarm' ? p(.085,.463,1.788,2.14) : 0
  const billow = spin*sin(phase*3)
  const jump = clip === 'jump' ? p(.028,.24,.5,.75) : 0
  const crouch = clip === 'jump' ? .5*p(0,.056,.075,.154)+.6*p(.592,.694,.71,.78)
    : clip === 'swarm' ? .7*p(0,.123,.14,.319)+.72*p(1.929,2.056,2.082,2.2) : 0
  const shadow = clip === 'sink' ? ramp(u,0,1) : clip === 'rise' ? 1-ramp(u,0,.84) : 0
  const inhale = clip === 'scream' ? p(0,.451,.475,.635) : 0
  const scream = clip === 'scream' ? p(.464,.613,2.25,2.516) : 0
  const gasp = clip === 'scream' ? p(2.245,2.488,2.51,2.65) : 0
  const hit = clip === 'hit' ? p(0,.075,.091,.339) : 0
  const recoil = clip === 'hit' ? p(.091,.178,.197,.38) : 0
  const breath = idle ? sin(phase) : 0
  const rhythm = gait ? cos(phase*2) : 0
  const shake = scream * sin((t-.6)*tau*4.85)
  const crouched = .54*wind + .74*inhale + .5*gasp + .81*slam + shadow + crouch + .46*recoil + .34*beckon
  const bend = .77*scream + .23*hammer + .14*spin - .12*crouched + .18*hit + .025*shake
  const weight = gait ? sin(phase+(run?.58:0)) : 0
  const sway = side*(4.4*wind-5.8*follow) + 1.15*breath + weight*(run?2.45:3.74) + 3.2*hit - 3*point
  const twist = side*(-.33*wind + .328*follow + .078*rake) + .19*hit - .151*point
    + .087*call + (gait ? .154*weight : .036*breath) + .03*shake
  const heave = 1.48*breath + 6.7*scream + .7*shake - 8*crouched + 4*hammer
    + (gait ? (run?2.95:1.57)*(1+rhythm) : 0) + 2.4*spin + 1.36*billow
  const surge = 6.8*rake + 5.2*slam - 3*wind - 6.7*hit + 1.1*breath + (run?6:gait?2:0)
  const opening = .16*breath+.6*rake+.65*slam+.5*hit+scream+.07*shake+.65*spin
  const plume = idle || gait ? sin(phase) : 0
  const arms = [], feet = []
  for (const s of [-1,1]) {
    const active = s===side, slash = active?rake:0, prep = active?wind:0
    const stretch = active?grow:0, off = side&&!active?rake:0, order = s===-1?point:0
    // Keep the sole travelling backward at exactly the movement speed
    // throughout stance. Recover the heel first, then swing to toe contact.
    const a = (u + (s===1?.5:0)) % 1, stance = run?.314:.542
    const stride = (run?108:66)/.74, back = stance*.5*stride
    const q = max(0,(a-stance)/(1-stance))
    const lift = sin(PI*q)**2
    const foot = a<stance ? back-a*stride : back*(2*ramp(q,0,1)-1)-sin(tau*q)*(run?5.8:3.8)
    feet.push({
      y:gait?foot:(s===1?10:-12)*jump + (s===1?-15:-8)*spin,
      z:gait?lift*(run?22:11)*(1+.36*sin(tau*q)):(s===1?9:18)*jump+(s===1?17:10)*spin+2.55*s*billow,
      pitch:gait?-lift*(run?.72:.38):-.35*jump-.54*spin,
    })
    arms.push({
      grow:stretch,
      wrist: .2*slash + .31*beckon + .156*order + .19*hammer - .156*spin + .045*breath,
      elbow: .192*slash + .34*prep + .31*order + .41*hammer + .52*beckon + .105*jump + .17*scream
        + (gait?.18+.128*weight*s:0),
      spread: .37*prep + .21*off + .433*hammer + .26*scream + .11*inhale + .15*shadow
        + .027*breath*s + .87*spin + .13*s*billow + .28*jump + .13*hit + .16*call + .066*gather,
      swing: 1.062*slash - .485*prep - .305*off + .19*scream + .93*hammer
        + 1.25*order + .62*call - .265*beckon + .23*slam + .29*gather + .14*shadow
        + .33*spin + jump*(.36+s*.32) + .32*hit + .05*breath*s
        - (gait ? (run?.47:.31)*s*sin(phase-stance*PI-.21) : 0),
      across: slash*(-.537+1.83*sweep) - .38*prep + .27*order + .47*beckon
        + .15*slam - .28*spin - .165*hit + .038*breath,
    })
  }
  return (X,Y,Z,i=-1) => {
    const s = X<0?-1:1, ax=abs(X), hand=arms[+(s>0)], foot=feet[+(s>0)]
    const label = i<0 ? (ax>25?1:0) : mesh.labels[i]
    let x=X,y=Y,z=Z
    const arm = Z<=55 && label>=0 ? label : ramp(ax,12,25)*ramp(Z,73,55)
    const head = ramp(Y,4,18)*ramp(Z,67,48)*(1-arm)
    const upper = max(arm,head,ramp(Z,18,62))
    // Weight the entire foot equally, including its forward-most toes.
    // A lateral falloff separates the moving thigh from the hanging sash.
    const leg = (1-arm)*(1-head)*ramp(Z,46,9)*ramp(ax,4,19)
    if (leg) {
      ;[y,z]=turn(y,z,-19,5,leg*foot.pitch)
      y+=leg*foot.y
      z+=leg*foot.z
      x-=s*leg*(gait?(run?10:4):jump*7+spin*9)
    }
    if (arm>0) {
      const fingers = ramp(Z,34,19)*arm
      const size = 1.10*hand.grow*fingers
      x+=(x-s*41)*size
      y+=(y+2)*size
      z+=(z-27)*size
      ;[y,z]=turn(y,z,-1,30,hand.wrist*fingers)
      ;[y,z]=turn(y,z,-6,51,hand.elbow*arm*ramp(Z,59,38))
      ;[x,z]=turn(x,z,17*s,66,s*hand.spread*arm)
      ;[y,z]=turn(y,z,0,66,arm*hand.swing)
      ;[x,y]=turn(x,y,16*s,0,arm*s*hand.across)
      // Preserve daylight beneath the enlarged knuckles on windup.
      z+=arm*(16*hand.grow*ramp(Z,59,25)+5*crouched+2.05-3.1*slam)
    }
    if (head) {
      const jaw = ramp(Z,46,41)*ramp(Y,19,25)
      z-=head*jaw*opening*3.1
      ;[x,y]=turn(x,y,0,11,head*(-.4*twist+.04*breath+.04*shake))
      ;[y,z]=turn(y,z,13,51,head*(.14*scream+.055*breath-.092*inhale))
    }
    if (Z>80) {
      const trail=ramp(Z,80,99)
      x+=trail*(3.25*plume+6*weight-19*twist+4*shake)
      y+=trail*(crouched*5-7*hit-3.2*rake+2.1*breath-4*spin+3*billow)
    }
    ;[y,z]=turn(y,z,-12,56,bend*upper*(1-arm*.92))
    ;[x,y]=turn(x,y,0,-10,twist*upper)
    x+=sway*upper
    y+=surge*upper
    z+=heave*upper
    return [x,y+16,max(0,z)]
  }
}
