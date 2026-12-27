//! Shared attachments for the native moving fleet. Each is instanced once
//! across all designs. Their frames are the same axle frames as their cars.
use super::*;
use crate::math::Vec3;
use crate::model::{bar, soft_box};
use crate::traffic::AgentPose;

pub(crate) fn prototypes(builder:&mut MeshBuilder, fleet:u64) {
    let p=Vec3::new;
    let k="car/contact";
    builder.quad(k,p(-1.,0.034,-1.),p(-1.,0.034,1.),p(1.,0.034,1.),p(1.,0.034,-1.),None);
    builder.bind(k,k);

    // A rubber boot sits flush on each side of the bowed roof. The
    // illuminated, double-faced blade has a waterproof lip at its base.
    let k="car/taxi";
    let spec=fleet_design(fleet,0);
    let form=Form::new(&spec);
    let x=spec.cabin[1]*0.44+spec.cabin[2]*0.56;
    let y=form.top(x);
    for z in [-0.215,0.215] {
        soft_box(builder,k,p(x,y,z),p(0.082,0.042,0.055),0.,4.5);
    }
    soft_box(builder,k,p(x,y+0.030,0.),p(0.104,0.014,0.359),0.,5.5);
    soft_box(builder,k,p(x,y+0.104,0.),p(0.086,0.073,0.350),0.,6.);
    builder.bind(k,k);
    builder.style(k,GroupStyle{cast_shadow:true,..Default::default()});

    // A seated silhouette behind the glass. Mesh below the belt is hidden
    // by the doors and dashboard. The frame is left-hand drive.
    let k="car/driver";
    soft_box(builder,k,p(-0.085,0.58,0.),p(0.135,0.315,0.194),0.17,2.3);
    soft_box(builder,k,p(-0.102,0.842,0.),p(0.065,0.10,0.063),0.10,2.2);
    soft_box(builder,k,p(-0.075,0.982,0.),p(0.105,0.132,0.084),0.08,2.3);
    soft_box(builder,k,p(0.004,0.937,0.),p(0.045,0.061,0.068),-0.13,2.6);
    soft_box(builder,k,p(-0.094,1.04,0.),p(0.109,0.09,0.094),-0.22,2.3);
    for side in [-1.,1.] {
        let shoulder=p(-0.083,0.748,side*0.165);
        let elbow=p(0.088,0.497,side*0.214);
        let hand=p(0.329,0.634,side*0.148);
        bar(builder,k,shoulder,elbow,0.065,0.05,6);
        bar(builder,k,elbow,hand,0.048,0.032,6);
        soft_box(builder,k,hand,p(0.04,0.063,0.037),0.31,2.);
    }
    builder.bind(k,k);
}

pub(super) fn append(parts:&mut Vec<(String,Instance)>, pose:&AgentPose, id:VehicleIdentity,spec:&Spec) {
    let part=|tint|Instance::new(pose.x,pose.y,pose.z,pose.heading,1.,tint);
    let half=spec.wheelbase*0.5;
    let track=wheels::half_track(spec);
    let mut shadow=part([half,track,0.]);
    shadow.scale_x=half+1.88;
    shadow.scale_z=spec.width*0.5+0.85;
    parts.push(("car/contact".into(),shadow));
    if id.taxi {
        let x=spec.cabin[1]*0.44+spec.cabin[2]*0.56;
        let y=Form::new(spec).top(x);
        parts.push(("car/taxi".into(),part([x,y,0.])));
    }
    let front=(spec.cabin[3]-0.98).min(spec.cabin[2]+0.22);
    let floor=spec.sill+0.12;
    let mut driver=part([front,floor,id.plate[0]*10.]);
    driver.scale_y=((spec.roof-floor-0.08)/1.13).min(1.);
    parts.push(("car/driver".into(),driver));
}
