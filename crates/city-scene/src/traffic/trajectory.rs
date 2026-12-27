//! Steering follows a continuous track within each lane. Keep the surveyed
//! polyline for the road renderer and for editing. Both paths have the same
//! endpoints so crossing a seam cannot change a vehicle's position.
use crate::math::{Path, Vec2, Vec3};

pub(super) fn track(path: &Path, width: f32) -> Path {
    let points = path.points();
    if points.len() < 3 {
        return path.clone();
    }
    let plan = |p: Vec3| Vec2::new(p.x,p.z);
    // Offsetting a polyline past the radius of an inside bend sometimes
    // leaves a tiny backwards leg, including at a trimmed lane end. Remove
    // that leg before fitting curves. Never remove either surveyed end.
    let mut cleaned = Vec::with_capacity(points.len());
    for &p in points {
        while cleaned.len()>=2 {
            let n=cleaned.len();
            let a=plan(cleaned[n-1]-cleaned[n-2]);
            let b=plan(p-cleaned[n-1]);
            let short=a.length_squared().min(b.length_squared());
            let reversal=if short<0.8*0.8 { -0.1 } else { -0.74 };
            if short > 0.002*0.002 &&
                (short>4.5*4.5 || a.dot(b) > reversal*(a.length_squared()*b.length_squared()).sqrt()) {
                break
            }
            cleaned.pop();
        }
        cleaned.push(p);
    }
    let points=cleaned.as_slice();
    let mut out = Vec::with_capacity(points.len());
    out.push(points[0]);
    for w in points.windows(3) {
        let [p,q,r] = [w[0],w[1],w[2]];
        let a = plan(q-p);
        let b = plan(r-q);
        let (l1,l2) = (a.length(),b.length());
        if l1.min(l2)<0.002 {
            continue;
        }
        let dot = (a.dot(b)/(l1*l2)).clamp(-1.,1.);
        if dot > 0.99995 {
            out.push(q);
            continue;
        }
        // Tangent circular fillet. Limit the maximum lateral deviation from
        // the lane centre and leave room for the next bend on each leg.
        let theta = dot.acos();
        let sn = (theta * 0.5).sin();
        let cs = (theta * 0.5).cos();
        let margin = (width*0.5-1.02).clamp(0.18,0.64);
        let arm = (margin * (1.+cs)/(sn*cs.max(0.65)))
            .min(l1*0.495).min(l2*0.495).min(6.);
        let left = q.lerp(p, arm/l1);
        let right = q.lerp(r, arm/l2);
        let segments = ((theta/0.09).ceil() as usize).clamp(2,36);
        // A rational quadratic with weight cos(theta/2) traces the circle
        // exactly. Interpolate against the vertex in a local frame so an
        // outlying road keeps the same sub-centimetre precision as downtown.
        out.push(left);
        for k in 1..segments {
            let t = k as f32 / segments as f32;
            let u = 1.-t;
            let h = (left-q)*(u*u)+(right-q)*(t*t);
            out.push(q+h/(u*u+2.*u*t*cs+t*t));
        }
        out.push(right);
    }
    out.push(*points.last().unwrap());
    Path::new(out)
}

/// Imported roads can leave the end of a lane pointing back into a bend.
/// A connector constructed from that tangent may require a lateral jump or
/// a wheel angle outside a passenger car's steering range. Reject the turn
/// at planning time. Never straighten a path through a median or an island.
pub(super) fn feasible(from:&Path,turn:&Path,to:&Path)->bool {
    let bearing=|p:&Path, start:bool| {
        let end=p.length();
        let d=end.min(1.25);
        if start {(p.plan_at(d)-p.plan_at(0.)).normalize()}
        else {(p.plan_at(end)-p.plan_at(end-d)).normalize()}
    };
    if from.is_empty() || turn.is_empty() || to.is_empty() ||
        from.end().distance(turn.start())>0.005 ||
        turn.end().distance(to.start())>0.005 ||
        bearing(from,false).dot(bearing(turn,true))<0.86 ||
        bearing(turn,false).dot(bearing(to,true))<0.86 {
        return false
    }
    for w in turn.points().windows(3) {
        let a=Vec2::new(w[1].x-w[0].x,w[1].z-w[0].z);
        let b=Vec2::new(w[2].x-w[1].x,w[2].z-w[1].z);
        // Inverse circumradius, using the chord to avoid arc-length error.
        let area=a.cross(b);
        if 4.*area*area > 0.34*0.34*a.length_squared()*b.length_squared()*(a+b).length_squared() {
            return false
        }
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rounding_keeps_endpoints_and_stays_in_the_lane() {
        let path = Path::from_plan([[0.,0.],[10.,0.],[10.,12.]]);
        let driven = track(&path,3.3);
        assert_eq!(path.start(),driven.start());
        assert_eq!(path.end(),driven.end());
        assert!(driven.length()<path.length());
        for w in driven.points().windows(3) {
            assert!((w[1].x-10.).abs().min(w[1].z.abs()) < 0.64);
            let dir = |p:Vec3| Vec2::new(p.x,p.z).normalize();
            assert!(dir(w[1]-w[0]).dot(dir(w[2]-w[1]))>0.988);
        }
    }

    #[test]
    fn a_backwards_mitre_cannot_turn_the_car_around() {
        let raw=Path::from_plan([[0.,0.],[4.,0.],[7.,0.],[6.1,0.],[5.2,0.],[5.1,-0.4],[8.,1.],[11.,2.5]]);
        let driven=track(&raw,3.5);
        assert_eq!(driven.start(),raw.start());
        assert_eq!(driven.end(),raw.end());
        for w in driven.points().windows(2) {assert!(w[1].x>=w[0].x)}
    }
}
