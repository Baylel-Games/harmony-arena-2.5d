// The wand is in her right hand (-X). +Y is forward, +Z is up.
// All coordinates are in arena units, including the sockets written to tracks.json.
const {sin,cos,PI,hypot,sqrt,min,max}=Math
const TAU=PI*2
export const add=(p,q)=>p.map((x,i)=>x+q[i])
export const sub=(p,q)=>p.map((x,i)=>x-q[i])
export const mul=(p,s)=>p.map(x=>x*s)
export const mix=(p,q,t)=>add(p,mul(sub(q,p),t))
export const unit=p=>mul(p,1/(hypot(...p)||1))
export const cross=([x,y,z],[a,b,c])=>[y*c-z*b,z*a-x*c,x*b-y*a]
export const turn=([x,y,z],a)=>[x*cos(a)-y*sin(a),x*sin(a)+y*cos(a),z]
export const pitch=([x,y,z],a)=>[x,y*cos(a)-z*sin(a),y*sin(a)+z*cos(a)]
const clamp=t=>max(0,min(1,t))
const ease=t=>clamp(t)**2*(3-2*clamp(t))

// Two-link IK. The pole gives the bend plane, even near full extension.
function joint(a,b,pole,r,s){
  const dir=unit(sub(b,a)), d=min(hypot(...sub(b,a)),r+s-.03)
  const along=(r*r+d*d-s*s)/(2*d)
  const open=unit(cross(cross(dir,pole),dir))
  return add(a,add(mul(dir,along),mul(open,sqrt(max(0,r*r-along*along)))))
}
function curve(keys,t){
  // Non-uniform cubic Hermite interpolation, stationary ends.
  let i=1
  while(i<keys.length-1 && keys[i][0]<t)i++
  const a=keys[i-1], b=keys[i], c=keys[max(0,i-2)], d=keys[min(keys.length-1,i+1)]
  const span=b[0]-a[0], u=clamp((t-a[0])/span)
  return a.slice(1).map((v,j)=>{
    const m0=i===1?0:(b[j+1]-c[j+1])*span/(b[0]-c[0])
    const m1=i===keys.length-1?0:(d[j+1]-a[j+1])*span/(d[0]-a[0])
    return v+(b[j+1]-v)*ease(u)+u*(1-u)*((1-u)*m0-u*m1)
  })
}

// One continuous phrase. The shared keys are the end AND the beginning
// of adjacent strokes. Only a stopped combo needs to recover to guard.
// [twist, lean, drop, right hand XYZ relative to chest, wand yaw and
//  elevation, free hand XYZ, lifted knee, ribbon drift]
const guard=[.45,.015,0, -27,-5,1, 1.62,.73, 19,12,-16, 0,0]
const across=[-1.06,.17,-4, 12,21,-5, -1.31,-.17, 24,-11,-8, 0,12]
const overhead=[.2,-.15,2, -9,7,23, .34,1.38, 24,13,-9, .98,-6]
const low=[-.66,.48,-9, 5,17,-22, -.59,-1.03, 26,-6,-7, 0,7]
export const beats=[
  {id:'wind-forehand',ticks:48,fire:21,frames:17,keys:[
    [0,...guard],
    [.16,.94,-.08,1, -27,-10,6, 1.98,.34, 16,22,-6, .18,-6],
    [.30,.44,.06,-2, -27,12,1, 1.10,.08, 23,17,-6, .1,-9],
    [21/48,-.55,.19,-5, -2,32,-4, .035,-.08, 28,-2,-7, 0,1],
    [.62,-1.03,.21,-6, 14,22,-8, -1.03,-.20, 25,-11,-6, 0,13],
    [.8,-1.2,.17,-4, 15,15,-6, -1.60,-.22, 23,-14,-7, 0,17],
    [1,...across]
  ]},
  {id:'wind-backhand',ticks:48,fire:21,frames:17,keys:[
    [0,...across],
    [.17,-1.17,.21,-6, 14,18,-10, -1.54,-.36, 23,-13,-7, 0,15],
    [.30,-.92,.21,-5, 10,26,-7, -.86,-.20, 25,-9,-8, 0,10],
    [21/48,-.36,.14,-2, -2,31,-2, .01,0, 27,5,-7, .15,-3],
    [.62,.53,.04,1, -28,13,5, 1.25,.20, 21,18,-7, .54,-16],
    [.77,.8,-.09,2, -28,-3,13, 1.63,.67, 18,21,-8, .83,-18],
    [1,...overhead]
  ]},
  {id:'wind-downstroke',ticks:54,fire:27,frames:19,keys:[
    [0,...overhead],
    [.20,.26,-.22,3, -7,3,24, .09,1.92, 24,14,-7, 1,-8],
    [.36,-.01,-.07,2, -7,22,16, .03,1.02, 27,12,-6, .72,-4],
    [.50,-.45,.17,-3, -3,31,0, -.015,0, 28,3,-7, .18,2],
    [.68,-.61,.48,-9, 1,20,-21, -.13,-1.03, 25,-6,-7, 0,10],
    [.82,-.72,.53,-10, 3,12,-23, -.42,-1.35, 24,-8,-6, 0,11],
    [1,...low]
  ]},
  {id:'wind-upswing',ticks:54,fire:27,frames:19,keys:[
    [0,...low],
    [.17,-.94,.49,-10, 11,14,-20, -1.05,-.87, 24,-9,-7, 0,11],
    [.34,-.97,.36,-8, 12,23,-17, -.71,-.59, 27,-7,-7, 0,13],
    [.50,-.46,.13,-3, -2,32,-4, .04,.02, 28,1,-6, .2,0],
    [.68,.3,-.06,2, -23,14,12, 1.10,.74, 23,16,-6, .81,-14],
    [.81,.7,-.15,3, -22,2,20, 1.65,1.01, 18,21,-6, 1,-17],
    [1,...guard]
  ]}
]

// A single click settles the extended arm. Held attacks bypass these returns.
export const returns=beats.slice(0,-1).map(b=>({
  id:b.id+'-rest',frames:8,keys:[[0,...b.keys.at(-1).slice(1)],
    [.52,-.1,.11,-2, -11,21,-3, .24,.3, 25,9,-7, 0,2],[1,...guard]]
}))
// The RMB draw can follow any of the four LMB poses. She sinks onto
// the front foot, crosses her wand low and holds the coil.
const coiled=[-1.26,.26,-7, 14,15,-10, -1.66,-.35, 23,-14,-7, 0,17]
export const crescent=[
  ...[guard,across,overhead,low].map((start,i)=>({
    id:['wind-draw','wind-draw-cross','wind-draw-high','wind-draw-low'][i],
    frames:8, keys:[
      [0,...start],
      [.5,...[
        [-.44,.16,-3, -3,30,-1, -.12,-.08, 27,2,-7, .18,5],
        [-1.13,.2,-6, 13,19,-8, -1.52,-.3, 24,-13,-7, 0,15],
        [-.52,.10,-2, 4,26,7, -.64,.37, 27,1,-6, .47,5],
        [-1,.42,-9, 12,22,-17, -1.3,-.61, 24,-10,-7, 0,12]
      ][i]],
      [1,...coiled]
    ]
  })),
  {id:'wind-gather',frames:13,keys:[
    [0,...coiled],
    [.28,-1.3,.24,-6, 14,15,-9, -1.72,-.25, 22,-15,-6, 0,22],
    [.58,-1.27,.28,-8, 14,13,-12, -1.73,-.46, 23,-13,-8, 0,14],
    [.83,-1.23,.28,-8, 14,14,-11, -1.63,-.43, 24,-13,-7, 0,20],
    [1,...coiled]
  ]},
  {id:'wind-cleave',frames:19,ticks:54,fire:15,keys:[
    [0,...coiled],
    [.11,-1.21,.29,-9, 15,17,-12, -1.56,-.3, 22,-14,-6, 0,20],
    [.19,-.98,.25,-8, 11,25,-8, -.91,-.17, 25,-10,-6, 0,14],
    [15/54,-.5,.24,-6, -1,32,-5, -.01,-.09, 27,-3,-7, .08,9],
    [.39,.36,.06,-2, -26,17,-1, 1.13,.04, 21,17,-9, .42,-14],
    [.52,1.04,-.1,2, -24,-12,9, 2.0,.32, 14,25,-6, .92,-26],
    [.66,1.22,-.13,3, -20,-17,15, 2.43,.79, 11,25,-5, 1,-23],
    [.83,.71,-.06,1, -26,-6,11, 1.91,1.06, 18,21,-7, .51,-11],
    [1,...guard]
  ]}
]
// Sweep the wand from low to high, rise onto the supporting foot and
// describe an arc over the crown. The open left arm counterbalances it.
export const sphere={id:'wind-orbit',frames:28,ticks:144,keys:[
  [0,...guard],
  [.075,.12,.19,-5, -21,14,-11, .77,-.48, 23,12,-12, 0,-4],
  [.16,-.64,.16,-6, 3,26,-1, -.67,.11, 23,-12,-7, .12,9],
  [.26,-.85,-.01,-1, 7,17,13, -1.33,.62, 21,-17,-4, .54,14],
  [.38,-.32,-.10,1, -5,12,21, -.37,.86, 27,-6,-2, .89,4],
  [.50,.32,-.16,2, -16,5,20, .86,.8, 28,9,-1, 1,-10],
  [.65,.76,-.10,1, -22,-8,16, 1.69,.58, 18,24,-4, .95,-18],
  [.78,.89,.04,-1, -24,-14,9, 2.11,.4, 11,26,0, .64,-13],
  [.90,.62,.11,-4, -28,-9,-3, 1.93,.25, 17,22,-7, .12,-5],
  [1,...guard]
]}
// A travelling pirouette. Plié, open to second, draw the lifted toe
// to the supporting knee, then open out on the landing. The game turns
// the whole stack around the supporting foot at the 120 Hz physics rate.
export const pirouette={id:'wind-pirouette',frames:15,ticks:42,keys:[
  [0,...guard],
  [.10,-.46,.23,-7, -28,14,-10, 1.04,-.21, 21,-13,-4, .05,4],
  [.23,-.28,.06,1, -32,6,2, 1.38,.04, 29,-7,0, .68,15],
  [.37,.22,-.055,4, -19,11,17, 1.52,.49, 22,14,5, 1,23],
  [.53,.33,-.075,4, -8,7,22, 1.64,.81, 6,17,14, 1,21],
  [.68,.18,-.035,4, -16,8,19, 1.71,.58, 16,15,8, 1,17],
  [.8,-.18,.045,1, -30,7,5, 1.36,.07, 30,-4,1, .72,14],
  [.92,.19,.19,-5, -30,2,-6, 1.36,-.14, 23,9,-12, .11,8],
  [1,...guard]
]}
// Scoop the wind off the floor, snap the tip through the centre line,
// then follow the rising air with the wand and an open left arm.
export const updraft={id:'wind-updraft',frames:17,ticks:48,fire:18,keys:[
  [0,...guard],
  [.125,.51,.25,-6, -28,6,-13, 1.32,-.50, 16,19,-5, 0,-9],
  [.25,.06,.43,-10, -17,17,-22, .54,-.99, 26,5,1, 0,-14],
  [18/48,-.42,.18,-4, -2,31,-5, .02,-.18, 27,-5,-4, .09,2],
  [.50,-.53,-.05,2, 1,21,15, -.03,.86, 24,-14,-8, .62,13],
  [.625,-.10,-.16,4, -6,6,24, .59,1.43, 29,1,-5, 1,17],
  [.79,.36,-.09,2, -21,1,15, 1.24,1.27, 22,12,-8, .69,5],
  [.92,.56,.03,-2, -27,-7,3, 1.72,.85, 17,14,-14, .1,-5],
  [1,...guard]
]}
// Grand jeté. Lower into plié, reach into a split and gather the feet
// under the torso before absorbing the landing with bent knees.
export const jete={id:'wind-jete',frames:25,ticks:96,keys:[
  [0,...guard],
  [.07,-.36,.28,-7, -19,-7,-17, 1.42,-.27, 19,8,-15, 0,4],
  [.19,-.31,.13,-1, -23,12,4, 1.22,.39, 21,-14,-1, .32,15],
  [.34,-.46,.05,1, -16,16,15, .72,.68, 17,-18,4, .94,22],
  [.47,-.50,.03,1, -13,17,16, .48,.85, 16,-19,5, 1,25],
  [.61,-.44,.04,1, -16,16,14, .68,.79, 20,-17,3, 1,22],
  [.77,-.25,.16,-1, -26,7,3, 1.45,.17, 28,-7,-1, .68,13],
  [.91,.14,.23,-3, -23,15,-8, 1.07,-.39, 21,9,-13, .1,8],
  [1,.36,.31,-9, -16,19,-13, .54,-.51, 25,1,-10, 0,2]
]}
// Brace the wand with the second hand, then lean into the pressure.
// The last twelve frame intervals loop with the sleeves and ribbons in motion.
const brace=[-.04,.26,-6, -1.5,17,-2, -.032,-.08, 1.2,18,-3, 0,8]
export const tempest={id:'wind-tempest',frames:25,keys:[
  [0,...guard],
  [.16,.54,-.1,-3, -14,8,8, .68,1.14, 6,17,2, 0,-4],
  [.31,.27,.06,-9, -4,11,5, -.08,.48, 0,12,4, 0,-8],
  [.44,-.08,.31,-5, -1,19,-1, -.03,-.07, 1,19,-1, 0,12],
  [.5,...brace],
  [.625,-.04,.29,-7, -1.5,16,-1, -.032,-.06, 1,17,-2, 0,13],
  [.75,-.04,.25,-6, -1.5,17,-2, -.032,-.095, 1.2,18,-3, 0,7],
  [.875,-.04,.28,-7, -1.5,16,-1, -.032,-.06, 1,17,-2, 0,4],
  [1,...brace]
]}
const clips=[...beats,...returns,...crescent,sphere,pirouette,updraft,jete,tempest]
export function pose(id,u){
  const beat=clips.find(b=>b.id===id),run=id==='wind-run',walk=id==='wind-walk'
  const moving=walk||run, t=TAU*u, breath=beat?0:sin(t)
  const fall=id==='wind-knock'?ease(u/.52):id==='wind-getup'?1-ease(u):0
  const [twist,lean,dip,rx,ry,rz,az,el,lx,ly,lz,knee,drift]=beat?curve(beat.keys,u):guard
  const lift=clamp(knee), sway=moving?cos(t):0
  const leaping=beat===jete
  const spin=beat===pirouette?lift:0
  const leanF=(run?.23:walk?.105:lean)
  const waist=moving?.21*sway:twist*.48
  const yaw=moving?-.29*sway:twist
  const bounce=moving? (run?-2.1-2.7*cos(2*t-1.42):-1.65-1.5*cos(2*t-.54)) : .6*breath
  const hip=[-3.8*lift+7.6*spin+(moving?1.12*sin(t+.4):0),beat?-dip*.46:0,40+bounce+dip]
  const trunk=(x,y,z)=>add(hip,turn(pitch([x,y,z],-leanF),yaw))
  const neck=trunk(0,1,28)
  // Spot the landing. The eyes stay behind the shoulders and then
  // whip around ahead of them as the arms come in.
  const headYaw=moving?yaw*.26:twist*.25+.12*(1-Math.min(1,Math.abs(drift)/8))
    +spin*1.1*(2*ease((u-.39)/.18)-1)
  const head=(x,y,z)=>add(neck,turn(pitch([x,y,z],.16+.028*breath),headYaw))
  const belt=(x,y,z)=>add(hip,turn([x,y,z],waist))
  const chest=trunk(0,0,22)
  const limbs=[]
  for(const s of [-1,1]){
    const R=s===-1
    const root=belt(5*s,0,0)
    let ankle=[s*7.2,-s*9,4], flex=0,rot=-s*.42
    if(moving){
      const q=(u+(R?0:.5))%1,stance=run?.34:.56
      const v=clamp((q-stance)/(1-stance)),h=sin(PI*v)
      const reach=run?16.65:15.4
      flex=-(run?1.12:.65)*h*(1+.28*sin(TAU*v))
      const forward=q<=stance?reach*(1-2*q/stance):reach*(2*ease(v)-1)-(run?5.9:2.9)*sin(TAU*v)
      ankle=[s*(run?4.5:5.2),forward,4+max((run?15.8:7.4)*h*(1+.29*sin(TAU*v)),-7.8*sin(flex))]
      rot=-s*.13
    }else if(leaping){
      // Extend along the local direction of travel, with pointed toes.
      ankle=mix(ankle,add(root,[s*2,-s*37,R?-6:-8]),lift)
      flex=-(R?.31:.22)*lift
      rot+=lift*(R?-.22:-2.46)
    }else if(beat===pirouette){
      ankle=mix(ankle,R?[.8,-5.1,9.05]:[2,2,30],spin)
      flex=-(R?.88:1.27)*spin
      rot-=spin*(R?.16:.41)
    }else if(beat===tempest){
      ankle=mix(ankle,[s*10,-s*15,4],ease(u*3))
    }else if(beat){
      if(!R){
        ankle=mix(ankle,[-1.8,4,24],lift)
        flex=-1.17*lift
        rot-=.13*lift
      }else{
        ankle=mix(ankle,[-4.4,4.4,6.5],lift)
        flex=-.33*lift
      }
    }
    const toe=add(ankle,turn(pitch([0,7,-1],flex),rot))
    const mid=joint(root,ankle,[s*(moving?.12:.64)+(!R?spin*1.7:0),1,0],19.6,19)
    const shoulder=trunk(s*10.2,0,22.6)
    let hand=add(chest,R?[rx,ry,rz]:[lx,ly,lz])
    if(moving){
      const swing=-s*sway
      hand=add(chest,R?[-17,(run?19:11)*swing+3,-14+5*swing]:[17,(run?17:10)*swing+4,-16+4*swing])
    }else if(!beat){
      hand=add(hand,[s*.7*breath,.6*breath,(R?1.5:-1.8)*breath])
    }
    // Keep a soft bend in the free elbow through the follow-through.
    const d=sub(hand,shoulder), reach=R?23.4:22.7
    if(hypot(...d)>reach)hand=add(shoulder,mul(unit(d),reach))
    const elbow=joint(shoulder,hand,R?[-.76,-.62,-.94]:[.28,-.97,-1.48],12.15,11.6)
    limbs.push({s,root,mid,ankle,flex,rot,toe,shoulder,elbow,hand})
  }
  const wand=turn(pitch([0,1,0],moving?-.3+.4*sway:el+.07*breath),moving?.72+.28*sway:az)
  const tip=add(limbs[0].hand,mul(wand,28))
  const ribbon=drift+(moving?3.4:2.7)*sin((beat===tempest?2*t:t)+.24)
  const flutter=moving||leaping||beat===tempest?sin(2*t):breath
  const place=p=>fall?add([0,0,12*fall],pitch(p,PI*.5*fall)):p
  const marks=[...limbs.map(l=>l.hand),...limbs.map(l=>l.toe),head(0,0,7),hip,tip].map(place)
  return {limbs,trunk,head,hip,belt,wand,tip,marks,place,ribbon,flutter,
    speed:beat===tempest?1.22*ease(u*2):leaping?1.13:run?1:walk?.48:0,fall,twist,spin}
}
