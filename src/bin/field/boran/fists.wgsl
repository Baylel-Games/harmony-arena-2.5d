// Project a screen offset onto one of Boran's horizontal attack planes.
// The inverse yaw includes the camera orbit. All lengths are in model units.
fn fist_plane(d:vec2<f32>, axis:vec2<f32>, z:f32) -> vec2<f32> {
    let up=sqrt(max(0.,1.-g.view.z*g.view.z));
    let q=vec2<f32>(d.x,(d.y+z*up)/max(.1,g.view.z));
    return vec2<f32>(dot(q,axis),dot(q,vec2<f32>(-axis.y,axis.x)));
}

// A soft pool under the compressed air and scattered knocks of dust at
// the edge of the gameplay cone. There is no wire between fist and target.
fn fist_pressure(d:vec2<f32>, motion:vec4<f32>, arc:vec4<f32>) -> vec3<f32> {
    let age=motion.z-9.;
    if(age<0.){return vec3<f32>(0.);}
    let violet=mix(vec3<f32>(112.,46.,214.),vec3<f32>(155.,114.,244.),motion.w);
    let floor_q=fist_plane(d,motion.xy,0.);
    let hit=g.blink[99];
    let at=select(g.blink[98].xy,hit.xy,hit.w>=0.);
    let size=g.blink[93].z;
    let r=length(floor_q-at)/size;
    let since=select(age,hit.w,hit.w>=0.);
    let phase=1.-smoothstep(0.,7.,since);
    let light=phase*(1.-smoothstep(3.,47.+since*3.,r));
    let span=abs(atan2(floor_q.x,floor_q.y+.0001));
    let edge=1.-smoothstep(arc.y-.32,arc.y,span);
    let front=arc.x*(.72+.28*smoothstep(0.,6.,age));
    let dust=(1.-smoothstep(2.,11.,age))*edge*
        (1.-smoothstep(0.,24.,abs(length(floor_q)-front)/size))*
        smoothstep(.40,.81,vnoise(floor_q/size,17.));
    return violet*(.60*light+.20*dust);
}

fn fist_crater(q:vec2<f32>, age:f32, radius:f32, power:f32, aa:f32) -> vec3<f32> {
    let r=length(q);
    if(r>radius+8.){return vec3<f32>(0.);}
    let violet=mix(vec3<f32>(94.,19.,225.),vec3<f32>(146.,71.,248.),power);
    let hot=mix(vec3<f32>(206.,126.,255.),vec3<f32>(255.,236.,255.),power);
    let burst=1.-smoothstep(0.,4.,age);
    let fade=1.-smoothstep(4.,15.9,age);
    let n=vnoise(q,11.);
    let m=vnoise(q,3.8);
    let rough=(n-.5)*5.5+(m-.5)*2.;
    // The compressed floor breaks outwards in low, uneven pieces.
    let wave=1.-pow(max(0.,1.-age/7.),2.2);
    let dist=r-(.17+.83*wave)*radius+rough*2.;
    let rim=1.-smoothstep(1.5,6.4+aa,abs(dist));
    let wake=max(0.,1.-abs(dist)/select(29.,10.,dist>0.));
    let glint=smoothstep(.22,.80,n);
    var light=fade*(violet*.58*wake*wake+hot*rim*(.09+.52*glint));
    light+=burst*hot*.72*(1.-smoothstep(6.,radius*.72,r));
    let sector=atan2(q.y,q.x+.0001)*1.5915494;
    let lane=floor(sector+.5);
    let seed=hash2(vec2<i32>(i32(lane+10.)%10,25));
    let spine=(sector-lane)*r*.628319+rough*2.7+sin(r*.21+seed*9.)*1.7;
    let fork=abs(spine+(r-38.-seed*24.)*(seed-.5)*2.1);
    let open=smoothstep(7.,23.,r)*(1.-smoothstep(radius*(.55+seed*.25),radius,r));
    let vein=1.-smoothstep(.25,1.24+aa,abs(spine));
    let twig=(1.-smoothstep(.14,.79+aa,fork))*smoothstep(37.,52.,r);
    light+=open*fade*(hot*(.72*vein+.5*twig)+violet*.42*max(0.,1.-abs(spine)/7.));
    return light;
}

fn fist_debris(d:vec2<f32>, color:vec3<f32>, age:f32, power:f32, aa:f32) -> vec3<f32> {
    var result=color;
    let fade=1.-smoothstep(10.,16.,age);
    let edge=mix(vec3<f32>(178.,116.,252.),vec3<f32>(226.,202.,255.),power);
    for(var i=98u;i<128u;i++){
        let rock=g.blink[i];
        let q=d-rock.xy;
        if(rock.w<=0. || any(abs(q)>vec2<f32>(rock.w*1.8+aa))){continue;}
        let axis=vec2<f32>(cos(rock.z),sin(rock.z));
        let x=dot(q,axis);
        let y=dot(q,vec2<f32>(-axis.y,axis.x));
        if(i%3u==0u){
            let ember=length(vec2<f32>(x*.57,y*1.63));
            result+=edge*fade*(1.-smoothstep(.04,rock.w*.77+aa,ember));
            continue;
        }
        // Chipped basalt with a cool dark underside and one lit facet.
        let side=max(abs(x+y*.25),abs(y)*1.22);
        let cut=max(side,max(.72*x-.88*y,-.83*x+.69*y));
        let mask=1.-smoothstep(rock.w-aa,rock.w+aa,cut);
        let face=select(vec3<f32>(38.,29.,57.),vec3<f32>(80.,65.,107.),x+.63*y<0.);
        let chip=smoothstep(rock.w*.38,rock.w*.90,-y+.29*x);
        result=mix(result,mix(face,edge,chip),mask*fade);
    }
    return result;
}

fn glove_project(xy:vec2<f32>,height:f32,axis:vec2<f32>) -> vec2<f32> {
    let up=sqrt(max(0.,1.-g.view.z*g.view.z));
    return vec2<f32>(dot(xy,vec2<f32>(axis.x,-axis.y)),dot(xy,axis.yx)*g.view.z-height*up);
}

fn shade(p:vec2<f32>, c:vec3<f32>, info:vec2<u32>)->vec3<f32> {
    let base=storm_shade(p,c,info);
    let origin=g.blink[94];
    if(origin.w<=0.){return base;}
    let d=(p-origin.xy)*origin.z;
    let size=g.blink[93].z;
    let arc=g.blink[96];
    let slam=origin.w>2.5;
    // Include the forward offset of the crater at any camera rotation.
    let pad=select(vec2<f32>(20.,50.)*size,vec2<f32>(17.,25.)*size+vec2<f32>(arc.y),slam);
    if(any(abs(d)>pad+vec2<f32>(arc.x))){return base;}
    let motion=g.blink[95];
    let fists=g.blink[97];
    let aa=.56*origin.z;
    let f=motion.z;
    let primary=glove_project(fists.xy,arc.z,motion.xy);
    let other=glove_project(fists.zw,arc.w,motion.xy);
    let reach=select(distance(d,primary),min(distance(d,primary),distance(d,other)),slam);
    let charge=select(smoothstep(1.,7.,f)*(1.-smoothstep(10.,16.,f)),
                      smoothstep(4.,13.,f)*(1.-smoothstep(16.,19.,f)),slam);
    let halo=max(0.,1.-reach/(47.*size));
    let glow=charge*halo*halo*mix(vec3<f32>(76.,25.,162.),vec3<f32>(119.,76.,209.),motion.w);
    // The airborne pieces are depth tested in the mesh pass.
    if((info.g & OBJECT)!=0u){
        return base+glow*.52;
    }
    if(!slam){return base+glow+fist_pressure(d,motion,arc);}
    if(f<14.9999){return base+glow;}
    let age=max(0.,f-15.);
    let q=fist_plane(d,motion.xy,0.)-vec2<f32>(0.,arc.y);
    let light=fist_crater(q/size,age,arc.x/size,motion.w,min(2.3,aa/size/max(.28,g.view.z)));
    let result=base+glow+light;
    let center=vec2<f32>(-motion.y,motion.x*g.view.z)*arc.y;
    let extent=abs(d-center);
    if(extent.x>arc.x+17.*size || extent.y>arc.x*g.view.z+25.*size){return result;}
    return fist_debris(d,result,age,motion.w,aa);
}
