"""Convert a local OSM XML extract to a metric, offline city reference.

Usage: python scripts/kuitun.py REGION.osm OUTPUT.json [longitude latitude]
All distances in the exported plan are metres. X east, Z south.
"""
import collections
import json
import math
import sys
import xml.etree.ElementTree as ET
from pathlib import Path


def ecef(lon, lat):
    lon, lat = map(math.radians, (lon, lat))
    e2 = 6.69437999014e-3
    n = 6378137 / math.sqrt(1 - e2 * math.sin(lat)**2)
    return (n * math.cos(lat) * math.cos(lon), n * math.cos(lat) * math.sin(lon),
            n * (1 - e2) * math.sin(lat))


def local_frame(lon, lat):
    base = ecef(lon, lat)
    lon, lat = map(math.radians, (lon, lat))

    def project(x, y):
        dx, dy, dz = (a - b for a, b in zip(ecef(x, y), base))
        east = dy * math.cos(lon) - dx * math.sin(lon)
        south = (dx * math.cos(lon) + dy * math.sin(lon)) * math.sin(lat) - dz * math.cos(lat)
        return [round(east, 3), round(south, 3)]
    return project


def convert(source, origin):
    root = ET.parse(source)
    bounds = root.find("bounds")
    project = local_frame(*origin)
    nodes = {int(n.get("id")): project(float(n.get("lon")), float(n.get("lat")))
             for n in root.findall("node")}
    classes = {"primary": "arterial", "secondary": "arterial", "tertiary": "collector",
               "residential": "local", "unclassified": "local", "trunk": "arterial"}
    ways, buildings, spaces, motorways = [], [], [], []
    for way in root.findall("way"):
        tags = {t.get("k"): t.get("v") for t in way.findall("tag")}
        ids = [int(n.get("ref")) for n in way.findall("nd")]
        if len(ids) < 2 or not all(n in nodes for n in ids):
            continue
        uid = int(way.get("id"))
        highway = tags.get("highway")
        if highway == "motorway" and tags.get("ref"):
            motorways.append((uid, ids, tags["ref"], tags.get("bridge","no") != "no"))
        if highway in classes and tags.get("area") != "yes" and tags.get("tunnel", "no") == "no":
            if tags.get("oneway") in ("-1", "reverse"):
                tags["oneway"] = "yes"
                ids.reverse()
            if tags.get("oneway") in ("1", "true"):
                tags["oneway"] = "yes"
            ways.append((uid, ids, tags, classes[highway]))
        if len(ids) < 4 or ids[0] != ids[-1]:
            continue
        ring = [nodes[n] for n in ids[:-1]]
        if tags.get("building", "no") not in ("no", "roof", "construction"):
            levels = tags.get("building:levels", "")
            building = dict(osm=uid, ring=ring, kind=tags["building"])
            if levels.isdigit() and 1 <= int(levels) <= 100:
                building["floors"] = int(levels)
            try:
                height = float(tags.get("height", "").rstrip(" m"))
                if 2 < height < 500:
                    building["height"] = height
            except ValueError:
                pass
            buildings.append(building)
        elif (tags.get("leisure") in ("pitch", "park", "garden", "stadium")
              or tags.get("place") == "square" or highway == "pedestrian"
              or tags.get("natural") in ("water", "wood")):
            spaces.append(dict(osm=uid, ring=ring, kind=tags.get("leisure") or tags.get("natural") or "square"))

    # A compact roundabout is a single junction. Its mapped way follows the
    # centre of the circulating lanes, with several nodes per divided arm.
    # Fit a circle algebraically before pairing the entries and exits.
    circles = {}
    round_nodes = {}
    normal = []
    for uid, ids, tags, cls in ways:
        if tags.get("junction") == "roundabout" and ids[0] == ids[-1] and len(ids) >= 7:
            fit = circle_fit([nodes[n] for n in ids[:-1]])
            if fit:
                centre, radius = fit
                key = min(ids)
                circles[key] = dict(osm=uid, node=key, centre=centre, radius=radius)
                round_nodes.update((n, key) for n in ids)
                continue
        normal.append((uid, ids, tags, cls))
    # Connect each original arm to the centre. Drop the offset entry flare
    # inside the junction, which is rebuilt as a tangent connector below.
    ways = []
    for uid, ids, tags, cls in normal:
        line = []
        for n in ids:
            q = round_nodes.get(n, n)
            if not line or q != line[-1]:
                line.append(q)
        if len(line) > 1:
            ways.append((uid, line, tags, cls))
    for key, item in circles.items():
        nodes[key] = item["centre"]

    # Shared nodes split OSM ways. Paired carriageways need one centre node
    # where they cross a divided street, since our road section spans both.
    counts = collections.Counter(n for _, ids, _, _ in ways for n in ids)
    edges = []
    for uid, ids, tags, cls in ways:
        start = 0
        for i in range(1, len(ids)):
            if counts[ids[i]] > 1 or i == len(ids)-1:
                edges.append((uid, ids[start:i+1], tags, cls))
                start = i
    parents = {}

    def find(n):
        while n in parents:
            n = parents[n]
        return n

    for _, ids, tags, _ in edges:
        a, b = ids[0], ids[-1]
        r = 38 if tags.get("oneway") == "yes" else 23
        if a not in circles and b not in circles and math.dist(nodes[a], nodes[b]) < r and find(a) != find(b):
            parents[find(b)] = find(a)
    # Intersections often split one side only. Match opposing, parallel
    # tangents and insert each missing junction into the opposite polyline.
    splits = collections.defaultdict(list)
    projected = collections.defaultdict(list)
    divided = [(k,ids,cls,t.get("name")) for k,(_,ids,t,cls) in enumerate(edges)
               if t.get("oneway")=="yes" and find(ids[0])!=find(ids[-1])]
    for i,ids,cls,name in divided:
        for n,q in ((ids[0],ids[1]), (ids[-1],ids[-2])):
            if n in circles:
                continue
            x,y = nodes[n]
            dx,dy = nodes[q][0]-x,nodes[q][1]-y
            if n == ids[-1]:
                dx,dy = -dx,-dy
            # A divided trunk may have a planted reserve the width of two
            # urban streets. Do not match it to a nearby frontage road.
            tag = edges[i][2]
            best = 48. if tag.get("highway") == "trunk" and tag.get("ref") else 24.
            match = None
            for j,other,oc,other_name in divided:
                if i==j or cls!=oc or (name and other_name and name!=other_name):
                    continue
                if edges[j][0] == edges[i][0]:
                    continue
                if best > 24 and edges[j][2].get("ref") != tag["ref"]:
                    continue
                for k,(a,b) in enumerate(zip(other,other[1:])):
                    u,v=nodes[a]
                    du,dv=nodes[b][0]-u,nodes[b][1]-v
                    d=math.hypot(du,dv)
                    # Some extracts digitise both halves of a divided road
                    # in the same direction. Accept these only on named
                    # streets with compatible class and number of lanes.
                    cos = (dx*du+dy*dv) / max(.01,d*math.hypot(dx,dy))
                    if d<1. or (cos>-.94 and not (cos>.985 and name and name==other_name
                                and n not in (other[0], other[-1])
                                and tag.get("lanes")==edges[j][2].get("lanes"))):
                        continue
                    t=max(0.,min(1.,((x-u)*du+(y-v)*dv)/(d*d)))
                    dist=math.hypot(x-u-du*t,y-v-dv*t)
                    if dist<best:
                        best=dist
                        match=(j,k,t,d,other,[u+du*t,v+dv*t])
            if match:
                j,k,t,d,other,foot=match
                # A shape vertex is not necessarily a junction. In particular
                # an access street on only one carriageway often projects
                # exactly onto a bend in its opposite. Split the latter even
                # when the projection has an integral vertex index.
                near=other[0] if k==0 and t*d<22 else other[-1] if k+2==len(other) and (1-t)*d<22 else None
                if near is not None:
                    if near not in circles and find(n)!=find(near):
                        parents[find(near)]=find(n)
                else:
                    splits[j].append((k+t,n,True))
                    projected[n].append(foot)
    expanded=[]
    for i,(uid,ids,tags,cls) in enumerate(edges):
        line=sorted([(float(j),n,False) for j,n in enumerate(ids)]+splits[i])
        start=0
        for j,(_,n,cut) in enumerate(line):
            if j and (j==len(line)-1 or cut):
                expanded.append((uid,[x for _,x,_ in line[start:j+1]],tags,cls))
                start=j
    edges=expanded
    groups = collections.defaultdict(list)
    for n in sorted({n for _, ids, _, _ in edges for n in (ids[0], ids[-1])}):
        groups[find(n)].append(nodes[n])
    for n,feet in projected.items():
        if len(groups[find(n)])==1:
            groups[find(n)].append([sum(v)/len(feet) for v in zip(*feet)])
    positions = {k: [round(sum(col) / len(pts), 3) for col in zip(*pts)] for k, pts in groups.items()}
    roads = {}
    for uid, ids, tags, cls in edges:
        a, b = find(ids[0]), find(ids[-1])
        if a == b:
            continue
        key = tuple(sorted((a, b)))
        if key in roads:
            prev=roads[key]
            prev["osm"].append(uid)
            prev["bridge"] |= tags.get("bridge","no")!="no"
            if prev["oneway"]=="yes" and tags.get("oneway")=="yes":
                prev["oneway"]="paired"
                if prev["a"]==a:
                    ids=ids[::-1]
                    prev["directionConflict"]=True
                # Keep a single two-way section on the shared axis.
                if len(prev["line"])==len(ids):
                    for i,n in enumerate(ids[-2:0:-1], 1):
                        prev["line"][i]=[round((x+y)*.5,3) for x,y in zip(prev["line"][i],nodes[n])]
            continue
        points = [positions[a]]
        for n in ids[1:-1]:
            q = nodes[n]
            if any(k in circles and math.dist(q, positions[k]) < circles[k]["radius"] + 61 for k in (a,b)):
                continue
            if math.dist(q, points[-1]) > 4 and math.dist(q, positions[b]) > 8:
                points.append(q)
        points.append(positions[b])
        # The map API includes whole ways extending far beyond the extract.
        if max(math.hypot(*q) for q in points) > 8500:
            continue
        roads[key] = {"osm": [uid], "a": a, "b": b, "class": cls, "line": points,
                      "bridge": tags.get("bridge", "no") != "no", "name": tags.get("name", ""),
                      "oneway": tags.get("oneway", "no"), "lanes": tags.get("lanes")}
    lines=approaches(list(roads.values()))
    lines.extend(highways(motorways,nodes,lines))
    return {"origin": origin, "bounds": bounds.attrib if bounds is not None else {},
            "attribution": "© OpenStreetMap contributors, ODbL 1.0, https://www.openstreetmap.org/copyright",
            "roads": lines, "buildings": buildings, "spaces": spaces, "roundabouts": list(circles.values())}


def circle_fit(points):
    """Fit in centred coordinates so the normal equation stays conditioned."""
    mx, my = (sum(v) / len(points) for v in zip(*points))
    uv = [(x-mx, y-my) for x,y in points]
    xx = sum(x*x for x,y in uv)
    xy = sum(x*y for x,y in uv)
    yy = sum(y*y for x,y in uv)
    xr = sum(x*(x*x+y*y) for x,y in uv)*0.5
    yr = sum(y*(x*x+y*y) for x,y in uv)*0.5
    det = xx*yy-xy*xy
    if det < 1.e-5:
        return None
    centre = [round(mx+(xr*yy-yr*xy)/det,3),round(my+(yr*xx-xr*xy)/det,3)]
    radii = [math.dist(p, centre) for p in points]
    radius = sum(radii)/len(radii)
    if 15 <= radius <= 65 and max(radii)-min(radii)<radius*0.17:
        return centre, round(radius,3)
    return None


def approaches(roads):
    # Mapped bridge spans stop at the abutments. Let the grade run into
    # adjoining pieces until the first real junction on each side.
    neighbours=collections.defaultdict(set)
    for i,r in enumerate(roads):
        for k in ("a","b"):
            neighbours[r[k]].add(i)
    removed=set()
    for i,r in enumerate(roads):
        if not r['bridge'] or i in removed:
            continue
        for end in ("a","b"):
            extra=0.
            while extra<285:
                node=r[end]
                if len(neighbours[node])!=2:
                    break
                j=next(iter(neighbours[node]-{i}))
                other=roads[j]
                if j in removed or other["class"]!=r["class"]:
                    break
                target=other["a"] if other["b"]==node else other["b"]
                if target in (r["a"],r["b"]):
                    break
                line=other["line"]
                if other[end]==node:
                    line=line[::-1]
                extra+=sum(math.dist(a,b) for a,b in zip(line,line[1:]))
                r['line']=line[:-1]+r['line'] if end=='a' else r['line']+line[1:]
                r['osm']=sorted(set(r['osm']+other['osm']))
                r[end]=target
                neighbours[target].remove(j)
                neighbours[target].add(i)
                removed.add(j)
    return [r for i,r in enumerate(roads) if i not in removed]


def highways(ways,nodes,streets):
    # Chain directed OSM ways before pairing opposite carriageways. A bridge
    # tag describes the deck only, so reserve both approach grades as well.
    result=[]
    for route in sorted({w[2] for w in ways}):
        members=[w for w in ways if w[2]==route]
        by_start={ids[0]:(uid,ids,bridge) for uid,ids,_,bridge in members}
        ends={ids[-1] for _,ids,_,_ in members}
        chains=[]
        for n in sorted(set(by_start)-ends):
            line=[]
            while n in by_start:
                uid,ids,bridge=by_start.pop(n)
                line.extend((nodes[a],nodes[b],uid,bridge) for a,b in zip(ids,ids[1:]))
                n=ids[-1]
            if sum(math.dist(a,b) for a,b,_,_ in line)>500:
                chains.append(line)
        while len(chains)>=2:
            line=chains.pop(0)
            def cost(other):
                return math.dist(line[0][0],other[-1][1])+math.dist(line[-1][1],other[0][0])
            other=min(chains,key=cost)
            if cost(other)>350:
                continue
            chains.remove(other)
            points=[]
            s=0
            for a,b,uid,bridge in line:
                length=math.dist(a,b)
                steps=max(1,math.ceil(length/55))
                for i in range(steps):
                    q=[x+(y-x)*i/steps for x,y in zip(a,b)]
                    def nearest(seg):
                        c,d,_,_=seg
                        diff=[v-u for u,v in zip(c,d)]
                        t=max(0,min(1,sum((v-u)*w for u,v,w in zip(c,q,diff))/max(0.01,sum(w*w for w in diff))))
                        r=[u+t*w for u,w in zip(c,diff)]
                        return math.dist(q,r),r
                    dist,r=min(map(nearest,other))
                    if dist<75:
                        q=[(u+v)/2 for u,v in zip(q,r)]
                    points.append((s+length*i/steps,[round(x,3) for x in q],uid,bridge))
                s+=length
            points.append((s,line[-1][1],line[-1][2],False))
            points=[p for p in points if math.hypot(*p[1])<8200]
            if len(points)<2:
                continue
            # A ground-level motorway passes beneath a street already marked
            # as a bridge. Other separated crossings need approach lengths.
            decks=[]
            for i,((start,a,_,bridge),(end,b,_,_)) in enumerate(zip(points,points[1:])):
                over=bridge
                def side(a,b,p):
                    return (b[0]-a[0])*(p[1]-a[1])-(b[1]-a[1])*(p[0]-a[0])
                for road in streets:
                    if road["bridge"]:
                        continue
                    for c,d in zip(road["line"],road["line"][1:]):
                        if side(a,b,c)*side(a,b,d)<0 and side(c,d,a)*side(c,d,b)<0:
                            over=True
                if over:
                    lo,hi=start-340,end+340
                    if decks and decks[-1][1]+120>=lo:
                        decks[-1][1]=hi
                    else:
                        decks.append([lo,hi])
            cuts={0,len(points)-1}
            for lo,hi in decks:
                for at in [lo,hi]:
                    cuts.add(min(range(len(points)),key=lambda i:abs(points[i][0]-at)))
            base=10**15+len(result)*100000
            for a,b in zip(sorted(cuts),sorted(cuts)[1:]):
                mid=(points[a][0]+points[b][0])/2
                group=points[a:b+1]
                result.append(dict(a=base+a,b=base+b,osm=sorted({p[2] for p in group}|
                    {uid for u,v,uid,_ in other if any(math.dist(u,p[1])<80 for p in group)}),
                    name=route, line=[p[1] for p in group], **{"class":"expressway"},
                    bridge=any(lo<=mid<=hi for lo,hi in decks),oneway="paired"))
    return result


if __name__ == "__main__":
    if len(sys.argv) not in (3, 5):
        sys.exit(__doc__)
    data = convert(sys.argv[1], list(map(float, sys.argv[3:])) or [84.9006885, 44.4245113])
    Path(sys.argv[2]).write_text(json.dumps(data, ensure_ascii=False, separators=(",", ":")), encoding="utf8")
    print({k: len(data[k]) for k in ("roads", "buildings", "spaces")})
