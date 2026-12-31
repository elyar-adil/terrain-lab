"""Neutral synthetic controls. No owner imagery or real measurements."""
import copy
import hashlib
import unittest
from photo_evidence_gate import gate

def h(s):return hashlib.sha256(s.encode()).hexdigest()

def fixture(moving=False):
    geom=h("neutral-asset")
    frames=[{"id":f,"sourceSha256":h(f),"sourceReviewed":True,"split":"fit" if f!="c" else "holdout"} for f in ["a","b","c"]]
    if moving:
        for i,f in enumerate(frames):
            f.update(poseId=f"pose-{i}",poseGeometrySha256=geom,poseTranslation=[i,0,0],poseRotation=[0,0,0])
    controls=[]
    for i,(p,o) in enumerate([([0,0,0],"structure-a"),([2,0,0],"structure-a"),([0,2,0],"structure-a"),([0,0,2],"structure-b")]):
        controls.append(dict(frame="c",anchorId=f"control-{i}",objectId=o,role="independent-holdout",surveyProvenance="neutral measured control",visible=True,worldXYZ=p,observedPx=[10,20],projectedPx=[10.5,20],uncertaintyPx=1.0))
    observations=[dict(frame=f["id"],surface="visible-face",geometrySha256=geom,featureId="corner",role="shape-fit" if f["split"]=="fit" else "shape-holdout",visible=True,observedPx=[5,8],projectedPx=[5,8.4],uncertaintyPx=1.0) for f in frames]
    if moving:
        observations.append(dict(observations[-1],featureId="rear-pose-only",role="pose-anchor"))
    return dict(schemaVersion=1,objectType="moving-rigid" if moving else "static",objectId="neutral",geometrySha256=geom,identity=dict(sameObjectReviewed=True,reviewNote="neutral control"),frames=frames,metricScale=dict(kind="independent-measurement",provenance="neutral surveyed scale"),cameraAnchors=controls,changedSurfaces=[dict(id="visible-face",scope="source-visible-only",measurementKind="point",requiresSkyGate=True)],observations=observations,skyChecks=[dict(surface="visible-face",frame="c",sourceSkyPixels=40,contradictionPixels=0,maskSha256=h("neutral-mask"))])

class EvidenceGateTests(unittest.TestCase):
    def test_clean_static_and_moving_controls(self):
        self.assertTrue(gate(fixture())["accepted"])
        self.assertTrue(gate(fixture(True))["accepted"])
    def reject(self, f, reason):
        got=gate(f)
        self.assertFalse(got["accepted"])
        self.assertTrue(any(reason in s for s in got["reasons"]), got)
    def test_training_feature_cannot_be_reused_in_holdout(self):
        x=fixture();x["observations"][-1]["role"]="shape-fit";self.reject(x,"wrong frame split")
    def test_pose_anchor_cannot_be_shape_holdout(self):
        x=fixture(True);x["observations"][-1]["featureId"]="corner";self.reject(x,"Feature reused")
    def test_unseen_surface_and_occluded_point(self):
        x=fixture();x["changedSurfaces"][0]["scope"]="unseen-back";self.reject(x,"Unobserved")
        x=fixture();x["observations"][-1]["visible"]=False;self.reject(x,"occluded")
    def test_holdout_measurement_residual_computed(self):
        x=fixture();x["observations"][-1]["projectedPx"]=[8,9];self.reject(x,"outside annotation")
    def test_sky_contradiction_fail_closed(self):
        x=fixture();x["skyChecks"][0]["contradictionPixels"]=1;self.reject(x,"sky contradicted")
    def test_missing_or_coplanar_independent_anchors(self):
        x=fixture();x["cameraAnchors"][-1]["worldXYZ"]=[2,2,0];self.reject(x,"non-coplanar")
        x=fixture();x["cameraAnchors"][-1]["objectId"]="neutral";self.reject(x,"target-contaminated")
    def test_duplicate_source_digest_and_unknown_identity(self):
        x=fixture();x["frames"][-1]["sourceSha256"]=x["frames"][0]["sourceSha256"];self.reject(x,"distinct")
        x=fixture();x["identity"]["sameObjectReviewed"]=False;self.reject(x,"identity")
    def test_metric_track_prior_not_measurement(self):
        x=fixture();x["metricScale"]["kind"]="camera-track-prior";self.reject(x,"Metric scale")
    def test_geometry_digest_mismatch_and_pose_reuse(self):
        x=fixture(True);x["frames"][-1]["poseGeometrySha256"]=h("different-geometry");self.reject(x,"rigid pose")
        x=fixture(True);x["frames"][-1]["poseId"]=x["frames"][0]["poseId"];self.reject(x,"non-independent")
    def test_nan_and_negative_uncertainty(self):
        x=fixture();x["observations"][-1]["uncertaintyPx"]=-1;self.reject(x,"measurement")
        x=fixture();x["observations"][-1]["projectedPx"]=[float("nan"),1];self.reject(x,"measurement")
    def test_insufficient_patch_rank(self):
        x=fixture();x["changedSurfaces"][0]["measurementKind"]="patch";self.reject(x,"point coverage")
        for fr in ["a","b","c"]:
            seed=next(o for o in x["observations"] if o["frame"]==fr)
            x["observations"].append(dict(seed,featureId="corner2",observedPx=[15,8],projectedPx=[15,8.4]))
            x["observations"].append(dict(seed,featureId="corner3",observedPx=[25,8],projectedPx=[25,8.4]))
        self.reject(x,"point coverage")
        for o in x["observations"]:
            if o["featureId"]=="corner3":o.update(observedPx=[15,18],projectedPx=[15,18.4])
        self.assertTrue(gate(x)["accepted"])
    def test_nonfinite_residual_from_finite_coordinates(self):
        x=fixture();x["observations"][-1]["observedPx"]=[-1e308,0];x["observations"][-1]["projectedPx"]=[1e308,0]
        self.reject(x,"Non-finite")
    def test_missing_heldout_surface(self):
        x=fixture();x["observations"].pop();self.reject(x,"lacks two fit views")

if __name__=="__main__":unittest.main()
