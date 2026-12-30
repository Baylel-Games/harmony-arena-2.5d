// The Weeping Grove shares Autumn Court's slate, bellflower inlay and
// vermilion lacquer. The field below is the same polygon used by Susuki.
// No colour grading is applied to the player, spell effects or warnings.
const grove_gold=vec3<f32>(231.,164.,80.);
const grove_copper=vec3<f32>(139.,77.,48.);
const grove_ink=vec3<f32>(50.,36.,52.);
const grove_ember=vec3<f32>(241.,100.,43.);
fn grove_bank(p:vec2<f32>,room:u32)->f32{
    switch room {
        case 1u: { return cw_terrace(p); }
        case 2u: { return cw_dist(p); }
        case 3u: { return min(cw_cavern(p),-cw_rift(p)); }
        case 4u: { return cw_keep(p); }
        case 5u: { return cw_court(p); }
        case 6u: { return marsh_bank(p); }
        case 7u: { return loom_deck(p); }
        case 8u: { return cw_cloister(p); }
        case 9u: { return cw_bastion(p); }
        default: { return cw_knell(p); }
    }
}

// Scattered leaves rotate with the eddies. On dry surfaces the field is
// stationary so that it stays registered to the cracks in the stone.
fn grove_litter(p:vec2<f32>,bed:vec3<f32>,chance:f32,time:f32)->vec3<f32>{
    let uv=(p+vec2<f32>(time*3.,.6*time))/vec2<f32>(21.,14.);
    let k=road_grit(uv);
    if(k>chance){return bed;}
    let v=road_grit(floor(uv)+vec2<f32>(41.,27.));
    let a=(k+v*1.6)*6.28+.5*sin(time*.8+k*25.);
    let local=(fract(uv)-vec2<f32>(.29+.42*v,.42+.14*cos(a)))*vec2<f32>(21.,14.);
    let q=vec2<f32>(dot(local,vec2<f32>(cos(a),sin(a))),dot(local,vec2<f32>(-sin(a),cos(a))));
    let h=abs(q.x)+abs(q.y)*1.48;
    var c=bed;
    if(h<2.8+1.6*v){
        let col=select(select(vec3<f32>(188.,55.,27.),grove_ember,v>.43),grove_gold,v>.81);
        c=mix(c,col*select(.66,1.,q.y>-.51),.83);
    }
    return c;
}
fn grove_pool(p:vec2<f32>,d:f32,t:f32,room:u32)->vec3<f32>{
    if(room==2u){
        let rgb=cw_water(p,d,t);
        let rim=vec3<f32>(47.,14.,2.)*smoothstep(.42,.93,vnoise(p,41.));
        return grove_litter(p,rgb*vec3<f32>(1.23,.87,.79)+rim,.13,t);
    }
    let inside=room==6u && cw_marsh(p)>0.;
    let v=p*vec2<f32>(.31,2.1);
    let wave=vnoise(v+vec2<f32>(t*5.,t*7.),11.);
    let eddy=vnoise(v-vec2<f32>(t*7.,t*3.),17.);
    let cut=grove_bank(p-vec2<f32>(0.,31.),room);
    if(cut>0.){
        var c=road_face(p,cut,vec3<f32>(77.,52.,59.));
        if(cut<2.){c+=vec3<f32>(38.,19.,8.);}
        return c;
    }
    let dusk=room>5u;
    var c=mix(vec3<f32>(21.,30.,48.),vec3<f32>(46.,68.,75.),eddy);
    if(inside){
        c=mix(vec3<f32>(22.,44.,67.),vec3<f32>(38.,113.,121.),eddy*wave+.2);
        // Amber reflections are broken into short streaks by the ripples.
        let streak=smoothstep(.64,.93,vnoise(p*vec2<f32>(1.3,.14)+vec2<f32>(8.*eddy,t),24.));
        c+=grove_gold*streak*(.17+.59*wave);
    }
    let hue=select(vec3<f32>(128.,55.,17.),vec3<f32>(57.,43.,62.),dusk);
    c+=hue*wave*wave;
    if(wave>.78 && eddy>.41){ c+=select(grove_gold,vec3<f32>(128.,199.,195.),dusk)*.39; }
    if(abs(d+5.+1.9*sin(.082*p.x+2.35*t))<1.38 && wave>.32){
        c+=vec3<f32>(50.,64.,61.);
    }
    if(inside){return grove_litter(p,c,.21,t);}
    return c;
}
// The hanging paths, well and bell tower look down into layers of forest
// mist. The shafts have inner masonry and ropes, not a second walkable floor.
fn grove_depth(p:vec2<f32>,d:f32,t:f32,room:u32)->vec3<f32>{
    let well=room==3u && cw_rift(p)>0.;
    let twin=room==7u && cw_loom(p)>0.;
    let height=select(48.,70.,well||twin||room>=9u);
    let lip=grove_bank(p-vec2<f32>(0.,height),room);
    let u=vec2<f32>(p.x*.53+7.*t,p.y*1.52);
    let cloud=vnoise(u,91.)*.63+vnoise(u+vec2<f32>(-t*13.,6.),32.)*.37;
    let near=1.-smoothstep(0.,87.,-d);
    let fire=room==10u && g.wind2.w>=2.;
    if(lip>0.){
        let h=min(lip,height);
        var c=road_face(p,h,vec3<f32>(71.,47.,52.))*(.36+.56*h/height);
        let post=abs(fract((p.x-3.)/83.)-.5)*83.;
        if(post<6.){c=grove_copper*.48;}
        if(post<3.){c*=.62;}
        if(h<4. || abs(h-height+9.)<2.){c=mix(c,grove_copper,.73);}
        if(h>12. && h<28. && post>32.){
            c=select(grove_gold*.56,grove_ember,fire)*(.7+.24*sin(t*4.4+p.x*.03));
        }
        return c;
    }
    var c=mix(vec3<f32>(16.,19.,38.),vec3<f32>(91.,71.,89.),smoothstep(.27,.83,cloud));
    if(well||twin){
        c*=.64;
        let glint=select(vec3<f32>(91.,56.,143.),vec3<f32>(32.,112.,122.),twin);
        c+=glint*(.27+cloud*.3)*(1.-near);
        let vein=abs(fract((d-5.*sin(t*.7))/22.)-.5);
        if(vein<.046){c+=glint*.31;}
    }else{
        let bank=vnoise(vec2<f32>(p.x+.12*p.y,p.y*.61),36.);
        c+=vec3<f32>(83.,31.,7.)*bank*bank;
        c+=select(vec3<f32>(44.,25.,13.),vec3<f32>(137.,42.,4.),fire)*cloud*cloud;
    }
    return c*(1.-near*.38);
}
// A quiet eight-petal mark glimpsed at the threshold. In Autumn Court
// it fills the dance floor. At the tower it fits inside the first orbit.
fn grove_flower(q:vec2<f32>,radius:f32,rgb:vec3<f32>)->vec3<f32>{
    let u=q*vec2<f32>(1.,1./cw_squash);
    let r=length(u)/radius;
    if(r>1.02){return rgb;}
    let a=atan2(u.y,u.x+.01);
    let line=abs(r-.5)+.57*abs(sin(a*4.));
    var c=rgb*.83;
    if(line<.39 && r>.11){
        c=mix(c,grove_copper,.4);
        if(line>.35 || abs(sin(a*4.))<.037){c=mix(c,grove_gold,.56);}
    }
    if(abs(r-.914)<.013 || abs(r-.99)<.013 || abs(r-.17)<.019){c=mix(c,grove_gold,.67);}
    if(abs(r-.954)+abs(sin(a*8.))*.19<.047 || r<.098){c=mix(c,grove_gold,.77);}
    return c;
}
fn grove_border(rgb:vec3<f32>,lateral:f32,along:f32,half_span:f32)->vec3<f32>{
    let v=abs(lateral)-half_span;
    if(abs(v)>9.){return rgb;}
    let diamond=abs(fract(along/37.)-.5)*37.+abs(v)*1.4;
    var c=mix(rgb,grove_ink,.73);
    if(diamond<6.7 || abs(v)>6.8){ c=mix(c,grove_gold,.56); }
    if(diamond<2.3){c=grove_copper;}
    return c;
}
fn grove_stone(p:vec2<f32>,d:f32,mode:u32,t:f32)->vec3<f32>{
    let q=p-vec2<f32>(720.,414.);
    let x=abs(q.x);
    let n=vnoise(p,65.);
    let speck=road_grit(p);
    let small=vnoise(p,11.);
    let grain=road_cut(p,vec2<f32>(64.,32.),.5);
    let moss=vec3<f32>(73.,81.,52.)*(.44+.27*n+.39*small+.32*speck);
    let stone=mix(vec3<f32>(84.,69.,82.),vec3<f32>(137.,99.,96.),n);
    let warm=mode<5u;
    var c=stone*grain;
    if(!warm){c=mix(c,vec3<f32>(73.,72.,98.)*grain,.32);}
    // Each route leads back into the same shrine. Worn stone, red timber
    // and the brass key pattern recur as the paths become more formal.
    switch mode{
        case 1u:{
            let paths=min(x*.7,abs(q.y+11.-q.x*.09));
            let skirt=paths-23.*n-17.*small;
            c=mix((stone+vec3<f32>(13.,14.,6.))*grain,moss,smoothstep(64.,87.,skirt));
            if(skirt>68. && small>.58 && speck>.83){c+=vec3<f32>(66.,42.,11.);}
            c=grove_flower(q+vec2<f32>(0.,11.),137.,c);
            if(x<176. && abs(q.y)>86.){c=grove_border(c,x,p.y,98.);}
        }
        case 2u:{
            if(p.x>1122. && p.x<1328. && p.y>=335. && p.y<437.){
                c=bamboo(vec2<f32>(p.y,p.x-1225.),102.)*vec3<f32>(1.12,.8,.82);
            }
            if(p.y>260. && p.y<526.){c=grove_border(c,x,p.y,143.);}
            c=grove_flower(p-vec2<f32>(720.,581.),104.,c);
            c=grove_flower(p-vec2<f32>(720.,219.),85.,c);
        }
        case 3u:{
            let v=(p-vec2<f32>(720.,400.))*vec2<f32>(1.,1.61);
            let r=length(v);
            c=grove_border(c,r-237.,atan2(v.y,v.x+.1)*237.,16.);
            if(d<48. && x<240. && abs(q.y)<169.){c=mix(c,grove_ink,.54);}
            if(x>181.){c=grove_border(c,q.y,p.x,97.);}
        }
        case 4u:{
            let row=p.y-404.;
            if(abs(row)<69.){c=mix(c,grove_ink,.56);}
            c=grove_border(c,row,p.x,71.);
            c=grove_border(c,x,p.y,132.);
            for(var i=0u;i<3u;i++){
                let v=vec2<f32>(p.x-338.-382.*f32(i),row*1.67);
                if(abs(length(v)-124.)<2.1){c=mix(c,grove_gold,.43);}
            }
        }
        case 6u:{
            let lane=min(abs(q.x-.11*q.y)*.67,abs(q.y-.15*q.x));
            c=mix(c,moss*vec3<f32>(.73,.95,1.21),smoothstep(66.,119.,lane-33.*n));
            let walk=p.y-393.-.086*(p.x-439.);
            let high=p.y-456.-.08*(p.x-915.);
            if(p.x>286. && p.x<608. && abs(walk)<43.){c=bamboo(vec2<f32>(p.x,walk),42.);}
            if(p.x>808. && p.x<1083. && abs(high)<44.){c=bamboo(vec2<f32>(p.x+5.,high),43.);}
        }
        case 7u:{
            let x0=abs(p.x-720.);
            if(x0<92. || abs(q.y)>192.){
                c=mix(c,bamboo(vec2<f32>(p.y,q.x),713.)*vec3<f32>(.82,.77,.91),.75);
                c=grove_border(c,x0,p.y,86.);
            }
            c=grove_border(c,d,abs(p.x+p.y),29.);
        }
        case 8u:{
            let walk=min(x*.68,abs(p.y-407.));
            if(walk<71.){
                c=mix(c,vec3<f32>(119.,44.,55.)*(.84+.35*small),.76);
                let k=abs(fract((p.y-q.x*.63)/36.)-.5)+abs(fract((p.y+q.x*.63)/36.)-.5);
                if(abs(k-.51)<.043){c*=1.24;}
            }
            c=grove_border(c,walk,p.x+p.y,73.);
            c=grove_flower(p-vec2<f32>(720.,407.),171.,c);
        }
        case 9u:{
            let rot=(q.y-.42*q.x)*.922;
            let climb=q.x+.42*q.y;
            if(abs(rot)<74.){
                let step=fract(climb/47.);
                c=(stone+vec3<f32>(12.,8.,2.))*(.78+.17*step+.09*small);
                if(step<.093){c*=.52;}
                if(step>.95){c*=1.32;}
            }
            c=grove_border(c,rot,climb,75.);
            c=grove_border(c,d,abs(p.x-p.y),23.);
        }
        default:{}
    }
    if(d<16.){c=road_laid(p,d,c,grove_gold*.84);}
    if(d>2. && d<62. && n+.51*small+.12*speck>.7+d*.013){c=mix(c,moss,.78);}
    // Fewer leaves along the center of the lanes keep attack markers legible.
    let drift=1.-smoothstep(0.,154.,d);
    if(small>.52+d*.0016 && speck>.69){c=mix(c,select(grove_ember,grove_gold,n>.65),.37*drift);}
    return grove_litter(p,c,.028+.49*drift*small,0.);
}

fn grove_colour(world:vec2<f32>)->vec3<f32>{
    let p=(world-vec2<f32>(1000.))*vec2<f32>(1.,cw_squash)+vec2<f32>(720.,414.);
    let mode=u32(g.game_fx.z);
    let time=g.game_fx.y;
    let d=grove_bank(p,mode);
    let x=abs(p.x-720.);
    var c:vec3<f32>;
    if(d<0.){
        if(mode==3u || mode==7u || mode>=9u){
            c=grove_depth(p,d,time,mode);
        }else{
            c=grove_pool(p,d,time,mode);
        }
    }else if(mode==10u){
        // Keep the mechanically active rings registered to the two seals.
        let dial=cathedral(p,time);
        let q=p-vec2<f32>(720.,414.);
        c=dial*vec3<f32>(1.31,1.,.86);
        c=grove_flower(q,142.,c);
        if(d>22.){c=grove_litter(p,c,.23*(1.-smoothstep(25.,156.,d)),0.);}
    }else{
        c=grove_stone(p,d,mode,time);
    }
    let stair=select(700.,649.,mode==7u);
    if(mode!=10u && ((p.y>stair && p.y<944. && x<86.) || (p.y>64. && p.y<153. && x<78.))){
        c=mix(road_steps(p,vec3<f32>(103.,79.,83.)),c,smoothstep(749.,944.,p.y));
    }
    for(var i=road_posts_start[mode-1u];i<road_posts_start[mode];i++){
        let post=road_posts[i];
        let delta=world-post.xy;
        let v=length((delta-vec2<f32>(11.,24.))*vec2<f32>(1.,.79));
        c*=mix(vec3<f32>(.48,.49,.59),vec3<f32>(1.),smoothstep(post.z*.72,post.z*1.83,v));
    }
    let foot=length((world-g.ground2.xy)/vec2<f32>(23.,14.));
    if(foot<1.){c*=select(.72,.49,foot<.73);}
    return echo_floor(world,c);
}

fn grove_shade(pixel:vec2<f32>,colour:vec3<f32>,info:vec2<u32>)->vec3<f32>{
    if(g.game_fx.z<1. || g.game_fx.z>10.){return colour;}
    let mode=u32(g.game_fx.z);
    let w=court_position(pixel);
    let p=(w-vec2<f32>(1000.))*vec2<f32>(1.,cw_squash)+vec2<f32>(720.,414.);
    let t=g.game_fx.y;
    let q=vec2<f32>(abs(p.x-720.),p.y);
    let vignette=max(smoothstep(482.,829.,q.x),smoothstep(258.,485.,abs(p.y-401.)));
    let late=mode>=6u;
    let night=mode==6u || mode==7u;
    let fire=mode==10u && g.wind2.w>=2.;
    let density=select(.23,.36,late);
    var c=colour*(1.-vignette*density);
    let solid=(info.g & OBJECT)!=0u;
    // Keep the canopies warm as the light goes out.
    if(solid && c.r>1.49*c.g && c.r>1.31*c.b && vignette>.02){
        c*=vec3<f32>(1.12,1.14,.97);
    }
    let dir=vec2<f32>(p.x+p.y*.46+12.*sin(t*.19),p.y*.051);
    let sun=smoothstep(.33,.86,vnoise(dir,61.))*(.44+.56*vnoise(dir,17.));
    let haze=1.-smoothstep(81.,650.,p.y);
    let gleam=select(vec3<f32>(1.,.78,.44),vec3<f32>(1.,.53,.26),mode>=3u);
    c+=select(gleam,vec3<f32>(.37,.64,.91),night)*sun*haze*select(35.,23.,late);
    if(mode==1u || mode==2u){
        let s=vec2<f32>(p.x+p.y*.63+24.*sin(t*.084),p.y*.077);
        let shaft=smoothstep(.35,.91,vnoise(s,91.))*(.4+.6*vnoise(s,34.));
        if(!solid){c+=vec3<f32>(29.,22.,9.)*shaft*(1.-smoothstep(325.,786.,p.y));}
    }
    if(late){
        let fog=vnoise(vec2<f32>(p.x*.5+t*8.,p.y*2.+t*2.),72.);
        let veil=smoothstep(.31,.77,fog)*(.12+vignette*.88);
        c+=select(vec3<f32>(20.,15.,23.),vec3<f32>(19.,29.,47.),night)*veil;
    }
    var warm=vec3<f32>(172.,81.,23.);
    var core=0.;
    let flicker=.98+.062*sin(t*4.8+.08*p.x)+.05*sin(t*11.);
    for(var i=road_lights_start[mode-1u];i<road_lights_start[mode];i++){
        let lamp=road_lights[i];
        let distance_to_lamp=p-lamp.xy+vec2<f32>(0.,lamp.z*1.92);
        let intensity=cw_glow(distance_to_lamp,lamp.z*3.1);
        let blue=(night && (i-road_lights_start[mode-1u])%3u!=0u) || (mode==10u && !fire);
        if(blue){c+=vec3<f32>(18.,137.,131.)*intensity*flicker;}
        else{core+=intensity;}
    }
    // Follow the lantern, its moving pool of light and its broken,
    // vertically stretched reflection together as the camera travels.
    if(mode==6u && q.x>128. && q.x<484. && q.y>134. && q.y<621.){
        var glow=0.;
        let ripple=vnoise(p*vec2<f32>(.56,2.4)-vec2<f32>(3.,6.)*t,9.);
        for(var i=0u;i<grove_lights_count;i++){
            let l=grove_lights[i];
            let a=f32(i)*2.43;
            let f=t*1.41+a;
            let v=p-l.xy-vec2<f32>(5.*cos(a+.68*t),3.*sin(f));
            if(abs(v.x)>58. || abs(v.y)>66.){continue;}
            let halo=v+vec2<f32>(0.,20.*l.z+.76*sin(f));
            glow+=cw_glow(halo,35.*l.z)*(.73+.11*sin(t*4.2+a));
            if(!solid && v.y>0.){
                let trail=vec2<f32>(v.x+(ripple-.5)*8.,v.y*.35);
                glow+=cw_glow(trail,19.*l.z)*ripple;
            }
        }
        c+=vec3<f32>(132.,65.,13.)*glow;
    }
    if(fire){warm=vec3<f32>(222.,82.,11.);c+=warm*.17*vignette*flicker;}
    return c+warm*core*flicker;
}
