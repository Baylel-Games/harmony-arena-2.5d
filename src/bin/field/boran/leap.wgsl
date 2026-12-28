// The fixed perimeter shows the full knock-up radius. Its inner stroke
// contracts during the descent and disappears on the exact landing frame.
fn leap_mark(q:vec2<f32>, age:f32, air:f32, radius:f32, aa:f32)->vec3<f32>{
    let r=length(q);
    if(r>radius+8.){return vec3<f32>(0.);}
    let fade=smoothstep(-1.,8.,air);
    let u=smoothstep(-23.,0.,age);
    let a=atan2(q.y,q.x+.0001);
    let dist=abs(r-radius);
    let light=1.-smoothstep(.2,1.15+aa,dist);
    let arc=smoothstep(.04,.44,cos(a*4.));
    let glint=1.-smoothstep(.3,1.3+aa,abs(r-radius*(1.-u)));
    let mist=1.-smoothstep(0.,19.,dist);
    let halo=(.27+.25*u)*mist*mist+.24*u*max(0.,1.-r/radius);
    return fade*(vec3<f32>(102.,24.,213.)*halo+vec3<f32>(185.,117.,252.)*
        (light*(.49+.32*arc+.19*u)+glint*arc*.35*u));
}

fn leap_break(q:vec2<f32>, floor_color:vec3<f32>, age:f32, radius:f32, power:f32, aa:f32)->vec3<f32>{
    let r=length(q);
    if(r>radius+19.){return floor_color;}
    let u=r/radius;
    let violet=mix(vec3<f32>(109.,18.,231.),vec3<f32>(126.,44.,255.),power);
    let hot=mix(vec3<f32>(231.,176.,255.),vec3<f32>(240.,232.,255.),power);
    let coarse=vnoise(q,18.);
    let fine=vnoise(q,5.);
    let jitter=(coarse-.5)*14.+(fine-.5)*4.;
    let burst=1.-smoothstep(.0,5.,age);
    let cooling=1.-smoothstep(16.,38.,age);
    let wave=1.-pow(max(0.,1.-age/10.),2.1);
    let trench=1.-smoothstep(.53,1.01,u+.08*(coarse-.5));
    // Break the floor into tilted wedges. A crack changes direction at
    // the buckled seam, with smaller diagonal forks on the outer faces.
    let a=atan2(q.y,q.x+.0001);
    let sector=a*2.228169;
    let lane=floor(sector+.5);
    let seed=hash2(vec2<i32>(i32(lane+14.)%14,47));
    let across=(sector-lane)*r*.448799;
    let seam=r-radius*(.22+.24*seed)+jitter+abs(across)*.42;
    let line=across+jitter*1.23+sin(r*.16+seed*17.)*1.6;
    let fork=line+seam*(seed-.5)*2.65;
    let crack=min(abs(line),min(abs(seam)*1.3,abs(fork)+max(0.,-seam)));
    let core=1.-smoothstep(.28,1.59+aa,crack);
    let gap=1.-smoothstep(1.7,4.3+aa,crack);
    let reflect=1.-smoothstep(2.4,6.+aa,crack);
    let face=.48+.31*seed+.14*fine;
    let rock=floor_color*face*(1.-.81*gap)+vec3<f32>(42.,36.,66.)*reflect*(1.-gap);
    let hit=smoothstep(.02,.18,u);
    var out=mix(floor_color,rock,cooling*trench*hit);
    let along=1.-smoothstep(.51+.31*seed,1.,u);
    let residual=(1.-smoothstep(6.+seed*8.,31.,age))*along*hit;
    let glow=1.-smoothstep(0.,11.,crack);
    out+=residual*.83*(hot*core*(.56+.64*burst)+violet*glow*glow*(.59+.42*seed));
    // The thin flash runs all the way to the gameplay boundary on landing.
    // A heavier, ragged shock front climbs outward through the rubble.
    let lip=1.-smoothstep(.28,1.65+aa,abs(r-radius));
    out+=burst*(lip*hot*.62+violet*max(0.,1.-u)*1.24);
    let edge=r-radius*(.14+.86*wave)+jitter*.71;
    let crest=1.-smoothstep(.69,3.8+aa,abs(edge));
    let pulse=1.-smoothstep(7.,18.,age);
    let wake=max(0.,1.-abs(edge)/select(29.,11.,edge>0.));
    let curl=1.-smoothstep(.25,1.4+aa,abs(edge+9.+jitter));
    let surge=hot*(crest*(.53+.73*coarse)+curl*fine)+violet*wake*wake*1.13;
    return out+.63*pulse*surge;
}

fn leap_spray(d:vec2<f32>, color:vec3<f32>, age:f32, count:u32, power:f32, aa:f32)->vec3<f32>{
    var out=color;
    let rim=mix(vec3<f32>(181.,124.,244.),vec3<f32>(229.,217.,255.),power);
    let fade=1.-smoothstep(20.,34.,age);
    for(var i=0u;i<count;i++){
        let rock=g.blink[24u+i];
        let delta=d-rock.xy;
        if(rock.w<=0. || any(abs(delta)>vec2<f32>(rock.w*2.2+aa))){continue;}
        let axis=vec2<f32>(cos(rock.z),sin(rock.z));
        let x=dot(delta,axis);
        let y=dot(delta,vec2<f32>(-axis.y,axis.x));
        if(i%5u==0u){
            let r=length(delta)/rock.w+.31*(vnoise(delta,5.)-.5);
            let dust=(1.-smoothstep(.51,1.11,r))*fade;
            out=mix(out,vec3<f32>(109.,91.,120.)+rim*.27*r,dust*.52);
        }else if(i%2u==0u){
            // White hot fragments stretch along their instantaneous velocity.
            let streak=length(vec2<f32>(x*.49,y*2.7));
            out+=rim*(1.-smoothstep(.2,rock.w+aa,streak))*fade;
        }else{
            let edge=max(max(abs(x+.32*y),abs(y)*1.24),max(.66*x-.91*y,-.96*x+.59*y));
            let mask=1.-smoothstep(rock.w-aa,rock.w+aa,edge);
            let side=select(vec3<f32>(33.,24.,56.),vec3<f32>(87.,72.,105.),x+.42*y<0.);
            let facet=smoothstep(.28,.65,(-y+.32*x)/rock.w);
            out=mix(out,mix(side,rim,facet),mask*fade);
        }
    }
    return out;
}

fn shade(p:vec2<f32>, c:vec3<f32>, info:vec2<u32>)->vec3<f32>{
    let base=clap_shade(p,c,info);
    let end=g.blink[21];
    if(g.blink[20].z>0. || end.z<=0.){return base;}
    let timing=g.blink[22];
    let air=timing.z;
    let age=timing.w;
    let radius=g.blink[23].x;
    let aa=.57*end.z;
    let soft=min(2.2,aa/max(.23,g.view.z));
    let d=(p-end.xy)*end.z;
    let start=(p-timing.xy)*end.z;
    let land=age>=0.;
    let burst=select(0.,1.-smoothstep(0.,7.,age),land);
    let coil=smoothstep(-7.,0.,air)*(1.-smoothstep(0.,7.,air));
    let close=max(0.,1.-length(d)/121.);
    let shine=burst*close*close+.39*coil*max(0.,1.-length(start)/59.);
    let lilac=vec3<f32>(145.,57.,255.);
    if((info.g & OBJECT)!=0u){
        let edge=select(1.,.24,is_object(vec2<i32>(p)+vec2<i32>(-2,-2)));
        return base+lilac*shine*edge;
    }
    var out=base*(1.-.19*burst);
    if(air<17. && all(abs(start)<vec2<f32>(103.))){
        let q=fist_plane(start,g.cam.zw,0.);
        let r=length(q);
        let n=vnoise(q,10.);
        let edge=abs(r-27.-clamp(air,0.,12.)*5.2+9.*(n-.5));
        let wake=(1.-smoothstep(1.,16.,air))*smoothstep(-2.,1.,air);
        out+=lilac*(.7*coil*max(0.,1.-r/53.)+wake*(.22+n)*(1.-smoothstep(.5,3.+soft,edge)));
    }
    if(all(abs(d)<vec2<f32>(radius+21.))){
        let q=fist_plane(d,g.cam.zw,0.);
        if(land){
            out=leap_break(q,out,age,radius,end.w,soft);
        }else{
            out+=leap_mark(q,age,air,radius,soft);
        }
    }
    let center=select(start,d,land);
    let count=u32(g.blink[23].y);
    if(count==0u || any(abs(center)>vec2<f32>(220.))){return out;}
    return leap_spray(center,out,select(air/.52,age,land),count,end.w,aa);
}
