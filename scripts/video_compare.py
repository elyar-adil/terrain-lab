"""Compare indexed native captures to the corresponding original video frames.

python scripts/video_compare.py TRACK.json VIDEO.mp4 CAPTURE_DIR REPORT_DIR
The renderer never needs access to the reference video. No resizing,
registration, histogram matching, sharpening or exposure correction.
"""
import argparse
import json
import math
from pathlib import Path

import cv2
import numpy as np


def read_png(path, flags=cv2.IMREAD_COLOR):
    image = cv2.imdecode(np.fromfile(str(path), dtype=np.uint8), flags)
    if image is None:
        raise ValueError(f"cannot read {path}")
    return image


def psnr(mse):
    # JSON has no Infinity literal. Keep mathematical perfection distinct
    # from a real, finite score.
    return "infinite" if mse == 0 else 10 * math.log10(255**2 / mse)


def luminance(image):
    return cv2.cvtColor(image, cv2.COLOR_BGR2GRAY).astype(np.float64)


def ssim_map(x, y):
    """Single-scale SSIM on decoded luma, 11x11 Gaussian window, sigma 1.5."""
    def blur(a):
        return cv2.GaussianBlur(a, (11, 11), 1.5)
    mx, my = blur(x), blur(y)
    vx, vy = blur(x*x) - mx*mx, blur(y*y) - my*my
    cov = blur(x*y) - mx*my
    c1, c2 = (0.01*255)**2, (0.03*255)**2
    return ((2*mx*my+c1)*(2*cov+c2))/((mx*mx+my*my+c1)*(vx+vy+c2))


def metrics(ref, rendered, keep=None):
    if ref.shape != rendered.shape or ref.ndim != 3 or ref.shape[-1] != 3:
        raise ValueError(f"size mismatch {ref.shape} vs {rendered.shape}")
    x, y = luminance(ref), luminance(rendered)
    if keep is None:
        keep = np.ones(x.shape, bool)
    if keep.shape != x.shape or not keep.any():
        raise ValueError("invalid mask")
    # Every SSIM neighbourhood must be fully in-bounds and inside the mask.
    inner = cv2.erode(keep.astype(np.uint8), np.ones((11, 11), np.uint8),
                      borderType=cv2.BORDER_CONSTANT, borderValue=0).astype(bool)
    if not inner.any():
        raise ValueError("mask contains no valid SSIM window")
    rgb_mse = float(np.mean((ref.astype(np.float64)-rendered)[keep]**2))
    y_mse = float(np.mean((x[keep]-y[keep])**2))
    return {"pixels": int(keep.sum()), "coverage": float(keep.mean()),
            "rgbMSE": rgb_mse, "rgbPSNRdB": psnr(rgb_mse), "lumaMSE": y_mse,
            "lumaPSNRdB": psnr(y_mse), "lumaSSIM": float(ssim_map(x, y)[inner].mean()),
            "ssimWindows": int(inner.sum())}


def flow(a, b):
    old, new = (cv2.cvtColor(frame, cv2.COLOR_BGR2GRAY) for frame in (a, b))
    return cv2.calcOpticalFlowFarneback(old, new, None, 0.5, 4, 17, 3, 5, 1.2, 0)


def motion(previous, current, keep):
    ref, rendered = previous
    end_ref, end_rendered = current
    f = flow(ref, end_ref)
    g = flow(rendered, end_rendered)
    delta = np.linalg.norm(f - g, axis=2)[keep]
    if not delta.size:
        return None
    # Optical flow is an estimate on each image pair. Occlusion, blurring and
    # independently moving cars contribute to this diagnostic.
    return {"meanFlowDifferencePx": float(delta.mean()),
            "p95FlowDifferencePx": float(np.percentile(delta, 95)),
            "meanReferenceFlowPx": float(np.linalg.norm(f, axis=2)[keep].mean()),
            "meanRenderFlowPx": float(np.linalg.norm(g, axis=2)[keep].mean()),
            "lumaDeltaMAE": float(np.abs((luminance(end_ref)-luminance(ref)) -
                                        (luminance(end_rendered)-luminance(rendered)))[keep].mean())}


def projection(view, xyz):
    eye, target = np.array(view["eye"]), np.array(view["target"])
    forward = target-eye
    forward = forward / np.linalg.norm(forward)
    right = np.cross(forward, [0., 1., 0.])
    right /= np.linalg.norm(right)
    up = np.cross(right, forward)
    lens = view.get("lens", {})
    roll = math.radians(lens.get("rollDegrees", 0.))
    right, up = (right*math.cos(roll) + up*math.sin(roll),
                 up*math.cos(roll) - right*math.sin(roll))
    delta = np.array(xyz)-eye
    z = np.dot(delta, forward)
    if z <= 0:
        raise ValueError("landmark behind camera")
    focal = view["height"]*0.5/math.tan(math.radians(view["fov"])/2)
    q = np.array([np.dot(delta, right), -np.dot(delta, up)])/z
    q *= 1 + lens.get("k1", 0.)*np.dot(q,q)
    return np.array([view["width"],view["height"]])*0.5 + focal*q


def landmarks(view, marks):
    errors = {}
    for mark in marks:
        xy = projection(view, mark["xyz"])
        error = np.linalg.norm(xy - mark["pixel"])
        group = "fit" if mark.get("fit") else "holdout"
        errors.setdefault(group, []).append(float(error))
    return {k: {"count": len(v), "rmsPx": math.sqrt(sum(e*e for e in v)/len(v)),
                "maxPx": max(v)} for k, v in errors.items()}


def aggregate(scores):
    def mean(field, weight):
        return sum(s[field]*s[weight] for s in scores)/sum(s[weight] for s in scores)
    return {"frames": len(scores), "rgbPSNRdB": psnr(mean("rgbMSE", "pixels")),
            "lumaPSNRdB": psnr(mean("lumaMSE", "pixels")),
            "lumaSSIM": mean("lumaSSIM", "ssimWindows"),
            "coverage": sum(s["coverage"] for s in scores)/len(scores)}


def compare(track_path, source, captures, out):
    track = json.loads(track_path.read_text(encoding="utf8"))
    manifest = json.loads((captures / "frames.json").read_text(encoding="utf8"))
    frames = manifest["frames"]
    if not frames or manifest.get("name") != track["name"]:
        raise ValueError("empty capture or mismatched track")
    if (captures/"track.json").exists():
        captured = json.loads((captures/"track.json").read_text(encoding="utf8"))
        if any(track.get(k) != captured.get(k) for k in ("view", "fps", "keys", "sourceFrames")):
            raise ValueError("capture used a different camera track")
    reference = cv2.VideoCapture(str(source))
    if not reference.isOpened():
        raise ValueError(f"cannot open {source}")
    size = [int(reference.get(i)) for i in (cv2.CAP_PROP_FRAME_WIDTH, cv2.CAP_PROP_FRAME_HEIGHT)]
    fps = reference.get(cv2.CAP_PROP_FPS)
    if size != [track["view"]["width"], track["view"]["height"]] or abs(track["fps"]-fps)>0.03:
        raise ValueError("reference resolution or frame rate does not match track")
    count = int(reference.get(cv2.CAP_PROP_FRAME_COUNT))
    if track.get("sourceFrames", count) != count:
        raise ValueError("unexpected reference length")
    out.mkdir(parents=True, exist_ok=True)
    rows = []
    annotations = {item["frame"]: item for item in track.get("annotations", [])}
    previous = None
    try:
        for index, frame in enumerate(frames):
            n = frame["frame"]
            if not track["keys"][0]["frame"] <= n <= track["keys"][-1]["frame"]:
                raise ValueError(f"frame {n} outside track")
            if previous is not None and previous[0]>=n:
                raise ValueError("frames must be strictly increasing")
            pos = int(reference.get(cv2.CAP_PROP_POS_FRAMES))
            if pos>n or n-pos>50:
                if not reference.set(cv2.CAP_PROP_POS_FRAMES, n):
                    raise ValueError(f"cannot seek frame {n}")
            else:
                for _ in range(pos, n):
                    if not reference.grab():
                        raise ValueError("truncated source")
            ok, ref = reference.read()
            if not ok or abs(reference.get(cv2.CAP_PROP_POS_FRAMES)-n-1)>0.5:
                raise ValueError(f"cannot verify source frame {n}")
            image = read_png(captures/frame["image"])
            row = {"frame": n, "seconds": n/fps, "full": metrics(ref, image)}
            keep = np.ones(ref.shape[:2], np.uint8)
            ann = annotations.get(n, {})
            if ann.get("landmarks"):
                row["projection"] = landmarks(frame["view"], ann["landmarks"])
            for poly in track.get("exclude", []) + ann.get("exclude", []):
                cv2.fillPoly(keep, [np.asarray(poly, dtype=np.int32)], 0)
            if ann.get("mask"):
                mask = read_png(track_path.parent/ann["mask"], cv2.IMREAD_GRAYSCALE)
                if mask.shape != keep.shape:
                    raise ValueError(f"mask size mismatch at {n}")
                keep[mask<128] = 0
            keep = keep.astype(bool)
            if not keep.all():
                row["masked"] = metrics(ref, image, keep)
            if previous is not None and n-previous[0]==1:
                row["motion"] = motion(previous[1], (ref, image), keep & previous[2])
            if index==0 or index==len(frames)-1 or ann or n % round(fps)==0:
                diff = np.abs(ref.astype(np.float32)-image).mean(axis=2)
                heat = cv2.applyColorMap(diff.astype(np.uint8), cv2.COLORMAP_INFERNO)
                preview = np.hstack((ref, image, heat))
                cv2.imencode(".png", preview)[1].tofile(str(out/f"{n:06}.png"))
            previous = n, (ref, image), keep
            rows.append(row)
    finally:
        reference.release()
    report = {"source": source.name, "sourceFrames": count, "fps": fps, "resolution": size,
              "track": track["name"], "full": aggregate([r["full"] for r in rows]),
              "capturedFraction":len(rows)/count,
              "method":"Decoded 8-bit RGB, OpenCV grayscale, 11x11 SSIM. No alignment or resampling.",
              "consecutivePairs":sum(r.get("motion") is not None for r in rows)}
    if any("masked" in r for r in rows):
        report["masked"] = aggregate([r.get("masked",r["full"]) for r in rows])
    report["frames"] = rows
    (out/"metrics.json").write_text(json.dumps(report, indent=2, ensure_ascii=False, allow_nan=False), encoding="utf8")
    return report


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    for key in ("track", "video", "captures", "output"):
        parser.add_argument(key, type=Path)
    args = parser.parse_args()
    report = compare(args.track, args.video, args.captures, args.output)
    print(json.dumps({k:v for k,v in report.items() if k!="frames"}, indent=2, ensure_ascii=False))
