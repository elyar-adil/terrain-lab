#!/usr/bin/env python3
"""Fail-closed gate for a proposed source-visible geometry change.

Input is a measurement manifest, not an image/model. It verifies provenance
identifiers and mathematical consistency of an independently authored fit;
it cannot certify that a human annotation or survey is truthful. Source
images and their measurements should remain in the owner's private workspace.
The gate never writes the city, downloads media, or infers hidden surfaces.

See `scripts/test_photo_evidence_gate.py` for a complete neutral manifest.
"""
from __future__ import annotations

import argparse
import itertools
import json
import math
import re
from pathlib import Path

_SHA = re.compile(r"[0-9a-f]{64}\Z")


def _sha(value):
    return isinstance(value, str) and _SHA.fullmatch(value) is not None


def _point(value, n):
    return (
        isinstance(value, list)
        and len(value) == n
        and all(type(x) in (float, int) and math.isfinite(x) for x in value)
    )


def _positive(value):
    return type(value) in (float, int) and math.isfinite(value) and value > 0


def _non_coplanar(points):
    """Reject nearly coplanar anchors in scale-normalized O(n^2) time."""
    if len(points) < 4:
        return False
    span = max(math.dist(a, b) for a, b in itertools.combinations(points, 2))
    if not math.isfinite(span) or span <= 0:
        return False
    origin = points[0]
    vectors = [[(p[i] - origin[i]) / span for i in range(3)] for p in points]
    axis = max(vectors, key=lambda p: sum(x*x for x in p))
    normals = [
        [axis[1]*v[2] - axis[2]*v[1],
         axis[2]*v[0] - axis[0]*v[2],
         axis[0]*v[1] - axis[1]*v[0]]
        for v in vectors
    ]
    normal = max(normals, key=lambda p: sum(x*x for x in p))
    return any(abs(sum(n*v for n, v in zip(normal, vector))) > 1e-5 for vector in vectors)


def _enough_surface_points(points, kind):
    """A point, visible edge, or 2D patch needs the corresponding rank."""
    if kind == "point":
        return len(points) >= 1
    if len(points) < 2:
        return False
    # Exceed the uncertainty of the endpoints, so duplicated or effectively
    # identical image pixels do not count as two distinct geometric samples.
    span = max(math.dist(a[0], b[0]) - a[1] - b[1] for a, b in itertools.combinations(points, 2))
    if not math.isfinite(span) or span <= 0:
        return False
    if kind == "edge":
        return True
    if kind != "patch" or len(points) < 3:
        return False
    a, b = max(itertools.combinations(points, 2), key=lambda ab: math.dist(ab[0][0], ab[1][0]))
    dx, dy = b[0][0]-a[0][0], b[0][1]-a[0][1]
    length = math.hypot(dx,dy)
    return any(abs(dx*(c[0][1]-a[0][1])-dy*(c[0][0]-a[0][0]))/length > a[1]+b[1]+c[1] for c in points)


def gate(manifest):
    """Return deterministic reasons and measured residuals; reject on any blocker."""
    reasons = []
    metrics = {"geometryResidualsPx": [], "cameraResidualsPx": []}
    if not isinstance(manifest, dict) or manifest.get("schemaVersion") != 1:
        return {"accepted": False, "reasons": ["Unsupported evidence schema"], "metrics": metrics}

    identity = manifest.get("identity")
    if not isinstance(identity, dict) or identity.get("sameObjectReviewed") is not True or not identity.get("reviewNote"):
        reasons.append("Same-object identity has not been independently reviewed")
    object_id = manifest.get("objectId")
    geometry = manifest.get("geometrySha256")
    if not isinstance(object_id, str) or not object_id or not _sha(geometry):
        reasons.append("Missing object identity or exact immutable geometry digest")

    frames = manifest.get("frames")
    valid = {}
    seen_source = set()
    if not isinstance(frames, list):
        frames = []
        reasons.append("Missing source-frame registry")
    for f in frames:
        if not isinstance(f, dict):
            reasons.append("Malformed source-frame record")
            continue
        requested = f.get("id")
        source = f.get("sourceSha256")
        if (not isinstance(requested, str) or not requested or requested in valid
            or not _sha(source) or source in seen_source
            or f.get("sourceReviewed") is not True
            or f.get("split") not in ("fit", "holdout")):
            reasons.append("Source frames must be distinct, reviewed and have disjoint roles")
            continue
        valid[requested] = f
        seen_source.add(source)

    train = {k for k, f in valid.items() if f["split"] == "fit"}
    holdout = {k for k, f in valid.items() if f["split"] == "holdout"}
    if len(train) < 2 or not holdout:
        reasons.append("Require at least two distinct source fit views plus a held-out view")

    scale = manifest.get("metricScale")
    if not isinstance(scale, dict) or scale.get("kind") != "independent-measurement" or not scale.get("provenance"):
        reasons.append("Metric scale is only a prior or lacks independent measurement provenance")

    camera = manifest.get("cameraAnchors")
    if not isinstance(camera, list):
        camera = []
    if len(camera) > 256:
        reasons.append("Camera anchor evidence exceeds bounded review budget")
        camera = []
    support = {}
    seen_camera = set()
    for a in camera:
        if (not isinstance(a, dict)
            or a.get("frame") not in valid
            or a.get("role") != "independent-holdout"
            or not isinstance(a.get("anchorId"), str)
            or not isinstance(a.get("objectId"), str)
            or a.get("objectId") == object_id
            or not a.get("surveyProvenance")
            or a.get("visible") is not True
            or not _point(a.get("worldXYZ"), 3)
            or not _point(a.get("observedPx"), 2)
            or not _point(a.get("projectedPx"), 2)
            or not _positive(a.get("uncertaintyPx"))):
            reasons.append("Invalid or target-contaminated independent camera anchor")
            continue
        k = (a["frame"], a["anchorId"])
        if k in seen_camera:
            reasons.append("Duplicate independent camera anchor")
            continue
        seen_camera.add(k)
        err = math.dist(a["observedPx"], a["projectedPx"])
        if not math.isfinite(err):
            reasons.append(f"Non-finite independent camera residual: {k}")
            continue
        metrics["cameraResidualsPx"].append({"frame": a["frame"], "anchorId": a["anchorId"], "errorPx": err})
        if err > a["uncertaintyPx"]:
            reasons.append(f"Independent camera anchor outside uncertainty: {k}")
        support.setdefault(a["frame"], []).append(a)
    for frame in holdout:
        controls = support.get(frame, [])
        # Distinct objects and non-coplanar points provide independent depth
        # leverage. A low-error window-wall homography alone cannot calibrate
        # metric world geometry, even if a second view repeats the same wall.
        if len({x["objectId"] for x in controls}) < 2 or not _non_coplanar([x["worldXYZ"] for x in controls]):
            reasons.append(f"No independent non-coplanar camera validation for held-out frame {frame}")

    surfaces = manifest.get("changedSurfaces")
    by_surface = {}
    if not isinstance(surfaces, list) or not surfaces:
        reasons.append("No source-visible changed surfaces declared")
        surfaces = []
    for s in surfaces:
        if (not isinstance(s, dict) or not isinstance(s.get("id"), str)
            or not s["id"] or s["id"] in by_surface or s.get("scope") != "source-visible-only"
            or s.get("measurementKind") not in ("point", "edge", "patch")):
            reasons.append("Unobserved or duplicate changed surface")
            continue
        by_surface[s["id"]] = {"fit": set(), "holdout": set(), "sky": s.get("requiresSkyGate") is True,
                              "kind": s["measurementKind"], "points": {}}

    moving = manifest.get("objectType") == "moving-rigid"
    if manifest.get("objectType") not in ("static", "moving-rigid"):
        reasons.append("Unknown object motion type")
    if moving:
        for frame, f in valid.items():
            # Distinct poses are fitted per view, not a single static position.
            # Same geometry digest, different pose is the intended invariant.
            if (f.get("poseGeometrySha256") != geometry
                or not isinstance(f.get("poseId"), str)
                or not f["poseId"]
                or not _point(f.get("poseTranslation"), 3)
                or not _point(f.get("poseRotation"), 3)):
                reasons.append(f"Missing independent per-frame rigid pose for {frame}")
        pose_ids = [f.get("poseId") for f in valid.values()]
        if any(not isinstance(v, str) for v in pose_ids) or len(set(map(str, pose_ids))) != len(pose_ids):
            reasons.append("Moving object reuses a non-independent frame pose")

    seen_features = set()
    observations = manifest.get("observations")
    if not isinstance(observations, list):
        observations = []
    for obs in observations:
        if (not isinstance(obs, dict) or obs.get("frame") not in valid
            or obs.get("surface") not in by_surface
            or obs.get("geometrySha256") != geometry
            or not isinstance(obs.get("featureId"), str)
            or obs.get("visible") is not True
            or not _point(obs.get("observedPx"), 2)
            or not _point(obs.get("projectedPx"), 2)
            or not _positive(obs.get("uncertaintyPx"))
            or obs.get("role") not in ("shape-fit", "pose-anchor", "shape-holdout")):
            reasons.append("Invalid or occluded observation, geometry digest, or measurement")
            continue
        k = (obs["frame"], obs["featureId"])
        if k in seen_features:
            reasons.append("Feature reused for both pose/shape or duplicate measurement")
            continue
        seen_features.add(k)
        frame = valid[obs["frame"]]
        role = obs["role"]
        if (role == "shape-fit" and frame["split"] != "fit") or (role == "shape-holdout" and frame["split"] != "holdout"):
            reasons.append("Held-out shape features were used for fitting, or wrong frame split")
            continue
        if role == "pose-anchor" and not moving:
            reasons.append("Static-object target was used to calibrate the camera")
            continue
        err = math.dist(obs["observedPx"], obs["projectedPx"])
        if not math.isfinite(err):
            reasons.append(f"Non-finite source-visible residual: {k}")
            continue
        metrics["geometryResidualsPx"].append({"frame": obs["frame"], "featureId": obs["featureId"], "role": role, "errorPx": err})
        if err > obs["uncertaintyPx"]:
            reasons.append(f"Source-visible feature outside annotation uncertainty: {k}")
        if role != "pose-anchor":
            surface = by_surface[obs["surface"]]
            surface[frame["split"]].add(obs["frame"])
            surface["points"].setdefault(obs["frame"], []).append((obs["observedPx"], obs["uncertaintyPx"]))

    for name, s in by_surface.items():
        if len(s["fit"]) < 2 or not s["holdout"]:
            reasons.append(f"Surface {name} lacks two fit views plus independent held-out shape evidence")
        for f in s["fit"] | s["holdout"]:
            if not _enough_surface_points(s["points"][f], s["kind"]):
                reasons.append(f"Insufficient independent visible point coverage of {s['kind']}: {name}, {f}")
        if s["sky"]:
            rows = manifest.get("skyChecks")
            rows = rows if isinstance(rows, list) else []
            for f in s["holdout"]:
                matches = [v for v in rows if isinstance(v, dict) and v.get("surface")==name and v.get("frame")==f]
                if (len(matches) != 1 or type(matches[0].get("sourceSkyPixels")) is not int
                    or matches[0]["sourceSkyPixels"] <= 0 or type(matches[0].get("contradictionPixels")) is not int
                    or matches[0]["contradictionPixels"] != 0
                    or not _sha(matches[0].get("maskSha256"))):
                    reasons.append(f"Source-proven sky contradicted or not checked: {name}, {f}")

    return {"accepted": not reasons, "reasons": list(dict.fromkeys(reasons)), "metrics": metrics}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("manifest", type=Path)
    args = parser.parse_args()
    try:
        report = gate(json.loads(args.manifest.read_text()))
    except (ValueError, OSError, TypeError, OverflowError) as error:
        report = {"accepted": False, "reasons": [str(error)], "metrics": {}}
    print(json.dumps(report, indent=2, allow_nan=False))
    return 0 if report["accepted"] else 2


if __name__ == "__main__":
    raise SystemExit(main())
