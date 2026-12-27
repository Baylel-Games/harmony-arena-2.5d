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
  idle:2.5, left:.64, right:.64, call:.76, point:.60,
  grasp:.82, swarm:2.2, sink:.24, rise:.26, jump:.78, scream:2.65, hit:.38,
}
// Sweep the foot rearward at court speed during contact. A Hermite return
// matches that velocity at both ends, with the heel folding behind the knee.
function stridePose(mesh, run, u) {
  const phase = tau*u
  const stance = run ? .314 : .542
  const stride = (run ? 108 : 66)/.74
  const cycle = phase - PI*stance
  const load = -cos(cycle + .24)
  const reach = -sin(cycle + .46)
  const drive = .5 - .5*cos(2*phase - (run ? 1.28 : 1.48))
  const rebound = .5 - .5*cos(2*phase - (run ? 1.79 : 1.93))
  const drop = run ? -3.4 + 10.5*drive : -2.6 + 7.6*drive
  const roll = -load*(run ? .17 : .135)
  const twist = reach*(run ? .30 : .224)
  const lean = run ? -.223+.181*rebound : -.14+.125*rebound
  const sway = load*(run ? 5.1 : 5.85)
  const thrust = run ? 6+3.7*sin(phase*2-.08) : 1+2.35*sin(phase*2-.47)
  const limbs = [-1,1].map(s => {
    const a = (u + (s===1 ? .5 : 0))%1
    const q = max(0,(a-stance)/(1-stance))
    const fold = sin(PI*q)**2
    const lead = -s*sin(cycle - .18)
    const catchUp = -s*sin(cycle - .61)
    const toe = a < stance ? (.5*stance - a)*stride
      : stride*(stance*(ramp(q,0,1)-.5) - (1-stance)*q*(1-q)*(1-2*q))
    return {
      toe, lift: fold*(run ? 22 : 11)*(1+.33*sin(tau*q)),
      pitch: -fold*(run ? .88 : .47)*(1+.48*sin(tau*q)),
      knee: (run ? 11 : 7)*fold*(1-.64*sin(tau*q)) + (1-drive)*4,
      swing: (run ? .56 : .37)*lead-.13,
      elbow: (run ? .32 : .18) + (run ? .18 : .105)*lead,
      wrist: (run ? .31 : .19)*catchUp - .13,
      spread: .044 + (run ? .133 : .075)*(1-lead*lead) - .064*lead,
      cross: (run ? .25 : .16)*max(0,catchUp),
    }
  })
  return (X,Y,Z,i=-1) => {
    const s = X<0 ? -1 : 1, ax=abs(X), limb=limbs[+(s>0)]
    const label = i<0 ? +(ax>25) : mesh.labels[i]
    const arm = Z<=55 && label>=0 ? label : ramp(ax,12,25)*ramp(Z,73,55)
    const head = ramp(Y,4,19)*ramp(Z,69,50)*(1-arm)
    const leg = (1-arm)*(1-head)*ramp(ax,4,16)*ramp(Z,44,17)
    const sole = leg*ramp(Z,26,9)
    const hip = (1-arm)*(1-head)*ramp(Z,9,29)
    const rib = max(arm,head,ramp(Z,25,61))
    const body = max(arm,head,hip)
    let x=X,y=Y,z=Z

    if (leg) {
      const knee = leg*ramp(Z,8,21)*ramp(Z,40,20)
      ;[y,z]=turn(y,z,-18,5,sole*limb.pitch)
      x-=s*((run ? 10 : 6)*sole + 2*knee)
      y+=limb.toe*(sole+.48*(leg-sole)) + knee*limb.knee
      z+=limb.lift*(sole+.58*(leg-sole)) - (1-drive)*knee*3
    }
    if (arm) {
      const fingers=arm*ramp(Z,31,16)
      ;[y,z]=turn(y,z,-1,26,limb.wrist*fingers)
      ;[y,z]=turn(y,z,-6,48,limb.elbow*arm*ramp(Z,57,38))
      ;[x,z]=turn(x,z,18*s,63,s*limb.spread*arm)
      ;[y,z]=turn(y,z,-4,63,limb.swing*arm)
      ;[x,y]=turn(x,y,20*s,-3,s*limb.cross*arm)
      // The wrist clears the paving as the loaded shoulder dips.
      z+=arm*ramp(Z,58,18)*((run ? 1.7 : 1.4) + 2.8*max(0,s*load))
    }

    // Oppose the pelvis and rib cage. Carry the hands with the shoulder
    // sockets, but let gravity keep the long forearms hanging below them.
    const pelvis = -.16*reach*hip*(1-rib)
    ;[x,y]=turn(x,y,0,-15,pelvis)
    ;[y,z]=turn(y,z,-15,38,lean*rib*(1-.72*arm))
    ;[x,z]=turn(x,z,0,40,roll*rib*(1-.54*arm))
    ;[x,y]=turn(x,y,0,-9,twist*rib*(1-.54*arm))
    x+=sway*body
    y+=thrust*rib
    z+=drop*body*(.59+.41*rib)
    // Keep the skull looking forward as the shoulders roll. A delayed
    // recovery puts the loose crest a fraction of a step behind the spine.
    if (head) {
      ;[x,y]=turn(x,y,sway,2,-.68*twist*head)
      z+=head*(-lean*26 - 1.9*sin(2*phase-1.6))
    }
    if (Z>77) {
      const plume=ramp(Z,77,99)
      x+=plume*(7.5*cos(cycle-.8)-4.2*sin(cycle-.45))
      y+=plume*((run ? -13 : -6)+4.3*sin(2*phase-1.7))
      z-=plume*(run ? 5.4 : 2.7)*(1-rebound)
    }
    return [x,y+16,max(0,z)]
  }
}

// Bake short transitions at each of twelve points in the stride. Blending
// before voxelisation keeps a single opaque surface and matching sockets.
export function settle(pose, mesh, clip, frame) {
  const phase = Math.floor(frame/3)/12
  const amount = (frame%3 + 1)/4
  const idle = pose(mesh, 'idle', 0)
  const moving = pose(mesh, clip, phase)
  const pass = 4*amount*(1-amount)
  return (x,y,z,i) => {
    const rest = idle(x,y,z,i)
    const step = moving(x,y,z,i)
    const p = rest.map((v,k)=>v+(step[k]-v)*amount)
    // Flex the knees as the stance opens or closes.
    p[2] = max(0,p[2] - 3.8*pass*ramp(z,8,42))
    return p
  }
}

export function master(mesh, clip, u) {
  if (clip === 'run' || clip === 'walk') return stridePose(mesh, clip === 'run', u)
  if (!Object.hasOwn(seconds, clip)) throw Error('Unknown ghoul action: '+clip)
  const t = u*seconds[clip], phase = u*tau
  const p = (a,b,c,d) => ramp(t,a,b)*(1-ramp(t,c,d))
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
  const shake = scream * sin((t-.6)*tau*4.85)
  const crouched = .54*wind + .74*inhale + .5*gasp + .81*slam + shadow + crouch + .46*recoil + .34*beckon
  const bend = .77*scream + .23*hammer + .14*spin - .12*crouched + .18*hit + .025*shake
  const sway = side*(4.4*wind-5.8*follow) + 1.15*breath + 3.2*hit - 3*point
  const twist = side*(-.33*wind + .328*follow + .078*rake) + .19*hit - .151*point
    + .087*call + .036*breath + .03*shake
  const heave = 1.48*breath + 6.7*scream + .7*shake - 8*crouched + 4*hammer
    + 2.4*spin + 1.36*billow
  const surge = 6.8*rake + 5.2*slam - 3*wind - 6.7*hit + 1.1*breath
  const opening = .16*breath+.6*rake+.65*slam+.5*hit+scream+.07*shake+.65*spin
  const plume = idle ? sin(phase) : 0
  // The pelvis leads a cast. The spine follows through, then the wrists
  // and crest settle last. The marked contacts use the gameplay clock.
  const drive = side ? p(.115,.258,.33,.484) : 0
  const drag = side ? p(.319,.446,.476,.613) : 0
  const pull = clip==='call' ? p(.098,.319,.337,.511) : 0
  const jab = clip==='point' ? p(.092,.255,.278,.444) : 0
  const lock = clip==='point' ? p(.285,.352,.39,.538) : 0
  const crack = clip==='grasp' ? p(.371,.449,.459,.586) : 0
  const dive = clip==='sink' ? p(0,.09,.121,.24) : 0
  const breakOut = clip==='rise' ? p(0,.136,.152,.26) : 0
  const launch = clip==='jump' ? p(.042,.131,.17,.291) : 0
  const land = clip==='jump' ? p(.585,.693,.708,.78)
    : clip==='swarm' ? p(1.86,2.053,2.07,2.2) : 0
  const tuck = clip==='jump' ? p(.17,.359,.41,.623) : 0
  const orbit = spin*cos(phase*2-.42)
  // Four pulses while yelling. The rib cage opens on each pulse but
  // the shoulders alternate at half the frequency to avoid a rigid shake.
  const beat = (t-.6)*tau/.4125
  const bark = scream*cos(beat)
  const swayCry = scream*sin(.5*beat+.54)
  const load = side*(.8*wind-.84*drive-.39*drag)+.83*call-.99*beckon
    -.85*jab+.28*lock+.33*hammer-.28*slam+.5*jump-.75*tuck
    +.58*orbit+.67*dive-.6*breakOut+.46*swayCry+.83*hit-.5*recoil
  const bendKnee = crouched+.41*drive+.33*drag+.5*pull+.39*jab+.25*lock
    +.24*crack+.34*dive+.51*land+.22*hit+.21*scream-.16*bark
  const hipTurn = side*(-.13*wind+.206*drive-.068*drag)+.16*pull-.15*jab
    +.08*slam-.13*orbit+.14*tuck-.16*shadow+.13*swayCry-.13*hit
  const bank = side*(.149*wind-.094*drive+.13*drag)-.155*pull+.101*beckon
    +.183*jab-.065*hammer+.078*crack-.152*orbit+.191*tuck-.11*launch
    +.15*shadow-.21*breakOut+.117*swayCry-.2*hit+.09*recoil
  const pitch = .083*wind-.084*drive-.12*drag-.16*pull+.146*beckon
    -.135*jab+.067*lock-.167*crack+.093*gather-.096*dive+.245*breakOut
    -.175*tuck+.16*launch-.128*land+.087*billow+.069*bark-.1*recoil
  const followHead = -.12*wind+.096*drive-.144*drag+.25*beckon-.24*pull
    +.176*jab-.24*crack+.154*gather+.120*orbit-.105*tuck+.083*bark
    -.16*shadow+.18*breakOut+.156*hit-.125*recoil
  const shoulder = 2.4*drive-2.7*drag+4.4*beckon-3.1*pull-2.4*jab
    +3.8*gather+5.4*breakOut+5.1*launch-3.9*land-3.4*tuck+2.6*bark-2.2*recoil
  const arms = [], feet = []
  for (const s of [-1,1]) {
    const active = s===side, slash = active?rake:0, prep = active?wind:0
    const stretch = active?grow:0, off = side&&!active?rake:0, order = s===-1?point:0
    feet.push({
      y:(s===1?10:-12)*jump + (s===1?-15:-8)*spin + 7*s*orbit - 6*tuck,
      z:(s===1?9:18)*jump+(s===1?17:10)*spin+4.3*s*billow+5*tuck,
      pitch:-.35*jump-.54*spin-.31*tuck+.24*s*orbit,
      heel: max(0,-s*load)*.24,
      flex: bendKnee+.34*max(0,s*load),
    })
    const lag = -.285*prep+.16*slash-.4*drag*(active?1:.32)-.25*pull+.22*beckon
      -.234*order+.272*lock-.21*hammer+.19*gather+.29*billow*s+.25*tuck
      -.32*launch+.13*land-.23*dive+.21*breakOut+.138*bark+.21*recoil
    arms.push({
      grow:stretch,
      wrist: .14*slash + .31*beckon + .156*order + .19*hammer - .156*spin + .045*breath + lag,
      elbow: .192*slash + .34*prep + .31*order + .41*hammer + .52*beckon + .105*jump + .17*scream
        + .18*drag + .22*tuck + .2*shadow + .135*billow + .107*swayCry*s,
      spread: .37*prep + .21*off + .433*hammer + .26*scream + .11*inhale + .15*shadow
        + .149*drag + .134*jab + .19*land + .184*breakOut + .09*bark + .07*s*call
        + .027*breath*s + .87*spin + .13*s*billow + .28*jump + .13*hit + .16*call + .066*gather,
      swing: 1.062*slash - .485*prep - .305*off + .19*scream + .93*hammer
        + 1.25*order + .62*call - .265*beckon + .23*slam + .29*gather + .14*shadow
        + .33*spin + jump*(.36+s*.32) + .32*hit + .05*breath*s
        + .24*pull*s - .39*jab*(s===1?1:0) + .18*orbit*s -.27*launch + .26*land
        - .29*dive + .48*breakOut + .133*bark - .18*swayCry*s + .24*recoil,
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
      const knee = leg*ramp(Z,7,21)*ramp(Z,40,20)
      const sole = leg*ramp(Z,26,9)
      if (foot.heel) [y,z]=turn(y,z,-8,0,-sole*foot.heel)
      ;[y,z]=turn(y,z,-19,5,leg*foot.pitch)
      y+=leg*foot.y+knee*(6.8*foot.flex+9*tuck+6*spin)
      z+=leg*foot.z-knee*2.9*foot.flex
      x+=knee*(2.9*load+1.6*s*bendKnee)
      x-=s*leg*(jump*7+spin*9)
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
      const clearance=3*drag+3*land+3*pull+1.8*jab+2.6*recoil+1.93*wind
      z+=arm*(16*hand.grow*ramp(Z,59,25)+5*crouched+2.05+1.69*slam+clearance)
    }
    if (head) {
      const jaw = ramp(Z,46,41)*ramp(Y,19,25)
      z-=head*jaw*opening*3.1
      ;[x,y]=turn(x,y,0,11,head*(-.4*twist+.04*breath+.04*shake))
      ;[y,z]=turn(y,z,13,51,head*(.14*scream+.055*breath-.092*inhale+followHead))
    }
    if (Z>80) {
      const trail=ramp(Z,80,99)
      x+=trail*(3.25*plume-19*twist+4*shake)
      y+=trail*(crouched*5-7*hit-3.2*rake+2.1*breath-4*spin+3*billow)
      x+=trail*(-7*bank+6*side*drag+6*orbit-4*swayCry)
      y+=trail*(5*drag-7*launch+5*land-6*breakOut+3*bark)
    }
    const hip = (1-arm)*(1-head)*ramp(Z,8,31)*(1-ramp(Z,40,66))
    if (hipTurn) [x,y]=turn(x,y,0,-17,hipTurn*hip)
    x+=5.8*load*hip
    y+=hip*(3.1*drive-3*bendKnee+4.7*jab+2.3*pull-4*hit+4*orbit)
    z+=hip*(-5.2*bendKnee+2.3*launch+2.4*hammer+1.4*bark)
    if (pitch) [y,z]=turn(y,z,-11,42,pitch*upper*(1-.82*arm))
    if (bank) [x,z]=turn(x,z,0,43,bank*upper*(1-.65*arm))
    ;[y,z]=turn(y,z,-12,56,bend*upper*(1-arm*.92))
    ;[x,y]=turn(x,y,0,-10,twist*upper)
    x+=sway*upper
    y+=(surge+7.5*jab+6*pull-4*beckon+2.1*bark)*upper
    z+=(heave+shoulder)*upper
    return [x,y+16,max(0,z)]
  }
}
