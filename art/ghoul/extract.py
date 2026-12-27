"""Extract bind-space coordinates, normals, corner UVs and albedo from the three FBXs."""

import os
import subprocess
from pathlib import Path

import bpy
import numpy as np


def array(collection, key, width, dtype=np.float32):
    data = np.zeros(len(collection) * width, dtype=dtype)
    collection.foreach_get(key, data)
    return data.reshape(-1, width)


def extract(path, output):
    bpy.ops.wm.read_factory_settings(use_empty=True)
    bpy.ops.import_scene.fbx(filepath=str(path), use_anim=False)
    (obj,) = (o for o in bpy.context.scene.objects if o.type == "MESH")
    mesh = obj.data
    mesh.calc_loop_triangles()
    matrix = obj.matrix_world.to_3x3()
    vertices = array(mesh.vertices, "co", 3) @ np.asarray(matrix).T + np.array(
        obj.matrix_world.translation
    )
    normals = array(mesh.vertices, "normal", 3) @ np.asarray(matrix.inverted())
    normals /= np.maximum(np.linalg.norm(normals, axis=1)[:, None], 1e-12)

    # The authoring poses assume a 100-unit, +Y-facing mesh standing at Z=0.
    low, high = vertices.min(axis=0), vertices.max(axis=0)
    origin = (low + high) / 2
    origin[2] = low[2]
    vertices = (vertices - origin) * 100 / (high[2] - low[2])
    vertices[:, 1] *= -1
    normals[:, 1] *= -1

    uv = array(mesh.uv_layers.active.data, "uv", 2)
    triangles = array(mesh.loop_triangles, "vertices", 3, np.uint32)
    corners = array(mesh.loop_triangles, "loops", 3, np.uint32)
    with output.with_suffix(".bin").open("wb") as stream:
        np.array([len(vertices), len(triangles)], dtype=np.uint32).tofile(stream)
        np.hstack([vertices, normals]).astype(np.float32).tofile(stream)
        triangles.tofile(stream)
        uv[corners].astype(np.float32).tofile(stream)
    subprocess.run(
        [
            "ffmpeg",
            "-v",
            "error",
            "-y",
            "-i",
            path.with_suffix(".png"),
            "-f",
            "rawvideo",
            "-pix_fmt",
            "rgb24",
            output.with_suffix(".rgb"),
        ],
        check=True,
    )


root = Path(os.environ["GHOUL_SOURCE"]).resolve()
out = Path("out/ghoul")
out.mkdir(parents=True, exist_ok=True)
for creature in ("Abyssal", "Frostbone", "Voidbone"):
    (source,) = root.glob(f"*/Meshy_AI_{creature}_*.fbx")
    extract(source, out / creature)
