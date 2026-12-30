// Flooded Causeway. Shoreline functions and plan projection are provided by
// road.rs. Distance is positive on the paving, negative in the water.
fn cw_dist(p:vec2<f32>) -> f32 {
    var d = 96.;
    if (p.y < 232. || p.y > 548. || p.x < 169. || p.x > 1270.) {
        d = cw_shore(p);
    }
    if (p.y > 270. && p.y < 560.) {
        if (p.x > 235. && p.x < 612.) { d = min(d, -cw_west(p)); }
        if (p.x > 838. && p.x < 1195.) { d = min(d, -cw_east(p)); }
    }
    return d;
}

fn cw_cascade(v:vec2<f32>, width:f32, t:f32, base:vec3<f32>) -> vec3<f32> {
    var rgb=base;
    let q=vec2<f32>(abs(v.x),v.y);
    if(q.y>=0. && q.y<42. && q.x<width+sin(0.35*q.y-t*4.)) {
        let bands=hash2(vec2<i32>(floor(vec2<f32>(v.x*.47,(v.y-t*104.)*.076))));
        rgb=mix(vec3<f32>(28.,119.,146.),vec3<f32>(134.,251.,221.),
                .28+.3*bands+.26*sin(v.x*1.14)+.006*q.y);
        if(q.y<2. || q.x>width-1.6){rgb*=1.28;}
    }
    let spray=v-vec2<f32>(0.,41.);
    let wave=length(spray*vec2<f32>(1.,3.7));
    let fuzz=vnoise(spray+vec2<f32>(0.,-27.*t),4.);
    if(wave<width*1.74+14.) {
        let r=fract(wave*.044-t*.71);
        if(spray.y>0. && r<.084 && fuzz>.26){rgb+=vec3<f32>(47.,85.,81.);}
        if(wave<width*.82+16.*fuzz){rgb=mix(rgb,vec3<f32>(198.,255.,238.),.43+fuzz*.41);}
    }
    return rgb;
}
fn cw_water(p:vec2<f32>,d:f32,t:f32)->vec3<f32>{
    let basin=(p.x>255. && p.x<1193. && p.y>295. && p.y<518.);
    let current=p*vec2<f32>(.46,2.4);
    let wave=vnoise(current+vec2<f32>(-12.,4.)*t,13.);
    let den=vnoise(current+vec2<f32>(19.*t,0.),6.);
    let deep=vnoise(p,120.);
    let light=select(.13,.5,basin)+.19*deep+.31*wave+.105*den;
    var rgb=mix(vec3<f32>(13.,32.,53.),vec3<f32>(34.,173.,165.),floor(light*15.)/15.);
    rgb+=vec3<f32>(20.,14.,17.)*den;
    if(wave>.79 && den>.44){rgb+=vec3<f32>(45.,72.,62.);}
    let surf=abs(d+3.+2.7*sin(p.x*.08+2.35*t));
    if(surf<1.6 && den>.35){rgb+=vec3<f32>(95.,130.,111.);}
    let edge_y=29.;
    let shadow=cw_dist(p-vec2<f32>(0.,edge_y));
    if(shadow>0.) {
        let hi=floor(shadow);
        let brick=fract((p.x+floor(hi/12.)*23.)/42.);
        rgb=vec3<f32>(38.,60.,78.)*(.46+.33*deep+.011*min(hi,29.));
        if(brick<.037 || fract(hi/12.)<.1){rgb*=.59;}
        if(brick>.96){rgb*=1.27;}
        let leaf=vnoise(p*vec2<f32>(2.,.39),8.);
        if(hi>41.-leaf*29. && leaf>.58){
            rgb=mix(vec3<f32>(35.,82.,53.),vec3<f32>(99.,153.,72.),den);
        }
        if(shadow<2. && wave>.43){rgb+=vec3<f32>(41.,88.,87.);}
    }else if(d> -18.){
        rgb*=.75+.012*(-d);
    }
    if(basin){
        rgb=cw_cascade(p-vec2<f32>(429.,331.),24.,t,rgb);
        rgb=cw_cascade(p-vec2<f32>(1048.,319.),14.,t+.3,rgb);
    }
    return rgb;
}
fn cw_compass(u:vec2<f32>, r:f32, rgb:vec3<f32>)->vec3<f32>{
    let q=u*vec2<f32>(1.,1./cw_squash);
    let a=atan2(q.y,q.x+.01);
    let spoke=abs(sin(a*3.));
    let len=length(q);
    let k=len/r;
    var col=rgb;
    if(k>1.08){return col;}
    let brass=vec3<f32>(220.,165.,77.);
    let mint=vec3<f32>(108.,222.,175.);
    col*=.89;
    if(k>.76 && k<.98){col*=.75;}
    if(min(min(abs(k-.76),abs(k-.98)),abs(k-.24))*r<1.4){col=mix(col,brass,.68);}
    if(min(abs(k-.68),abs(k-1.04))*r<1.){col=mix(col,mint,.61);}
    if(abs(k-.87)+abs(sin(a*6.))*.29<.095){col=mix(col,select(brass,mint,spoke>.5),.89);}
    let petal=abs(k-.37)+spoke*.69;
    if(k>.17 && petal<.34){col=mix(col,brass,select(.3,.73,petal>.30));}
    if(dot(abs(q),vec2<f32>(1.,.73))<r*.106){col=mix(col,brass,.86);}
    return col;
}
fn causeway_colour(world:vec2<f32>)->vec3<f32>{
    let p=(world-vec2<f32>(1000.))*vec2<f32>(1.,cw_squash)+vec2<f32>(720.,414.);
    let d=cw_dist(p);
    let t=g.game_fx.y;
    let x=abs(p.x-720.);
    let stair=x<89. && p.y>699. && p.y<897.;
    if(d<0. && !stair){return cw_water(p,d,t);}
    let grit=hash2(vec2<i32>(floor(world)));
    let large=vnoise(world,45.);
    let noise=vnoise(world,8.);
    let row=floor(p.y/28.);
    let q=vec2<f32>(p.x+row*32.+18.*hash2(vec2<i32>(i32(row),23)),p.y);
    let uv=q/vec2<f32>(67.,28.);
    let cell=vec2<i32>(floor(uv));
    let panel=hash2(cell);
    let b=fract(uv)*vec2<f32>(67.,28.);
    let near_edge=min(b,vec2<f32>(67.,28.)-b);
    let bevel=min(min(near_edge.x,near_edge.y),near_edge.x+near_edge.y-2.7);
    var rgb=vec3<f32>(77.,107.,107.)+vec3<f32>(panel*13.+large*9.+noise*5.+grit*6.);
    if(bevel<.82) {rgb*=.63;}
    else if(bevel<1.9){rgb*=select(.88,1.14,b.y<3. || b.x<3.);}
    if(grit>.98 || grit<.025){rgb*=select(.83,1.14,grit>.9);}
    let split=abs(b.x-12.-panel*125.+3.*sin(b.y*.6)+2.*sin(b.y*.17));
    if(panel<.38 && split<.82 && b.y<9.+34.*panel){rgb*=.72;}
    if(bevel<3.6 && noise>.77){rgb*=.69;}
    if(panel>.73 && length(b-vec2<f32>(panel*62.,7.+panel*9.))<1.6){rgb*=.74;}

    // Wood on the east crossing, flagstones on the other two.
    if(p.x>1122. && p.x<1328. && p.y>=335. && p.y<437.){
        let plank=floor((p.y-335.)/9.);
        let y=fract((p.y-335.)/9.)*9.;
        let end=abs(abs(p.x-1225.)-90.);
        let ring=vnoise(p*vec2<f32>(.3,3.),8.);
        rgb=vec3<f32>(153.,102.,66.)*(.88+.17*hash2(vec2<i32>(i32(plank),1))+.18*ring);
        if(y<1.2){rgb*=.46;}else if(y<2.2){rgb*=1.29;}
        if(end<5.){rgb=vec3<f32>(105.,67.,42.)*(.8+.42*noise);}
        if(length(vec2<f32>(end,y-4.5))<1.7){rgb=vec3<f32>(221.,158.,69.);}
    }
    if(d<14.) {
        rgb=vec3<f32>(53.,78.,88.)*(.89+noise*.24);
        if(d>11.8 || d<2.){rgb=vec3<f32>(173.,176.,132.);}
        if(abs(d-6.)+abs(fract((p.x+p.y)/23.)-.5)*12.<2.5){rgb=vec3<f32>(116.,194.,167.);}
    }
    if(d<43. && large+noise*.53+grit*.14>0.63+d*.018){
        rgb=mix(rgb,vec3<f32>(105.,150.,60.)*(.64+noise*.5+grit*.37),.88);
        if(grit>.992){rgb=vec3<f32>(234.,222.,147.);}
    }
    let groove=abs(x-135.);
    if(p.y>264. && p.y<523. && groove<7.){
        rgb*=.80;
        if(abs(groove-4.)<1. || groove+abs(fract((p.y-267.)/23.)-.5)*24.<5.){
            rgb=mix(rgb,vec3<f32>(236.,189.,100.),.82);
        }
    }
    let rule=min(abs(p.y-232.),abs(p.y-584.));
    if(x>148. && x<313. && (rule<.88 || rule+abs(fract(x/39.)-.5)*33.<3.)){
        rgb=mix(rgb,vec3<f32>(220.,169.,86.),.72);
    }
    rgb=cw_compass(p-vec2<f32>(720.,588.),114.,rgb);
    rgb=cw_compass(p-vec2<f32>(720.,221.),80.,rgb);
    rgb=cw_compass(p-vec2<f32>(1202.,265.),54.,rgb);
    rgb=cw_compass(p-vec2<f32>(205.,409.),60.,rgb);
    if(stair || (x<81. && p.y<150.)){
        let y=fract((p.y-140.)/11.);
        rgb=vec3<f32>(74.,94.,107.)*select(.54,1.,y<.7);
        if(abs(y-.65)<.07){rgb*=1.51;}
        if(abs(x-74.)<1.6){rgb=vec3<f32>(202.,163.,100.);}
    }
    let cloud=smoothstep(.22,.74,vnoise(p+vec2<f32>(t*4.,0.),118.));
    rgb*=.91+.135*cloud;
    // Broad stone feet cast cool contact shadows toward the southeast.
    for (var i=road_posts_start[1u];i<road_posts_start[2u];i++) {
        let pier=road_posts[i];
        let delta=world-pier.xy;
        if (abs(delta.x)<100. && abs(delta.y)<135.) {
            let shade=length((delta-vec2<f32>(13.,24.))*vec2<f32>(1.,.79));
            let k=smoothstep(pier.z*.83,pier.z*1.72,shade);
            rgb*=mix(vec3<f32>(.59,.66,.72),vec3<f32>(1.),k);
            if (length(delta)<pier.z*1.32 && grit+.3*noise>1.05) {
                rgb+=vec3<f32>(14.,21.,-9.);
            }
        }
    }
    let soles=length((world-g.ground2.xy)/vec2<f32>(23.,14.));
    if(soles<1.){rgb*=select(.72,.49,soles<.73);}
    return echo_floor(world,rgb);
}

// Work in the same camera projection as the flagstones. The warm cores
// follow the braziers even when the view changes. These lights leave all
// eight dynamic light slots available for skills, impacts and the gate.
fn cw_glow(delta:vec2<f32>,size:f32)->f32{
    let r2=dot(delta,delta)/(size*size);
    return max(0.,1./(1.+r2*5.)-.09)+.53*max(0.,1.-r2*8.);
}
fn shade(pixel:vec2<f32>,colour:vec3<f32>,info:vec2<u32>)->vec3<f32>{
    var c=court_shade(pixel,colour,info);
    if(weeping_grove && g.game_fx.z!=5.){return grove_shade(pixel,c,info);}
    if(g.game_fx.z!=2.){return road_shade(pixel,c,info);}
    let w=court_position(pixel);
    let p=(w-vec2<f32>(1000.))*vec2<f32>(1.,cw_squash)+vec2<f32>(720.,414.);
    let t=g.game_fx.y;
    let q=vec2<f32>(abs(p.x-720.),p.y);
    let leaves=c.g>c.r*1.17 && c.g>c.b*1.05;
    if (leaves && (info.g & OBJECT)!=0u) {
        c=c*vec3<f32>(1.46,1.22,.93)+vec3<f32>(4.,2.,-2.);
    }
    let bank=smoothstep(565.,793.,q.x)+smoothstep(595.,864.,p.y)+1.-smoothstep(-52.,186.,p.y);
    c*=1.-.195*min(1.38,bank);
    // Sun filtering through the moving canopy, with softer light over
    // the combat lane so the charge and the thread stay easy to read.
    let sun=vec2<f32>(p.x-p.y*.39+4.*sin(t*.19),p.y*.053);
    let haze=1.-smoothstep(131.,706.,p.y);
    let rays=smoothstep(.37,.84,vnoise(sun,71.))*(.48+.52*vnoise(sun,14.));
    let shaft=rays*haze*(1.-smoothstep(340.,765.,q.x));
    let gleam=vec3<f32>(1.,.98,.83);
    c+=gleam*shaft*(31.+.074*c.g);
    let lamp=cw_glow(q-vec2<f32>(84.,101.),71.)
        +cw_glow(q-vec2<f32>(569.,212.),74.)
        +cw_glow(q-vec2<f32>(608.,512.),74.)
        +cw_glow(q-vec2<f32>(108.,668.),72.);
    let bridge=cw_glow(p-vec2<f32>(550.,340.),48.)
        +cw_glow(p-vec2<f32>(550.,418.),48.)
        +cw_glow(p-vec2<f32>(890.,330.),48.)
        +cw_glow(p-vec2<f32>(890.,387.),48.);
    let flicker=.96+.07*sin(t*4.8+.08*p.x)+.04*sin(t*11.);
    c+=vec3<f32>(137.,79.,27.)*(lamp+.70*bridge)*flicker;
    return c;
}
