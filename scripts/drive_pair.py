"""Stack native captures on the left and matching source frames on the right."""

import argparse
import json
import shutil
import subprocess
from fractions import Fraction
from pathlib import Path

import cv2
import numpy as np

from video_compare import read_png


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("captures", type=Path)
    parser.add_argument("video", type=Path)
    parser.add_argument("output", type=Path)
    parser.add_argument("--frames", type=int, nargs=2, metavar=("FIRST", "LAST"))
    parser.add_argument("--still", type=int, nargs="+", default=[])
    args = parser.parse_args()
    manifest = json.loads((args.captures / "frames.json").read_text(encoding="utf8"))
    rows = manifest["frames"]
    first, last = args.frames or (rows[0]["frame"], rows[-1]["frame"])
    rows = [row for row in rows if first <= row["frame"] <= last]
    if not rows or [r["frame"] for r in rows] != list(range(first, last + 1)):
        parser.error("need consecutive native frames from FIRST through LAST inclusive")
    if any(f < first or f > last for f in args.still):
        parser.error("still outside requested range")
    ffmpeg = shutil.which("ffmpeg")
    if not ffmpeg:
        import imageio_ffmpeg
        ffmpeg = imageio_ffmpeg.get_ffmpeg_exe()
    clip = cv2.VideoCapture(str(args.video))
    if not clip.isOpened() or abs(clip.get(cv2.CAP_PROP_FPS) - manifest["fps"]) > .001:
        parser.error("cannot open video or source frame rate differs from track")
    if not clip.set(cv2.CAP_PROP_POS_FRAMES, first) or clip.get(cv2.CAP_PROP_POS_FRAMES) != first:
        parser.error("source cannot seek to first frame")
    width, height = (int(clip.get(p)) for p in (cv2.CAP_PROP_FRAME_WIDTH, cv2.CAP_PROP_FRAME_HEIGHT))
    rate = str(Fraction(manifest["fps"]).limit_denominator(100000))
    args.output.parent.mkdir(parents=True, exist_ok=True)
    command = [ffmpeg, "-hide_banner", "-loglevel", "error", "-n", "-f", "rawvideo",
               "-pix_fmt", "bgr24", "-s", f"{2*width}x{height}", "-r", rate, "-i", "-",
               "-an", "-c:v", "libx264", "-preset", "veryfast", "-crf", "15",
               "-pix_fmt", "yuv420p", "-movflags", "+faststart", str(args.output)]
    with subprocess.Popen(command, stdin=subprocess.PIPE) as encoder:
        for row in rows:
            frame = row["frame"]
            ok, right = clip.read()
            left = read_png(args.captures / row["image"])
            if not ok or left.shape != right.shape:
                raise ValueError(f"missing source frame or dimensions differ at {frame}")
            pair = np.hstack((left, right))
            if frame in args.still:
                path = args.output.with_name(f"{args.output.stem}-{frame}.png")
                cv2.imencode(".png", pair)[1].tofile(str(path))
            encoder.stdin.write(memoryview(pair))
    clip.release()
    if encoder.returncode:
        raise subprocess.CalledProcessError(encoder.returncode, command)
    print(f"{len(rows)} frames, {2*width}x{height}, {first}..{last} -> {args.output}")


if __name__ == "__main__":
    main()
