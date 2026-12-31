# Photo-evidence gate for reconstructed geometry

The city generator must not promote a photogrammetric hypothesis merely because its fit views look convincing. A photo-visible part of a building, plant, or vehicle can be reviewed independently of its unobserved surfaces. Generate **a candidate**, measure it against reviewed source photographs, hold out one or more different views, and only promote the source-visible changes when the evidence passes.

```sh
python scripts/photo_evidence_gate.py /path/to/private-evidence.json
python -m unittest discover -s scripts -p 'test_photo_evidence_gate.py' -v
```

The executable returns JSON and exit status **0** only for an accepted manifest, or **2** for rejection. It does not edit the city, capture images, calibrate the camera, train models, or publish raw photographs. The included tests construct neutral synthetic controls; do not commit owner photographs, measurements, or direct source-video bytes to a public repository.

## Evidence contract (schemaVersion: 1)

A complete neutral manifest is built by `fixture()` in `scripts/test_photo_evidence_gate.py`.

- `objectId`, `objectType` (`static` or `moving-rigid`), `geometrySha256`: identify the same immutable geometry across all views. `identity.sameObjectReviewed` and `identity.reviewNote` must reflect actual human/source review, not a guessed class label.
- `frames`: unique view IDs and SHA-256 hashes of reviewed actual source images; each is either `fit` or `holdout`. At least two different fit views and one separate held-out view. A re-encoded duplicate image is not a new angle, even though hashes differ; the reviewer must enforce this.
- `metricScale`: independently measured scale and provenance. An authored camera-track prior is **not** independent metric evidence.
- `cameraAnchors`: held-out validation measurements for *other* identifiable static objects, with surveyed world coordinates, actual pixel coordinates, candidate projected pixels, annotation uncertainty, and independent survey provenance. Per held-out frame require sufficiently non-coplanar points spanning at least two other objects. One planar facade homography is insufficient for metric camera validation. The gate computes errors itself and requires each to be within its own stated uncertainty.
- `changedSurfaces`: only `source-visible-only` changes. Distinguish a `point` (one landmark), `edge` (two distinct points), and `patch` (three non-collinear points). Each claimed part needs distinct evidence in two fit views and one independently held-out view; a small point-only result must not be used to claim a complete building facade or vehicle.
- `observations`: exact geometry digest, frame, visible surface/feature ID, actual observed pixel and projected candidate pixel, source annotation uncertainty. `shape-fit` and `shape-holdout` belong to exclusively different frame roles. Occluded/unseen samples cannot count.
- For a moving rigid object, each frame records `poseId`, `poseGeometrySha256`, `poseTranslation`, and `poseRotation`. Poses are independently fitted using explicitly labeled `pose-anchor` features; those features cannot also count as held-out shape observations. Rear-only observations do not establish the front, far side, wheelbase, or other hidden parts.
- `requiresSkyGate`: if a silhouette has a source-visible clear-sky region, supply a per-held-out-view `skyChecks` entry with exact private mask digest, nonempty source-sky count and zero contradicted source-sky pixels. Choose the mask from the *source*, before evaluating the candidate, and exclude only genuine ambiguous/occluded boundaries. No candidate is promoted without this check for a claimed sky-visible silhouette.

### Limits and reproducibility

This is an evidence audit, not a certification of truth. A hash establishes which supplied bytes were referenced, not whether a source is authentic. Camera pose, model parameters, source correspondence and annotation accuracy need independent provenance and review. The gate does not reconstruct missing pixels; it only checks the supplied measurements and their disjoint roles. Store exact source/candidate image hashes, calibration inputs, fit/held-out view IDs and projected landmark output alongside the private measurement manifest. Use the same source view, lens and geometry for the real render comparison.

A rejected result is useful. Keep it as a diagnostic, improve camera control or gather actual independent views before changing geometry again. Do not tune parameters against a failed held-out frame and then call the same frame a hold-out; obtain another view or explicitly redesignate it as training input.
