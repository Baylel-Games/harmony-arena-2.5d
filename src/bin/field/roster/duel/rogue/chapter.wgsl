// The Final Ascent. "p" is in the 1440 x 828 room plans in road/chapter.
// These are world surfaces. Highlights and silhouettes survive the F view.
fn marsh_bank(p:vec2<f32>)->f32{
    return min(cw_marsh(p),-max(max(cw_creek(p),cw_delta(p)),max(cw_outlet(p),cw_inlet(p))));
}
fn moonwater(p:vec2<f32>,d:f32,t:f32)->vec3<f32>{
    let uv=vec2<f32>(p.x*.59,p.y*2.7);
    let wave=vnoise(uv+vec2<f32>(19.*t,6.*t),18.);
    let ripple=vnoise(uv*vec2<f32>(.89,1.92)-vec2<f32>(13.*t,0.),9.);
    let light=vnoise(p+vec2<f32>(t*4.,0.),130.);
    let y=p.y+3.*wave;
    let h=fract(.055*y+.1*t+wave*.18+ripple*.05);
    let dew=wave*.57+ripple*.26+h*.17;
    var c=mix(vec3<f32>(23.,30.,66.),vec3<f32>(30.,101.,123.),light*.61+.38*dew);
    c+=vec3<f32>(61.,27.,57.)*smoothstep(.42,.85,light)*(.22+.63*wave);
    let shoal=1.-smoothstep(5.,46.,-d);
    c+=vec3<f32>(0.,51.,36.)*shoal;
    if(dew>.694 && h>.71){c+=vec3<f32>(69.,113.,125.)*(.44+shoal*.41);}
    if(abs(d+5.+wave*4.)<1.6 || abs(d+16.+wave*6.)<1.22 && ripple>.39){
        c=mix(c,road_ice,.71);
    }
    let lip=marsh_bank(p-vec2<f32>(0.,16.));
    if(lip>0.){
        c=vec3<f32>(44.,35.,52.)*(.62+vnoise(p,5.));
        if(lip<2.6){c=vec3<f32>(79.,160.,157.);}
        if(lip>12.){c*=.59;}
    }
    return c;
}
fn bamboo(p:vec2<f32>,hemi:f32)->vec3<f32>{
    let q=vec2<f32>(p.x,abs(p.y));
    let bx=floor(p.x/14.);
    let pick=hash2(vec2<i32>(i32(bx),83));
    let seam=fract(p.x/14.);
    let d=hemi+pick*5.-q.y;
    var c=mix(vec3<f32>(116.,76.,59.),vec3<f32>(184.,130.,86.),pick);
    let fiber=sin(p.x*3.1+vnoise(p,12.)*1.8);
    c*=1.+.074*fiber+.1*road_grit(p);
    if(seam<.106 || d<.3){c*=.48;}
    else if(seam<.21){c*=1.32;}
    if(fract((p.y+pick*118.)/54.)<.061){c*=.79;}
    if(abs(d-6.)<6.){c*=.72;}
    let knot=abs(q.y-hemi+8.);
    if(knot<3.6){
        c=road_brass*select(.47,.79,fract((q.x+p.y)/5.)>.36);
        if(knot>2.66){c*=.44;}
    }
    if(abs(q.y-hemi+17.)<2. && abs(seam-.5)<.15){c*=.39;}
    return c;
}
fn moonwake(p:vec2<f32>,t:f32)->vec3<f32>{
    let d=marsh_bank(p);
    if(d<0.){return moonwater(p,d,t);}
    let n=vnoise(p,39.);
    let nt=vnoise(p,6.);
    let grass=vec3<f32>(55.,104.,81.)*(.76+.23*nt+.31*n+.21*road_grit(p));
    var c=mix(grass,vec3<f32>(111.,87.,136.),smoothstep(.57,.84,n)*.72);
    if(nt<.31 && road_grit(p)>.84){c+=vec3<f32>(77.,92.,42.);}
    let bend=715.+(p.y-399.)*.113+16.*sin(p.y*.025);
    let curve=405.+(p.x-586.)*.149+17.*sin(p.x*.009);
    let lane=min(abs(p.x-bend)*.72,abs(p.y-curve));
    let spur=abs(p.y-374.+(p.x-1145.)*.46)+max(0.,1040.-p.x);
    let cut=min(lane,spur);
    var earth=vec3<f32>(111.,105.,122.)*road_cut(p,vec2<f32>(49.,25.),.5);
    earth+=vec3<f32>(13.,18.,4.)*n;
    let moss=11.*nt+18.*n;
    c=mix(c,earth,1.-smoothstep(40.,61.,cut-moss));
    if(d<17.+(nt-.5)*8.){
        c=mix(vec3<f32>(55.,48.,68.),grass,.44+.32*n);
        if(d>10.){c*=1.19;}
        if(d<2.5){c*=.55;}
    }
    let walk=p.y-393.-.086*(p.x-439.);
    let high=p.y-456.-.08*(p.x-915.);
    if(p.x>286. && p.x<608. && abs(walk)<43.){
        c=bamboo(vec2<f32>(p.x,walk),42.);
    }
    if(p.x>808. && p.x<1083. && abs(high)<44.){
        c=bamboo(vec2<f32>(p.x+5.,high),43.);
    }
    // A scatter of pale blossom petals between the causeways.
    if(cut>68. && n>.56 && road_grit(p*.46)>.965){
        c=mix(c,vec3<f32>(243.,132.,197.),.65*road_grit(p));
    }
    return c;
}

fn loom_deck(p:vec2<f32>)->f32{
    return min(cw_loom(p),-max(cw_shaft(p),cw_shuttle(p)));
}
fn loom_drop(p:vec2<f32>,d:f32,t:f32)->vec3<f32>{
    // Spinning bands of silk and the lamps on the workshop floor below.
    let gap=loom_deck(p-vec2<f32>(.0,65.));
    let haze=1.-smoothstep(35.,203.,abs(d));
    let web=vec2<f32>(p.x+p.y*.23,p.y-p.x*.17);
    let spools=fract(web/vec2<f32>(61.,49.))-.5;
    let i=road_grit(floor(web/vec2<f32>(61.,49.)));
    var c=vec3<f32>(13.,20.,39.)+vec3<f32>(5.,38.,41.)*haze;
    if(i>.59){
        let ring=length(spools);
        c+=vec3<f32>(28.,61.,57.)*(1.-smoothstep(.21,.5,ring));
        if(abs(ring-.30)<.025 || ring<.061){c+=vec3<f32>(66.,41.,16.);}
    }
    let a=fract((web.x*.83+web.y*.44)/92.);
    if(a<.37){
        let fibre=fract(a*17.);
        let strand=mix(vec3<f32>(87.,31.,45.),vec3<f32>(24.,96.,104.),step(.0,sin((web.x+web.y*.53)*.026)));
        c=mix(c,strand,.39+.32*fibre+.07*sin(p.y*.14+t*2.));
    }
    if(gap>0.) {
        let v=fract(p.x/46.);
        c=road_face(p,gap,vec3<f32>(67.,46.,48.))*(1.-.52*smoothstep(0.,74.,-d));
        if(v<.17){c=vec3<f32>(16.,26.,37.);}
        if(v>.18 && v<.21){c+=road_brass*.26;}
        if(gap<3.){c*=.45;}
    }
    return c;
}
fn loomworks(p:vec2<f32>,t:f32)->vec3<f32>{
    let d=loom_deck(p);
    if(d<0.){return loom_drop(p,d,t);}
    let q=p-vec2<f32>(720.,414.);
    let loom=vec2<f32>(p.x+.41*p.y,1.18*p.y-.37*p.x);
    let wood=road_cut(loom,vec2<f32>(132.,19.),.5);
    let grain=vnoise(loom*vec2<f32>(.11,1.),3.);
    var c=vec3<f32>(123.,84.,73.)*wood*(.9+.21*grain);
    let lane=min(abs(p.x-759.)*.74,min(abs(p.y-584.),abs(p.y-277.)));
    let selvage=lane-45.;
    let thread=fract((p.x+p.y)*.305);
    if(selvage<11. && d>14.){
        let weave=abs(fract((abs(q.x)+abs(q.y)*1.64)/36.)-.5);
        let flower=abs(fract((abs(q.x)-abs(q.y)*1.64)/36.)-.5);
        let dye=mix(vec3<f32>(37.,74.,83.),vec3<f32>(42.,107.,117.),(1.-weave)*.85);
        c=dye*(.9+.15*thread+.08*road_grit(p));
        if(weave+flower<.25){c+=vec3<f32>(23.,27.,19.);}
        if(selvage>0.){c*=.69;}
        if(abs(selvage-1.)<1.3 || abs(selvage-10.)<1.2 ||
           (abs(selvage-5.)+weave*10.<3. && flower<.46)){c=road_brass*.87;}
        if(selvage< -38.){c*=.9+.12*flower;}
    }
    if(d<19.){
        c=vec3<f32>(64.,44.,52.)*wood;
        if(abs(d-16.)<1.68 || abs(d-2.)<1.81){c=road_brass*.81;}
        if(abs(d-9.)+23.*abs(fract((p.x+.7*p.y)/31.)-.5)<3.8){c=road_ice*.81;}
    }
    return c;
}

// Long red nave, raised rosette and soot-stained limestone transepts.
fn ashen_cloister(p:vec2<f32>,t:f32)->vec3<f32>{
    let d=cw_cloister(p);
    let xy=(p-vec2<f32>(720.,407.))/vec2<f32>(1.,cw_squash);
    let q=abs(xy);
    let dust=vnoise(p,45.);
    if(d<0.){
        let wall=cw_cloister(p-vec2<f32>(0.,72.));
        let v=abs(fract(p.x/74.)-.5);
        var c=vec3<f32>(57.,43.,62.)*(.46+.47*dust+.14*vnoise(p,12.));
        let lamps=vec2<f32>(p.x+p.y*.63,p.y-p.x*.21)/vec2<f32>(24.,22.);
        let h=road_grit(lamps);
        if(h>.53){
            let glow=length(fract(lamps)-.5);
            c+=road_fire*pow(max(0.,1.-glow*1.94),4.)*.88;
            if(glow<.07){c=road_brass;}
        }
        if(wall>0.){
            c=road_face(p,wall,vec3<f32>(79.,65.,81.));
            if(v<.29 && wall>5. && wall<50.-v*43.){c*=.46;}
            if(v>.346){c*=1.24;}
        }
        return c;
    }
    let marble=road_cut(p,vec2<f32>(53.,37.),0.);
    let grain=vnoise(vec2<f32>(p.x*.31,p.y+p.x*.51+dust*16.),7.);
    var c=vec3<f32>(140.,134.,139.)*marble*(.81+dust*.24+.13*grain);
    let vein=abs(grain-.44);
    if(vein<.032){c*=.93;}
    let lane=min(q.x,q.y);
    let rug=lane-82.;
    let axis=max(q.x,q.y);
    let hem=abs(fract(axis/29.)-.5)*16.;
    if(rug<10.){
        let crest=abs(fract((axis+q.x+q.y)/83.)-.5);
        let diamonds=abs(fract(lane/61.)-.5)+abs(fract(axis/61.)-.5);
        c=mix(vec3<f32>(123.,45.,67.),vec3<f32>(147.,56.,63.),.36+dust*.63);
        c*=.93+.09*road_grit(p)+.1*crest;
        if(abs(diamonds-.41)<.057){c*=1.12;}
        if(rug> -11.){c*=.62;}
        if(abs(rug-7.)<1.6 || abs(rug+9.)<1.7 || (hem+abs(rug)<5.4)){c=road_brass*.93;}
        if(abs(rug+18.)<1.1){c*=1.42;}
    }
    let r=length(xy);
    if(r<184.){
        let a=atan2(xy.y,xy.x+.001);
        let petal=abs(sin(a*6.));
        let hue=.5+.5*cos(a*6.);
        let rose=abs(r-107.)+49.*pow(petal,1.9);
        c=vec3<f32>(71.,57.,80.)*marble;
        if(rose<45.){c=mix(vec3<f32>(74.,79.,119.),vec3<f32>(145.,57.,80.),hue)*marble;}
        if(abs(rose-46.)<2.1 || abs(r-160.)<2.7 || abs(r-181.)<2.4 ||
            abs(r-171.)+abs(sin(a*24.))*9.<5.6 || abs(r-59.)<3.){c=road_brass*.93;}
    }
    // Light cast by the clerestory. Outside the path of the three seals.
    let w=vec2<f32>(q.x+xy.y*.22,xy.y);
    let stripe=abs(fract(w.x/67.)-.5);
    let pool=1.-smoothstep(80.,275.,length(w-vec2<f32>(302.,-175.)));
    c+=mix(vec3<f32>(59.,16.,3.),vec3<f32>(11.,37.,61.),dust)*pool*smoothstep(.04,.12,stripe);
    return road_laid(p,d,c,vec3<f32>(173.,127.,79.));
}

// A pair of wide molten rivers cuts through the blast works.
fn slag(p:vec2<f32>,d:f32,t:f32)->vec3<f32>{
    let flow=vec2<f32>(p.x*.44-sign(p.y-414.)*t*24.,p.y*1.69);
    let h=vnoise(flow,19.);
    let k=vnoise(flow+vec2<f32>(0.,h*17.),7.);
    let rock=vnoise(p+vec2<f32>(t*14.,0.),37.);
    var c=mix(vec3<f32>(115.,30.,27.),vec3<f32>(255.,122.,29.),h*.74+k*.41);
    if(abs(h-.34)<.058 || k>.78){c=vec3<f32>(255.,187.,53.);}
    if(rock*.63+h*.37<.385){
        c=mix(vec3<f32>(59.,34.,44.),vec3<f32>(127.,42.,31.),h+.12);
    }
    let wall=cw_bastion(p-vec2<f32>(0.,62.));
    if(wall>0.){
        c=road_face(p,wall,vec3<f32>(76.,46.,50.));
        let pipe=fract(p.x/102.);
        if(pipe<.16){c*=.47+pipe*6.;}
        c+=road_fire*(1.-smoothstep(0.,32.,wall))*.94;
        if(wall<3.+k*3.){c+=road_brass*.55;}
    } else {
        c*=1.-.52*smoothstep(51.,204.,-d);
    }
    return c;
}
fn foundry(p:vec2<f32>,t:f32)->vec3<f32>{
    let d=cw_bastion(p);
    if(d<0.){return slag(p,d,t);}
    let n=vnoise(p,23.);
    let uv=(p-vec2<f32>(718.,410.))/vec2<f32>(94.,64.);
    let joints=abs(fract(uv)-.5);
    let face=max(joints.x,joints.y);
    let bolt=length((joints-.402)*vec2<f32>(1.,.74));
    let scuff=vnoise(vec2<f32>(p.x*.25,p.y*2.),5.);
    var c=mix(vec3<f32>(76.,69.,75.),vec3<f32>(115.,94.,85.),road_grit(uv)*.41+.38*n+.21*scuff);
    c*=.94+road_grit(p)*.11;
    if(face>.482){c*=.57;}
    else if(face>.455){c*=1.18;}
    if(bolt<.044){c*=select(.54,1.33,bolt<.024);}
    let q=p-vec2<f32>(718.,410.);
    let lane=vec2<f32>(dot(q,vec2<f32>(.91,.41)),dot(q,vec2<f32>(-.41,.91)));
    let rail=abs(lane.y);
    if(rail<63.){
        let seam=fract(lane.x/27.);
        c=vec3<f32>(63.,59.,67.)*(.81+.35*seam+.2*n);
        if(seam<.083){c*=.45;}
        if(abs(rail-51.)<9.){c=mix(c,road_brass,.38);}
        if(abs(rail-55.)<2.2 || abs(rail-47.)<1.6){c=road_brass*.79;}
        if(abs(rail-34.)<4.2 && fract(lane.x/39.)>.49){c*=1.31;}
    }
    if(d<24.){
        c=vec3<f32>(70.,52.,53.)*(.81+.35*n);
        if(d>20. || d<3.){c*=1.7;}
        if(abs(d-11.)<6. && fract((p.x+p.y*1.49)/25.)<.48){c=road_brass*.72;}
    }
    return c+road_fire*(1.-smoothstep(0.,52.,d))*(.33+.073*sin(t*4.+p.x*.019));
}

fn starfield(p:vec2<f32>,t:f32)->vec3<f32>{
    let uv=vec2<f32>(p.x-t*2.,p.y+.24*p.x+35.*sin(p.x*.008));
    let f=vnoise(uv,143.);
    let cloud=vnoise(uv-vec2<f32>(3.*t,0.),37.);
    var c=mix(vec3<f32>(6.,11.,33.),vec3<f32>(43.,54.,112.),f);
    c+=vec3<f32>(74.,36.,81.)*max(0.,cloud+.71*f-.71);
    for(var i=1.;i<=2.;i+=1.){
        let stars=p/(21.*i)+vec2<f32>(.0,33.*i);
        let pick=road_grit(stars);
        let q=abs(fract(stars)-vec2<f32>(.15+.71*pick,.18+.66*road_grit(stars+vec2<f32>(3.,5.))));
        if(pick>.56){
            let b=1.-smoothstep(.0,.076,length(q));
            let tail=max(0.,1.-min(q.x,q.y)*57.-max(q.x,q.y)*6.8);
            c+=vec3<f32>(177.,198.,255.)*(b+tail)*(.81+.19*sin(pick*400.+t*2.7));
        }
    }
    return c;
}
fn cathedral(p:vec2<f32>,t:f32)->vec3<f32>{
    let d=cw_knell(p);
    let pos=(p-vec2<f32>(720.,414.))*vec2<f32>(1.,1./cw_squash);
    let radial=length(pos);
    let a=atan2(pos.y,pos.x+.001);
    let phase=g.wind2.w;
    let second=phase>1.5;
    let broken=phase==1. || phase==3.;
    let metal=vec3<f32>(210.,155.,79.);
    let ink=vec3<f32>(41.,37.,64.);
    let fire=select(vec3<f32>(124.,143.,241.),vec3<f32>(255.,144.,45.),second);
    let orbit=select(fire,road_ice,broken);
    let pulse=.89+.11*cos(t*3.);
    if(d<0.){
        let face=cw_knell(p-vec2<f32>(0.,57.));
        if(face>0.){
            var c=road_face(p,face,ink);
            let arches=abs(fract((p.x+19.)/66.)-.5);
            if(face<40.-arches*48. && arches<.32){
                c=ink*.39+fire*(1.-smoothstep(0.,.29,arches))*.39;
            }
            if(abs(face-47.)<2. || face<3.){c=metal*.76;}
            return c;
        }
        var c=starfield(p,t);
        let arc=abs(radial-618.);
        if(arc<1.43 || abs(arc-12.)<1.2){c+=orbit*.46;}
        let signet=abs(sin(36.*a+t*.08));
        if(arc+22.*signet<8.){c=orbit*.84;}
        return c+orbit*.23*(1.-smoothstep(0.,50.,-d));
    }
    let r=radial;
    let n=vnoise(p,28.);
    let marble=vnoise(vec2<f32>(p.x*.32+37.*n,p.y+p.x*.46),13.);
    let spokes=select(24.,48.,r>288.);
    let uv=vec2<f32>(a*spokes/6.2831853,r/72.);
    let f=abs(fract(uv)-.5);
    var c=mix(vec3<f32>(54.,58.,98.),vec3<f32>(80.,86.,121.),.41*road_grit(uv)+.29*n+.29*marble);
    c*=.94+.115*road_grit(p);
    if((f.x>.488 || f.y>.486) && r>132.){c*=.67;}
    // A graduated astrolabe. Broken chains turn their gold inlay mint.
    let q=abs(r-cw_outer);
    let k=abs(fract(a*60./6.2831853)-.5);
    if(q<36.){
        c=mix(ink,c,.26);
        if(q>33. || abs(q-25.)<1.34){c=metal*.87;}
        if(q<20. && k>.456){c=metal*.66;}
        if(q+44.*abs(sin(a*6.))<18.){c=metal*pulse;}
    }
    let inner=abs(r-cw_inner);
    let ring=select(inner,q,second);
    if(inner<2. || abs(inner-8.)<1.){c=metal*.74;}
    if(abs(r-425.)<1.61 || abs(r-439.)<1.12){c=metal*.73;}
    if(abs(r-432.)+abs(sin(a*48.))*13.<4.8){c=metal*.88;}
    let tick=abs(sin(a*6.));
    let leaf=abs(r-243.)+48.*pow(tick,.64);
    if(abs(leaf-50.)<1.86){c=mix(c,metal,.59);}
    if(abs(r-169.)+abs(sin(a*12.))*49.<12.){c=metal*.93;}
    if(r<148.){
        let star=abs(r-64.)+pow(abs(sin(a*4.)),.55)*r;
        c=mix(ink,c,.71);
        if(star<70.){c=mix(c,metal,.23);}
        if(abs(star-70.)<2.2 || abs(r-140.)<2. || abs(r-36.)<2.3){c=metal*.86;}
        if(r<29.){c=mix(ink,orbit,.31);}
    }
    if(abs(r-274.)<9.){
        let fast=abs(sin(a*5.+.19*t));
        if(abs(r-274.)+fast*40.<6.){c=orbit*.83;}
    }
    if(second && r>142.){
        let seam=abs(sin(7.*a+.13*sin(r*.074)+.23*n+.12*marble))*r/7.;
        let fall=smoothstep(165.,389.,r);
        if(seam<3.8){c*=.51;}
        if(seam<1.7){c+=orbit*fall*pulse*.83;}
        c+=orbit*(1.-smoothstep(0.,20.,seam))*.23*fall;
    }
    c+=orbit*(1.-smoothstep(0.,23.,ring))*.21*pulse;
    if(ring<1.63){c=mix(c,orbit,.78);}
    if(d<16.){c=road_laid(p,d,ink,metal);}
    return c;
}
