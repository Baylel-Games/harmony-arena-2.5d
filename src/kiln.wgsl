// The preview plinth is independent of the character art.
fn floor_colour(p: vec2<f32>) -> vec3<f32> {
  let uv = (p - g.view.xy * .5);
  let dark = vec3<f32>(14.,15.,29.);
  let dither = hash2(vec2<i32>(p))-.5;
  let haloL = clamp(1.-length((uv+vec2<f32>(4.,6.))*vec2<f32>(.006,.009)),0.,1.);
  var c = dark+vec3<f32>(36.,43.,61.)*haloL;
  if(g.view.w>0.5){return vec3<f32>(40.,44.,62.);}
  let w = vec2<f32>(uv.x,uv.y/g.view.z)+g.cam.xy;
  let r = length(w) / (g.ground2.w*.86);
  let theta = atan2(w.y,w.x);
  let k = 1.-smoothstep(.0,.48,abs(uv.x)/g.view.x);
  let shine = exp(-abs(w.y+56.)*.009);
  // A veil of lit ash behind the figure.
  c += vec3<f32>(17.,9.,8.)*shine*k;
  let grit = floor(vec2<f32>(p.x*.5,p.y));
  c += vec3<f32>(dither*2.7 + floor(vnoise(grit,14.)*5.));
  let floor_weight = smoothstep(-160.,-60.,w.y);
  let ring = sin(theta*12.);
  let wave = cos(theta*8.);
  if(floor_weight>0.){
    let chip=hash2(vec2<i32>(floor(w*.4)));
    let band=floor(r/23.);
    let slab=floor(theta*3.82+band*.5);
    let joint=abs(fract(theta*3.82+band*.5)-.5);
    var tile=vec3<f32>(25.,24.,40.)+vec3<f32>(10.,10.,14.)*hash2(vec2<i32>(i32(band),i32(slab)));
    tile+=vec3<f32>(chip*4.+floor(vnoise(w,15.)*4.));
    if(r>43. && (joint>.48 || fract(r/23.)<.051)){tile*=.62;}
    tile+=vec3<f32>(26.,22.,24.)*(1.-smoothstep(15.,120.,r));
    if(r<42.){tile+=vec3<f32>(7.,7.,10.);}
    let ember=vec3<f32>(255.,116.,38.);
    let brass=vec3<f32>(163.,95.,54.);
    let facet=abs(sin(theta*8.));
    let rune=abs(r-68.)+facet*13.;
    if(abs(r-41.)<.68||abs(r-57.)<.82||abs(r-79.)<.63){tile=brass*.72;}
    if(abs(r-61.)<1.6 || abs(r-75.)<1.5){tile=vec3<f32>(19.,13.,23.);}
    if(abs(r-61.)<.86||abs(r-75.)<.74||abs(rune-5.)<1.2){tile=brass;}
    if(rune<3.6 || (abs(r-68.)<1.1 && facet>.62)){tile=ember;}
    if(abs(r-85.)<1.3 && abs(ring)<.82){tile=brass*.63;}
    if(r>79. && r<94. && facet*21.<(94.-r)*.49){tile=mix(brass,ember,.25);}
    tile+=vec3<f32>(50.,15.,3.)*exp(-abs(r-68.)*.12)*(.7+.3*cos(g.wind.w*3.141593+theta*6.));
    let a=clamp(1.-length(w*vec2<f32>(.021,.067)),0.,1.);
    tile*=1.-.61*smoothstep(.04,.48,a);
    c=mix(c,tile,floor_weight);
  }
  return c*(1.-.4*smoothstep(.32,.6,length(uv/g.view.xy)));
}
fn shade(p: vec2<f32>, colour: vec3<f32>, info: vec2<u32>) -> vec3<f32> {
  if ((info.g&OBJECT)!=0u) {
    if((info.g&LAMP)!=0u){return colour;}
    return colour * vec3<f32>(1.16,1.08,1.02);
  }
  if(g.view.w>.5){return colour;}
  var result=colour;
  // Slow cinders, looping in two seconds.
  let cell = vec2<f32>(29.,37.);
  let layer = p + vec2<f32>(0.,g.wind.w*18.5);
  let id = vec2<i32>(floor(layer/cell));
  let seed = vec2<i32>(id.x,id.y % 5);
  let h = hash2(seed);
  let n = hash2(seed + vec2<i32>(9,41));
  let dist = abs(fract(layer/cell)*cell-vec2<f32>(4.+h*19.+sin(g.wind.w*3.141593+n*60.)*2.,n*32.+4.));
  let light = .55+.45*sin(n*60.+g.wind.w*3.141593+f32(id.y)*6.283185);
  if(abs(p.x-g.view.x*.5)>35. && h>.36 && dist.x<.53 && dist.y<.59+.4*n){
    result+=vec3<f32>(214.,89.,29.)*light;
  }
  return result;
}
