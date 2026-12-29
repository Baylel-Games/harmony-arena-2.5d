// The entire court is flat. The inlays, target pads and boundary all live
// on the floor, so there is no foreground geometry to hide a fighter.
const forest_canopy = false;

// Group games carry individual feet and ring colours. The same
// world-space distance works for wide arena shots and the lane camera.
fn group_markers(world:vec2<f32>, base:vec3<f32>) -> vec3<f32> {
  var tile=base;
  for (var i=0u; i<min(u32(g.world.z),6u); i++) {
    let actor=g.pushers[10u+i];
    let d=world-actor.xy;
    if(actor.z>0. && dot(d,d)<2116.) {
      let foot=length(d/vec2<f32>(23.,14.));
      if(foot<1.){ tile*=select(.72,.49,foot<.73); }
      if(g.game_fx.x<0.) {
        let own=actor.w>=8.;
        let id=u32(actor.w)&7u;
        var hue=select(vec3<f32>(103.,234.,216.),vec3<f32>(255.,133.,110.),id==1u);
        if(id==2u){hue=vec3<f32>(252.,195.,112.);}
        if(id==3u){hue=vec3<f32>(191.,165.,255.);}
        if(id==4u){hue=vec3<f32>(149.,220.,112.);}
        if(id==5u){hue=vec3<f32>(126.,180.,255.);}
        let rim=abs(length(d)-25.)*g.view.w;
        if(rim<2.1){tile*=.49;}
        if(rim<select(.92,1.52,own)){tile=mix(tile,hue,.95);}
        if(own && abs(length(d)-30.)*g.view.w<.65){tile=vec3<f32>(248.,245.,210.);}
      }
    }
  }
  return tile;
}

fn floor_colour(p: vec2<f32>) -> vec3<f32> {
  let world = court_position(p);
  let u = world - vec2<f32>(1000.);
  if(g.ground2.z<=-4194304.) {
    return group_markers(world,twin_floor(world));
  }
  let r = length(u);
  let v = abs(u);
  // In a duel z carries a second contact position, packed in eleven-bit coordinates.
  let duel=g.ground2.z<0.;
  let edge = select(g.ground2.z,786.,duel) - max(v.x,v.y);
  let fine = hash2(vec2<i32>(world));
  let mottling = vnoise(world,21.) + .42*vnoise(world,6.);
  let grainy = floor(mottling*4.)*2. + fine*4.;
  let slate = vec3<f32>(76.,94.,108.);
  let umber = vec3<f32>(54.,54.,63.);
  let brass = vec3<f32>(195.,154.,93.);
  let jade = vec3<f32>(85.,167.,161.);
  if(edge < -36.) {
    return vec3<f32>(24.,35.,49.)+vec3<f32>(13.,18.,21.)*vnoise(world,94.);
  }

  // Weathered paving. Half a block of stagger on alternating courses
  // gives a clear reference for speed without a high-contrast grid.
  let row=floor((u.y+32.)/64.);
  let uv=(u+vec2<f32>(48.*row+48.,32.))/vec2<f32>(96.,64.);
  let cell = vec2<i32>(floor(uv));
  let tile = fract(uv)*vec2<f32>(96.,64.);
  let bevel = min(tile.x,tile.y);
  var colour = slate+vec3<f32>(grainy+14.*hash2(cell)-10.);
  if(bevel<1.) {colour*=.73;}
  else if(bevel<2.) {colour*=1.11;}
  if(fine>.98) {colour*=1.14;}
  if(fine<.025) {colour*=.87;}

  // Compass in the centre and two thin distance markers.
  let bearing=atan2(u.y,u.x+.001);
  let spoke=abs(sin(bearing*4.));
  let tooth=abs(sin(bearing*16.));
  if(r<115.){
    colour*=.89;
    if(r>91. && r<107.){colour*=.78;}
    if(abs(r-90.)<2. || abs(r-107.)<2.){colour=umber;}
    if(abs(r-90.)<1. || abs(r-107.)<1.){colour=brass*.85;}
    if(abs(r-98.)+tooth*15.<5.){colour=jade;}
    let leaf=abs(r-44.)+spoke*41.;
    if(r>18. && leaf<37.){colour=umber+vec3<f32>(grainy);}
    if(r>22. && leaf<31.){colour=mix(colour,brass,.55);}
    if(r>24. && leaf<24.){colour=slate*.85;}
    if(abs(r-27.)<1.4 || abs(r-82.)<1.){colour=brass;}
    if(abs(r-98.)+spoke*49.<12.){colour=brass;}
  }
  let band=min(abs(r-288.),abs(r-576.));
  if(band<5.){colour*=.83;}
  if(band<1.35 || (band<4. && tooth<.11)){colour=mix(colour,brass,.69);}
  if(band+spoke*110.<12.){colour=brass*.88;}
  let pad=select(length(vec2<f32>(v.x-180.,u.y+26.)),100.,duel);
  if(pad<37.) {colour=slate*.68+vec3<f32>(grainy);}
  if(abs(pad-36.)<1.6 || abs(pad-29.)<1.){colour=brass*.8;}
  if(pad<18.) {colour*=.68;}

  // The axis-aligned lip meets the same four planes as the player collider.
  if(edge<32.){
    let axis=min(v.x,v.y);
    let slice=fract(axis/36.);
    if(edge<20.){colour*=.6;}
    if(edge<0.){colour*=.53;}
    if(slice<.047){colour*=.72;}
    if(abs(edge-21.)<1.5 || abs(edge-1.)<2.){colour=brass;}
    if(abs(edge-11.)+abs(slice-.5)*24.<6.){colour=jade;}
    if(abs(edge+30.)<2.){colour=slate*.65;}
  }
  if(duel && g.world.z>=3.){ return group_markers(world,colour); }
  let foot=length((world-g.ground2.xy)/vec2<f32>(23.,14.));
  if(foot<1.){colour*=select(.72,.49,foot<.73);}
  if(duel) {
    let second=u32(-g.ground2.z);
    let at=vec2<f32>(f32(second&2047u),f32(second>>11u));
    let f=length((world-at)/vec2<f32>(23.,14.));
    if(f<1.){colour*=select(.72,.49,f<.73);}
    if(g.game_fx.x<0.){
      // A local floor marker stays visible underneath tall stacks,
      // including when both players have picked the same character.
      let first=world-g.ground2.xy;
      let other=world-at;
      let near=dot(first,first)<dot(other,other);
      let delta=select(other,first,near);
      let own=near==(g.game_fx.x> -1.5);
      let hue=select(vec3<f32>(255.,92.,76.),vec3<f32>(76.,233.,213.),own);
      let rim=abs(length(delta)-25.)*g.view.w;
      if(rim<2.1){colour*=.54;}
      if(rim<1.15){colour=mix(colour,hue,.95);}
    }
  }
  return colour;
}
