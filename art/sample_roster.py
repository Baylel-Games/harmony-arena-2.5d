"""Run read-only in the HarmonyArena editor with Python and Geometry Scripting.
Only writes intermediate data into the Susuki project's ignored out directory.
Our bake stores bind-space skinning and poses independently of FBX axes or Blender."""
import json, math, traceback
import unreal as u
from pathlib import Path
out=Path(__file__).resolve().parents[1]/'out'/'roster'
out.mkdir(parents=True,exist_ok=True)
core='/Game/Arena/Core/Animations/'
characters='/Game/Characters/'
roster={
    'shadow':('Abaraku/Shadow_Rigged','Abaraku/Material_001_Diffuse',core+'Abaraku/','AS_Abaraku_Cast_Beam AS_Abaraku_Cast_Blast AS_Abaraku_Cast_Detonate AS_Abaraku_Cast_Eclipse AS_Abaraku_Cast_Laser AS_Abaraku_Cast_Realm AS_Abaraku_Cast_Rise AS_Abaraku_Cast_Screen AS_flyB_S0_0C AS_flyB_S1_0C AS_flyB_S2_0C AS_flyB_S3_0C AS_flyB_S4_0C AS_flyB_Z1rapid_rise00 AS_flyB_Z2descent00'),
    'ice':('Colossus/colossus','Colossus/Material_001_Diffuse',core+'Colossus/','AS_Colossus_','Idle Walk_F Run_F Jab Hook Finisher Charge LeapLoad Jump JumpAgain Fall Land IcePunch ElbowDrop GlacierWall GroundSlam Backhand Straight FaultLine'),
    'star':('RadiantStarcaster/Radiant_Starcaster_Rigged','RadiantStarcaster/Material_001_Diffuse',characters+'RadiantStarcaster/Animations/','AS_Radiant_','Idle_Starlight Run_Fwd_600 Barrage_Snap Cannon_Fire Cannon_Fire_Air Cannon_Hold Cannon_Hold_Air Cannon_Lift Cannon_Lift_Air Divine Flicker Flicker_Air Lightpath Lightpath_Air Primary_TwinPulse Volley_Cast Volley_Cast_Air Volley_Kick Warp Warp_Air'),
    'elder':('Elder/elder','Elder/Material_001_Diffuse',core+'Elder/','AS_Elder_Cast1 AS_Elder_Cast2 AS_Elder_Cast3 AS_Mage_Elemental_Water_Conjure_01 AS_flyB_S0_0C CrawlingGhoul_IdleBurrowIntoGround CrawlingGhoul_IdleBurstOutFromGround Anim_Roll_Forward_01'),
    'treant':('Treant/treant','Treant/Material_001_Diffuse',characters+'Treant/','AS_Treant_Swing'),
    'hunt':('Bekonto/SK_Bekonto','Bekonto/T_Bekonto_Color',characters+'Bekonto/Motion/','A_Bekonto_','RunF JumpStart JumpFall JumpEnd RollF RollB RollL RollR SkyAim SkyDive SkyFall SkyLand SkyRise SkyShot1 SkyShot2 SkyShot3 SkyShot4 SkyShot5 HeroLand'),
    'hound':('Bekonto/SunHound/SK_Hound','Bekonto/SunHound/T_Hound_Color',characters+'Bekonto/SunHound/','A_Hound_','Idle Run Bite BiteLow BiteHook Stop Death'),
    'bow':('Bekonto/SM_Emberbolt','Bekonto/T_Emberbolt_Color','',''),
    'fire':('ChasmWarrior/chasm-warrior','ChasmWarrior/Material_001_Diffuse',core+'Abilities/','AS_Scorch_InfernoFist'),
    'sand':('Kumbaba/Dune_Warden_Rigged','Kumbaba/Material_001_Diffuse',core+'Kumbaba/','AS_Kumbaba_FlurryCast'),
}
def xyz(v):
    return [round(x,5) for x in (v.x,v.y,v.z)]
def transform(t):
    q=t.rotation
    return xyz(t.translation)+[round(x,6) for x in (q.x,q.y,q.z,q.w)]+xyz(t.scale3d)
def save(file,record):
    (out/file).write_text(json.dumps(record,separators=(',',':'),allow_nan=False),encoding='utf-8')
def log(text):
    u.log('SUSUKI '+text)
def texture(path,name):
    asset=u.load_asset(characters+path)
    task=u.AssetExportTask()
    for key,value in dict(object=asset,filename=str(out/(name+'.png')),automated=True,replace_identical=True,prompt=False,exporter=u.TextureExporterPNG()).items():
        task.set_editor_property(key,value)
    if not u.Exporter.run_asset_export_task(task):
        raise RuntimeError('texture export '+path)
def shape(mesh,name,bones):
    m=u.DynamicMesh()
    copy=u.GeometryScript_AssetUtils.copy_mesh_from_skeletal_mesh if bones else u.GeometryScript_AssetUtils.copy_mesh_from_static_mesh
    _,ok=copy(mesh,m,u.GeometryScriptCopyMeshFromAssetOptions(),u.GeometryScriptMeshReadLOD())
    nv=m.get_vertex_count()
    nt=m.get_triangle_count()
    log(f'{name} {nv} verts {nt} faces {ok}')
    assert (nv and nt)
    vs=[];weights=[]
    for i in range(nv):
        p,valid=m.get_vertex_position(i)
        assert valid
        vs.append(xyz(p))
        if bones:
            _,ws,valid=m.get_vertex_bone_weights(i)
            assert valid and ws
            weights.append([[w.bone_index,round(w.weight,6)] for w in ws])
    tris=[];uv=[]
    for i in range(nt):
        face,valid=m.get_triangle_indices(i)
        assert valid
        tris.append([face.x,face.y,face.z])
        a,b,c,ok=m.get_triangle_u_vs(0,i)
        assert ok
        uv.append([[round(v.x,6),round(v.y,6)] for v in (a,b,c)])
    save(name+'.geo.json',dict(vertices=vs,faces=tris,uv=uv,weights=weights,bones=bones))
def pose_track(mesh,bind,path,n):
    if not u.EditorAssetLibrary.does_asset_exist(path):
        log('missing '+path)
        return
    c=u.load_asset(path)
    opts=u.AnimPoseEvaluationOptions()
    if mesh and c.get_editor_property('skeleton')==mesh.skeleton:
        opts.set_editor_property('optional_skeletal_mesh',mesh)
    opts.set_editor_property('extract_root_motion',False)
    opts.set_editor_property('incorporate_root_motion_into_pose',True)
    px=u.AnimPoseExtensions
    length=c.get_play_length()
    # The punch links and the last double slam are authored on exact 60 Hz keys.
    count=round(length*60) if n in ('AS_Colossus_Jab','AS_Colossus_Hook','AS_Colossus_Finisher') else max(1,math.ceil(length*24))
    frames=[]
    for i in range(count+1):
        pose=px.get_anim_pose_at_time(c,i*length/count,opts)
        if i==0:
            names={str(b).lower():b for b in px.get_bone_names(pose)}
            track=[(j,k,names[k]) for j,k in enumerate(bind) if k in names]
        frames.append([transform(px.get_bone_pose(pose,b,u.AnimPoseSpaces.WORLD)) for j,k,b in track])
    save(n+'.pose.json',dict(length=round(length,6),indices=[j for j,k,b in track],frames=frames))
    log(f'{n}: {count+1} keys ({length:.3f}s), {len(track)}/{len(bind)} bones')
def extract(elder_only=False):
    for name,row in roster.items():
        if elder_only and name not in ('elder','treant'):
            continue
        try:
            mesh=u.load_asset(characters+row[0])
            assert mesh
            bind={}
            if name!='bow':
                mod=u.SkeletonModifier()
                assert mod.set_skeletal_mesh(mesh)
                for b in mod.get_all_bone_names():
                    bind[str(b).lower()]=transform(mod.get_bone_transform(b,True))
                save(name+'.bind.json',bind)
            if not (out/(name+'.geo.json')).exists():
                try: shape(mesh,name,list(bind))
                except Exception: log(traceback.format_exc())
            if not (out/(name+'.png')).exists():
                try: texture(row[1],name)
                except Exception: log(traceback.format_exc())
            # Shared humanoid launch, fall and supine poses use each mesh's
            # own bone table, including Bekonto's shorter helper chain.
            if name in ('sand','fire','ice','shadow','star','hunt','elder'):
                for label in ('Launch_F','Air_F','GetUp_Supine'):
                    key=name+'_knock_'+label
                    if not (out/(key+'.pose.json')).exists():
                        pose_track(mesh,bind,core+'HitReactions/Knock/AS_Knock_'+label,key)
            clips=[row[3]+key for key in row[4].split()] if len(row)>4 else row[3].split()
            for clip in clips:
                # The flight stance is also named AS_flyB_S0_0C in Abaraku's pack.
                # Preserve the skeleton-specific bone indices for every pose.
                key = name+'_'+clip if name in ('elder','treant') else clip
                if not (out/(key+'.pose.json')).exists():
                    pose_track(mesh,bind,row[2]+clip,key)
            if name in ('elder','treant'):
                common='/Game/Arena/Core/Mannequins/Anims/Unarmed/'
                moves={'idle':common+'MM_Idle', 'run':common+'Jog/MF_Unarmed_Jog_Fwd'}
                if name=='elder':
                    moves.update(jump=common+'Jump/MM_Jump', forest=characters+'Elder/Motion/AS_Elder_AncientForest')
                else:
                    moves['rise']=core+'Elder/CrawlingGhoul_IdleBurstOutFromGround'
                for label,path in moves.items():
                    pose_track(mesh,bind,path,name+'_'+label)
        except Exception: log(traceback.format_exc())
    if elder_only:
        return
    data=u.load_asset('/Game/Characters/Bekonto/DA_BekontoMotion')
    shots={}
    for c in data.get_editor_property('clips'):
        shots[str(c.get_editor_property('name'))]=dict(duration=c.get_editor_property('duration'),
            guides=[xyz(p) for p in c.get_editor_property('guides')],
            weapon=[[q.x,q.y,q.z,q.w] for q in c.get_editor_property('weapon')])
    save('hunter.guides.json',shots)
    extra={
        'hunt':{'Idle':'Idle/Crossbow_Idle','Aim':'Idle/Crossbow_Aim_Idle','Fire':'Attack/Crossbow_Attack_01','Reload':'Reload/Crossbow_ReloadBowStringAimToAim','Raise':'Transition/Crossbow_IdleToAim','Walk':'Movement/Walk/Aim/Crossbow_Aim_WalkF'},
        'star':{'Jump':'/Game/Arena/Core/Mannequins/Anims/Unarmed/Jump/MM_Jump'}}
    for name,map_ in extra.items():
        mesh=u.load_asset(characters+roster[name][0])
        bind=json.loads((out/(name+'.bind.json')).read_text())
        for key,path in map_.items():
            if not path.startswith('/'): path='/Game/CrossbowPackAnim/Animation/UE5/'+path
            pose_track(mesh,bind,path,name+'_'+key)
    log('done')
def inspect_kits(elder_only=False):
    def get(o,k):
        try:return o.get_editor_property(k)
        except Exception:return None
    def props(obj,fields):
        result={}
        for k in fields.split():
            v=get(obj,k)
            if v is not None:
                if isinstance(v,float): v=round(v,5)
                if not isinstance(v,(int,float,str,bool)): v=v.get_name() if hasattr(v,'get_name') else str(v)
                result[k]=v
        return result
    meta={}
    for name in (['Elder'] if elder_only else ['Kumbaba','Abaraku','Colossus','FireFighter','RadiantStarcaster','Bekonto','Elder']):
        kit=u.load_asset('/Game/Arena/Core/Kits/DA_Kit_'+name if name!='RadiantStarcaster' else characters+'RadiantStarcaster/Animations/DA_Kit_RadiantStarcaster')
        row=props(kit,'combo_play_rate hero_max_health hero_name walk_speed_scale momentum_bonus momentum_sword_grow momentum_distance combo_montage fly_fuel_seconds fly_refill_seconds')
        meta[name]=row
        row['kit']={}
        row['montages']={}
        bank=[get(kit,'combo_montage')]
        if name=='Colossus':bank.append(u.load_asset(core+'Colossus/AM_Colossus_Combo'))
        if name=='Kumbaba':bank.append(u.load_asset(core+'AM_Kumbaba_Combo'))
        if name=='FireFighter':bank.append(u.load_asset(core+'AM_SwordV1_Combo'))
        for a in get(kit,'abilities'):
            row['kit'][str(get(a,'name'))]=props(a,'montage play_rate start_time max_duration cooldown dash_distance dash_duration root_motion_scale hold_walk_speed guard_seconds ram_damage vanish_seconds allow_in_air flurry_damage flurry_gap flurry_windup flurry_travel flurry_beat flurry_slashes flurry_range flurry_radius flurry_last_scale flurry_stun flurry_finish_start ram_push ram_reach rain_damage rain_swords rain_spread rain_radius rain_turns rain_gap rain_range rain_speed')
            bank.append(get(a,'montage'))
        lib=u.AnimationLibrary
        for m in bank:
            if not m:continue
            rec=dict(duration=round(m.get_play_length(),5),events=[],clips=[])
            row['montages'][m.get_name()]=rec
            for event in lib.get_animation_notify_events(m):
                obj=get(event,'notify') or get(event,'notify_state_class')
                prop=props(obj,'damage base_damage radius reach width range count gap speed step_distance interval shot_damage impact_damage damage_scale kind lifetime bolt_damage')
                prop.update(kind=obj.get_class().get_name() if obj else 'mark',at=round(lib.get_anim_notify_event_trigger_time(event),5),duration=round(lib.get_anim_notify_event_duration(event),5))
                rec['events'].append(prop)
            track=get(get(m,'slot_anim_tracks')[0],'anim_track')
            for segment in get(track,'anim_segments'):
                rec['clips'].append(props(segment,'anim_reference anim_start_time anim_end_time anim_play_rate start_pos'))
    save('elder.kit.json' if elder_only else 'kits.json',meta)
args = u.SystemLibrary.get_command_line()
if '-RosterElderOnly' in args:
    extract(elder_only=True)
    if u.EditorAssetLibrary.does_asset_exist('/Game/Arena/Core/Kits/DA_Kit_Elder'):
        inspect_kits(elder_only=True)
elif '-RosterReactionsOnly' in args:
    # Fit the upper-body envelope once on the common Manny skeleton. During
    # play it can be layered over running, casting and airborne hero stacks.
    bind=json.loads((out/'fire.bind.json').read_text())
    for tier in ('Medium','Heavy'):
        for side in 'FBLR':
            clip=f'A_Manny_Unarmed_Stand_Tense_Hitreact_{tier}_Chest_{side}_01'
            pose_track(None,bind,'/Game/Hitreact_Content/Anims/Hitreact/'+clip,
                       'chest_'+tier+'_'+side)
elif '-RosterPunchesOnly' in args:
    bind = json.loads((out/'ice.bind.json').read_text())
    for name in ('Jab','Hook','Finisher'):
        clip='AS_Colossus_'+name
        pose_track(None,bind,core+'Colossus/'+clip,clip)
else:
    if '-RosterMetadataOnly' not in args:
        extract()
    inspect_kits()
