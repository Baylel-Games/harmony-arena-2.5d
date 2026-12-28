// The terraces and peaks use the same camera as the arena. Use three
// different depths for the skyline, the lit parapet and the near rain.
fn ridge(x:f32, seed:f32)->f32{
    let q=vec2<f32>(x,seed);
    return 40.*vnoise(q,59.)+15.*vnoise(q,17.)+5.*vnoise(q,4.)+2.*vnoise(q,1.3);
}

fn thunderhead(q:vec2<f32>,pan:f32,drift:f32,t:f32,power:f32,flash:f32)->vec3<f32>{
    let sky=vec3<f32>(13.,18.,43.);
    let mist=mix(vec3<f32>(55.,104.,145.),vec3<f32>(101.,79.,168.),power);
    let far=q.x+pan*.15+drift*.04;
    let drop=vec2<f32>(far+t*4.,q.y*2.7);
    let vapour=.66*vnoise(drop,53.)+.27*vnoise(drop,18.)+.13*vnoise(drop,6.);
    let moon=length(vec2<f32>((fract((far+78.)/381.)-.5)*381.,q.y-75.));
    let shine=exp(-moon/43.);
    let beam=vec3<f32>(112.,149.,188.)*(1.-power*.2);
    var c=sky+mist*(.95-smoothstep(4.,136.,q.y)*.87)+beam*(shine*.63+flash*.76);
    if(moon<21.){c+=vec3<f32>(138.,147.,154.)*(.92+.08*vnoise(drop,6.));}
    c=mix(c,sky+mist*.14,smoothstep(.22,.88,vapour)*.83);
    c+=mist*flash*.7;
    let a=ridge(far,132.)*1.35;
    if(q.y<a){c=sky+mist*(.46+.33*(1.-q.y/a)+.42*flash);}
    let b=ridge(q.x+pan*.32+drift*.14,257.)*.89;
    if(q.y<b){c=sky+mist*(.14+.29*(1.-q.y/b)+.27*flash);}
    let x=q.x+pan*.6+drift*.44;
    let h=ridge(x,415.)*.49;
    if(q.y<h){c=sky+mist*(.05+.19*(1.-q.y/h)+.09*flash);}
    // Distant lanterns and the silhouette of the balustrade.
    let u=q.x+pan+drift*.84;
    let pole=abs(fract(u/106.)-.5)*106.;
    let rail=abs(fract(u/13.25)-.5)*13.25;
    let post=vec3<f32>(12.,14.,31.);
    if(q.y<3. || abs(q.y-8.)<1. || abs(q.y-5.)<.6 || (rail<1. && q.y<8.) || (pole<2. && q.y<17.)){c=post;}
    let glow=length(vec2<f32>(pole,q.y-18.));
    let flame=.88+.12*sin(7.*t+floor(u/106.)*6.);
    if(pole<3. && abs(q.y-18.)<4.){c=vec3<f32>(255.,165.,68.)*flame;}
    if(pole<5.-(q.y-21.)*1.4 && q.y>21. && q.y<24. || pole<4.2 && abs(q.y-14.)<.8){c=post;}
    c+=vec3<f32>(185.,77.,18.)*flame*exp(-glow/6.4);
    return c;
}

fn showers(pos:vec2<f32>,t:f32,slope:f32,seed:f32)->f32{
    let grid=vec2<f32>(pos.x-pos.y*slope,pos.y-t*562.);
    let scale=vec2<f32>(34.,89.);
    let id=vec2<i32>(floor(grid/scale));
    let h=hash2(id+vec2<i32>(i32(seed),67));
    let k=hash2(id+vec2<i32>(55,i32(seed)));
    let delta=abs(fract(grid/scale)*scale-vec2<f32>(2.+30.*h,16.+57.*k));
    return max(0.,1.-delta.x*1.16)*max(0.,1.-delta.y/(5.+10.*h))*k;
}

// Short lived spray trails the planted hands. Sparks travel ballistically:
// unlike the rain, fragments stay attached to the point of impact.
fn spray(q:vec2<f32>,age:f32,squash:f32,wide:bool,power:f32)->vec3<f32>{
    if(age<0. || age>.83){return vec3<f32>(0.);}
    var c=vec3<f32>(0.);
    let total=select(12,56,wide);
    let extent=select(.3,1.,wide);
    let factor=sqrt(1.-squash*squash);
    for(var j=0; j<total; j++){
        let s=f32(j);
        let a=fract(.62171*s)*6.28318;
        let dt=(age-.066*fract(s*.89))/extent;
        if(dt<0.){continue;}
        let d=99.+155.*fract(s*.419);
        let z=dt*(137.+222.*fract(s*.17)-412.*dt);
        if(z<0.){continue;}
        let r=(11.+dt*d)*extent;
        let pos=vec2<f32>(cos(a)*r,sin(a)*r*squash-z*factor*extent);
        let delta=q-pos;
        if(abs(delta.x)>6. || abs(delta.y)>9.){continue;}
        let size=(1.+3.*fract(s*.378))*extent;
        let shine=fract(s*.71);
        let m=length(vec2<f32>(delta.x+.49*delta.y*cos(a),delta.y*.69));
        let bright=mix(vec3<f32>(255.,162.,70.),vec3<f32>(159.,96.,255.),power);
        let shade=select(vec3<f32>(37.,35.,65.),bright,shine<.58);
        if(m<size){c+=shade*(1.-smoothstep(.42,.78,dt));}
        if(shine<.58){c+=bright*max(0.,1.-m/(size*2.7))*.39;}
    }
    return c;
}

fn vein(path:vec2<f32>, seed:f32, energy:f32) -> vec3<f32> {
    let v=vec2<f32>(path.x,seed*29.);
    let r=(vnoise(v,27.)-.5)*27.+(vnoise(v,9.)-.5)*12.+(vnoise(v,3.)-.5)*5.;
    let wire=abs(path.y-r);
    let branch=abs(path.y-r*.57+(path.x-58.)*.63);
    let f=1.-smoothstep(.24,1.2,wire);
    let twig=(1.-smoothstep(.14,.66,branch))*smoothstep(54.,77.,path.x)*(1.-smoothstep(79.,113.,path.x));
    let glow=exp(-wire*.16);
    return energy*(vec3<f32>(127.,55.,251.)*glow+vec3<f32>(210.,201.,255.)*(f+twig));
}

fn shade(p:vec2<f32>, c:vec3<f32>, info:vec2<u32>)->vec3<f32>{
    let state=g.blink[94];
    let time=state.x;
    let power=state.y;
    let age=state.z;
    let alt=state.w;
    let anchor=g.blink[95];
    let extra=g.blink[96];
    let speed=extra.x;
    let uv=p/g.view.xy;
    let screen=(p-g.view.xy*.5-g.shake.xy)/g.view.w;
    let local=screen-anchor.xy;
    let tilt=g.view.z;
    let actor=(info.g&OBJECT)!=0u;
    let drift=-anchor.w*g.cam.w+anchor.x;
    let pan=-anchor.z*202.;
    let rail= -local.y-192.*tilt;
    let strike=exp(-abs(time-12.431)*12.);
    let flash=exp(-age*14.)+.62*exp(-abs(time-0.18)*17.)+.34*exp(-abs(time-8.05)*12.)+
        .59*exp(-abs(time-15.35)*14.)+.46*exp(-abs(time-26.52)*13.)+strike;
    let tint=mix(vec3<f32>(85.,167.,226.),vec3<f32>(162.,94.,255.),power);
    let centre=local+vec2<f32>(0.,alt+40.+power*16.);
    let pool=exp(-dot(centre,centre)*.00016);
    var out=vec3<f32>(0.);
    if(actor){
        out=storm_shade(p,c,info);
        let edge= !is_object(vec2<i32>(p)+vec2<i32>(-2,-2));
        out=out*vec3<f32>(1.12,1.08,1.09)-vec3<f32>(3.,3.,1.);
        out+=tint*(.16*flash+select(0.,.39+.34*flash,edge));
    }else{
        let w=court_position(p);
        let ground=vec2<f32>(local.x,local.y/tilt);
        let grit=vnoise(w,15.);
        // Wet blue slate and copper tracery under a travelling pool of light.
        let wet=vnoise(vec2<f32>(screen.x+drift+pan,ground.y*3.1),12.);
        let glint=pow(max(0.,1.-abs(fract((screen.x+pan+drift*.84)/106.)-.5)*7.4),2.);
        let high=smoothstep(0.,200.,-ground.y);
        let grade=vec3<f32>(.25,.33,.51)+vec3<f32>(.22,.19,.21)*pool;
        let hot=max(0.,c.r-c.b);
        out=c*grade+vec3<f32>(.59,.18,.04)*hot;
        out+=vec3<f32>(208.,94.,18.)*glint*high*wet*wet*.61;
        out+=tint*(.10*pool+.12*high+(.22+.39*grit)*flash+.09*wet*wet);
        if(rail>0.){
            out=thunderhead(vec2<f32>(screen.x,rail),pan,drift,time,power,flash);
        }
        // The last two jumps draw charge out of the clouds.
        if(alt>25. && power>.5){
            let height=-local.y-alt;
            let load=smoothstep(25.,102.,alt);
            let bias=select(-1.,1.,local.x>0.);
            let path=vec2<f32>(height,abs(local.x)-30.-(height-90.)*.68);
            out+=vein(path,floor(time*10.)+bias*4.,load*smoothstep(66.,109.,height)*(.8+.24*sin(time*31.)));
        }
        if(extra.y>=0. && power>.5 && abs(g.cam.w)>.45){
            let x=local.x*sign(g.cam.w);
            let y=local.y+57.+.18*x+sin(extra.y*6.283)*8.;
            let current=smoothstep(8.,51.,x)*(1.-smoothstep(50.,174.,x))*abs(g.cam.w);
            out+=vein(vec2<f32>(x,y),floor(time*13.),current*.82);
            out+=vein(vec2<f32>(x,y-27.),floor(time*11.)+5.,current*.43);
        }
        if(age<.39 && power>.5){
            let rel=local-vec2<f32>(-g.cam.w,g.cam.z*tilt)*42.;
            let amp=1.-smoothstep(.06,.39,age);
            let bolt=vec2<f32>(-rel.y,abs(rel.x)+.29*rel.y-19.);
            out+=vein(bolt,sign(rel.x)*5.+floor(age*13.),amp*smoothstep(2.,33.,-rel.y));
        }
        let pulse=storm_shade(p,c,info)-field_shade(p,c,info);
        out+=pulse;
        if(age<.92){
            let hit=ground-vec2<f32>(-g.cam.w,g.cam.z)*36.*(1.+power*.18);
            let blast=storm_ground(hit,age,0.,128.+power*52.,.7/g.view.w);
            out+=mix(blast.zxy*vec3<f32>(1.,.98,.71),blast,.38+power*.62);
            let wave=length(hit)-26.-age*276.+grit*12.;
            let dust=(1.-smoothstep(.12,.75,age))*max(0.,1.-abs(wave)/26.);
            out+=vec3<f32>(114.,107.,158.)*dust*wet;
        }
    }
    if(age<.83){
        let strikePos=vec2<f32>(-g.cam.w,g.cam.z*tilt)*36.*(1.+power*.18);
        out+=spray(local-strikePos,age,tilt,true,power);
    }
    if(extra.y>=0.){
        let offset=vec2<f32>(-g.cam.w,g.cam.z*tilt);
        let dist=(36.-extra.y*132.)*(1.+power*.18);
        let q=local-offset*dist;
        if(abs(q.x)<72. && abs(q.y)<56.){
            let dx=vec2<f32>(g.cam.z,g.cam.w*tilt)*20.;
            let dt=extra.y*.59;
            out+=spray(q-dx,dt,tilt,false,power)+spray(q+dx,dt+.03,tilt,false,power);
        }
    }
    let wind= -.19+g.cam.w*speed*.21;
    let rain=showers(p,time,wind,5.)+showers(p*1.58,time*.91,wind,8.)*.68;
    out+=vec3<f32>(123.,158.,208.)*rain*select(.49,.24,actor);
    let corner=smoothstep(.22,.74,length((uv-.5)*vec2<f32>(1.,.91)));
    let grain=(hash2(vec2<i32>(p)+vec2<i32>(i32(time*30.),1))-.5)*2.6;
    out=out*(1.-.46*corner)+vec3<f32>(grain);
    if(extra.w>.5){
        out=mix(vec3<f32>(6.,6.,20.)+vec3<f32>(11.,6.,25.)*exp(-9.*abs(uv.y-.54)),out,.13+.87*smoothstep(.28,.65,uv.x));
    }
    return max(vec3<f32>(0.),out);
}
