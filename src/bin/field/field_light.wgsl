// The custom floor frees ground and bg for a moving flame and an impact.
// Their xyz are world positions, w controls both bloom and reflected light.
fn court_position(p:vec2<f32>)->vec2<f32> {
  let centre=g.view.xy*.5;
  return world_at(centre+(p-centre)/max(g.view.w,.001));
}

fn fire_light(p:vec2<f32>, world:vec2<f32>, source:vec4<f32>)->vec3<f32> {
  if(source.w<=0.) {return vec3<f32>(0.);}
  let d=source.xy-g.cam.xy;
  let height=source.z*sqrt(max(0.,1.-g.view.z*g.view.z));
  let screen=vec2<f32>(dot(d,vec2<f32>(g.cam.z,-g.cam.w)),dot(d,g.cam.wz)*g.view.z-height);
  let r=length((p-g.view.xy*.5)/max(g.view.w,.001)-screen);
  let glow=max(0.,1.-r/(47.*source.w));
  let hot=max(0.,1.-r/(18.*source.w));
  let reflected=max(0.,1.-length(world-source.xy)/80.);
  if(g.ground2.w > 0.) {
    let v=u32(g.ground2.w);
    let rgb=vec3<f32>(f32((v>>16u)&255u),f32((v>>8u)&255u),f32(v&255u));
    return source.w*(rgb*(.4*glow*glow+.21*hot+.19*reflected*reflected));
  }
  return source.w*(vec3<f32>(105.,35.,4.)*glow*glow+vec3<f32>(70.,62.,21.)*hot+
    vec3<f32>(73.,25.,3.)*reflected*reflected);
}

// Lights in the lens, anchored to the resolved impact and to the actual
// endpoints of the charged beam, arrow or solar kick in this frame.
fn exposure(p:vec2<f32>)->vec3<f32>{
  let hit=g.pushers[0];
  let spark=g.pushers[1];
  let time=g.game_fx.y;
  var c=vec3<f32>(0.);
  if(hit.z>0.) {
    let v=(p-hit.xy)/hit.z;
    let dist=length(v);
    let wave=1.-hit.w;
    let size=.36+sqrt(hit.w)*.97;
    let halo=pow(max(0.,1.-dist/(size*1.63)),3.);
    let flare=max(0.,1.-abs(v.x)/2.3)*max(0.,1.-abs(v.y)*22.);
    let edge=max(0.,1.-abs(dist-size)*35.);
    c+=spark.xyz*(.33+.67*spark.w)*wave*wave*(halo*1.43+.58*flare+.32*edge);
  }
  let seg=g.pushers[2];
  let light=g.pushers[3];
  if(light.w>.1){
    let axis=seg.zw-seg.xy;
    let diff=p-seg.xy;
    let len=max(length(axis),1.);
    let u=clamp(dot(diff,axis)/(len*len),0.,1.);
    let off=(diff-axis*u)/light.w;
    let d=length(off);
    let across=dot(off,vec2<f32>(-axis.y,axis.x))/len;
    let v=sin(u*3.141592);
    let wave=sin(u*18.-time*20.);
    let tail=select(1.,u,g.pushers[4].x>2.);
    let pulse=.69+.31*cos(u*21.-time*38.);
    let halo=pow(max(0.,1.-d/3.3),2.);
    let tip=max(0.,1.-length(p-seg.zw)/light.w*.23);
    let coil=max(0.,1.-abs(abs(across)-abs(wave)*v*1.5)*12.)*max(0.,1.-d*.4);
    let middle=max(0.,1.-d*3.2);
    c+=tail*light.xyz*(halo*(.32+.25*pulse)+v*.91*coil+tip*tip*.91);
    c+=tail*vec3<f32>(184.,171.,163.)*(middle+tip*tip*tip*.4);
  }
  return c;
}

fn field_shade(p: vec2<f32>, colour: vec3<f32>, info: vec2<u32>) -> vec3<f32> {
  let vignette = smoothstep(.35,.76,length(p/g.view.xy-.5));
  var c=colour;
  if((info.g & OBJECT)!=0u && (info.g & LAMP)==0u){
      let plant = c.g>c.r*1.04 && c.g>c.b*1.08;
      let low = f32(info.r)<19.;
      let cool = mix(vec3<f32>(1.,.98,1.),vec3<f32>(.57,.79,.87),select(.0,1.,plant));
      c=c*cool+select(vec3<f32>(0.),vec3<f32>(2.,5.,12.),plant);
      if(low && !plant && c.g>c.r*.67 && c.g>110.) {c*=.75;}
  }
  let w = court_position(p);
  let canopy = smoothstep(100.,180.,length(w-vec2<f32>(1000.)));
  if(forest_canopy && (info.g & OBJECT)==0u){
      c *= 1.-canopy*.23*(1.-smoothstep(.34,.59,vnoise(w,48.)));
  }
  if(g.game_fx.x>0.) {
    // Cinematic exposure, entirely inside Susuki's picture pass. The
    // introduction spot and film grain use the same timeline as the cuts.
    let v=u32(g.game_fx.x);
    let tint=vec3<f32>(f32((v>>16u)&255u),f32((v>>8u)&255u),f32(v&255u))/255.;
    let screen=p/g.view.xy;
    let edge=smoothstep(.22,.71,length((screen-.5)*vec2<f32>(1.,.8)));
    let accent=1.-smoothstep(.0,.54,length((screen-vec2<f32>(.5,.51))*vec2<f32>(.69,1.)));
    let texture=hash2(vec2<i32>(p)+vec2<i32>(i32(g.game_fx.y*29.),0))-0.5;
    let spot=g.game_fx.z;
    if((info.g & OBJECT)==0u){
      c=c*(vec3<f32>(.46,.51,.58)+.23*tint)*(1.08-.69*edge)*(1.-spot*.48);
      c+=tint*(9.+accent*20.+spot*15.)+vec3<f32>(0.,0.,6.);
    }else{
      c=max(vec3<f32>(0.),1.13*c-vec3<f32>(4.));
    }
    c+=vec3<f32>(texture*3.);
    return c*(1.-.35*edge)+fire_light(p,w,g.ground)+fire_light(p,w,g.bg)+exposure(p);
  }
  return c*(1.-.28*vignette) + fire_light(p,w,g.ground) + fire_light(p,w,g.bg);
}
