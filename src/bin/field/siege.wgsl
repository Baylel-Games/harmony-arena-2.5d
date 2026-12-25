// Twin Gates. Geometry and lane centres follow siege/geography.rs.
fn tg_lane(x:f32)->f32 {
  return 600.+238.*smoothstep(40.,1200.,x)-218.*smoothstep(1470.,2160.,x);
}
fn tg_water(p:vec2<f32>)->f32 {
  let a=min(length(p-vec2<f32>(303.,-8.))-166.,length(p-vec2<f32>(490.,30.))-191.);
  let b=min(length(p-vec2<f32>(655.,-24.))-128.,length(p-vec2<f32>(1270.,16.))-159.);
  let c=min(length(p-vec2<f32>(1448.,-23.))-185.,length(p-vec2<f32>(1615.,19.))-136.);
  return min(a,min(b,c));
}
fn tg_grove(a:vec2<f32>)->f32 {
  let b=min(length(a-vec2<f32>(503.,349.))-90.,length(a-vec2<f32>(1503.,365.))-108.);
  let c=min(length(a-vec2<f32>(1662.,331.))-90.,length(a-vec2<f32>(1881.,0.))-161.);
  let d=min(length(a-vec2<f32>(227.,1060.))-121.,length(a-vec2<f32>(1915.,1080.))-126.);
  return min(min(b,c),min(d,length(a-vec2<f32>(2280.,970.))-99.));
}
fn tg_stone(world:vec2<f32>,size:vec2<f32>,shade:vec3<f32>,grain:f32,light:f32)->vec3<f32> {
  let Y=floor(world.y/size.y);
  let u=(world+vec2<f32>(floor(Y*.5)*size.x+Y*size.x*.5,0.))/size;
  let tile=fract(u)*size;
  let cell=vec2<i32>(floor(u));
  let seed=hash2(cell);
  let d=min(tile,size-tile);
  let edge=min(min(d.x,d.y),d.x+d.y-3.);
  let v=shade+vec3<f32>(seed*11.-6.+grain);
  var c=v;
  if(edge<1.6) {c*=.75;}
  else if(edge<3.1) {c*=select(.95,1.10,(d.y<d.x && tile.y>5.)||(d.x<=d.y&&tile.x<5.));}
  if(seed>.72 && tile.x>size.x*.68 && abs(tile.y-(tile.x-size.x)*.45-10.)<.81) {c*=.83;}
  return c*light;
}

fn twin_floor(world:vec2<f32>)->vec3<f32> {
  let u=world-vec2<f32>(1000.);
  let a=abs(u);
  let t=g.shadow.z;
  let wisps=vnoise(world+vec2<f32>(71.,-82.),131.);
  let micro=hash2(vec2<i32>(floor(world/1.6)));
  let growth=vnoise(world,45.);
  let grain=vnoise(world,8.)*8.+micro*6.+growth*10.-12.;
  let slate=vec3<f32>(96.,118.,128.) + vec3<f32>(floor(wisps*5.)*2.-4.);
  let charcoal=vec3<f32>(46.,59.,66.);
  let edge_gold=vec3<f32>(198.,163.,100.);
  let team=select(vec3<f32>(65.,206.,200.),vec3<f32>(248.,98.,76.),(u.x>0.)!=(g.shadow.w>0.5));
  let border=max(max(a.x-3100.,a.y-1250.),(a.x+a.y-3540.)*.7071);
  let bridge=min(a.x,abs(a.x-948.));
  let island=tg_water(vec2<f32>(a.x,u.y))+growth*7.-3.5+grain*.19;
  let rough=wisps*53.+growth*32.+grain*.61-42.;
  if(border+rough>18.) {
    // Layered mist behind the tree line.
    let edge=1.-smoothstep(47.,390.,border+rough);
    let far=vec3<f32>(12.,29.,45.)+wisps*vec3<f32>(13.,18.,24.);
    let hills=vec3<f32>(22.,52.,53.)+growth*vec3<f32>(16.,29.,15.);
    let brush=clamp(.65*growth+.45*wisps+grain*.012,0.,1.);
    let mist=vec3<f32>(6.,17.,22.)*floor(4.*brush)*.19;
    var c=mix(far,hills,edge*.68) + mist;
    if(brush>.65 && edge>.33){c*=1.14;}
    return c;
  }
  if(island<0.) {
    let q=world*vec2<f32>(.56,1.7);
    let wind=vnoise(q+vec2<f32>(t*9.,t*3.),21.);
    let tide=round((sin(u.x*.029+t*1.6)+sin(u.y*.045-t*.92))*2.);
    let shallow=clamp(1.+(island+wind*12.+tide)/116.,0.,1.);
    let bed=vec3<f32>(18.,61.,82.);
    let shore=vec3<f32>(48.,146.,146.);
    let bank= -island;
    let surf=wind*7.+tide;
    var water=mix(bed,shore,shallow)+vec3<f32>(grain*.32+floor(wind*5.)*2.);
    let ripple=fract((u.y+t*2.+tide*.41+4.*wind)/13.);
    if(ripple<.12 && micro+wind>1.17){water+=vec3<f32>(12.,27.,28.);}
    if(bank<11.+surf+growth*7.){
      water=mix(water,vec3<f32>(132.,199.,175.),.38);
    }
    if(abs(bank-16.-tide*1.6-wind*13.)<1.6 && micro>.51){
      water+=vec3<f32>(38.,63.,61.);
    }
    if(bank < 4. || bridge<116.){water*=.53;}
    if(bridge<155. || a.x>1370.) {water*=.89;}
    // Warm shafts from the four posts on each side of the bridge.
    let dy=min(abs(a.y-151.),abs(a.y-48.));
    let shine=1.-smoothstep(8.,74.,length(vec2<f32>(bridge-107.,dy*.67)));
    water+=vec3<f32>(80.,53.,14.)*shine*shine*(.5+wind);
    if(shine>.32 && ripple<.17){water+=vec3<f32>(78.,64.,33.)*shine;}
    if(a.y>125. && bridge>157.){
      let pebble=vnoise(world,8.)+.16*micro;
      if(bank<31. && pebble>.80){water=mix(water,vec3<f32>(66.,112.,100.),.82);}
      if(bank<14. && pebble>.78){water=mix(water,vec3<f32>(156.,167.,129.),.68);}
    }
    return water;
  }

  let stone=tg_stone(world,vec2<f32>(56.,38.),slate,grain,1.);
  let altar=length(a-vec2<f32>(2680.,0.));
  let fountain=length(a-vec2<f32>(2890.,0.));
  let axis=tg_lane(a.x);
  let arc=(a-vec2<f32>(2160.,0.))/vec2<f32>(520.,620.);
  let slope=(tg_lane(a.x+2.)-tg_lane(a.x-2.))*.25;
  let signedRoad=select((a.y-axis)*inverseSqrt(1.+slope*slope),(length(arc)-1.)*570.,a.x>2160.);
  let path=abs(signedRoad);
  let center=vec2<f32>(948.,338.);
  let camp=length(a-center);
  let grove=tg_grove(a);
  let trails=min(bridge,abs(a.x-2312.+a.y*.195));
  let clump=hash2(vec2<i32>(floor(world/6.)));
  let shade=clamp(wisps*1.25+growth*.49-.42,0.,1.);
  let clover=vnoise(world+vec2<f32>(11.,19.),20.);
  let lawns=mix(vec3<f32>(31.,75.,66.),vec3<f32>(75.,122.,74.),shade)+grain*.87+
            vec3<f32>(4.,13.,1.)*(clover-.50);
  // Shift colour with the canopy. Fine leaf litter gathers around
  // exposed roots and lane shoulders, away from the readable centre.
  let autumn=smoothstep(120.,985.,u.y);
  let underwood=1.-smoothstep(10.,224.,grove+rough);
  let shadeNorth=vec3<f32>(-3.,1.,7.)*(1.-smoothstep(-912.,-215.,u.y));
  var c=lawns+shadeNorth+autumn*vec3<f32>(15.,3.,-4.)*(.44+growth+underwood*.75);
  let leaves=clump>.68 && micro>.73 && (underwood>.41 || (growth>.58 && clover>.48));
  if(leaves && path>113. && camp>134.) {
    let gold=mix(vec3<f32>(147.,91.,50.),vec3<f32>(236.,183.,69.),micro);
    let bud=select(vec3<f32>(137.,181.,112.),vec3<f32>(177.,164.,210.),clump>.9);
    c=mix(c,mix(bud,gold,autumn),.29+.35*underwood);
  }
  if(clump>.81 && micro>.45){c+=vec3<f32>(7.,14.,2.);}
  if(clump<.04 && micro>.43){c*=.81;}
  if(micro>.991 && growth>.61){c=mix(c,vec3<f32>(226.,193.,109.),.73);}
  if(path>191. && clump>.84 && growth>.64 && micro>.68){
    c=mix(c,vec3<f32>(146.,161.,91.),.51);
  }
  // Narrow, broken earth paths from each river crossing to the two lanes.
  let trail=abs(trails-12.*sin(a.y*.021)-rough*.46);
  let sand=vec3<f32>(126.,111.,79.)+grain+growth*vec3<f32>(20.,14.,10.);
  if(a.y<axis+55.){
    let dust=1.-smoothstep(31.,99.,trail+grain*.55);
    c=mix(c,sand,dust*.73);
    if(trail<36. && growth>.62 && micro>.8){c+=vec3<f32>(20.,17.,12.);}
  }
  // Dressed paths follow the bend. Large patches of joints and moss wear
  // away into sand toward the edges instead of forming a rectangular grid.
  if(path<216.) {
    let edge=path+rough*.43+grain*.68;
    let laneMask=1.-smoothstep(93.,170.,edge);
    let warp=vec2<f32>(growth,clover)*5.;
    let longitudinal=select(a.x,2160.+570.*atan2(arc.x,arc.y+.001),a.x>2160.);
    let slab=tg_stone(vec2<f32>(longitudinal,signedRoad)+warp,vec2<f32>(53.,37.),
                     vec3<f32>(121.,132.,132.),grain,.96);
    let pale=mix(sand,slab,smoothstep(.16,.76,clover*.42+growth*.57+wisps*.26));
    let hard=1.-smoothstep(72.,121.,edge);
    var road=mix(sand*.95,pale,hard*.84);
    if(abs(path-92.)<2.1 && growth>.25){road*=.73;}
    if(abs(path-88.)<1.6 && growth>.38){road=mix(road,edge_gold,.83);}
    if(path<86.) {road*=.95+.09*(1.-path/86.);}
    if(path<24. && a.x<2160. && a.x>159.){
      let dx=abs(fract((a.x-path*.73+40.)/268.)-.5)*268.;
      if(dx<3.6){road=mix(road,team,.42);}
      else if(dx>9.&&dx<11.&&path<13.){road=mix(road,edge_gold,.68);}
    }
    c=mix(c,road,laneMask);
  }
  if(island<32.) {
    let rim=vec3<f32>(126.,134.,99.)+grain+growth*14.;
    c=mix(c,rim,1.-smoothstep(3.,29.,island+grain));
    if(island<5.){c*=.59;}
    if(island>5.&&island<8.){c*=1.21;}
  }
  // Timber crossings with a bronze compass in the middle.
  if(bridge<123. && a.y<224.){
    let cut=(1.-smoothstep(160.,224.,a.y))*(1.-smoothstep(99.,120.,bridge));
    var walk=tg_stone(world.yx,vec2<f32>(22.,106.),vec3<f32>(123.,98.,76.),grain,1.);
    let slat=fract((a.y+2.)/17.);
    if(slat<.08){walk*=.72;}
    if(bridge>89.){walk*=.64;}
    if(abs(bridge-93.)<2.2||abs(bridge-100.)<2.5){walk=mix(walk,edge_gold,.71);}
    if(abs(a.y-151.)<6.){walk*=.66;}
    if(abs(a.y-151.)<2.){walk=mix(walk,edge_gold,.75);}
    let span=length(vec2<f32>(bridge,a.y));
    if(span<65.){
      let spokes=abs(sin(4.*atan2(a.y,bridge+.001)));
      walk=mix(walk,vec3<f32>(44.,63.,74.)+grain,.78);
      if(abs(span-61.)<1.6||abs(span-54.)<1.1){walk=mix(walk,edge_gold,.85);}
      if(span<53. && abs(span+35.*spokes-50.)<2.8){walk=mix(walk,edge_gold,.72);}
      if(span<15.-4.*spokes){walk=mix(walk,vec3<f32>(69.,195.,181.),.75);}
    }
    let post=length(vec2<f32>(bridge-107.,min(abs(a.y-151.),abs(a.y-48.))));
    walk+=vec3<f32>(52.,35.,13.)*max(0.,1.-post/62.);
    c=mix(c,walk,cut);
  }
  // Ochre clearings and a broken ring of inset stones.
  if(camp<169.){
    let theta=atan2(a.y-center.y,a.x-center.x+.001);
    let rim=camp+3.*sin(theta*8.)+grain*.14;
    let ground=vec3<f32>(126.,102.,73.)+growth*vec3<f32>(29.,24.,16.)+grain;
    c=mix(c,ground,.93*(1.-smoothstep(91.,155.,camp+rough*.59)));
    if(abs(rim-107.)<7. && fract(theta*3.82)>.21) { c=stone*.79; }
    if(abs(rim-97.)<1.5 || abs(rim-81.)<1.1) {c=mix(c,edge_gold,.73);}
    if(abs(camp-88.)+abs(sin(6.*theta))*17.<7.){c=edge_gold;}
  }
  // Dark mulch unifies the boulders and the rooted forest clusters.
  c=mix(c,c*vec3<f32>(.50,.62,.62),1.-smoothstep(-2.,64.,grove+rough*.67));
  let base=min(altar-227.,fountain-165.);
  if(base<14.){
    let rad=atan2(a.y,a.x-2680.+.001);
    var pad=mix(stone,vec3<f32>(65.,81.,90.),.56);
    if(abs(base)<10. || abs(base+28.)<2.){pad*=.61;}
    if(abs(base+6.)<2.){pad=mix(pad,edge_gold,.79);}
    if(altar<157.) {
      let leaf=abs(altar-102.)+abs(sin(rad*6.))*47.;
      pad*=.8;
      if(leaf<42.){pad=mix(pad,team,.23);}
      if(abs(leaf-38.)<1.8){pad=mix(pad,edge_gold,.77);}
      if(abs(altar-94.)<3. || abs(altar-149.)<2.){pad=edge_gold*.88;}
    }
    if(fountain<115.) {
      pad=mix(pad,team,.15);
      if(abs(fountain-107.)<2.1||abs(fountain-95.)<1.5){pad=mix(team,edge_gold,.46);}
      let d=abs(a-vec2<f32>(2890.,0.));
      if(max(d.x,d.y)<24.&&min(d.x,d.y)<6.){pad=mix(pad,team,.62);}
    }
    c=mix(c,pad,1.-smoothstep(0.,14.,base));
  }
  let nearest=select(640.,select(1400.,2160.,a.x>1780.),a.x>1020.);
  let near_post=a-vec2<f32>(nearest,tg_lane(nearest)+58.);
  let socket=length(near_post);
  if(socket<82.) {
    let studs=abs(sin(atan2(near_post.y,near_post.x+.001)*8.));
    c=mix(c,charcoal,.57);
    if(abs(socket-78.)<1.6||abs(socket-63.)<1.8){c=edge_gold*.90;}
    if(abs(socket-70.)+studs*13.<4.8){c=team*.78;}
    if(socket<52.){c*=.75;}
  }
  let nearLamp=min(length(a-vec2<f32>(2651.,234.)),length(a-vec2<f32>(1940.,960.)));
  let aureole=max(0.,1.-nearLamp/110.);
  c+=mix(team,vec3<f32>(233.,169.,98.),.39)*aureole*aureole*(.31+.041*sin(t*4.2));
  c*=1.-.53*smoothstep(-84.,22.,border+rough);
  return c;
}
