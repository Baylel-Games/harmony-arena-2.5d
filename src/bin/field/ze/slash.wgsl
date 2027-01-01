// Three tapered strokes following the attacker's local +Y. The screen-space
// basis tracks camera turn and tilt as well as the fighter's committed yaw.
fn ze_swipe(pixel:vec2<f32>, side:f32, slope:f32)->vec3<f32>{
  let frame=g.pushers[5];
  let phase=g.pushers[6].x;
  let tip=clamp((phase-.22)*1.98,0.,1.);
  let up=sqrt(max(0.,1.-g.view.z*g.view.z));
  let d=(pixel-frame.xy)/g.view.w+vec2<f32>(0.,31.*up);
  let across=vec2<f32>(side*frame.z,side*frame.w*g.view.z+slope*.32*up);
  let front=vec2<f32>(-frame.w,frame.z*g.view.z);
  let det=across.x*front.y-front.x*across.y;
  if(abs(det)<.03){return vec3<f32>(0.);}
  let x=dot(d,vec2<f32>(front.y,-front.x))/det;
  let y=dot(d,vec2<f32>(-across.y,across.x))/det;
  let u=atan2(x,y+.001)/2.1+.5;
  if(u<0. || u>tip){return vec3<f32>(0.);}
  let r=length(vec2<f32>(x,y));
  let tail=smoothstep(0.,.6,u-tip+.61);
  let alpha=(1.-smoothstep(.65,.95,phase))*smoothstep(0.,.15,u)*tail;
  let blade=abs(r-g.pushers[6].z+11.+7.*cos(u*6.283));
  let dist=min(blade,abs(blade-8.));
  let edge=1.-smoothstep(.1,1.8*alpha+.3,dist);
  return alpha*(vec3<f32>(187.,249.,241.)*edge+
    vec3<f32>(4.,91.,85.)*(1.-smoothstep(0.,9.,dist)));
}
fn ze_cord(p:vec2<f32>,base:vec3<f32>)->vec3<f32>{
  let state=g.pushers[8];
  let aqua=vec3<f32>(65.,249.,212.);
  let gold=vec3<f32>(255.,194.,76.);
  if(state.x<0.){
    let q=abs(p-state.yz);
    let ring=abs(length(q)-15.*g.view.w);
    return mix(base,aqua,select(0.,.95,ring<1.2 && min(q.x,q.y)<6.*g.view.w));
  }
  let line=g.pushers[7];
  let v=line.zw-line.xy;
  let q=p-line.xy;
  let k=clamp(dot(q,v)/max(1.,dot(v,v)),0.,1.);
  let r=length(q-k*v);
  let tint=select(aqua,gold,state.x>1.);
  var col=base;
  if (r<8.){
    let pulse=fract(k*length(v)/24.+state.y*7.);
    col=mix(col,vec3<f32>(16.,24.,32.),1.-smoothstep(1.8,2.95,r));
    col+=tint*.28*exp(-.52*r);
    col=mix(col,mix(tint,vec3<f32>(255.),.67*step(.68,pulse)),1.-smoothstep(.52,1.56,r));
  }
  let tip=p-line.zw;
  let dist=length(tip);
  if(dist<23.){
    let burst=1.-smoothstep(0.,.16,abs(state.y-.16));
    let a=atan2(tip.y,tip.x+.001);
    let star=pow(abs(cos(a*2.+.4)),9.);
    col+=tint*(1.-smoothstep(1.,5.+star*11.*burst,dist));
    col+=tint*.75*(1.-smoothstep(0.,1.7,abs(dist-6.5)));
  }
  if(state.w>0. && dist<40.*g.view.w){
    let t=tip/g.view.w;
    let cut=vec2<f32>(t.x-t.y,t.x+t.y)*.707;
    let lines=abs(cut.y-clamp(round(cut.y/6.),-1.,1.)*6.);
    let fade=1.-smoothstep(6.,32.,abs(cut.x+24.*state.w-12.));
    col+=vec3<f32>(180.,248.,218.)*state.w*fade*(1.-smoothstep(.5,2.,lines));
  }
  let guide=g.pushers[9];
  if(guide.z>0.){
    let a=g.pushers[5].xy;
    let d=guide.xy-a;
    let u=clamp(dot(p-a,d)/max(1.,dot(d,d)),0.,1.);
    let trail=length(p-a-u*d);
    if(u>.23 && trail<1.3 && fract(u*8.-state.y*3.)<.43){col=mix(col,tint,.78);}
    if(abs(length(p-guide.xy)-3.5)<1.){col=tint;}
  }
  return col;
}
fn shade(p:vec2<f32>,colour:vec3<f32>,info:vec2<u32>)->vec3<f32>{
  var c=field_shade(p,colour,info);
  let clip=g.pushers[6].y;
  if(g.pushers[8].x!=0.){c=ze_cord(p,c);}
  if(clip>=6. && clip<10.){
    if(clip!=7.){c+=ze_swipe(p,1.,select(1.,-1.,clip==8.));}
    if(clip==7. || clip==9.){c+=ze_swipe(p,-1.,1.);}
  }
  return c;
}
