// The interactive surfaces are painted before hostile casts. The exact
// sizes are sent by the simulation. A spent surface still shows its timer.
fn road_device(q:vec2<f32>, extent:vec2<f32>, shape:u32, radius:f32, u:f32,
               state:u32, tile:vec3<f32>)->vec3<f32>{
    if(any(abs(q)>vec2<f32>(radius+30.))){return tile;}
    let time=g.game_fx.y;
    var c=tile;
    let gold=vec3<f32>(255.,196.,85.);
    if(shape==9u){
        let e=extent-abs(q);
        let d=min(e.x,e.y);
        let heat=select(select(0.,.39+.61*u,state==1u),1.,state==2u);
        if(d< -7.) {return c;}
        let dot_uv=abs(fract((q+extent)/(extent*vec2<f32>(.5,2./3.)))-.5);
        let socket=length(dot_uv);
        let panel=min(.5-dot_uv.x,.5-dot_uv.y);
        let coal=vec3<f32>(255.,54.,22.);
        let glow=vec3<f32>(255.,197.,77.);
        let flicker=sin(time*17.)*.13+.72;
        let flash=select(.16,0.,state==3u)+flicker*heat;
        if(d>=0.){
            c=vec3<f32>(58.,51.,60.)*(.92+.19*vnoise(q,5.)+panel*.49);
            if(panel<.033){c*=.4;}
            else if(panel<.061){c*=1.28;}
            if(socket<.256){c*=select(1.63,.37,socket<.215);}
            if(socket<.141){c=vec3<f32>(22.,16.,31.)+flash*coal;}
            if(d<6.){
                c=vec3<f32>(155.,105.,74.)*select(.7,1.3,d<2.);
                if(d<1. || d>5.){c*=.41;}
                if(abs(e.y-3.)<1.84 && fract((q.x-q.y)/22.)<.28){c*=.27;}
            }
            if(length(e-vec2<f32>(5.))<3.3){c=gold*.82;}
            if(state==3u){
                c*=.64;
                if(abs(e.y-3.)<1.6 && q.x<extent.x*(2.*u-1.)){c=gold*.82;}
            }
            if(state==1u){
                let a=abs(q)/extent;
                let shrinking=abs(max(a.x,a.y)-(1.-u));
                if(shrinking<.025 && u<.96){c=glow*.91;}
                if(fract((q.x-q.y+time*46.)*.043)<.21){c+=coal*.19;}
            }
            c+=coal*heat*(.28+flicker*.26);
        }
        if(state==1u || state==2u){
            if(abs(d)<4.){c=mix(coal,glow,select(.16,.88,abs(d)<1.76));}
            c+=coal*max(0.,1.-abs(d)/9.)*.33;
        }
        return c;
    }
    let r=length(q);
    if(shape==12u){
        // The entire annulus strikes on the third toll. The solid rims do
        // not move. Only the highlight between them counts down to impact.
        let band=f32(state);
        let edge=abs(r-radius);
        if(edge>band){return c;}
        let lit=vec3<f32>(255.,92.,49.);
        let glint=vec3<f32>(255.,187.,93.);
        let tick=fract(atan2(q.x,q.y+.0001)*7.64+time*.34);
        let pulse=.48+.31*u+.12*sin(time*12.);
        c=mix(c,lit,.14+.21*u);
        if(edge>band-2.6){c=mix(lit,glint,pulse);}
        if(abs(edge-band*(1.-u))<2.1){c=mix(c,glint,pulse);}
        if(tick<.11 && edge>band-10.){c+=glint*.25;}
        return c;
    }
    let x=r/radius;
    if(r>radius+21.){return c;}
    let a=atan2(q.x,-q.y+.0001)/6.2831853;
    let k=fract(a);
    let alive=u>.9999;
    let spin=sin(6.2831853*(k*4.-time*.56));
    let shine=vec3<f32>(234.,255.,221.);
    var light=gold;
    var soil=vec3<f32>(111.,48.,29.);
    if(shape==7u){
        light=vec3<f32>(78.,255.,205.);
        soil=vec3<f32>(23.,81.,78.);
    }else if(shape==8u){
        light=vec3<f32>(187.,103.,255.);
        soil=vec3<f32>(45.,21.,90.);
        if(g.game_fx.z==7.){light=road_ice;soil=vec3<f32>(19.,65.,90.);}
    }else if(shape==11u){
        light=vec3<f32>(100.,200.,255.);
        soil=vec3<f32>(27.,48.,104.);
    }
    if(x<1.10){
        c=mix(c,soil,select(.79,.94,x>.84));
        if(abs(x-.855)<.021 || abs(x-1.063)<.024){c=gold*.69;}
        if(x>.89 && x<1.03 && abs(fract(16.*k)-.5)<.084){c=light*.66;}
    }
    if(!alive) {
        if(x<1.06){c*=.72;}
        if(abs(x-.95)<.042 && k<u){c=light*.89;}
        return c;
    }
    if(shape==7u && x<.85){
        // Three feathers run north, in phase with the rising particles.
        let chevron=abs(fract((q.y-abs(q.x)*.69+time*32.)/26.)-.5)*26.;
        let taper=abs(q.x)*.101;
        if(chevron<8.-taper && abs(q.x)<32.){
            c=mix(light,shine,select(.09,.85,chevron<4.-taper));
            c*=1.-smoothstep(.59,.87,x);
        }
        if(abs(x-.72)<.023 && abs(q.x)>32.){c=light;}
    }
    if(shape==8u && x<.89){
        let orb=abs(fract(2.*k+x*1.94+time*.64)-.5);
        c=mix(vec3<f32>(18.,18.,46.),soil,x+.48);
        c+=light*(.28+.57*x)*smoothstep(.13,.43,orb)*x;
        if(orb>.452 && x>.23){c=mix(light,vec3<f32>(108.,252.,244.),x);}
        if(abs(x-.83)<.041){c=shine;}
    }
    if(shape==11u && x<.85){
        let angle=(fract(k*6.+.5)-.5)*1.047198;
        let flake=abs(sin(angle)*x);
        let along=cos(angle)*x;
        let fork=abs(flake-(along-.34));
        c+=light*.28*(1.-smoothstep(.02,.23,flake));
        if(flake<.042 || (fork<.041 && along>.32 && along<.61) ||
            abs(x-.22)<.038 || x<.14){c=mix(light,shine,.62);}
    }
    if(shape==10u && x<.88){
        let lotus=abs(x-.54)+abs(sin(a*25.13274))*.6;
        if(lotus<.32){c=mix(soil,gold,select(.56,.94,lotus>.24));}
        if(x<.32 || abs(x-.85)<.05){c=gold;}
    }
    if(abs(x-.969)<.038){c=mix(light,shine,.45+.37*spin);}
    let dazzle=max(0.,1.-abs(r-radius)/18.);
    return c+light*(.075+.27*dazzle*dazzle+.063*spin)*max(0.,1.4-x*.84);
}
