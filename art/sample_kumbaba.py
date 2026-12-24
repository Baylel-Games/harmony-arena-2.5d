"""Read the Kumbaba kit and sample its pose tracks. Never edits the Unreal project."""
import json
import math
from pathlib import Path
import unreal as u

base = Path(__file__).resolve().parent
bones = ["root", "pelvis", "spine_05", "neck_01", "head"]
bones += [b + "_" + side for side in ["r", "l"] for b in
          ["upperarm", "lowerarm", "hand", "thigh", "calf", "foot", "ball"]]
opts = u.AnimPoseEvaluationOptions()
opts.set_editor_property("extract_root_motion", False)
opts.set_editor_property("incorporate_root_motion_into_pose", True)
px = u.AnimPoseExtensions
kit = u.load_asset("/Game/Arena/Core/Kits/DA_Kit_Kumbaba")
def get(o, k, default=None):
    try:
        return o.get_editor_property(k)
    except Exception:
        return default

def props(o, names):
    d = {}
    for key in names.split():
        v = get(o, key)
        if v is not None:
            if isinstance(v, float):
                v = round(v, 5)
            if not isinstance(v, (int, float, str, bool)):
                v = v.get_name() if hasattr(v, 'get_name') else str(v)
            d[key] = v
    return d


def blade():
    bp = u.load_asset("/Game/Arena/Core/Blueprints/BP_ThirdPersonCharacter")
    data = u.get_engine_subsystem(u.SubobjectDataSubsystem)
    for h in data.k2_gather_subobject_data_for_blueprint(bp):
        part = u.SubobjectDataBlueprintFunctionLibrary.get_associated_object(data.k2_find_subobject_data_from_handle(h))
        if part and part.get_name().replace("_GEN_VARIABLE", "") == "SwordV1":
            grip = u.Transform(location=get(part,"relative_location"),rotation=get(part,"relative_rotation"),
                               scale=get(part,"relative_scale3d"))
            mesh = get(kit, "sword_mesh")
            return [u.MathLibrary.transform_location(grip,get(mesh.find_socket(name),"relative_location"))
                    for name in ("BladeMid", "BladeTip")]
    raise ValueError("Missing grip")

weapon = blade()
def pose_at(clip, t):
    pose = px.get_anim_pose_at_time(clip, t, opts)
    transforms = [px.get_bone_pose(pose,b,u.AnimPoseSpaces.WORLD) for b in bones]
    points = [b.translation for b in transforms]
    points += [u.MathLibrary.transform_location(transforms[7], v) for v in weapon]
    return [[round(x,2) for x in (p.x,p.y,p.z)] for p in points]

anim = "/Game/Arena/Core/Animations/"
info = dict(bones=bones+["blade_mid","blade_tip"],fps=30,
    kit=props(kit,"combo_play_rate momentum_distance momentum_decay momentum_decay_delay momentum_bonus momentum_sword_grow walk_speed_scale"),
    rows={}, montages={}, locomotion={}, clips={})
clips = {}
def remember(c):
    clips[c.get_name()] = c
    return c.get_name()

montages = {}
for r in get(kit,"abilities"):
    name = str(get(r,"name"))
    info["rows"][name]=props(r,"montage kind play_rate cooldown start_time max_duration dash_distance dash_duration root_motion_scale hold_walk_speed guard_seconds ram_damage vanish_seconds decoy_run flurry_slashes flurry_windup flurry_gap flurry_radius flurry_range flurry_travel flurry_beat flurry_ghost_clip flurry_finish flurry_finish_start")
    for field in ("montage","flurry_finish","parry_counter"):
        m=get(r,field)
        if m: montages[m.get_name()]=m
    for field in ("decoy_run","flurry_ghost_clip"):
        if get(r,field): remember(get(r,field))

for path in ("AM_Kumbaba_Combo","Abilities/AM_Kumbaba_AirSpin","Abilities/AM_Kumbaba_Stance",
             "Abilities/AM_Kumbaba_RushRun","Abilities/AM_Kumbaba_Emerge","Abilities/AM_Sword_DoubleJump",
             "Harmony/AM_Glass_Kumbaba","Harmony/AM_Glass_Scorch"):
    m=u.load_asset(anim+path)
    if m: montages[m.get_name()]=m
lib=u.AnimationLibrary
for name,m in montages.items():
    record=dict(events=[],segments=[],duration=round(m.get_play_length(),5))
    info["montages"][name]=record
    for e in lib.get_animation_notify_events(m):
        obj=get(e,"notify") or get(e,"notify_state_class")
        event=props(obj,"damage radius reach width range count gap speed step_distance interval")
        event.update(kind=obj.get_class().get_name() if obj else "mark",at=round(lib.get_anim_notify_event_trigger_time(e),5),duration=round(lib.get_anim_notify_event_duration(e),5))
        record["events"].append(event)
    track=get(get(m,"slot_anim_tracks")[0],"anim_track")
    for seg in get(track,"anim_segments"):
        c=get(seg,"anim_reference")
        item=props(seg,"anim_start_time anim_end_time anim_play_rate start_pos")
        item["clip"]=remember(c)
        record["segments"].append(item)
bs=u.load_asset(anim+"Kumbaba/BS_Kumbaba_Locomotion")
for row in get(bs,"sample_data"):
    pos = get(row,"sample_value")
    if abs(pos.x)<1 and get(row,"animation"):
        info["locomotion"][str(round(pos.y))]=remember(get(row,"animation"))
for name,c in clips.items():
    length=c.get_play_length()
    info['clips'][name]=dict(duration=round(length,5), poses=[pose_at(c,min(length,i/30)) for i in range(math.ceil(length*30)+1)])
    u.log("SKILL "+name)
# Cyclone is stored as root-relative rotations outside the montage library.
# Rebuild the donor pose using Manny's local offsets, then attach both sword
# sockets to the new hand transform. The wind-up occupies the last 35%.
def air_pose():
    bank = u.load_asset(anim+"Air/DA_AirPoses")
    joints = [str(n).lower() for n in get(bank, "joints")]
    cyclone = next(row for row in get(bank, "clips") if str(get(row, "name")).lower()=="cyclone")
    rotations = get(cyclone, "rotations")
    pose = px.get_anim_pose_at_time(clips["MM_Idle"], 0., opts)
    local = {n:px.get_bone_pose(pose,n,u.AnimPoseSpaces.LOCAL).translation for n in joints}
    parents = {}
    paths = ["pelvis spine_01 spine_02 spine_03 spine_04 spine_05 neck_01 neck_02 head"]
    for s in ("_l","_r"):
        paths += ["spine_05 "+ " ".join(n+s for n in ("clavicle","upperarm","lowerarm","hand")),
                  "pelvis "+ " ".join(n+s for n in ("thigh","calf","foot","ball"))]
    for path in paths:
        ns = path.split()
        parents.update(zip(ns[1:],ns))
    frames = []
    for frame in range(len(rotations)//len(joints)):
        q = dict(zip(joints,rotations[frame*len(joints):(frame+1)*len(joints)]))
        world = {"root": u.Vector(), "pelvis":local["pelvis"]}
        for n,parent in parents.items():
            tr = u.Transform(location=world[parent])
            tr.rotation = q[parent]
            world[n] = u.MathLibrary.transform_location(tr,local[n])
        grip = u.Transform(location=world["hand_r"])
        grip.rotation = q["hand_r"]
        pts = [world[b] for b in bones]+[u.MathLibrary.transform_location(grip,v) for v in weapon]
        frames.append([[round(x,2) for x in (v.x,v.y,v.z)] for v in pts])
    info["clips"]["Cyclone"]=dict(duration=(len(frames)-1)/info["fps"],poses=frames)
    u.log("SKILL Cyclone "+str(len(frames)))

air_pose()
(base/"kumbaba.json").write_text(json.dumps(info,separators=(",",":"))+"\n",encoding="utf-8")
