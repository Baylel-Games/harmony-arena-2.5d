"""Read the Scorch kit and sample its pose tracks. Never edits the Unreal project."""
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
kit = u.load_asset("/Game/Arena/Core/Kits/DA_Kit_FireFighter")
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

def pose_at(clip, t):
    pose = px.get_anim_pose_at_time(clip, t, opts)
    result = []
    for bone in bones:
        v = px.get_bone_pose(pose, bone, u.AnimPoseSpaces.WORLD).translation
        result.append([round(x, 2) for x in [v.x, v.y, v.z]])
    return result

info = dict(bones=bones, fps=30, kit=props(kit, "fly_fuel_seconds fly_refill_seconds combo_play_rate"), rows={}, montages={})
motions = {}
for row in get(kit, 'abilities'):
    key = str(get(row, 'name'))
    info["rows"][key] = props(row, 'montage montage_left montage_right play_rate cooldown start_time start_time_left start_time_right max_duration dash_distance dash_duration root_motion_scale allow_in_air')
    for field in ("montage", "montage_left", "montage_right"):
        m = get(row, field)
        if m:
            motions[m.get_name()] = m
for field in ("jump_left", "jump_right", "jump_again", "combo_montage"):
    m = get(kit, field)
    if m:
        motions[m.get_name()] = m
for extra in ('AM_Sword_JumpLeft','AM_Sword_JumpRight','AM_Sword_DoubleJump'):
    motions[extra] = u.load_asset('/Game/Arena/Core/Animations/Abilities/'+extra)
lib = u.AnimationLibrary
for name, montage in motions.items():
    record = dict(duration=round(montage.get_play_length(),5), events=[], clips=[])
    info["montages"][name] = record
    for event in lib.get_animation_notify_events(montage):
        obj = get(event, 'notify') or get(event, 'notify_state_class')
        e = props(obj, "first_hit hot_time burn_every bone radius speed curve_angle curve_roll curve_distance hits hit_every max_range forward_offset width length front_start front_speed damage")
        e.update(kind=obj.get_class().get_name() if obj else str(get(event,"notify_name")),
                 at=round(lib.get_anim_notify_event_trigger_time(event),5),
                 duration=round(lib.get_anim_notify_event_duration(event),5))
        record["events"].append(e)
    track = get(get(montage, "slot_anim_tracks")[0], "anim_track")
    for s in get(track, "anim_segments"):
        clip = get(s,"anim_reference")
        item = props(s, "anim_start_time anim_end_time anim_play_rate start_pos")
        item.update(name=clip.get_name(), duration=round(clip.get_play_length(),5))
        record["clips"].append(item)
out = base.parent / "out" / "skill-kit.json"
out.write_text(json.dumps(info, indent=2),encoding="utf-8")
for name, montage in motions.items():
    if name in ('AM_SwordV1_Combo', 'AM_Punch_Block'):
        continue
    track = get(get(montage, "slot_anim_tracks")[0], "anim_track")
    for item,s in zip(info["montages"][name]["clips"],get(track,"anim_segments")):
        clip = get(s,"anim_reference")
        length = clip.get_play_length()
        item["poses"] = [pose_at(clip, min(length, i/30.)) for i in range(math.ceil(length*30)+1)]
    u.log('SKILL ' + name)
info["jet"] = {}
for name, suffix in (("up","3U"), ("front","0C"), ("left","2L"), ("right","1R")):
    clip = u.load_asset("/Game/Arena/Core/Animations/Abaraku/AS_flyB_S4_"+suffix)
    info["jet"][name] = pose_at(clip, 0.)
(base / "skills.json").write_text(json.dumps(info,separators=(",",":"))+"\n",encoding="utf-8")
