"""Read the three Scorch basic attacks from Harmony Arena with UnrealEditor-Cmd.
The output contains only joint positions for the pixel rig. No assets are saved.
"""
import json
import traceback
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
path = "/Game/Arena/Core/Animations/"

def sample(clip, t):
    pose = px.get_anim_pose_at_time(clip, t, opts)
    result = []
    for bone in bones:
        v = px.get_bone_pose(pose, bone, u.AnimPoseSpaces.WORLD).translation
        result.append([round(x, 2) for x in [v.x, v.y, v.z]])
    return result

try:
    kit = u.load_asset("/Game/Arena/Core/Kits/DA_Kit_FireFighter")
    rate = kit.get_editor_property("combo_play_rate")
    m = u.load_asset(path + "AM_SwordV1_Combo")
    segments = m.get_editor_property("slot_anim_tracks")[0].get_editor_property("anim_track").get_editor_property("anim_segments")
    result = dict(bones=bones, rate=round(rate, 4), fps=60, clips=[])
    for i, segment in enumerate(segments):
        clip = segment.get_editor_property("anim_reference")
        duration = clip.get_play_length()
        rows = [sample(clip, min(j / 60., duration)) for j in range(round(60 * duration) + 1)]
        result["clips"].append(dict(name=clip.get_name(), duration=round(duration, 5),
                                 rate=round(segment.get_editor_property("anim_play_rate"), 4), poses=rows))
    lib = u.AnimationLibrary
    result["tracks"] = {}
    for track in ["Fire", "Leg Trail", "Combo", "Cancel", "Aim"]:
        events = lib.get_animation_notify_events_for_track(m, track)
        result["tracks"][track] = []
        for event in events:
            start = lib.get_anim_notify_event_trigger_time(event)
            info = dict(at=round(start, 5), duration=round(lib.get_anim_notify_event_duration(event), 5))
            if track == "Fire":
                notify = event.get_editor_property("notify")
                info["bone"] = str(notify.get_editor_property("bone"))
                for key in ["curve_angle", "curve_roll", "curve_distance", "speed", "damage", "radius"]:
                    info[key] = notify.get_editor_property(key)
            result["tracks"][track].append(info)
        result["tracks"][track].sort(key=lambda x: x["at"])
    (base / "combo.json").write_text(json.dumps(result, separators=(",", ":"))+"\n", encoding="utf-8")
except Exception:
    (base.parent / "out" / "sample-failure.log").write_text(traceback.format_exc(), encoding="utf-8")
    raise
