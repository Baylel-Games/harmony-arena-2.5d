import {O,at,add,sub,mix,rot,tau,clamp,spline,curve,bell,ease,orient} from './math.mjs'
import {leap,touch,descend} from './gait.mjs'
import {stance,join,take,rotatePose,solve} from './skeleton.mjs'
const {cos,sin,PI}=Math

// Every path is authored in fractions of the actual gameplay cast. Toe
// and wrist paths have separate beats from hip rotation and eye line.
// Last two columns on each shin key are pitch and bank, not a scale.
const foot=([goal,yaw,pitch,bank,pole])=>[...goal,yaw,pitch,bank,...pole]
const hand=([goal,pole])=>[...goal,...pole]
function keys(u,initial,knots=[]){
  if(!knots.length)return initial
  const path=[]
  if(knots[0][0]>0)path.push([0,...initial])
  path.push(...knots)
  if(knots.at(-1)[0]<1)path.push([1,...initial])
  if(path.some(v=>v.length!==initial.length+1))throw Error('Pose width: '+path)
  return spline(u,path)
}
export function chart(hero,r,u,{hips,body,look,turn=0,left,right,front,rear}){
  const leg=(i,path)=>{
    const a=keys(u,foot(r.feet[i]),path)
    return [a.slice(0,3),a[3],a[4],a[5],a.slice(6)]
  }
  const arm=(i,path)=>{
    const a=keys(u,hand(r.hands[i]),path)
    return [a.slice(0,3),a.slice(3)]
  }
  return stance(hero,{hips:keys(u,r.hips,hips),body:keys(u,r.body,body),look:keys(u,r.look,look),
    feet:[leg(0,right),leg(1,left)],hands:[arm(0,rear),arm(1,front)],turn})
}

function pushKick(r,u){
  // Front kick, not a pendulum. Move the weight onto the rear instep,
  // lift a folded knee and extend the heel for the 120 ms contact.
  const strike=.12/.32
  return chart('saya',r,u,{
    hips:[[.12,-4.23,-4.56,40.44,.43,.09,-.02],[.265,-5.62,-3.93,43.5,.81,.04,.025],
      [strike,-4.6,-.3,44.16,1.08,-.13,-.11],[.48,-4.82,-.67,43.9,1.02,-.1,-.093],
      [.68,-5.84,-3.53,43.22,.67,.02,.02],[.845,-2.61,-2.02,41.28,.45,.08,.04]],
    body:[[.14,.36,.19,-.08],[.25,.25,.02,-.095],[.41,.03,-.264,-.095],
      [.57,.19,-.195,-.06],[.81,.69,.19,.04]],
    look:[[.13,-.03,-.043,.018],[.37,.02,.075,-.04],[.7,.08,.035,-.06]],
    left:[[.12,8.88,10.06,9.3,.07,.53,.04,.15,1,.13],
      [.236,6.9,11.38,23.91,.08,.79,.05,.22,.93,.52],
      [.304,4.6,22.58,32.24,.14,.21,.23,.13,.61,1],
      [strike,1.43,41.62,36.16,.044,-.72,.23,.15,.25,1],
      [.445,.2,41.14,36.93,-.016,-.68,.24,.14,.25,1],
      [.535,1.43,30.37,36.28,-.056,-.21,.19,.16,.37,1],
      [.675,5.1,10.48,24.76,-.065,.72,.17,.22,1,.61],
      [.81,9.23,9.84,7.44,.05,.4,.037,.14,1,.04],[.875,...foot(r.feet[1])]],
    rear:[[.13,-6.27,11.42,2.38,-.6,-.3,-1],[.39,-5.55,18.86,-1.47,-1,-.4,-.79],
      [.64,-5.46,14.07,1.46,-1,-.1,-1]],
    front:[[.16,11.69,16.91,2.94,.63,-.52,-1],[.429,26.67,-4.19,-11,.61,-1,-.15],
      [.57,22.13,-1.53,-12.7,.56,-1,-.43],[.8,10.14,14.23,-4,.64,-.2,-1]]
  })
}
function roundhouse(r,u){
  // The left foot pivots about the metatarsal. The rear knee travels
  // outside the silhouette, sweeps across the target at 170 ms and
  // folds on the far side before returning behind the lead foot.
  const hit=.17/.41
  const turn=curve(u,[0,0],[.14,.11],[.33,.81],[.48,1],[.58,.91],[.82,.12],[1,0])
  const [sole,yaw]=r.feet[1]
  const angle=yaw-turn*1.86
  const pivot=add(sole,sub(rot([0,5.15,0],yaw),rot([0,5.15,0],angle)))
  const pose=chart('saya',r,u,{
    hips:[[.125,1.39,.17,40.02,.76,.14,.035],[.273,4.68,4.01,43.25,.02,.013,.067],
      [hit,4.34,6.34,44.25,-1.28,-.14,.18],[.50,5.61,6.76,43.92,-1.57,-.16,.13],
      [.67,5.46,5.44,42.57,-.61,-.028,.09],[.86,1.15,.85,40.58,.63,.1,-.044]],
    body:[[.13,.91,.162,.09],[.26,.45,-.05,.17],[hit,-.49,-.388,.39],[.515,-1,-.32,.39],
      [.64,-.49,-.02,.16],[.864,.79,.231,-.028]],
    look:[[.163,.09,-.08,.083],[hit,-.135,.045,.24],[.509,-.36,.1,.24],[.72,-.06,.02,.07]],
    right:[[.105,-10.03,-12.36,5.03,.86,.27,.11,-.66,1,.15],
      [.204,-13.7,-9.6,14.57,.96,.91,.25,-.68,.94,.46],
      [.278,-20,.37,24.52,.68,1.13,.34,-.6,1,.84],
      [.352,-21.05,27.87,43.18,.03,.11,.84,.17,.45,1],
      [hit,-.3,48.91,59.15,-.72,-.36,1.38,.77,.1,.91],
      [.486,17.92,44.42,57.47,-1.17,-.37,1.33,.69,.08,1],
      [.562,21.13,29.28,47.78,-1.31,-.27,.97,.56,.58,1],
      [.678,-10.28,5.68,25.13,.01,.77,.55,-.77,1,.27],
      [.819,-11.03,-10.03,8.86,.72,.59,.19,-.88,1,.17],[.91,...foot(r.feet[0])]],
    rear:[[.14,-4.82,13.55,1.66,-.83,-.4,-.91],[.279,-16.64,4.71,-5.2,-.55,-1,-.74],
      [.423,-28.79,-3.47,-14.13,-.91,-.76,-.48],[.547,-24.64,-6.02,-15.73,-1,-.32,-.44],
      [.73,-7.61,14.22,-1.98,-.84,-.51,-.85]],
    front:[[.144,7.67,23.6,.38,.31,-.37,-.91],[.334,6.27,14.5,2.92,.84,-1,-.68],
      [.473,-1.74,11.64,1.34,.83,-.28,-1],[.64,6.68,12.58,3.54,.56,-.88,-1],
      [.79,14.31,16.28,-4.14,.69,-.38,-1]]
  })
  const footL=pose.limbs[1]
  const target=[pivot[0],pivot[1],sole[2]+2.25*turn]
  const aim=rot([.04,1,0],angle)
  const [knee,ankle]=solve(footL.hip,target,aim,20.55,20.45)
  footL.knee=knee;footL.shoe=orient(ankle,angle,turn*.38)
  return pose
}

function sweep(r,u){
  // Low full turn. The left leg coils under the pelvis, the left hand
  // braces, the outside heel crosses the front arc at exactly 250 ms.
  const hit=.25/.42
  const turn=curve(u,[0,0],[.13,.25],[.265,-.32],[.445,-1.84],[hit,-3.61],[.731,-5.27],[.892,-6.14],[1,-tau])
  const load=bell(u,0,.427,1,.74),reach=bell(u,.19,.505,.906,.66)
  const base=rot([3.18,3.05,4.52],-turn)
  const f=mix(r.feet[1][0],base,load)
  const footYaw=.045-.61*load
  const tip=rot([.44,40.32,6.02],3.61)
  const start=r.feet[0][0]
  const B=mix(start,tip,reach)
  // Rotate through the back arc before extending. Offsetting the folded
  // leg outward avoids crossing the support knee during the chamber.
  B[0]-=13.2*sin(PI*reach)
  const stanceL=[f,footYaw,.14*load,0,[-.11+.38*load,1,.25]]
  const stanceR=[B,.88+2.36*reach,.26*reach,.74*reach,[-.74,.72-1.11*reach,.15+.79*reach]]
  return chart('saya',{...r,feet:[stanceR,stanceL]},u,{
    turn,
    hips:[[.21,1.7,2.3,31.5,.32,.13,.14],[.46,-1.3,-.87,16.1,-.9,.18,.16],
      [hit,-.9,-2.13,14.73,-1.18,.21,.11],[.753,.7,-2.14,17,-.61,.12,.19],
      [.9,-1.38,.4,32.31,.27,.17,.11]],
    body:[[.187,1,.43,.025],[.43,.04,.68,.39],[hit,-.11,.75,.49],[.714,-.38,.68,.31],[.883,.25,.42,.18]],
    look:[[.19,-.39,.06,0],[.4,-.77,.16,.16],[hit,-.74,.12,.24],[.816,-.36,-.05,.06]],
    front:[[.234,15.46,11.32,-12.33,.69,.12,-1],[.465,12.64,8.3,-25.9,.66,-.89,-.64],
      [.69,9.77,7.62,-26.44,.91,-.67,-.5],[.882,15.76,11.22,-11.76,.64,-.56,-.92]],
    rear:[[.26,-18.96,9.45,3.33,-.77,-1,-.25],[.535,-28.17,-8.12,4.75,-.4,-1,-.38],
      [.723,-26.22,-8.77,6.04,-.69,-1,-.33],[.856,-16.52,4.53,6.5,-1,-.43,-.71]]
  })
}

export function fight(key,u,r){
  if(key==='stepjab'||key==='stepcross'){
    const second=key==='stepcross'
    const {pose,wind}=fight(second?'cross':'jab',u,r)
    // Keep moving kicks light on the ground. The supporting leg travels
    // back as the character advances and folds under the airborne hips.
    const push=bell(u,.04,.32,.88,.53)
    const lift=(second?7.1:5.7)*push
    const l=pose.limbs[second?1:0]
    const drift=curve(u,[0,0],[.15,-6],[.51,-16],[.73,-3],[.86,5],[1,0])
    const target=add(l.shoe.p,[0,drift,(second?5.8:3.47)*push])
    const [knee,ankle]=solve(l.hip,target,sub(l.knee,l.hip),20.55,20.45)
    l.knee=knee
    const yaw=Math.atan2(l.shoe.x[1],l.shoe.x[0])
    l.shoe=orient(ankle,yaw,.83*push)
    wind.back+=.37*push
    return {pose:rotatePose(pose,O,0,0,[0,0,lift]),wind,ground:'air'}
  }
  const fn={jab:pushKick,cross:roundhouse,sweep,flip:somersault,dive,glide:hover,drift:glide,miss:missDive,wheel:bicycle,
    dash:scissors,guard:parry,recover:releaseGuard,counter:counterKick,throw:fan,airthrow:airFan}[key]
  if(!fn)throw Error(key)
  const pose=fn(r,u),t=u*tau
  const impulse=bell(u,.05,.36,.95,.6)
  const spin=key==='sweep'
  const wind={back:impulse*.39,side:(spin?1.54:key==='cross'?-.64:.43)*impulse,
    flick:sin(t-.43)*impulse,drop:.51*impulse}
  if(key==='dash'||key==='counter'){
    const a=bell(u,0,.26,1,.58)
    return {pose,wind:{back:1.04*a,side:(key==='counter'?.96:.44)*a,flick:.55*sin(t),drop:.52*a},ground:'air'}
  }
  if(key==='drift'||key==='glide'){
    const sail=key==='drift'?sin(PI*u):.08
    return {pose,wind:{back:.62+.5*sail,side:.28*sin(t-.4),flick:.64*sin(t),drop:.112},ground:'air'}
  }
  if(key==='dive'||key==='miss'){
    const d=key==='miss'?1-ease(u,0,.57):ease(u,0,.64)
    return {pose,wind:{back:.28+.25*d,side:.12*sin(t),flick:.51*sin(t),drop:d*1.41},ground:'air'}
  }
  if(key==='wheel'||key==='flip'){
    const wheel=key==='wheel'
    return {pose,wind:{back:.36,side:.36*sin(t+.14),flick:.34*cos(t),drop:.21*sin(t)},ground:wheel?'plant':'air'}
  }
  return {pose,wind,ground:'plant'}
}

function somersault(r,u){
  const pitch=curve(u,[0,0],[.12,-.16],[.27,-1.03],[.41,-2.14],
    [.535,-3.3],[.682,-4.88],[.874,-6.068],[1,-tau])
  const p=chart('saya',r,u,{
    hips:[[.14,-1.65,-2,40.5,.41,.13,-.04],[.36,0,0,45.1,.035,.01,0],
      [.55,0,0,46,-.13,.09,.04],[.82,-.19,0,41,.03,.17,.13]],
    body:[[.16,.33,-.14,-.02],[.32,.08,-.28,-.064],[.537,.02,.28,.033],[.79,.21,.23,.05]],
    look:[[.22,.14,-.48,.06],[.42,.03,-.19,.07],[.622,-.06,.53,.04],[.79,0,.33,.15]],
    right:[[.17,-6.91,-8.01,6.45,.42,.49,0,-.39,1,.24],
      [.266,-6.6,9.21,6.4,.15,.78,.13,-.33,1,.33],
      [.4,-6.5,20.44,11.47,.07,.89,.23,-.1,.99,.47],
      [.59,-5.56,13.89,29.28,.12,.87,.19,-.15,.85,.66],
      [.81,-6.4,6.73,23.41,.03,.58,.21,-.19,1,.51]],
    left:[[.129,8.73,12.88,14.61,.14,.93,.01,.28,1,.21],
      [.267,7.76,11.36,27.18,.08,1.08,-.08,.24,1,.66],
      [.431,6.52,12.13,32.96,-.09,.79,-.08,.31,1,.76],
      [.604,6.01,13.96,32.36,-.23,.91,-.06,.24,1,.83],
      [.765,6.62,-3.44,14.43,-.11,1.23,.02,.26,1,.4]],
    rear:[[.14,-16.97,4.24,-7.2,-1,-1,-.38],[.32,-23.48,5.48,13.57,-1,-1,-.67],
      [.57,-9.43,13.52,-15.86,-1,-.16,-.51],[.775,-23.97,6.41,-8.7,-1,-.76,-.8]],
    front:[[.13,12.92,16.91,7.26,.71,-1,-1],[.28,24.32,8.16,16.71,1,-1,-.46],
      [.514,10.36,14.33,-11.89,1,-.02,-.48],[.732,23.74,9.11,-7.65,1,-.91,-.81]]
  })
  // Rotate around the moving centre of mass, never around a planted toe.
  const roll=.24*sin(PI*u)*sin(tau*u)
  const spin=rotatePose(p,[0,0,46],pitch,roll,[0,0,4.26*sin(PI*u)])
  return join('saya',spin,leap('saya',r,.27/.85),ease(u,.755,1))
}

function bicycle(r,u){
  // The airborne volley is retimed around the 350 ms gameplay release.
  // Crouch and load first, switch legs in the air, whip the heel through
  // on the strike, finish the somersault and absorb the landing.
  const f=curve(u,[0,0],[.34,1.21],[.465,3.54],[.57,6.22],[.69,9.78],
    [.8,13.4],[.88,16.56],[.956,18.86],[1,20.3])
  const fall=take('saya','aerial',f)
  const brace=chart('saya',r,u,{
    hips:[[.16,-2.8,-3.2,38.17,.71,.12,-.064],[.26,-3.11,-3.79,33.73,.79,.19,-.07]],
    body:[[.17,.78,.24,.14],[.237,.91,.46,.075]],
    look:[[.18,.04,.04,.05]],
    front:[[.233,4.15,21.18,7.82,.74,.36,-1]],
    rear:[[.224,-21.91,-5.41,-9.51,-1,-1,.29]]
  })
  if(u<.36)return join('saya',brace,fall,ease(u,.218,.36))
  if(u<.831)return fall
  const settle=descend('saya',r,clamp((u-.83)/.17))
  return join('saya',fall,settle,ease(u,.831,.944))
}
function hover(r,u){
  const wing=stance('saya',{hips:[-.9,-1.81,43,.27,.11,.08],body:[.27,.28,.02],
    look:[.04,.04,-.04],feet:[[[-7.66,-15.35,12.53],.31,1.13,.33,[-.6,1,.05]],
      [[9.58,2.44,26.26],-.11,.8,-.25,[.27,1,.49]]],
    hands:[[[-29.58,-10.07,6.27],[-1,-1,-.86]],[[29.45,6.61,4.35],[1,-1,-.68]]]})
  const open=join('saya',leap('saya',r,.42),wing,ease(u,0,.68))
  return rotatePose(open,[0,0,43],.067*sin(tau*u),.112*sin(PI*u))
}
function glide(r,u){
  const sail=stance('saya',{hips:[-.27,-5.52,41.73,.32,.34,.02],body:[.46,.65,.14],
    look:[.04,-.075,.087],feet:[[[-8.23,-25.15,9.52],.33,1.16,.32,[-.4,1,.32]],
      [[7.77,-4.57,18.52],-.066,.84,-.23,[.36,1,.25]]],
    hands:[[[-25.93,-19.67,-4.53],[-1,-1,-.45]],[[25.4,-12.53,2.23],[1,-1,-.46]]]})
  if(u<.47)return join('saya',hover(r,1),sail,ease(u,0,.47))
  return join('saya',sail,touch('saya',r),ease(u,.51,1))
}
function dive(r,u){
  const p=chart('saya',r,u,{
    hips:[[.17,-.87,-2.45,41.15,.38,.16,-.02],[.61,-2.7,-3.92,38.59,.77,-.06,-.035],
      [1,-2.25,-3.11,39.29,.94,-.02,-.036]],
    body:[[.21,.17,.37,.11],[.71,.37,-.188,-.153],[1,.45,-.08,-.073]],
    look:[[.21,-.01,.26,.12],[.85,.02,.18,.01],[1,.034,.15,.024]],
    right:[[.21,-9.47,-4.36,24.28,.66,1.03,.22,-.41,1,.34],
      [.73,-8.67,-16.62,21.14,.92,1.06,.53,-.82,.93,.18],
      [1,-9.62,-16.23,16.02,.86,1.09,.44,-.68,1,.09]],
    left:[[.16,7.75,8.31,28.22,.17,.7,.21,.23,1,.55],
      [.41,7.81,21.25,18.68,.15,.29,.01,.14,1,.67],
      [.66,2.19,24.83,6.88,.17,-.41,.31,.05,1,.37],[1,.6,21.36,4.43,.13,-.36,.21,.04,1,.3]],
    rear:[[.273,-19.39,4.25,-8.26,-1,-1,-.32],[.793,-26.68,-11.94,8.58,-1,-1,-.25],
      [1,-24.19,-10.73,6.83,-1,-1,-.7]],
    front:[[.21,13.34,11.51,4.43,.89,-.62,-1],[.66,17.04,-9.52,17.71,1,-1,-.41],
      [1,13.11,-11.39,15.77,1,-1,-.36]]
  })
  return join('saya',leap('saya',r,.43),p,ease(u,0,.25))
}
function missDive(r,u){
  const kneel=stance('saya',{...r,hips:[2.15,6.27,22.94,.28,.15,.01],
    body:[.22,.78,-.31],look:[.08,.19,-.26],feet:[[[-9.28,-19.05,6.95],.75,.77,.13,[-.27,.38,-1]],
      [[7.55,20.37,4.51],.05,0,0,[.28,1,.22]]],
    hands:[[[-14.94,8.64,-23.35],[-1,-1,-.3]],[[25.75,-9.67,1.8],[.66,-1,-.5]]]})
  if(u<.29)return join('saya',dive(r,1),kneel,ease(u,0,.29))
  return join('saya',kneel,stance('saya',r),ease(u,.38,1))
}

function parry(r,u){
  const turn=bell(u,0,.26,1.31,1.01)
  const open=stance('saya',{...r,hips:[-2.27,-3.18,39.58,.29,.145,-.079],body:[.21,.17,-.07],look:[.08,-.034,-.088],
    hands:[[[3.71,13.85,4.54],[-1,-.38,-1]],[[-4.82,17.35,1.18],[1,-.32,-1]]]})
  const close=stance('saya',{...r,hips:[.22,-.16,40.46,.44,.071,-.034],body:[.38,.13,.024],look:[.045,-.061,.014],
    hands:[[[-.56,13.51,2.52],[-1,-.19,-1]],[[2.41,19.87,4.84],[1,-.14,-1]]]})
  const settle=join('saya',open,close,ease(u,.24,.93))
  return join('saya',stance('saya',r),settle,turn)
}
function releaseGuard(r,u){
  const release=stance('saya',{...r,hips:[1.6,1.34,39.7,.42,.13,-.04],body:[.28,.25,.03],
    hands:[[[-16.82,9.73,-5.7],[-.8,-1,-1]],[[16.5,15.75,-1.7],[.87,-1,-.68]]]})
  if(u<.36)return join('saya',parry(r,1),release,ease(u,0,.36))
  return join('saya',release,stance('saya',r),ease(u,.36,1))
}
function counterKick(r,u){
  // A successful deflect releases from the cross guard into a turning
  // kick. This stays below the opponent's chest; no second Q backflip.
  const spin=curve(u,[0,0],[.11,-.16],[.27,-1.16],[.42,-2.62],[.54,-3.54],
    [.67,-4.76],[.84,-5.98],[1,-tau])
  const p=chart('saya',r,u,{
    turn:spin,
    hips:[[.14,-1.18,-.78,37.31,.1,.16,.12],[.36,-.76,1.98,44.38,-.24,.31,.06],
      [.55,-2.55,-4.26,47.02,-.16,.41,.13],[.78,-1.56,1.24,39.57,.14,.15,.06]],
    body:[[.16,-.21,.41,.131],[.418,-.54,.66,.09],[.56,-.63,.628,.25],[.88,.21,.23,.04]],
    look:[[.23,-.81,-.12,.2],[.52,-1.1,.034,.31],[.832,-.34,.067,.11]],
    right:[[.186,-11.7,-8.01,12.5,.4,.51,.28,-.45,1,.29],
      [.32,-15.58,-19.57,25.69,1.14,1.11,.61,-.94,.27,.15],
      [.478,-7.55,-43.1,40.77,2.65,.32,.72,-.74,.01,-1],
      [.581,1.02,-41.71,43.46,2.84,.26,.74,-.79,.02,-1],
      [.759,-11.47,-13.21,17.84,.53,.73,.11,-.68,.78,.51]],
    left:[[.24,8.64,7.15,7.3,-.13,.53,-.01,.57,1,.16],
      [.51,6.53,7.97,16.98,-.25,.84,-.13,.66,1,.21],
      [.782,4.15,10.64,4.67,.02,.08,0,.32,1,.02]],
    rear:[[.15,-7.35,12.28,1.41,-1,-.31,-.85],[.445,-24.83,6.77,3.54,-1,-.38,-.73],
      [.672,-10.65,7.98,2.58,-1,-.14,-.94]],
    front:[[.25,15.51,11.51,1.27,1,-1,-.26],[.55,27.86,7.91,-8.46,1,-.68,-.46],
      [.817,14.65,8.73,-7.78,1,-.43,-1]]
  })
  return join('saya',parry(r,1),p,ease(u,0,.21))
}

function scissors(r,u){
  const p=chart('saya',r,u,{
    hips:[[.188,-1.8,-4.6,35.88,.46,.39,-.06],[.446,.69,-3.54,34.41,.68,.39,.08],
      [.69,-.61,-4.74,33.16,.62,.34,.071],[.84,-1.32,-2.13,38.67,.67,.15,.019]],
    body:[[.204,.05,.74,-.09],[.47,-.28,.93,.079],[.742,.34,.69,.07],[.88,.57,.34,.055]],
    look:[[.12,-.07,-.04,.07],[.48,-.136,-.17,.145],[.73,.02,-.043,.011]],
    right:[[.193,-5.85,-23.25,12.81,.39,1.17,.29,-.6,1,.21],
      [.43,-7.45,-34.06,9.14,.44,1.2,.43,-.28,1,.04],
      [.76,-11.36,-20.71,6.41,.51,.42,.16,-.6,1,.19]],
    left:[[.147,7.16,11.45,11.44,.05,.69,-.06,.54,1,.27],
      [.386,9.32,14.03,20.86,-.22,.91,-.13,.6,1,.21],
      [.592,5.75,28.98,6.45,.02,.21,.04,.49,1,.16],
      [.766,6.76,18.79,4.51,.02,0,0,.45,1,.09]],
    rear:[[.22,-7.54,13.16,.73,-1,-.5,-1],[.48,-13.16,15.43,-7.66,-1,-.37,-1],
      [.67,-14.5,13.67,-12.47,-1,-.33,-1]],
    front:[[.21,14.87,-8.58,-6.95,.87,-1,-.44],[.49,15.37,-23.94,1.73,.5,-1,-.36],
      [.7,22.69,-8.31,-4.84,1,-1,-.35]]
  })
  return p
}

function fan(r,u){
  return chart('saya',r,u,{
    hips:[[.124,-2.33,-3.13,40.03,.87,.09,-.027],[.313,2.63,3.31,41.28,.02,.059,.046],
      [.447,3.4,4.07,42.18,-.08,.12,.064],[.747,.81,1.17,42.81,.33,.06,.021]],
    body:[[.106,1.13,.073,-.044],[.324,-.25,.261,.075],[.45,-.58,.294,.13],[.725,.21,.18,.042]],
    look:[[.13,-.04,-.11,.05],[.382,-.03,-.01,.12],[.67,.036,-.1,.031]],
    rear:[[.137,4.34,8.86,3.8,-1,-.48,-1],[.3125,-.51,26.01,-5.64,-.71,-.25,-1],
      [.462,-16.71,23.44,-6.72,-1,-.19,-1],[.718,-17.35,7.45,-8.11,-1,-.3,-1]],
    front:[[.119,8.16,15.73,-3.94,1,-.83,-1],[.34,23.46,-6.22,-9.6,.43,-1,-.36],
      [.622,15.56,2.39,-10.25,.38,-1,-.48]]
  })
}
function airFan(r,u){
  const pose=fan(r,u)
  const airborne=leap('saya',r,.493)
  const partial=join('saya',pose,airborne,.83)
  pose.limbs.forEach((v,i)=>{
    const l=partial.limbs[i]
    v.knee=add(v.hip,sub(l.knee,l.hip))
    v.shoe={...l.shoe,p:add(v.hip,sub(l.shoe.p,l.hip))}
  })
  const recoil=rotatePose(pose,pose.H.p,-.57*bell(u,.301,.67,1),.05)
  return join('saya',airborne,recoil,bell(u,0,.231,1,.71))
}
