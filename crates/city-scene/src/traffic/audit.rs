//! Slow, data-driven check on a supplied scene. Counts contacts as unique
//! pairs of vehicles, not as frames, to distinguish new conflicts from queues.
use super::*;
use std::{collections::BTreeSet, env, fs, path::PathBuf, time::Instant};

fn overlaps(a: &Agent, b: &Agent) -> bool {
    let d = b.pose.plan() - a.pose.plan();
    if d.length_squared() > 42. || (a.pose.y - b.pose.y).abs() > 1.7 {
        return false;
    }
    let direction=|h:f32|Vec2::new(h.cos(),-h.sin());
    let (u,v)=(direction(a.pose.heading),direction(b.pose.heading));
    let d=d+v*((b.size.nose-b.size.tail)*0.5)-u*((a.size.nose-a.size.tail)*0.5);
    let (s,c)=(u.cross(v).abs(),u.dot(v).abs());
    [(u,a.size,b.size),(v,b.size,a.size)].iter().all(|&(n,p,q)| {
        let along=p.nose+p.tail+c*(q.nose+q.tail)+s*q.width;
        let across=p.width+c*q.width+s*(q.nose+q.tail);
        d.dot(n).abs() < along*0.5 && d.cross(n).abs() < across*0.5
    })
}

#[test]
#[ignore = "set DISTRICT to a generated project and TRAFFIC_SECONDS to run a fleet audit"]
fn project_traffic() {
    let dir = PathBuf::from(env::var_os("DISTRICT").unwrap());
    let seconds: usize = env::var("TRAFFIC_SECONDS").unwrap_or_else(|_| "70".into()).parse().unwrap();
    let city: urban::ModernCity = serde_json::from_slice(&fs::read(dir.join("city.json")).unwrap()).unwrap();
    let network = crate::scene::derive_city(&city);
    let project: serde_json::Value = serde_json::from_slice(&fs::read(dir.join("config.json")).unwrap()).unwrap();
    let mut cfg: TrafficProfile = serde_json::from_value(project.get("traffic").cloned().unwrap_or(serde_json::json!({}))).unwrap();
    let warm = (cfg.warmup_seconds * 30.).round() as usize;
    cfg.warmup_seconds = 0.;
    let signals = crate::street::signal_plan(&network);
    let start = Instant::now();
    let mut sim = TrafficSim::moving(&network, signals, city.seed, cfg).unwrap();
    eprintln!("fleet {} created in {:.3}s", sim.agent_count(), start.elapsed().as_secs_f32());
    let mut contacts = BTreeSet::new();
    let mut brakes = 0;
    let mut amber = 0;
    let mut jumps = 0;
    let mut jump_pieces = BTreeSet::new();
    let mut worst = 0.0_f32;
    let mut times = vec![];
    let mut prev: Vec<_> = sim.poses().copied().collect();
    for t in 0..(seconds * 30 + warm) {
        let start = Instant::now();
        sim.tick();
        times.push(start.elapsed().as_secs_f32() * 1000.);
        for (i, a) in sim.agents.iter().enumerate() {
            let pose = a.pose;
            let p = prev[i];
            prev[i] = pose;
            let residual = (p.plan().distance(pose.plan()) - (p.speed + pose.speed) * 0.5 * TICK).abs();
            worst = worst.max(residual);
            jumps += usize::from(residual > 0.006);
            let piece = &a.route[a.piece];
            if residual > 0.006 && jump_pieces.insert(sim.key(piece.element)) && jump_pieces.len() <= 25 {
                let path = sim.path_of(piece.element);
                let s = a.s-piece.start_s;
                let (a,b,c) = (path.plan_at(s-1.),path.plan_at(s),path.plan_at(s+1.));
                let da = (b-a).cross(c-b).atan2((b-a).dot(c-b)).to_degrees();
                eprintln!("jump {:.2}s #{i} {:?} s={s:.2}/{:.2} residual={residual:.4} v={:.2}->{:.2} turn={da:.1} xy=({:.1},{:.1})",t as f32*TICK,piece.element,path.length(),p.speed,pose.speed,pose.x,pose.z);
            }
            if pose.speed < p.speed - 7.0 * TICK {
                brakes += 1;
                if brakes < 10 {
                    eprintln!("brake {:.2}s #{i} {:?} s={:.1} xy=({:.1},{:.1}) {:.2}->{:.2}",t as f32*TICK,piece.element,a.s-piece.start_s,pose.x,pose.z,p.speed,pose.speed);
                }
            }
            for last in a.route[a.piece.saturating_sub(1)..=a.piece].iter() {
            if let Some(station) = last.stop_line
                && let line=station-(a.size.nose-CAR_LENGTH*0.5).max(0.)
                && a.s > line && a.s - (pose.odometer - p.odometer) <= line
                && aspect_at(sim.time, if last.axis == 0 { "ns" } else { "ew" }) != 2 {
                amber += 1;
            }
            }
            // The index is from the beginning of this tick. At 30 Hz every
            // vehicle moves less than 1 m, so expand the search by 2 m.
            let (x, z) = cell(pose.plan());
            for u in x-1..=x+1 {
                for v in z-1..=z+1 {
                    let Some(ids) = sim.neighbours.get(&(u,v)) else {continue};
                    for &j in ids {
                        if j <= i { continue; }
                        let b = &sim.agents[j];
                        if overlaps(a, b) && contacts.insert((i,j)) && contacts.len() <= 200 {
                            let name=|e|match e{Element::Lane(i)=>&network.lanes[i].id,Element::Connector(i)=>&network.connectors[i].id};
                            eprintln!("contact {:.2}s ({:.1},{:.1}) {i}/{j} {:?}/{:?} ahead {:?}/{:?} speed {:.1}/{:.1} {} VS {}",
                                t as f32*TICK,pose.x,pose.z,piece.element,b.route[b.piece].element,
                                sim.next_turn(a),sim.next_turn(b),pose.speed,b.speed,name(piece.element),name(b.route[b.piece].element));
                        }
                    }
                }
            }
        }
        if t + 1 == warm || (t+1) % 300 == 0 {
            let moving = sim.poses().filter(|a| a.speed > 0.4).count();
            let junction = sim.agents.iter().filter(|a| matches!(a.route[a.piece].element, Element::Connector(_))).count();
            let terminal = sim.agents.iter().filter(|a| a.terminal).count();
            eprintln!("t={:.2} moving={moving} junction={junction} terminal={terminal} contacts={} harsh={brakes}",(t+1) as f32*TICK,contacts.len());
            if t + 1 == warm {
                let mut poses = vec![];
                for (i, a) in sim.poses().enumerate() {
                    let id = sim.identity(i);
                    poses.push(serde_json::json!({"id":i,"pose":a,"taxi":id.taxi,"variant":id.variant}));
                }
                if let Some(path) = env::var_os("TRAFFIC_POSES") {
                    fs::write(path,serde_json::to_vec(&poses).unwrap()).unwrap();
                }
            }
        }
    }
    times.sort_by(f32::total_cmp);
    for (i,a) in sim.agents.iter().enumerate().filter(|(_,a)|a.blocked_for>DEADLOCK_SECONDS).take(32) {
        eprintln!("stalled #{i} {:.0}s ({:.0},{:.0}) {:?} signal={:?} yield={:?} lead={:?} turn={:?} now={:?}",
        a.blocked_for,a.pose.x,a.pose.z,a.route[a.piece].element,sim.signal_gap(a),sim.yield_gap(i),sim.leader(i),sim.next_turn(a),a.route[a.piece]);
    }
    eprintln!("{} ticks, P50/P95/P99 {:.2}/{:.2}/{:.2}ms, contacts={} harsh={} red/amber={} jumps={} worst={:.5}m stalled={}",times.len(),
        times[times.len()/2],times[95*times.len()/100],times[99*times.len()/100],contacts.len(),brakes,amber,jumps,worst,sim.snapshot().stalled.len());
    assert_eq!(jumps,0);
    assert_eq!(amber,0);
    assert_eq!(brakes,0);
    assert!(contacts.is_empty());
}
