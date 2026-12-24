const forest_canopy = true;
// The crossing, paving and the sun court are sampled on the world grid.
fn floor_colour(p: vec2<f32>) -> vec3<f32> {
  let world = world_at(p);
  let u = world - vec2<f32>(1000.);
  let r = length(u);
  let jitter = hash2(vec2<i32>(world));
  let n = vnoise(world,43.)*.7 + vnoise(world,15.)*.3;
  let grainy = jitter * 0.13;
  let y = u.y - 238. - 26.*sin(u.x*.012);
  let path = min(abs(u.x),abs(u.y));
  let rough = vnoise(world,7.)-.5;
  let coast = abs(y)+rough*4.;
  var colour = vec3<f32>(42.,82.,62.);
  if (n+grainy>.47) { colour=vec3<f32>(57.,93.,64.); }
  if (n+grainy>.68) { colour=vec3<f32>(78.,113.,58.); }
  if (n+grainy>.81) { colour=vec3<f32>(100.,127.,68.); }
  if (coast<24.) {colour=vec3<f32>(44.,69.,55.);}
  if (coast<21.) {
    let q = vec2<f32>(u.x-floor(g.wind.w*20.), y*2.9);
    let wave = vnoise(q,12.)+.29*vnoise(q-vec2<f32>(floor(g.wind.w*13.),0.),5.);
    colour = select(vec3<f32>(23.,85.,109.),vec3<f32>(34.,120.,136.),wave>.5);
    if(wave>.78 || coast>16.) {colour=vec3<f32>(54.,150.,151.);}
    if((wave>.86 && jitter>.6) || (coast>18. && wave>.64)) {colour=vec3<f32>(168.,222.,199.);}
    if(abs(u.x)<26.) {
       let edge=abs(u.x);
       let seam=fract((u.y+5.)/8.);
       colour=vec3<f32>(135.,84.,48.)*(.86+.25*vnoise(u*vec2<f32>(1.,7.),6.));
       if (seam<.13||edge>24.){colour=vec3<f32>(54.,36.,31.);}
       if (seam>.83){colour=vec3<f32>(180.,124.,68.);}
       if (abs(edge-19.)<1.6 && abs(seam-.5)<.2){colour=vec3<f32>(53.,40.,38.);}
    }
  } else if (path<25.+rough*9.+(n-.5)*8.) {
    colour = vec3<f32>(148.,114.,72.);
    if (path+rough*5.>19.) {colour = vec3<f32>(108.,91.,56.);}
    if (path<13. && n>.34) {colour=vec3<f32>(169.,139.,96.);}
    if(jitter>.968) {colour*=1.23;}
    if(jitter<.068) {colour*=.82;}
    let v=select(u,u.yx,abs(u.y)>abs(u.x));
    let row=floor(v.x/15.);
    let slab = vec2<f32>(fract(v.x/15.),fract((v.y+row*13.)/21.));
    if(abs(v.y)<16. && slab.x>.075 && slab.y>.06 && hash2(vec2<i32>(i32(row),3))>.54){
      colour=vec3<f32>(147.,132.,110.)+vec3<f32>(vnoise(u,8.)*26.);
      if(slab.x<.15 || slab.y<.13){colour+=vec3<f32>(28.);}
      if(slab.x>.88){colour*=.62;}
    }
  }
  if (r<103.+rough*3.) {
    let a=atan2(u.y,u.x);
    let radial = floor(r/20.);
    let joint = fract(a*3.8197186+radial*.5);
    let tile = floor(a*3.8197186+radial*.5);
    var face = vec3<f32>(120.,114.,111.)+vec3<f32>(18.,18.,15.)*hash2(vec2<i32>(i32(tile),i32(radial)));
    face+=vec3<f32>(floor(vnoise(world,8.)*5.)*2.+4.*jitter);
    if(joint<.045 && r>25. || fract(r/20.)<.061){face*=.69;}
    if(joint>.95 && r>30. || fract(r/20.)>.94){face*=1.10;}
    if(r>91.){face*=.74;}
    if(r<27.) {face=vec3<f32>(87.,78.,78.)+vec3<f32>(8.*n);}
    let brass=vec3<f32>(236.,178.,79.);
    let carve=vec3<f32>(82.,55.,43.);
    let sun=abs(sin(a*8.));
    let star=abs(r-67.)+sun*28.;
    if(r<62. && r>30. && r+sun*18.<48.+7.*cos(a*8.)) {face=carve;}
    if(r>31. && r+sun*18.<44.+7.*cos(a*8.)) {face=brass;}
    if(abs(r-30.)<3. || abs(r-66.)<3. || abs(r-89.)<3. || star<11.){face=carve;}
    if(abs(r-30.)<1.45 || abs(r-66.)<1.1 || abs(r-89.)<1.2 || star<7.7) {face=brass;}
    if(star<4.2){face=vec3<f32>(146.,53.,29.);}
    if(r>95. && jitter<.27){face*=.68;}
    colour=face;
  }
  // Contact shadow at the feet. Its shape stays grounded during the flight phase.
  let rel = world - g.ground2.xy;
  let foot = length(rel/vec2<f32>(26.,15.));
  if(foot<1.){colour*=select(.72,.49,foot<.73);}
  return colour;
}
