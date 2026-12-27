//! Lane occupancy and right of way. Intersection geometry is immutable while
//! traffic runs. Build its swept conflict intervals once, then look up only
//! the vehicles approaching those intervals on each fixed step.
use super::*;
use crate::network::Connector;

pub(super) fn horizon(a:&Agent,grip:f32)->f32 {
    (a.speed*a.speed/(2.*COMFORT*grip)+45.).max(85.)
}

#[derive(Clone,Copy,Debug)]
pub(super) struct Visit {
    pub agent:usize,
    /// Signed distances. Negative means the front has already crossed.
    entry:f32,
    stop:f32,
    lane:usize,
}

impl Visit {
    pub(super) fn new(agent:usize,a:&Agent,k:usize)->Self {
        let p=&a.route[k];
        let entry=p.start_s-a.s;
        let stop=a.route[k-1].stop_line.map_or(entry-a.size.nose-1.3,|s|
            s-a.s-(a.size.nose-CAR_LENGTH*0.5).max(0.));
        let Element::Lane(lane)=a.route[k-1].element else {unreachable!()};
        Self{agent,entry,stop,lane}
    }

    fn committed(self,driver:&Agent,grip:f32)->bool {
        // Do not revoke priority once a vehicle is too close for a normal
        // stop. A conflicting driver can see this transition before the
        // vehicle actually enters the intersection.
        self.stop < 0. || (driver.speed>0.15 &&
            self.stop < driver.speed*driver.speed/(2.*BRAKE*grip)+0.21*driver.speed)
    }
}

#[derive(Debug, Clone, Copy)]
struct Crossing {
    other: usize,
    /// Earliest and latest centreline positions sharing a swept area.
    entrance: f32,
    other_entrance:f32,
    other_exit:f32,
    priority: std::cmp::Ordering,
}

pub(super) struct JunctionRules {
    conflicts:Vec<Vec<Crossing>>,
    /// A very oblique side street can run over the final metres of the
    /// approach to the main road. Allow space ahead of both stop bars.
    setback:Vec<f32>,
    /// A queue bay shares a physical lane with the kerb lane up to the
    /// taper. This relationship survives bends and bridge approaches.
    shared:Vec<Option<usize>>,
    /// Distinct paths departing the same lane share a short initial reach.
    forks:Vec<Vec<(usize,f32)>>,
}

fn rank(n:&Network,c:&Connector)->u8 {
    let Some(r)=n.lane(&c.from_lane).and_then(|l|n.road(l.road)) else {return 0};
    if r.oneway && !r.is_motorway() {return 0}
    use urban::ModernRoadClass::*;
    match r.class {Expressway=>4,Arterial=>3,Collector=>2,Local=>1}
}

fn priority(n:&Network,a:&Connector,b:&Connector)->std::cmp::Ordering {
    use std::cmp::Ordering::*;
    use Movement::*;
    let da=a.path.tangent_at(0.);
    let db=b.path.tangent_at(0.);
    let dot=da.dot(db);
    let class=rank(n,a).cmp(&rank(n,b));
    if class!=Equal {return class}
    if dot < -0.68 {
        // Opposing traffic. Left turns yield to vehicles going straight.
        // A right-turning vehicle yields to an opposing left turn.
        let score=|m|match m{Straight=>3,Left=>2,Right=>1,UTurn=>0};
        return score(a.movement).cmp(&score(b.movement));
    }
    if dot.abs()<0.68 {
        return if da.cross(db)<0.{Less}else{Greater};
    }
    Equal
}

impl JunctionRules {
    pub(super) fn build(net:&Network, ids:&HashMap<&str,usize>,tracks:&[Path])->Self {
        let mut shared=vec![None;net.lanes.len()];
        for (i,l) in net.lanes.iter().enumerate() {
            let Some(r)=net.road(l.road) else {continue};
            if l.index==r.section.motor_lanes_per_direction && l.use_kind==LaneUse::RightTurn {
                for id in &r.lane_ids {
                    let Some(&j)=ids.get(id.as_str()) else {continue};
                    let other=&net.lanes[j];
                    if other.direction==l.direction && l.index==other.index+1
                        && !matches!(other.use_kind,LaneUse::Shoulder|LaneUse::Bike) {
                        shared[i]=Some(j);
                        shared[j]=Some(i);
                        break
                    }
                }
            }
        }
        let mut conflicts=vec![Vec::new();net.connectors.len()];
        let mut forks=vec![Vec::new();net.connectors.len()];
        let mut setback=vec![0_f32;net.connectors.len()];
        let mut groups=HashMap::<u32,Vec<usize>>::new();
        for (i,c) in net.connectors.iter().enumerate() {
            groups.entry(c.node).or_default().push(i);
            if let Some(lane)=net.lane(&c.from_lane)
                && let Some(road)=net.road(lane.road) {
                let at_start=road.from_node==lane.to_node;
                let walk=if at_start{road.walk_start}else{road.walk_end};
                let controlled=if at_start {road.crossing_start} else {road.crossing_end};
                if controlled || walk {
                    // Leave the zebra clear even on an unsignalled approach,
                    // e.g. a roundabout entry. Do not move the actual stop
                    // station at a controlled intersection past its bar.
                    let spec=&net.spec;
                    let back=if controlled {spec.stop_line_at(road.class)+spec.stop_line_width*0.5}
                    else {spec.crosswalk_centre(road.class)+0.5*spec.crosswalk_depth(road.class)+0.45};
                    setback[i]=(back-1.3).max(0.);
                }
            }
        }
        for group in groups.values() {
            if group.len()<2 {continue}
            let samples:Vec<_>=group.iter().map(|&i|{
                let turn=&net.connectors[i];
                let path=&turn.path;
                let count=(path.length()/1.05).ceil().clamp(1.,1024.) as usize;
                let mut samples=Vec::with_capacity(count+24);
                if let Some(&lane)=ids.get(turn.from_lane.as_str()){
                    let from=&tracks[lane];
                    let length=from.length();
                    for k in (1..=length.min(23.) as usize).rev(){
                        let s=k as f32;
                        let p=from.sample(length-s).0;
                        samples.push((-s,Vec2::new(p.x,p.z),p.y));
                    }
                }
                samples.extend((0..=count).map(|k|{
                    let s=path.length()*k as f32/count as f32;
                    let p=path.sample(s).0;
                    (s,Vec2::new(p.x,p.z),p.y)
                }));
                samples
            }).collect();
            for (k,&i) in group.iter().enumerate() {
                let a=&net.connectors[i];
                for (l,&j) in group[..k].iter().enumerate() {
                    let b=&net.connectors[j];
                    let mut first_a=f32::INFINITY;
                    let mut first_b=f32::INFINITY;
                    let mut last_a=f32::NEG_INFINITY;
                    let mut last_b=f32::NEG_INFINITY;
                    for &(s,p,y) in &samples[k] {
                        for &(t,q,h) in &samples[l] {
                            if (h-y).abs()<2. && p.distance_squared(q)<2.48*2.48 {
                                first_a=first_a.min(s);first_b=first_b.min(t);
                                last_a=last_a.max(s);last_b=last_b.max(t);
                            }
                        }
                    }
                    if !first_a.is_finite() {continue}
                    if a.from_lane==b.from_lane {
                        forks[i].push((j,last_b+2.));
                        forks[j].push((i,last_a+2.));
                        continue
                    }
                    // A widened queue shares the kerb lane before its taper.
                    // It is handled by the longitudinal follower instead.
                    if last_a<0. && last_b<0. && net.lane(&a.from_lane).zip(net.lane(&b.from_lane))
                        .is_some_and(|(a,b)|a.road==b.road) {continue}
                    setback[i]=setback[i].max(-first_a);
                    setback[j]=setback[j].max(-first_b);
                    let right=priority(net,a,b);
                    conflicts[i].push(Crossing{other:j,entrance:first_a,other_entrance:first_b,other_exit:last_b,priority:right});
                    conflicts[j].push(Crossing{other:i,entrance:first_b,other_entrance:first_a,other_exit:last_a,priority:right.reverse()});
                }
            }
        }
        Self{conflicts,shared,forks,setback}
    }
}

impl TrafficSim {
    /// Follow along a route. Euclidean projection into the direction of
    /// travel mistakes cars on adjacent lanes for a lead car on a bend.
    pub(super) fn leader(&self,index:usize)->Option<(f32,f32)> {
        let a=&self.agents[index];
        let reach=horizon(a,self.grip);
        let mut best=None;
        let mut offer=|d:f32,b:&Agent| {
            let space=d-a.size.nose-b.size.tail;
            if d>0. && d<reach && best.is_none_or(|(g,_)|space<g) {best=Some((space,b.speed))}
        };
        for p in &a.route[a.piece..] {
            let start=p.start_s-a.s;
            if start>reach {break}
            for &j in &self.occupied[self.key(p.element)] {
                if j==index {continue}
                let b=&self.agents[j];
                let d=start+(b.s-b.route[b.piece].start_s);
                offer(d,b);
            }
            match p.element {
                Element::Lane(i) => if let Some(peer)=self.rules.shared[i] {
                    for &j in &self.occupied[peer] {
                        if j==index {continue}
                        let b=&self.agents[j];
                        let s=b.s-b.route[b.piece].start_s;
                        if s+start>0. && s+start<reach &&
                            self.lane_tracks[i].plan_at(s).distance_squared(b.pose.plan())<2.55*2.55 {
                            offer(s+start,b);
                        }
                    }
                },
                Element::Connector(i) => for &(peer,end) in &self.rules.forks[i] {
                    for &j in &self.occupied[self.network.lanes.len()+peer] {
                        if j==index {continue}
                        let b=&self.agents[j];
                        let station=b.s-b.route[b.piece].start_s;
                        if station<end {offer(station+start,b)}
                    }
                },
            }
        }
        best
    }

    pub(super) fn yield_gap(&self,index:usize)->Option<f32> {
        let a=&self.agents[index];
        let reach=horizon(a,self.grip);
        for (k,p) in a.route.iter().enumerate().skip(a.piece) {
            if p.start_s-a.s>reach {break}
            let Element::Connector(ci)=p.element else {continue};
            if k==0 {continue}
            let own=self.visit(index,a,k,ci);
            if own.stop<0. {continue}
            for c in &self.rules.conflicts[ci] {
                for &other in &self.turns[c.other] {
                    if other.agent==index {continue}
                    let b=&self.agents[other.agent];
                    if other.entry+c.other_exit+b.size.tail+0.9<0. {continue}
                    let inside=other.stop<0.;
                    let committed=own.committed(a,self.grip);
                    let theirs=other.committed(b,self.grip);
                    if !inside && self.signal_gap(b).is_some_and(|d|d<=other.entry) {
                        continue
                    }
                    // Only the head of a queue can claim the intersection.
                    // A second vehicle turning differently behind the first
                    // must not defeat the priority of a vehicle across it.
                    if !inside && self.occupied[other.lane].iter().any(|&j|{
                        let driver=&self.agents[j];
                        j!=other.agent && self.lane_tracks[other.lane].length()
                            -(driver.s-driver.route[driver.piece].start_s)<other.entry-0.02
                    }) {continue}
                    // At a mutual standstill (e.g. four-way right priority),
                    // let the longest waiting head move first. A vehicle in
                    // the intersection or already committed still wins.
                    if !theirs && !committed && own.stop<1. && other.stop<1.
                        && a.waiting.max(b.waiting)>3. {
                        if a.waiting>b.waiting || (a.waiting==b.waiting && index<other.agent){continue}
                        return Some(own.stop)
                    }
                    let eta=(own.entry+c.entrance).max(0.)/a.speed.max(3.);
                    let eta_b=(other.entry+c.other_entrance).max(0.)/b.speed.max(3.);
                    // Cars starting side by side on green reach their bars
                    // together even if a long through path meets the turn
                    // far across the box. Do not extrapolate from rest.
                    if !inside && other.stop>7. && eta_b>eta+3.5 {continue}
                    if !inside && committed && !theirs {continue}
                    let first=eta_b<eta-0.1 || ((eta_b-eta).abs()<=0.1 && other.agent<index);
                    if !inside && (committed==theirs) {
                        if (committed || c.priority.is_eq()) && !first {continue}
                        if !committed && c.priority.is_gt() {continue}
                    }
                    return Some(own.stop)
                }
            }
        }
        None
    }

    pub(super) fn visit(&self,index:usize,a:&Agent,k:usize,ci:usize)->Visit {
        let mut own=Visit::new(index,a,k);
        own.stop=own.stop.min(own.entry-self.rules.setback[ci]-a.size.nose-1.3);
        own
    }
}
