# Reference-conditioned vehicle geometry (experimental)

This path is **reference-only and opt-in**. It neither imports a third-party
asset into the city nor modifies the existing traffic fleet or renderer
defaults. Real scans or multi-view photographs can condition our own
procedural shape parameters. Never commit source scans, source triangles,
textures, vehicle branding, or private source photos. Store reference
provenance, applicable license, producer attribution, file digests, coordinate
transform and measurement uncertainty privately. A license to inspect/download
a scan does not establish rights to a production vehicle design or its logos.

## Body-only section fitter

Use NumPy and SciPy. Supply a reviewed, normalized N×3 float point array in
metres (x longitudinal, y up with body floor near zero, z transverse symmetric
axis at zero), and **source-observed** longitudinal starting locations of the
two wheel-arch centres. Do not invent unavailable points or camera poses.

```sh
python scripts/fit_reference_vehicle.py /private/scan-points.npy /private/fit-output \
  --arch-centres -1.15 1.15 --center-height .55
```

The CLI uses only positive transverse measurements to fit a polar radius
control lattice, robust body/sill observations and two circular arch cuts;
cubic interpolation yields a new analytically tessellated body. End faces use
separate axial displacement charts with independent observed support. Negative
side source points are not used to fit these shape controls; full opposite-side
diagnostic errors remain visible. The original model's faces and materials are
never an input to the fitter. Unobserved underside is deliberately open. It is
not a complete vehicle: separately validated glazing openings, lamp shapes,
door and panel gaps, mirrors, wheel assemblies, trims, roof details, underside
and materials are future work. The current cap/loft chart overlap can cause
surface artifacts; `--chart-mode stitch` is an experimental locally bounded
transition with possible remaining cracks, not a guarantee of manifold mesh.

Output is private: `section-fit.json` records fitted controls and support;
`generated-section-loft.json` is the existing car harness mesh format.
The reported nearest-vertex distances are upper bounds, not true mesh distances.
For exact point-to-triangle distances build the separate offline BVH utility:

```sh
c++ -O3 scripts/reference_triangle_distance.cpp -o /private/triangle-distance
/private/triangle-distance /private/generated.meshbin /private/heldout.xyzbin
```

Mesh format: little-endian uint32 vertex count and triangle count, packed
float32 XYZ vertices, packed uint32 triangle indices. Query file is packed
float32 XYZ samples in metres. Verify source camera and metric origin separately
and do not conflate these diagnostics with final acceptance.

Lower tessellation uses the same fitted controls and different sampling:
```sh
python scripts/fit_reference_vehicle.py /private/scan-points.npy /private/fit-lod \
  --arch-centres -1.15 1.15 --center-height .55 \
  --mesh-stations 101 --mesh-angles 49 --end-rows 31 --end-columns 37 --feature-refine
```
Compare real source silhouettes at fixed cameras and exact triangle distances,
then independently decide LOD screen-space thresholds. Do not enable the
experimental output in street traffic until accepted.

## Native procedural preview (no source mesh loading)

For a separately measured production envelope, use current native
`car::measured_reference` API. Write a private JSON `envelope` with factual
length/width/height/wheelbase/front_track/rear_track/ground_clearance; optional
`profile` specifies front overhang, four longitudinal roof breaks, five
belt heights, tyre width/rim radius/wheel radius. If omitted, the profile is a
clearly provisional sedan start, not a real-world fit. No source asset geometry
or texture is read by this native preview.

```sh
TERRAIN_MEASURED_REFERENCE=/private/vehicle-profile.json \
  cargo run -p city-scene --example dump_cars -- public/audit-cars.json
npm run dev
```

Local preview file is gitignored and must not be packaged or deployed.
`car-harness.html?reference=1&variant=0&view=front34` and `&mask=1` provide
actual renderer preview and silhouette-only review. Plate text is not modeled
for a reference prototype. Ordinary fleet generation is unchanged.

No model-specific source, fitted profiles or mesh are checked in. The neutral
tests assert proper dimensions, independent holdout, sensible tessellation and
invalid-scale rejection. An actual reference body scan remains an evidence
source, not a substitute for right-angle/photo/source model identity checks.
