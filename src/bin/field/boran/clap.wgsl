// The front moves in the horizontal plane. The forks above it are already
// in screen space, so turning the camera preserves their varying heights.
fn clap_floor(q:vec2<f32>, radius:f32, half:f32, tail:f32, aa:f32, power:f32)->vec3<f32>{
    let r=length(q);
    if(q.y<=0. || r>radius+14.){return vec3<f32>(0.);}
    let theta=atan2(q.x,q.y)/half;
    let side=(1.-abs(theta))*half*r;
    if(side < -13.){return vec3<f32>(0.);}
    let violet=mix(vec3<f32>(92.,9.,218.),vec3<f32>(109.,28.,243.),power);
    let lilac=mix(vec3<f32>(170.,66.,255.),vec3<f32>(194.,110.,255.),power);
    let hot=mix(vec3<f32>(229.,201.,255.),vec3<f32>(243.,239.,255.),power);
    let wake=radius-r;
    let surface=vnoise(q,18.);
    let grit=vnoise(q,4.7);
    let jag=(surface-.5)*8.+(grit-.5)*3.;
    let edge=wake-jag;
    let clip=smoothstep(-3.,3.,side);
    let taper=smoothstep(-1.,15.,side);
    let fade=1.-smoothstep(0.,8.,tail);
    let finish=1.-smoothstep(2.,15.,tail);
    let lead=1.-smoothstep(1.2,5.1+aa,abs(edge-2.));
    let bloom=max(0.,1.-abs(edge)/select(51.,13.,edge<0.));
    // Two peeling waves. The secondary lip breaks up behind the bright
    // front instead of drawing a second closed outline around the cone.
    let echo=edge-(8.+radius*.091)*taper-2.*jag;
    let curl=smoothstep(.22,.74,surface+.15*grit);
    let after=(1.-smoothstep(.22,1.66+aa,abs(echo)))*curl;
    var light=.49*fade*clip*(violet*bloom*bloom*(.92+.64*grit)+hot*lead*(.47+.62*curl)+lilac*after*.84);
    let inside=smoothstep(0.,7.,wake)*smoothstep(4.,38.,r);
    let width=max(0.,1.-abs(side)/12.);
    let rail=1.-smoothstep(.31,1.38+aa,abs(side-2.+jag*.76));
    light+=.52*fade*inside*(violet*width*width+lilac*rail*(.38+.68*surface));
    // Long radial strokes with gaps between the spokes and staggered tips.
    let lanes=theta*13.5;
    let lane=floor(lanes+.5);
    let seed=hash2(vec2<i32>(i32(lane),43));
    let along=wake-(9.+seed*21.);
    let cut=smoothstep(-9.,11.,along)*(1.-smoothstep(36.+seed*28.,63.+seed*98.,along));
    let u=(lanes-lane)*r*half/13.5+jag*.35;
    let stroke=(1.-smoothstep(.0,.56+cut*(.31+seed)+aa,abs(u)))*cut;
    let wash=(1.-smoothstep(5.,220.,wake))*(.19+.23*surface+.19*seed);
    light+=.51*inside*taper*finish*(violet*wash+lilac*stroke*(.13+.43*seed));
    // Splintering filaments are rooted on the stones after the wave passes.
    let split=theta*4.5;
    let shard=floor(split+.5);
    let bud=hash2(vec2<i32>(i32(shard),13));
    let spine=(split-shard)*half*r/4.5+jag*2.5+3.1*sin(r*.13+bud*16.);
    let branch=abs(spine+(r-71.-bud*74.)*(.54+bud*.4)-jag*1.1);
    let cone=inside*taper*finish*(1.-smoothstep(159.,369.,wake))*smoothstep(-2.,45.,wake+bud*37.);
    let vein=1.-smoothstep(.14,1.16+aa,abs(spine));
    let fork=(1.-smoothstep(.09,.83+aa,branch))*(1.-smoothstep(5.,29.,abs(spine)));
    let halo=max(0.,1.-abs(spine)/9.);
    light+=.43*cone*(violet*.71*halo*halo+hot*(.68*vein+.39*fork));
    return light;
}

fn clap_flash(d:vec2<f32>, age:f32, aa:f32)->vec3<f32>{
    let r=length(d);
    if(age<0. || age>=7. || r>79.){return vec3<f32>(0.);}
    let pulse=1.-smoothstep(0.,6.5,age);
    let b=max(0.,1.-r/64.);
    let ray=atan2(d.y,d.x+.0001)*2.387324;
    let spoke=floor(ray+.5);
    let len=hash2(vec2<i32>(i32(spoke+15.)%15,8));
    let span=21.+44.*len+age*2.;
    let radial=max(0.,1.-r/span);
    let width=radial*radial*5.2;
    let star=1.-smoothstep(width*.19,width+aa,abs(ray-spoke)*r*.418879);
    let core=star*radial+2.2*(1.-smoothstep(.0,17.,r));
    let ring=abs(r-(8.+age*9.));
    let rim=(1.-smoothstep(.21,1.59+aa,ring))*(.2+.49*len);
    return pulse*(vec3<f32>(141.,32.,238.)*b*b*1.48+vec3<f32>(247.,220.,255.)*(core*1.65+rim));
}

fn clap_air(d:vec2<f32>, count:u32, aa:f32)->vec3<f32>{
    var wire=vec3<f32>(0.);
    for(var i=0u;i<count;i++){
        let start=25u+13u*i;
        let box=g.blink[start];
        if(any(d<box.xy-vec2<f32>(23.)) || any(d>box.zw+vec2<f32>(23.))){continue;}
        for(var j=1u;j<12u;j++){
            let a=g.blink[start+j];
            let b=g.blink[start+j+1u];
            let pad=vec2<f32>(max(a.z,b.z)*7.5+1.);
            if(any(d<min(a.xy,b.xy)-pad) || any(d>max(a.xy,b.xy)+pad)){continue;}
            wire=max(wire,discharge(d,a,b,aa));
        }
    }
    return wire;
}

fn shade(p:vec2<f32>, c:vec3<f32>, info:vec2<u32>)->vec3<f32>{
    let base=fist_shade(p,c,info);
    let origin=g.blink[20];
    if(origin.z<=0.){return base;}
    let d=(p-origin.xy)*origin.z;
    let power=origin.w;
    let motion=g.blink[21];
    let age=motion.z;
    let impact=g.blink[22];
    let hands=g.blink[23];
    let wind=smoothstep(-12.,-1.,age)*(1.-smoothstep(.0,4.,age));
    let dark=.17*wind+.09*smoothstep(-.5,0.,age)*(1.-smoothstep(1.,9.,age));
    let actor=(info.g & OBJECT)!=0u;
    var out=base;
    if(!actor){out*=vec3<f32>(1.-dark,1.-dark,1.-.52*dark);}
    let bounds=max(132.,impact.z+24.);
    if(any(abs(d)>vec2<f32>(bounds))){return out;}
    let aa=.61*origin.z;
    let palms=min(distance(d,hands.xy),distance(d,hands.zw));
    let energy=max(0.,1.-palms/29.);
    let gleam=wind*energy*energy;
    let tint=mix(vec3<f32>(132.,31.,244.),vec3<f32>(188.,96.,255.),power);
    let flash=clap_flash(d-impact.xy,age,aa);
    if(actor){
        // Reflect the discharge without obscuring Boran's wind-up or face.
        let edge=select(1.,.24,is_object(vec2<i32>(p)+vec2<i32>(-2,-2)));
        return base+tint*gleam*(.51+.29*edge)+flash*(.19+.45*edge);
    }
    out+=tint*gleam+flash;
    if(age>=0.){
        let q=fist_plane(d,motion.xy,0.);
        let soft=min(2.4,aa/max(.23,g.view.z));
        out+=clap_floor(q,impact.z,impact.w,age-motion.w,soft,power);
    }
    let air=clap_air(d,u32(g.blink[24].x),aa);
    return out+select(.71,1.,age<3.)*air*mix(vec3<f32>(.91,.73,1.),vec3<f32>(1.,.98,1.),power);
}
