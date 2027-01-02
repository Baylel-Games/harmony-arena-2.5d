// The effects pass receives unzoomed court coordinates. World-space engraving
// stays glued to the paving while light from raised sockets follows the camera.
const gh_mint = vec3<f32>(71.,222.,204.);
const gh_ice = vec3<f32>(185.,252.,248.);
const gh_iris = vec3<f32>(123.,84.,232.);
const gh_ink = vec3<f32>(5.,6.,22.);

fn gh_stroke(d:f32, w:f32)->f32 {
  return 1.-smoothstep(w*.47,w+.46,abs(d));
}
fn gh_soft(d:f32, radius:f32)->f32 {
  let a = max(0.,1.-abs(d)/radius);
  return a*a;
}
fn gh_relative(p:vec2<f32>, src:vec3<f32>)->vec2<f32> {
  let d=src.xy-g.cam.xy;
  let elev=src.z*sqrt(max(0.,1.-g.view.z*g.view.z));
  let offset=vec2<f32>(dot(d,vec2<f32>(g.cam.z,-g.cam.w)),dot(d,g.cam.wz)*g.view.z-elev);
  return (p-g.view.xy*.5)/max(g.view.w,.001)-g.shake.xy-offset;
}

// A narrow outer cut, a broken inner fillet, paired fangs and suspended lozenges.
// The outermost line always denotes the actual edge even during a pulse.
fn gh_seal(d:vec2<f32>, radius:f32, teeth:f32, turn:f32)->vec3<f32> {
  let r=length(d);
  let edge=radius-r;
  if (edge < -14. || edge > 51.) {return vec3<f32>(0.);}
  let a=atan2(d.y,d.x+.0001)/6.2831853;
  let x=abs(fract(a*teeth+turn+.5)-.5);
  let w=min(1.,radius/114.);
  let b=edge/max(.61,w);
  let lobe=gh_stroke(x*74.+abs(b-10.)-7.,1.4);
  let notch=gh_stroke(x*74.+abs(b-10.),1.8);
  let fang=gh_stroke((.5-x)*69.-abs(b-11.)*.67-1.,1.28)*
      smoothstep(2.,6.,b)*(1.-smoothstep(20.,26.,b));
  let lines=gh_stroke(edge,.91)+gh_stroke(b-11.,1.)*smoothstep(.1,.14,x)*(1.-smoothstep(.34,.38,x));
  let inset=gh_stroke(b-17.,.9)*smoothstep(.19,.28,x)*(1.-smoothstep(.41,.44,x));
  let penumbra=gh_soft(abs(edge),14.)+.22*gh_soft(abs(edge-13.),21.);
  return gh_iris*(.38*penumbra+.46*inset)+gh_mint*(.58*lines+.82*fang)+gh_ice*(lobe*.73+notch*.98);
}

// Two advected noise scales give the silhouette small hard-edged droplets
// without per-frame random flicker. Only Shadow extends the pool into a wake.
fn gh_smoke(base:vec3<f32>, d:vec2<f32>, now:f32, yaw:f32, shadow:f32, power:f32)->vec3<f32> {
  let forward=vec2<f32>(-sin(yaw),cos(yaw));
  let along=dot(d,forward);
  let span=clamp(-along,0.,99.*shadow);
  let curl=span*.098+now*6.;
  let v=d+forward*span+vec2<f32>(forward.y,-forward.x)*(span*.069*sin(curl));
  let flow=vec2<f32>(now*8.,now*12.);
  let fog=vnoise(d+flow,18.)+.38*vnoise(d-flow*1.27,6.);
  let r=length(v);
  let radius=(30.+shadow*12.+power*6.)*(1.-span*.0065);
  let border=r-radius-(fog-.68)*25.;
  let core=1.-smoothstep(-10.,10.,border);
  let darkness=(.32*(1.-smoothstep(-9.,25.,border))+.62*core)*(1.-span*.006);
  let pool=mix(base,gh_ink,darkness);
  let ripples=gh_stroke((fract(border*.066+now*.64)-.5)*15.,.41);
  let tint=mix(gh_iris,gh_mint,smoothstep(.72,1.12,fog));
  let rim=gh_stroke(border,1.25)*smoothstep(.63,1.12,fog);
  let wisps=gh_soft(abs(border),15.)*(.13+.28*ripples);
  var c=pool+tint*(wisps+rim*.51)*(.63+shadow*.43+power*.33)*(1.-span*.008);
  if (shadow>.0) {
    let tail=smoothstep(3.,31.,span)*(1.-smoothstep(66.,99.,span));
    let streak=gh_stroke(r-radius*.72-3.*sin(curl),1.4);
    let mist=gh_soft(abs(border),21.);
    c+=shadow*(gh_iris*(.29*mist+tail*.53*streak)+gh_mint*(.32*rim+.37*tail*mist));
    // Narrow, paired lights preserve orientation while the model is submerged.
    let lateral=abs(dot(d,vec2<f32>(forward.y,-forward.x)))-8.;
    let slit=abs(lateral)*.46+abs(along-12.-lateral*.41);
    c+=shadow*(gh_ice*gh_stroke(slit,1.98)+gh_mint*gh_soft(slit,9.));
  }
  return c;
}

// Back-lit streamers rise between the floor and the hovering master.
// The caller masks solid pixels, so silhouettes and raised hands stay crisp.
fn gh_lift(d:vec2<f32>, now:f32, height:f32, strength:f32)->vec3<f32> {
  let h=-d.y;
  if (h < 0. || h > height || abs(d.x)>89.) {return vec3<f32>(0.);}
  let v=h/height;
  let envelope=smoothstep(0.,.09,v)*(1.-smoothstep(.62,1.,v));
  let a=now*4.7+v*5.2;
  let grain=vnoise(vec2<f32>(d.x*1.8,h*.47-now*37.),9.);
  let slit=abs(d.x-(33.+18.*v)*sin(a)+(grain-.5)*12.);
  let ray=gh_soft(slit,28.)*.18+gh_stroke(slit,1.2)*.36;
  let veil=gh_soft(abs(d.x),86.)*floor(grain*5.)*.069;
  return (gh_mint*ray+gh_iris*veil)*envelope*strength;
}

// Black Grasp. Keep the true footprint visible from the first frame.
// One inward ring reaches the centre at the instant the claws close.
fn gh_grasp(base:vec3<f32>, d:vec2<f32>, radius:f32, phase:f32)->vec3<f32> {
  let r=length(d);
  let edge=radius-r;
  let windup=min(phase,1.);
  let impact=gh_soft(abs(phase-1.05),.47);
  let fade=1.-smoothstep(1.12,2.77,phase);
  let inside=smoothstep(-1.,5.,edge);
  let angle=atan2(d.y,d.x+.0001);
  let smoke=vnoise(d*.74+vec2<f32>(phase*4.,-phase*7.),13.);
  let seam=abs(sin(angle*4.+.72*smoke+.009*r));
  let cracks=gh_soft(seam,.19)*smoothstep(5.,30.,r);
  let ring=abs(r-(radius-17.)*(1.-windup));
  let dark=mix(base,gh_ink,inside*(.55+.24*smoke));
  let runes=gh_seal(d,radius,8.,-.18*windup);
  let rim=gh_mint*(.48*gh_stroke(edge,2.)+.13*gh_soft(abs(edge),14.));
  let flow=gh_iris*(.38*cracks+.18*smoke+.67*gh_soft(ring,12.))
          +gh_ice*.46*gh_stroke(ring,1.8);
  let burst=impact*(gh_mint*(.23+.6*cracks)+gh_ice*.55*gh_soft(r,33.));
  return mix(base,dark+(.78+.36*impact)*runes+rim+inside*(flow+burst),fade);
}

fn gh_shade(p:vec2<f32>, raw:vec3<f32>, info:vec2<u32>, w:vec2<f32>, i:u32)->vec3<f32> {
  let hero=g.player_fx[i][0];
  let act=g.player_fx[i][1];
  let sites=g.player_fx[i][2];
  let pet=g.player_fx[i][3];
  let face=g.player_fx[i][4];
  let claw=g.player_fx[i][5];
  let blast=g.player_fx[i][6];
  let now=hero.w;
  let t=act.y;
  let id=u32(act.x);
  let d=w-hero.xy;
  let r=length(d);
  let root=!gh_courtyard && sites.w>0. && distance(w,sites.xy)<sites.w+16.;
  // A distant pet or ground seal can have a local aura. Skip the expensive
  // engraving, smoke and lighting for the rest of the map.
  if (!gh_courtyard && !root && r>450. && (pet.z==0. || distance(w,pet.xy)>65.) &&
      (blast.w==0. || distance(w,blast.xy)>160.)) { return raw; }
  let solid=(info.g & OBJECT)!=0u;
  let call=id==3u;
  let grasp=id==5u;
  let swarm=id==6u;
  let wail=id==9u;
  let charge=select(0.,smoothstep(0.,.6,t)*(1.-smoothstep(2.25,2.65,t)),wail);
  let spin=select(0.,smoothstep(.06,.56,t)*(1.-smoothstep(1.95,2.2,t)),swarm);
  let power=charge+spin;
  var c=raw;
  if (!solid) {
    if (gh_courtyard) {
      // Indigo stone, warm brass. Ease the exposure down as the voice builds.
      let warm=smoothstep(8.,52.,raw.r-raw.b);
      let pool=gh_soft(r,480.);
      let grade=mix(vec3<f32>(.43,.52,.73),vec3<f32>(.84,.66,.54),warm);
      c=raw*grade*(.91+.32*pool-.26*power)+vec3<f32>(4.,6.,14.);
    }
    if (r<94.+act.w*90.) {
      c=gh_smoke(c,d,now,act.z,act.w,power);
    }
    if (pet.z>.0) {
      let q=length(w-pet.xy);
      if (q<65.) {
        c=mix(c,gh_ink,.73*pet.z*gh_soft(q,49.));
        c+=gh_iris*(.26+.26*pet.w)*pet.z*gh_soft(abs(q-23.),26.);
      }
    }
    if (root) {
      c=gh_grasp(c,w-sites.xy,sites.w,sites.z);
    }
    let summon=select(claw.xy,sites.zw,gh_courtyard);
    if (call && distance(w,summon)<90.) {
      let to=w-summon;
      let strength=smoothstep(.02,.23,t)*(1.-smoothstep(.43,.76,t));
      let q=length(to);
      let open=smoothstep(.01,.29,t);
      c=mix(c,gh_ink,.86*strength*(1.-smoothstep(38.,64.,q)));
      c+=strength*(gh_seal(to,56.,8.,-t)+gh_mint*.58*gh_soft(abs(q-49.*open),9.));
    }
    if (grasp) {
      let to=w-sites.xy;
      let q=length(to);
      let strength=smoothstep(.0,.11,t)*(1.-smoothstep(.53,.82,t));
      let flash=gh_soft(abs(t-.46),.22);
      let axis=sites.xy-hero.xy;
      let u=clamp(dot(axis,d)/max(dot(axis,axis),1.),0.,1.);
      let path=length(d-u*axis);
      if (path<27. && u<2.8*t) {
        let groove=path-vnoise(w,9.)*8.;
        c=mix(c,gh_ink,strength*.76*gh_stroke(path,13.));
        c+=gh_iris*strength*.62*gh_stroke(groove,1.7);
      }
      if (q<92.) {
        c=mix(c,gh_ink,strength*.67*(1.-smoothstep(53.,77.,q)));
        c+=strength*gh_seal(to,68.,7.,t*.82);
        let ring=abs(q-63.*(1.-smoothstep(.0,.45,t)));
        c+=gh_iris*strength*(gh_stroke(ring,1.65)+.39*gh_soft(ring,16.));
        c+=flash*(gh_mint*gh_soft(q,82.)+gh_ice*.66*gh_stroke(q-57.,6.));
      }
    }
    if (power>0. && r<max(310.,face.w+32.)) {
      let radius=select(face.w,280.,swarm);
      let a=atan2(d.y,d.x+.0001);
      let phase=select(max(0.,t-.6)*2.424,(t-.16)*1.76,swarm);
      let cycle=fract(phase);
      let crest=radius*select(cycle,1.-cycle,swarm);
      let edge=abs(r-crest-3.*sin(a*7.+t*9.));
      let wave=sin(cycle*3.14159265);
      let ink=1.-smoothstep(radius-12.,radius+3.,r);
      let ribs=abs(sin(a*5.+(r*.009+t*1.54)*spin));
      let runes=gh_seal(d,radius,select(12.,10.,swarm),select(-.37*t,.5,swarm));
      c=mix(c,gh_ink,.59*ink*power);
      c+=power*(runes+gh_iris*(.14+.27*wave)*ink*gh_soft(ribs,.5));
      c+=power*wave*(gh_mint*(.65*gh_stroke(edge,1.9)+.36*gh_soft(edge,18.))
          +gh_iris*.47*gh_stroke(edge-8.,1.2));
      if (wail) {
        // The inhale draws a single ring inwards before the first outgoing front.
        let inhale=radius*(1.-smoothstep(.0,.6,t));
        let echo=abs(r-inhale);
        c+=gh_iris*charge*(1.-smoothstep(.52,.61,t))*
           (.74*gh_stroke(echo,2.)+.5*gh_soft(echo,26.));
      }
    }
    if (power>0.) {
      c+=gh_lift(gh_relative(p,vec3<f32>(hero.xy,0.)),now,127.+hero.z,power);
    }
  } else if (gh_courtyard) {
    // Keep the original value contrast and preserve emissive highlights.
    if ((info.g & LAMP)==0u) {c=raw*vec3<f32>(.96,.98,1.04)+vec3<f32>(1.,2.,4.);}
  }
  // A second pressure front travels in the air. Elliptical projection keeps
  // its low edge level with the floor at every tilt. Break it into resonant bands.
  if (wail && t>.60 && t<2.48) {
    let phase=(t-.6)/.4125;
    let u=fract(phase);
    let wave=sin(u*3.14159)*charge*(1.-smoothstep(3.96,4.14,phase));
    let source=mix(face.xyz-vec3<f32>(0.,0.,2.),vec3<f32>(hero.xy,36.),smoothstep(0.,.55,u));
    let q=gh_relative(p,source);
    let plane=q/vec2<f32>(1.,.52+.39*g.view.z);
    let a=atan2(plane.y,plane.x+.001);
    let radius=length(plane);
    let fringe=sin(a*19.+now*7.)*sin(a*8.-now*11.);
    let edge=radius-(21.+(face.w-29.)*u)+fringe*5.;
    let rim=gh_stroke(edge,1.3)+gh_stroke(edge+8.+fringe*3.,.74)*.55;
    let air=gh_iris*gh_soft(edge,27.)*.49+gh_mint*(.81*rim+.26*gh_soft(edge,11.));
    c+=wave*air*select(1.,.45,solid);
    // Faint radial striations between the mouth and each advancing front.
    let tooth=pow(abs(sin(a*21.+.84*sin(a*7.+t))),18.);
    c+=gh_ice*wave*tooth*gh_soft(edge+21.,32.)*.50*smoothstep(7.,23.,radius);
  }
  let eyes=gh_relative(p,face.xyz);
  let glow=.23+.035*sin(now*3.4)+power*.27;
  c+=gh_mint*glow*gh_soft(length(eyes),21.+power*26.)*(1.-act.w);
  // Fine spectral haze around the neck and shoulders, behind the silhouette.
  if (!solid && act.w<1.) {
    let h=gh_relative(p,hero.xyz+vec3<f32>(0.,0.,48.));
    if (abs(h.x)<72. && abs(h.y)<68.) {
      let noise=vnoise(h+vec2<f32>(sin(now*1.5)*7.,now*22.),12.);
      let halo=length(h*vec2<f32>(.9,1.1))+noise*17.;
      let rim=gh_soft(halo-38.,32.);
      c=mix(c,gh_ink,.79*rim*(1.-act.w));
      c+=(gh_mint*max(0.,noise-.51)*.76+gh_iris*.20)*rim*(1.-act.w);
    }
  }
  if (claw.w>0.) {
    let q=length(gh_relative(p,claw.xyz));
    c+=claw.w*(gh_iris*.32*gh_soft(q,63.)+gh_mint*.42*gh_soft(q,27.));
  }
  if (blast.w>0.) {
    let impact=gh_relative(p,blast.xyz);
    let q=length(impact);
    let glare=gh_soft(abs(impact.x),58.)*gh_stroke(impact.y,1.);
    c+=blast.w*.63*(gh_mint*.64*gh_soft(q,59.)+gh_ice*(.82*gh_soft(q,19.)+.64*glare));
  }
  return c;
}

fn shade(p:vec2<f32>, colour:vec3<f32>, info:vec2<u32>)->vec3<f32> {
  var c=field_shade(p,colour,info);
  let count=min(6u,u32(g.world.w));
  if (count==0u) { return c; }
  let w=court_position(p);
  for (var i=0u; i<count; i++) {
    c=gh_shade(p,c,info,w,i);
  }
  return c;
}
