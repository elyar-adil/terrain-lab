"""Export a calibrated COLMAP shot in the same metric frame as a city plan.

python scripts/camera_track.py CALIBRATION.json MODEL_DIR VIDEO.mp4 TRACK.json
Only poses, lens intrinsics and annotations go into the real-time player.
"""
import argparse
import json
import math
from pathlib import Path

import numpy as np


def unit(v):
    length = np.linalg.norm(v)
    if length < 1.e-8:
        raise ValueError("degenerate survey axis")
    return v/length


def export(cfg, images, intrinsics, fps, count):
    f, cx, cy, k1 = intrinsics
    a = np.array(cfg["basis"], dtype=float)
    if np.linalg.det(a) <= 0 or not np.allclose(a @ a.T, np.eye(3), atol=1.e-5):
        raise ValueError("basis must be a right-handed rotation")
    yaw = math.radians(cfg["bearing"])
    s, c = math.sin(yaw), math.cos(yaw)
    transform = np.array([[c,0,-s],[0,1,0],[s,0,c]]) @ a
    scale = cfg["metresPerUnit"]
    if scale <= 0:
        raise ValueError("invalid scale")
    anchor = np.array(cfg["origin"])
    keys = []
    for frame, position, rotation in sorted(images, key=lambda v:v[0]):
        eye = np.array(cfg["anchor"]) + scale * (transform @ (position-anchor))
        if "mountHeight" in cfg:
            # The imported roadbed is level. Vertical drift of the sparse
            # reconstruction must not become camera suspension movement.
            eye[1] = cfg["mountHeight"]
        right, _, forward = rotation @ transform.T
        horizon = unit(np.cross(forward,[0.,1.,0.]))
        up = np.cross(horizon,forward)
        roll = math.degrees(math.atan2(right @ up, right @ horizon))
        keys.append(dict(frame=frame, eye=eye.round(5).tolist(),
                         target=(eye+forward*cfg.get("lookAhead",55)).round(5).tolist(),
                         rollDegrees=round(roll,6)))
    if not keys or keys[-1]["frame"] >= count or len({k["frame"] for k in keys})!=len(keys):
        raise ValueError("invalid frame sequence")
    view = dict(cfg["view"],width=int(cx*2),height=int(cy*2),
                fov=math.degrees(2*math.atan(cy/f)),eye=keys[0]["eye"],
                target=keys[0]["target"],lens=dict(k1=k1,rollDegrees=keys[0]["rollDegrees"]))
    return dict(name=cfg["name"],fps=fps,sourceFrames=count,keys=keys,view=view,
                calibration=cfg, annotations=cfg.get("annotations",[]),exclude=cfg.get("exclude",[]))


def convert(calibration, model, video, output):
    import cv2
    import pycolmap
    cfg = json.loads(calibration.read_text(encoding="utf8"))
    data = pycolmap.Reconstruction(str(model))
    if len(data.cameras) != 1:
        raise ValueError("a shot must share a single lens")
    cam = next(iter(data.cameras.values()))
    capture = cv2.VideoCapture(str(video))
    try:
        if not capture.isOpened():
            raise ValueError(f"cannot open {video}")
        w,h,fps,count = [capture.get(i) for i in (3,4,5,7)]
    finally:
        capture.release()
    if (cam.model.name!="SIMPLE_RADIAL" or (w,h)!=(cam.width,cam.height)
            or not np.allclose(cam.params[1:3], (w/2,h/2), atol=1.e-5)):
        raise ValueError("expected a centred SIMPLE_RADIAL calibration at native resolution")
    images = [(int(Path(im.name).stem), im.projection_center(), im.cam_from_world().rotation.matrix())
              for im in data.images.values()]
    track = export(cfg,images,cam.params,fps,int(count))
    output.parent.mkdir(parents=True,exist_ok=True)
    output.write_text(json.dumps(track,ensure_ascii=False,allow_nan=False,indent=2)+"\n",encoding="utf8")
    print(len(images),"poses",track["keys"][0]["frame"],track["keys"][-1]["frame"])


if __name__ == "__main__":
    parser=argparse.ArgumentParser(description=__doc__)
    for name in ("calibration","model","video","output"):
        parser.add_argument(name,type=Path)
    convert(**vars(parser.parse_args()))
