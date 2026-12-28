// Boran's combat pass. Distances are in court units. Keep the floor
// discharge in world space while the leader is drawn behind the character.
fn discharge(p:vec2<f32>, a:vec4<f32>, b:vec4<f32>, aa:f32) -> vec3<f32> {
    let v=b.xy-a.xy;
    let u=clamp(dot(p-a.xy,v)/max(dot(v,v),.0001),0.,1.);
    let q=mix(a,b,u);
    let r=distance(p,q.xy);
    let core=1.-smoothstep(max(0.,q.z-aa),q.z+aa,r);
    let halo=max(0.,1.-r/(q.z*7.5+1.));
    return q.w*(vec3<f32>(134.,22.,248.)*halo*halo+vec3<f32>(163.,218.,193.)*core);
}

fn storm_ground(q:vec2<f32>, t:f32, load:f32, radius:f32, aa:f32) -> vec3<f32> {
    let r=length(q);
    if(r>radius+22.) {return vec3<f32>(0.);}
    let norm=r/radius;
    let phase=atan2(q.y,q.x+.0001);
    let violet=vec3<f32>(93.,15.,221.);
    let lilac=vec3<f32>(184.,90.,255.);
    let hot=vec3<f32>(248.,226.,255.);
    // The thin filaments crawl towards the caster before he opens his arms.
    let gather=abs(r-(0.82-load*.61)*radius);
    let n=vnoise(q,18.);
    let fine=vnoise(q,5.);
    let crackle=abs(gather+9.*(n-.5)+3.*(fine-.5));
    var light=violet*(.61*load*max(0.,1.-r/102.)+.27*load*max(0.,1.-crackle/5.));
    if(t< -.00001){return light;}
    let time=max(t,0.);
    let head=1.-pow(max(0.,1.-time/.31),2.6);
    let front=radius*(.12+.88*head);
    let fade=1.-smoothstep(.15,.55,time);
    let ember=1.-smoothstep(.14,.81,time);
    let jitter=(n-.5)*12.+(fine-.5)*4.;
    let dist=r-front+jitter;
    let wake=max(0.,1.-abs(dist)/select(37.,12.,dist>0.));
    let band=1.-smoothstep(1.05,3.8+aa,abs(dist));
    let rim=1.-smoothstep(.2,1.15+aa,abs(dist+7.+jitter*.9));
    let curls=clamp(.6+.38*sin(phase*11.+n*9.+time*12.)+.37*(fine-.5),0.,1.);
    light+=fade*(violet*1.35*wake*wake+band*(lilac*.76+hot*.85*curls)+rim*lilac*curls);
    // Fissures are live across the entire damage footprint on impact.
    // Wide, asymmetric forks break up their spacing and leave darker gaps.
    let sect=phase*1.9098593;
    let lane=floor(sect+.5);
    let seed=hash2(vec2<i32>(i32(lane+12.)%12,17));
    let line=(sect-lane)*r*.524+17.*(n-.5)+6.*(fine-.5)+sin(r*.12+4.*seed)*2.;
    let spur=abs(line+(r-76.-seed*31.)*(seed-.5)*1.8);
    let branch=smoothstep(.44,.64,norm)*(1.-smoothstep(.75,.95,norm));
    let len=.68+.34*seed;
    let end=1.-smoothstep(len-.2,len,norm);
    let intensity=ember*end*smoothstep(.07,.24,norm)*(.87+.22*sin(32.*time+seed*9.));
    let path=abs(line);
    let fissure=max(1.-smoothstep(.38,1.4+aa,path),branch*(1.-smoothstep(.2,1.+aa,spur)));
    light+=intensity*(violet*max(0.,1.-path/11.)+hot*fissure);
    light+=vec3<f32>(119.,48.,208.)*(1.-smoothstep(.0,.28,time))*(1.-smoothstep(.24,1.,norm));
    return light;
}

fn shade(p:vec2<f32>, c:vec3<f32>, info:vec2<u32>)->vec3<f32> {
    let base=field_shade(p,c,info);
    let anchor=g.player_fx[0][0];
    if(anchor.z<=0.) {return base;}
    let fx=g.player_fx[0][1];
    let timing=g.player_fx[0][2];
    let t=timing.x;
    let d=(p-anchor.xy)*vec2<f32>(anchor.z,-anchor.z);
    let aa=.56*anchor.z;
    let actor=(info.g & OBJECT)!=0u;
    let squash=max(.1,g.view.z);
    let ground=vec2<f32>(d.x,-d.y/squash);
    let world=vec2<f32>(dot(ground,g.cam.zw),dot(ground,vec2<f32>(-g.cam.w,g.cam.z)));
    let dark=timing.y*.35+fx.y*.13;
    let bloom=max(0.,1.-length(d-vec2<f32>(0.,anchor.w))/120.);
    let flare=bloom*bloom*(fx.x+.2*timing.y);
    if(actor){
        let edge=select(1.,.2,is_object(vec2<i32>(p)+vec2<i32>(-2,-2)));
        return base+vec3<f32>(102.,54.,188.)*(flare+.68*fx.y)*edge;
    }
    var out=base*vec3<f32>(1.-dark,1.-dark,1.-.53*dark);
    let pool=max(0.,1.-length(ground)/84.);
    out+=vec3<f32>(33.,12.,66.)*pool*pool*fx.z;
    if(abs(d.x)>timing.z+28.){return out;}
    if(t<.82) {
        out+=storm_ground(world,t,timing.y,timing.z,aa);
        out+=vec3<f32>(118.,53.,235.)*flare;
    }
    var spark=vec3<f32>(0.);
    if(fx.w>0.){
        var bolt=d;
        if(timing.w<.44){
            let wobble=vnoise(d+vec2<f32>(0.,floor(26.*timing.w)*4.),6.);
            bolt.x+=3.8*(wobble-.5);
        }
        for(var i=1u; i<=u32(fx.w); i++){
            let box=g.player_fx[i][0];
            if(any(bolt<box.xy-vec2<f32>(19.)) || any(bolt>box.zw+vec2<f32>(19.))){continue;}
            for(var j=1u; j<6u; j++){
                spark=max(spark,discharge(bolt,g.player_fx[i][j],g.player_fx[i][j+1u],aa));
            }
        }
    }
    // A pair of forked arcs lashes out from the fists over the wave.
    if(t>= -.00001 && t<.41){
        let x=abs(d.x);
        let side=select(0.,82.,d.x<0.);
        let u=clamp((x-30.)/121.,0.,1.);
        let pulse=(1.-smoothstep(.1,.41,t))*smoothstep(26.,49.,x)*(1.-smoothstep(134.,159.,x));
        let z=anchor.w*(.97-.97*u)+sin(u*3.14159)*21.;
        let seed=vec2<f32>(x,side+floor(16.*t)*12.);
        let ripple=37.*(vnoise(seed,15.)-.5)+13.*(vnoise(seed,4.7)-.5);
        let h=d.y-z-ripple;
        let fork=abs(h+(u-.49)*68.+ripple*.6+10.*(vnoise(seed,6.)-.5));
        let wire=1.-smoothstep(.58,1.65+aa,abs(h));
        let glow=max(0.,1.-abs(h)/15.);
        let twig=(1.-smoothstep(.16,1.1+aa,fork))*smoothstep(.45,.58,u)*(1.-smoothstep(.61,.8,u));
        spark=max(spark,pulse*(vec3<f32>(141.,22.,255.)*glow*glow+vec3<f32>(226.,193.,255.)*(wire+twig)));
    }
    if(t>= -.00001 && t<.76 && d.y<101.) {
        for(var j=64u;j<92u;j++){
            let shard=g.blink[j];
            if(shard.z==0. || any(abs(d-shard.zw)>vec2<f32>(15.))){continue;}
            let intensity=1.-smoothstep(.18,.76,t);
            spark=max(spark,discharge(d,vec4<f32>(shard.xy,.18,.08),vec4<f32>(shard.zw,1.32,intensity),aa));
        }
    }
    return out+spark;
}
