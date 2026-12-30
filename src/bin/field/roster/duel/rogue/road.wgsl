// The Old Road uses the same north-up projection as collision, route
// finding and the map. Signed distances are positive on the paving.
const road_brass=vec3<f32>(223.,160.,80.);
const road_ice=vec3<f32>(77.,235.,237.);
const road_plum=vec3<f32>(177.,100.,249.);
const road_fire=vec3<f32>(249.,93.,32.);

fn road_grit(q:vec2<f32>)->f32{
    return hash2(vec2<i32>(floor(q)));
}
fn road_cut(q:vec2<f32>,size:vec2<f32>,s:f32)->f32{
    let row=floor(q.y/size.y);
    let uv=(q+vec2<f32>(row*size.x*s,0.))/size;
    let b=fract(uv)*size;
    let h=road_grit(uv);
    let n=vnoise(q,6.);
    let d=min(b,size-b);
    let e=min(min(d.x,d.y),d.x+d.y-2.7-h*2.);
    var v=.853+.113*h+.11*n+.105*road_grit(q);
    if(e<.79){v*=.66;}
    else if(e<1.78){v*=select(.87,1.14,b.y<3. || b.x<3.);}
    if(e<4.2 && n>.71){v*=.78;}
    let chip=abs(b.x-h*size.x-8.-3.*sin(b.y*.39)-sin(b.y*1.12));
    if(h<.27 && chip<.79 && b.y<8.+h*size.y){v*=.65;}
    return v;
}
fn road_face(p:vec2<f32>,rise:f32,stone:vec3<f32>)->vec3<f32>{
    let band=floor(rise/14.);
    let uv=vec2<f32>(p.x+band*25.,rise)/vec2<f32>(51.,14.);
    var c=stone*(.76+.31*road_grit(uv)+.11*road_grit(p));
    if(fract(uv.x)<.039 || fract(uv.y)<.105){c*=.4;}
    if(fract(uv.x)>.95 || fract(uv.y)>.91){c*=1.24;}
    return c;
}
fn road_steps(p:vec2<f32>,base:vec3<f32>)->vec3<f32>{
    let y=fract((p.y-140.)/12.);
    let x=abs(p.x-720.);
    var c=base*select(.54,1.,y<.72);
    if(y>.61 && y<.74){c*=1.42;}
    if(x>75.){c*=.68;}
    if(abs(x-74.)<1.6){c=road_brass;}
    if(abs(x-82.)<1.6){c=road_brass*.56;}
    return c;
}
fn road_laid(p:vec2<f32>,d:f32,rgb:vec3<f32>,trim:vec3<f32>)->vec3<f32>{
    if(d>15.){return rgb;}
    var c=rgb*.7;
    let k=abs(fract((p.x+p.y*.76)/25.)-.5);
    if(k>.461){c*=.5;}
    if(d>13. || d<2.){c=mix(c,trim,.81);}
    if(abs(d-7.5)+k*17.<3.4){c=trim;}
    return c;
}

// Windmill Terrace. The wagon lanes meet in a mosaic of four sails.
// Below the dry stone retaining wall the fields run down into mist.
fn terrace(p:vec2<f32>,t:f32)->vec3<f32>{
    let d=cw_terrace(p);
    let q=p-vec2<f32>(720.,399.);
    let x=abs(q.x);
    let n=vnoise(p,7.);
    let f=road_grit(p);
    if(d<0.) {
        let below=cw_terrace(p-vec2<f32>(0.,53.));
        if(below>0.){
            let moss=vnoise(p*vec2<f32>(1.,.24),6.);
            var wall=road_face(p,below,vec3<f32>(78.,64.,59.));
            if(below>54.-moss*29. && moss>.41){
                wall=mix(vec3<f32>(34.,83.,60.),vec3<f32>(124.,158.,68.),n);
            }
            return wall;
        }
        let v=vec2<f32>(p.x+p.y*.53,p.y-p.x*.183)/vec2<f32>(194.,62.);
        let h=road_grit(v);
        let b=abs(fract(v)-.5);
        var valley=mix(vec3<f32>(69.,105.,66.),vec3<f32>(198.,166.,74.),h);
        valley*=.77+.3*abs(sin(v.y*41.+v.x*3.))+.16*n;
        if(max(b.x,b.y)>.466-.056*n){valley*=.51;}
        let fog=1.-smoothstep(-230.,-43.,d);
        return mix(valley,vec3<f32>(124.,176.,186.),.29+fog*.61);
    }
    let h=vnoise(p,48.);
    let straw=vec3<f32>(181.,157.,111.);
    let grass=mix(vec3<f32>(55.,108.,68.),vec3<f32>(139.,163.,65.),h);
    var c=grass*(.83+n*.22+f*.23);
    let footpath=abs(q.y+26.*sin(p.x*.008)+29.);
    let fork=abs(x-1.42*q.y-36.);
    let west=abs(x+1.89*q.y-35.);
    let r=length(q*vec2<f32>(1.,1.62));
    let lane=min(x-93.,min(footpath-44.,min(fork-88.,west-77.)));
    let edge=min(lane,r-216.)+.61*(14.-min(14.,d));
    let broken=edge-22.*h-12.*n-7.*f;
    if(broken<7. && d>5.){
        let s=road_cut(p,vec2<f32>(61.,26.),.5);
        let road=mix(vec3<f32>(138.,131.,113.),straw,h*.84)*s;
        c=mix(road,c,smoothstep(-20.,6.,broken+.27*max(0.,14.-d)));
        if(lane<0. && abs(x-82.)<3. && r>220.){c*=.76;}
        if(abs(x-77.)<1.4 && r>220.){c=mix(c,road_brass,.65);}
    }
    if(edge>9.){
        if(f>.96 || f<.045){c*=select(.73,1.25,f>.5);}
        if(f>.982 && n>.66){c=vec3<f32>(253.,225.,145.);}
        if(f<.007 && n<.22){c=vec3<f32>(227.,182.,211.);}
        if(n>.63 && f>.63){c.g+=14.;}
    }
    if(d<12.){c=road_laid(p,d,c,vec3<f32>(197.,184.,124.));}
    if(r<212.){
        let a=atan2(q.y*1.62,q.x+.01);
        let k=abs(fract(a*.63662+1.+r*.001)-.5);
        if(r>184.){c*=.78;}
        if(min(abs(r-210.),abs(r-186.))<1.87){c=road_brass;}
        if(abs(r-197.)+abs(fract(a*5.093)-.5)*39.<7.){c=vec3<f32>(253.,218.,116.);}
        if(r<162. && r>44. && k<.093+r*.00042){
            c=mix(c,vec3<f32>(92.,93.,71.),.52);
            if(k>.080+r*.00042 || abs(r-160.)<2.){c=road_brass;}
        }
        if(r<52.){c=cw_compass(q,48.,c);}
    }
    let shadow=vnoise(p+vec2<f32>(-14.*t,0.),127.);
    return c*(.85+.22*shadow);
}


// The Sunken Vault. Receding galleries and narrow falling flecks give the
// shaft depth. The dark gap is visible between both walkable crescents.
fn road_abyss(p:vec2<f32>,d:f32,t:f32)->vec3<f32>{
    let q=p-vec2<f32>(720.,403.);
    let r=length(q*vec2<f32>(.91,1.35));
    let ray=abs(q.x)*.038+t*.29;
    let mist=vnoise(p+vec2<f32>(sin(ray)*7.,t*18.),33.);
    let delta=p-vec2<f32>(0.,28.);
    let down=cw_rift(delta);
    var c=vec3<f32>(11.,8.,33.)+vec3<f32>(26.,31.,59.)*mist;
    if(down<0.){
        c=road_face(p,-down,vec3<f32>(56.,53.,97.));
        if(-down<2.){c+=road_plum*.4;}
    } else {
        let w=length((q-vec2<f32>(0.,61.))*vec2<f32>(1.,2.));
        let grad=smoothstep(3.,169.,w);
        let ring=fract((w+11.)/42.);
        c=vec3<f32>(16.,11.,37.)+vec3<f32>(42.,22.,78.)*grad*grad;
        if(ring>.82 && w<175.){c+=road_plum*grad*select(.095,.41,ring>.963);}
        c+=vec3<f32>(36.,18.,95.)*smoothstep(.42,.93,mist);
        let veins=vnoise((p+vec2<f32>(0.,-t*48.))*vec2<f32>(3.,.18),9.);
        if(veins>.78){c+=vec3<f32>(28.,53.,111.)*grad;}
        if(road_grit(floor(p-vec2<f32>(0.,t*33.)))>.9987){c+=road_ice*.66;}
    }
    let rim=exp(-d*.062);
    return c+road_plum*rim*.23+vec3<f32>(6.,11.,21.)*smoothstep(41.,156.,r);
}
fn vault(p:vec2<f32>,t:f32)->vec3<f32>{
    let d=cw_cavern(p);
    let well=cw_rift(p);
    if(well>0.){return road_abyss(p,well,t);}
    if(d<0.){
        let near=cw_cavern(p-vec2<f32>(0.,74.));
        if(near>0.){
            var rock=road_face(p,near,vec3<f32>(38.,34.,71.));
            if(near>41. && abs(fract((p.x+21.)/86.)-.5)<.029){rock+=road_ice*.37;}
            return rock*smoothstep(-7.,64.,near);
        }
        let haze=vnoise(p+vec2<f32>(t*7.,t*3.),96.);
        return vec3<f32>(10.,13.,31.)+vec3<f32>(33.,24.,56.)*haze;
    }
    let q=p-vec2<f32>(720.,404.);
    let scale=vec2<f32>(1.,1./cw_squash);
    let n=vnoise(p,81.);
    let s=road_cut(p,vec2<f32>(66.,37.),.5);
    var c=mix(vec3<f32>(45.,57.,86.),vec3<f32>(78.,92.,124.),n)*s;
    let r=length(q*scale);
    let h=abs(q.x);
    let dist=-well;
    let lo=vec3<f32>(141.,146.,204.);
    let a=atan2(q.y*scale.y,q.x+.01);
    let lod=abs(fract(a*7.63944)-.5);
    if(dist<33.){
        c*=.77;
        if(dist<14.){c=road_laid(p,dist,c,road_ice*.89);}
        if(abs(dist-30.)<1.38){c=lo;}
        if(abs(dist-21.)+lod*14.<3.8){c=road_plum;}
        c+=road_plum*.27*exp(-dist*.055);
    }
    if(abs(r-249.)<8. || abs(r-387.)<6.){
        c*=.74;
        if(lod>.39){c+=lo*.45;}
    }
    if(min(abs(r-259.),abs(r-380.))<1.21){c=mix(c,lo,.62);}
    let spur=abs(abs(q.y)-154.)+smoothstep(213.,333.,h)*21.;
    if(spur<8. && h>97.){
        c*=.68;
        if(abs(spur-5.8)<1.17){c=lo*.84;}
        if(spur+abs(fract(h*.041)-.5)*22.<4.){c=road_ice*.81;}
    }
    if(h>163. && abs(q.y)<16. && h<266.){
        let steps=abs(fract((h+t*20.+abs(q.y))/24.)-.5);
        if(steps<.112){c=mix(c,road_ice,.52);}
    }
    let wave=sin(a*8.+t)*.5+.5;
    c+=road_plum*exp(-dist*.027)*(.19+.15*wave);
    if(d<15.){c=road_laid(p,d,c,lo*.87);}
    return c;
}


// Cinder Rampart. The warm iron track links the pressure plates. A
// cold basalt deck keeps the red warnings legible above the active moat.
fn road_lava(p:vec2<f32>,d:f32,t:f32)->vec3<f32>{
    let y=p.y-t*15.;
    let flow=vec2<f32>(p.x+sin(p.y*.025+t)*4.,y*1.72);
    let pool=vnoise(flow,46.);
    let veins=vnoise(flow+vec2<f32>(t*14.,0.),12.);
    let foam=vnoise(p*.74+vec2<f32>(0.,-t*3.),5.);
    let a=pool*.54+veins*.29+foam*.17;
    var c=vec3<f32>(68.,37.,50.);
    if(a>.35){
        c=mix(vec3<f32>(156.,37.,23.),vec3<f32>(255.,134.,34.),smoothstep(.42,.76,a));
        if(a>.68 || a<.373){c=vec3<f32>(255.,189.,63.);}
    }
    let b=cw_keep(p-vec2<f32>(0.,51.));
    if(b>0.){
        c=road_face(p,b,vec3<f32>(61.,46.,58.));
        c+=road_fire*(1.-smoothstep(-2.,29.,b))*.66;
        if(b<2.8+veins*3.){c+=road_brass*.58;}
    } else {
        c*=.93-.4*smoothstep(50.,188.,-d);
    }
    return c;
}
fn rampart(p:vec2<f32>,t:f32)->vec3<f32>{
    let d=cw_keep(p);
    if(d<0.){return road_lava(p,d,t);}
    let q=p-vec2<f32>(720.,404.);
    let x=abs(q.x);
    let y=abs(q.y);
    let n=vnoise(p,68.);
    var steel=mix(vec3<f32>(61.,60.,71.),vec3<f32>(105.,91.,90.),n);
    let slab=road_cut(p,vec2<f32>(80.,39.),0.);
    var c=steel*slab;
    if(x<97. && y>54.){
        c*=.87;
        let v=abs(x-79.);
        if(v<5.){c*=.6;}
        if(v<1.6){c=road_brass*.8;}
        if(v+abs(fract(q.y/32.)-.5)*24.<5.){c=road_brass;}
        if(x<44. && y>81. && y<247.){
            let h=abs(fract((q.y+x*.48)/46.)-.5)*46.;
            if(h<3.){c=mix(c,road_brass,.38);}
        }
    }
    if(x<490. && y<52.){
        c*=vec3<f32>(1.2,.92,.81);
        let yedge=abs(y-42.);
        if(yedge<6.){c*=.55;}
        if(abs(yedge-4.1)<1.23){c=road_brass*.63;}
        if(yedge+abs(fract(q.x/19.)-.5)*27.<3.8){c=road_brass;}
        let socket=abs(fract((x+y*1.16)/48.)-.5);
        if(y<16. && socket<.16){c=mix(c,road_brass,.34);}
    }
    if(y>66. && x>136. && x<324.){
        let s=max(abs(x-230.),abs(y-124.)*1.74);
        if(s<92.){c*=.81;}
        if(min(abs(s-87.),abs(s-68.))<1.9){c=road_brass*.72;}
        if(s<74. && abs(abs(x-230.)-abs(y-124.)*1.7)<2.){c+=road_brass*.36;}
    }
    if(d<15.){c=road_laid(p,d,c,road_brass*.83);}
    return c+road_fire*exp(-d*.022)*(.21+.08*sin(p.x*.014+t));
}


// Autumn Court. A gilded bell flower occupies the centre of the dancing
// floor. The diagonal grooves connect the four possible counterchimes.
fn autumn(p:vec2<f32>,t:f32)->vec3<f32>{
    let d=cw_court(p);
    let q=p-vec2<f32>(720.,402.);
    let n=vnoise(p,65.);
    let f=road_grit(p);
    if(d<0.){
        let near=cw_court(p-vec2<f32>(0.,43.));
        if(near>0.){return road_face(p,near,vec3<f32>(86.,52.,61.));}
        let ripples=vnoise(p*vec2<f32>(.31,2.1)+vec2<f32>(t*5.,t*7.),11.);
        var pool=vec3<f32>(26.,32.,59.)+vec3<f32>(33.,51.,45.)*n;
        pool+=vec3<f32>(97.,48.,29.)*ripples*ripples;
        if(ripples>.77 && f>.29){pool+=vec3<f32>(102.,57.,26.);}
        return pool;
    }
    let h=vec2<f32>(q.x,q.y/.58);
    let r=length(h);
    let a=atan2(h.y,h.x+.01);
    let petal=abs(sin(a*4.));
    let thread=abs(sin(a*8.));
    let x=abs(q.x);
    let y=abs(q.y);
    let gold=vec3<f32>(245.,172.,84.);
    var c=mix(vec3<f32>(88.,66.,84.),vec3<f32>(143.,94.,99.),n);
    c*=road_cut(p,vec2<f32>(64.,32.),.5);
    if(r>527.){c*=.78;}
    if(r>480. && r<527.){
        c*=vec3<f32>(.74,.56,.67);
        let k=abs(fract(a*5.09296)-.5);
        if(k*95.+abs(r-505.)<10.){c=gold;}
        if(abs(r-506.)<1.){c=gold*.69;}
    }
    let band=min(abs(r-523.),abs(r-488.));
    let cut=min(abs(r-366.),abs(r-207.));
    if(band<2.8 || cut<1.6){c=mix(c,gold,select(.49,.84,band<4.));}
    if(abs(cut-9.)<.91 || abs(band-7.)<1.1){c=mix(c,gold,.46);}
    let groove=abs(y-x*.391);
    if(groove<1.28 && r<490. && r>199.){c=mix(c,gold,.43);}
    if(r<466. && r>202. && x<45.){
        c*=vec3<f32>(1.21,.8,.71);
        let knot=abs(fract(q.y/32.)-.5)*32.+x*.42;
        if(abs(knot-15.)<1.2 || abs(x-41.)<1.3){c=mix(c,gold,.55);}
    }
    if(r<171.){
        c*=.84;
        let v=abs(r-86.)+petal*99.;
        if(v<73. && r>18.){
            c=mix(c,road_brass,.38);
            if(v>67. || petal<.035){c=mix(c,gold,.59);}
        }
        if(abs(r-148.)<1.67 || abs(r-165.)<1.68){c=mix(c,gold,.68);}
        if(abs(r-156.)+thread*57.<11.){c=gold*.86;}
        if(r<31.){c=gold*select(.53,.87,r<18. || r>27.);}
    }
    let leaf=vnoise(p,13.);
    if(d<14.){c=road_laid(p,d,c,gold*.94);}
    if(leaf>.45+d*.0019 && f>.72){
        let w=road_grit(p/vec2<f32>(3.,2.));
        c=mix(c,select(vec3<f32>(214.,61.,29.),gold,w>.75),.7);
    }
    return c;
}


// Lights belong to the projected plan, including during follow-camera
// motion. The skill and impact lights remain available to Susuki.
fn road_colour(world:vec2<f32>)->vec3<f32>{
    if(weeping_grove && g.game_fx.z!=5.){return grove_colour(world);}
    if(g.game_fx.z==2.){return causeway_colour(world);}
    let p=(world-vec2<f32>(1000.))*vec2<f32>(1.,cw_squash)+vec2<f32>(720.,414.);
    let mode=u32(g.game_fx.z);
    let time=g.game_fx.y;
    var c:vec3<f32>;
    switch mode{
        case 1u:{ c=terrace(p,time); }
        case 3u:{ c=vault(p,time); }
        case 4u:{ c=rampart(p,time); }
        case 5u:{ c=autumn(p,time); }
        case 6u:{ c=moonwake(p,time); }
        case 7u:{ c=loomworks(p,time); }
        case 8u:{ c=ashen_cloister(p,time); }
        case 9u:{ c=foundry(p,time); }
        default:{ c=cathedral(p,time); }
    }
    let x=abs(p.x-720.);
    let stair=select(700.,649.,mode==7u);
    if(mode!=10u && ((p.y>stair && p.y<944. && x<86.) || (p.y>64. && p.y<153. && x<78.))){
        var tint=vec3<f32>(98.,78.,82.);
        if(mode==3u){tint=vec3<f32>(67.,79.,113.);}
        if(mode==1u){tint=vec3<f32>(138.,131.,119.);}
        if(mode==6u){tint=vec3<f32>(115.,97.,127.);}
        if(mode==7u){tint=vec3<f32>(81.,106.,111.);}
        if(mode==8u){tint=vec3<f32>(138.,135.,144.);}
        c=mix(road_steps(p,tint),c,smoothstep(749.,944.,p.y));
    }
    {
        let first=road_posts_start[mode-1u];
        for (var i=first;i<road_posts_start[mode];i++) {
            let post=road_posts[i];
            let delta=world-post.xy;
            if (abs(delta.x)<102. && abs(delta.y)<143.) {
                let v=length((delta-vec2<f32>(11.,24.))*vec2<f32>(1.,.79));
                let k=smoothstep(post.z*.8,post.z*1.71,v);
                c*=mix(vec3<f32>(.5,.57,.67),vec3<f32>(1.),k);
                if(mode==3u){c+=road_plum*.11*(1.-k);}
                if(mode==4u && i>first+1u){c+=road_fire*.29*(1.-k);}
            }
        }
    }
    let foot=length((world-g.ground2.xy)/vec2<f32>(23.,14.));
    if(foot<1.){c*=select(.72,.49,foot<.73);}
    return echo_floor(world,c);
}

fn road_shade(pixel:vec2<f32>,colour:vec3<f32>,info:vec2<u32>)->vec3<f32>{
    if(g.game_fx.z<1. || g.game_fx.z>10.){return colour;}
    let mode=u32(g.game_fx.z);
    let w=court_position(pixel);
    let p=(w-vec2<f32>(1000.))*vec2<f32>(1.,cw_squash)+vec2<f32>(720.,414.);
    let t=g.game_fx.y;
    let q=vec2<f32>(abs(p.x-720.),p.y);
    let vignette=max(smoothstep(491.,798.,q.x),smoothstep(257.,456.,abs(p.y-401.)));
    var c=colour*(1.-vignette*.31);
    let solid=(info.g & OBJECT)!=0u;
    var warm=vec3<f32>(161.,84.,24.);
    var core=0.;
    let flicker=.98+.062*sin(t*4.8+.08*p.x)+.05*sin(t*11.);
    for(var i=road_lights_start[mode-1u];i<road_lights_start[mode];i++){
        let lamp=road_lights[i];
        let h=lamp.z*1.8;
        core+=cw_glow(p-lamp.xy+vec2<f32>(0.,h),lamp.z*3.1);
    }
    if(mode==1u || mode==5u){
        let dir=vec2<f32>(p.x+p.y*.46+12.*sin(t*.19),p.y*.051);
        let sun=smoothstep(.33,.86,vnoise(dir,61.))*(.44+.56*vnoise(dir,17.));
        let haze=1.-smoothstep(81.,650.,p.y);
        let gleam=select(vec3<f32>(1.,.91,.54),vec3<f32>(1.,.66,.35),mode==5u);
        if(mode==1u && solid && c.g>1.17*c.r && c.g>1.12*c.b){
            c=c*vec3<f32>(1.32,1.21,.85)+vec3<f32>(14.,8.,0.);
        }
        if(mode==5u && solid && c.r>1.7*c.g && c.r>1.23*c.b){
            c*=vec3<f32>(1.18,1.19,.96);
        }
        c+=gleam*sun*haze*(31.+.059*c.g);
    }
    if(mode==3u){
        warm=vec3<f32>(46.,109.,187.);
        let glint=cw_glow(q-vec2<f32>(382.,165.),102.)+cw_glow(q-vec2<f32>(404.,487.),94.);
        c+=vec3<f32>(87.,46.,154.)*glint*(.94+.14*sin(t*2.7));
        let haze=smoothstep(0.,250.,q.x)*(1.-smoothstep(275.,517.,q.x));
        c+=vec3<f32>(4.,2.,11.)*haze;
    }
    if(mode==4u){
        let light=cw_glow(q-vec2<f32>(230.,463.),109.);
        c+=vec3<f32>(188.,80.,25.)*light*flicker;
        c+=vec3<f32>(22.,4.,.5)*vignette;
    }
    if(mode==6u){
        warm=vec3<f32>(155.,53.,126.);
        let gleam=vnoise(vec2<f32>(p.x+p.y*.34+t*3.,p.y*.09),71.);
        c+=vec3<f32>(17.,34.,44.)*smoothstep(.41,.83,gleam)*(1.-smoothstep(41.,698.,p.y));
        if(solid && c.b>c.g*1.35 && c.r>c.g*1.26){c*=vec3<f32>(1.21,1.,1.16);}
    }
    if(mode==7u){
        warm=vec3<f32>(21.,149.,178.);
        c+=vec3<f32>(5.,25.,32.)*vignette;
    }
    if(mode==8u){
        let shaft=vec2<f32>(p.x+.27*p.y+7.*sin(t*.19),p.y*.07);
        let sun=smoothstep(.35,.91,vnoise(shaft,60.))*(.58+.42*vnoise(shaft,14.));
        c+=vec3<f32>(51.,36.,17.)*sun*(1.-smoothstep(162.,612.,p.y));
    }
    if(mode==9u){
        c+=vec3<f32>(42.,9.,2.)*vignette*flicker;
    }
    if(mode==10u){
        warm=select(vec3<f32>(100.,72.,212.),vec3<f32>(217.,99.,37.),g.wind2.w>=2.);
        c+=warm*(.07+.03*sin(t*2.7))*vignette;
    }
    return c+warm*core*flicker;
}
