// The combat layer has no wind pushers. The first eight pairs use
// their vectors, the rest are the unused high slots of the light bank.
// g.game_fx = (cinematic tint, seconds, theme, number of warning shapes).
// g.wind2.w is the orbit and chain state on Knell’s dial.
fn echo_floor(world:vec2<f32>,tile:vec3<f32>)->vec3<f32> {
  let clock=g.game_fx.y;
  let mode=g.game_fx.z;
  let pos=world-vec2<f32>(1000.);
  let r=length(pos);
  let bearing=atan2(pos.y,pos.x+.001);
  let mint=vec3<f32>(85.,241.,199.);
  let brass=vec3<f32>(255.,196.,92.);
  var out=tile*vec3<f32>(.88,.96,1.02);
  if(mode<0.) {
    // Coloured light catches the old arena's brass compass.
    let rim=abs(r-102.);
    let sigil=abs(sin(bearing*14.+clock*.43));
    out=tile*vec3<f32>(.39,.51,.63);
    out=out*(1.-smoothstep(80.,275.,r)*.66);
    out+=mint*.09*exp(-r*r/11200.);
    if(rim<1.6 || abs(r-86.)<.56 || abs(r-112.)<.7){out=brass*.83;}
    if(rim+sigil*16.<7.){out=mint*.9;}
    if(r>64. && r<81. && abs(sin(16.*bearing-clock*.36))<.09){out=brass*.72;}
    return out;
  }
  if(mode>4.5){out*=vec3<f32>(.99,.89,.97);}
  if(mode>9.5){out*=vec3<f32>(.95,.87,.96);}
  if(mode>0.) {
    let you=length(world-g.ground2.xy);
    if(abs(you-24.)<3.){out*=.53;}
    if(abs(you-24.)<1.45){out=mint*.91;}
  }
  let n=min(u32(g.game_fx.w),16u);
  // A quiet dotted guide joins the two actual receivers. Draw it below
  // both the bright portal glyphs and enemy telegraphs, even over a pit.
  if(mode==7. && n>=2u && g.pushers[1].x==8. && g.pushers[1].z>=.9999){
    let a=g.pushers[0].xy;
    let v=g.pushers[2].xy-a;
    let u=clamp(dot(world-a,v)/max(dot(v,v),.001),0.,1.);
    let d=distance(world,a+v*u);
    if(d<3. && fract(u*43.-clock*.49)<.35){out=mix(out,mint,.7);}
  }
  for(var i=0u;i<n;i++) {
    var ab:vec4<f32>;
    var data:vec4<f32>;
    if(i<8u){ab=g.pushers[2u*i];data=g.pushers[2u*i+1u];}
    else{ab=g.lights[i];data=g.light_col[i];}
    let shape=u32(data.x);
    let radius=data.y;
    let u=clamp(data.z,0.,1.);
    let style=u32(data.w);
    let q=world-ab.xy;
    let v=ab.zw-ab.xy;
    if(shape>=7u) {
      out=road_device(q,v,shape,radius,u,style,out);
      // A device can cover the player's foot ring, a hostile cast must not.
      let foot=abs(length(world-g.ground2.xy)-24.);
      if(foot<1.45){out=mint*.91;}
      continue;
    }
    let len=max(length(v),.001);
    let along=dot(q,v)/len;
    let across=dot(q,vec2<f32>(-v.y,v.x))/len;
    let dst=length(q);
    let seg=length(q-v*clamp(along/len,0.,1.));
    var sd=dst-radius;
    var lines=abs(dst-radius*u);
    var dash=world.x+world.y;
    if(shape==1u) {
      sd=seg-radius;
      lines=abs(seg-radius*(1.-u));
      dash=along;
    }else if(shape==3u) {
      sd=abs(dst-radius)-13.;
      lines=abs(dst-radius);
    }else if(shape==4u) {
      let wedge=abs(across)*cos(.46)-along*sin(.46);
      sd=min(dst-27.,max(wedge,sd));
    }else if(shape==5u){
      sd=max(75.-dst,sd);
      lines=abs(dst-(75.+u*(radius-75.)));
    }else if(shape==6u){
      if(abs(sd)<2.1){out=mix(out,brass,.58);}
      if(abs(sd)<5.4&&abs(sin(atan2(q.y,q.x+.01)*4.+clock))<.16){out=mint;}
      continue;
    }
    if(sd>10.){continue;}
    let live_hit=style==1u;
    let later=style==2u;
    let calm=style==3u;
    let purple=style==4u;
    var tone=vec3<f32>(255.,79.,41.);
    var tip=vec3<f32>(255.,226.,130.);
    if(live_hit){tone=vec3<f32>(255.,65.,51.);tip=vec3<f32>(255.,246.,189.);}
    if(later){tone=brass;}
    if(calm){tone=mint;tip=vec3<f32>(230.,255.,244.);}
    if(purple){tone=vec3<f32>(247.,76.,209.);tip=vec3<f32>(255.,213.,234.);}
    let beat=.45+.55*sin(6.28318*(u*2.7+.35));
    if(sd<0.){
      let fill=select(.13+u*.16,.41,live_hit);
      out=mix(out,tone,select(fill,.087,later));
      if(fract((world.x-world.y)*.059+clock*.7)<.13 && !calm && !later){out+=tone*.12;}
      if(lines<1.36&&!later){out=mix(out,tip,.61);}
      if(shape==1u && radius>20. && abs(across)<10. && fract((along-abs(across)*-1.08-clock*80.)/59.)<.074){
        out=mix(out,tip,.71);
      }
    }
    if(later && fract(dash*.04)<.42){continue;}
    let px=abs(sd)*max(.64,g.view.w);
    if(px<4.2){out=mix(out,tone,.56-.08*px);}
    if(px<1.23){out=mix(tone,tip,select(.32+u*.38,.93,live_hit));}
    out+=tone*(.1+.08*beat)*max(0.,1.-px/7.);
    if(abs(sd)<2.5&&u>.88){out+=tip*.27;}
  }
  return out;
}
