"""Opt-in source-conditioned sectional vehicle body fitter.

No scan mesh faces, photos, or asset data are included. Positive transverse
half conditions a compact symmetric polar loft and separate end face patches;
the entire negative half is held out for diagnostic distances. This is not
an automatic eligibility/identity checker; use photo_evidence_gate.py and
independent source review. Output is a private experimental generated body
shell, not a traffic asset. Requires NumPy and SciPy.
"""
from pathlib import Path
import argparse,json,numpy as np
from scipy.interpolate import SmoothBivariateSpline, RectBivariateSpline, PchipInterpolator
from scipy.spatial import cKDTree
from scipy.optimize import least_squares
from scipy.ndimage import gaussian_filter
parser=argparse.ArgumentParser(description="Fit an independent procedural section surface to a normalized metric car body scan. No original face topology used.")
parser.add_argument("points",type=Path,help="N×3 .npy sampled points, metres, x longitudinal y upward z transverse; symmetric axis z=0")
parser.add_argument("output_dir",type=Path)
parser.add_argument("--arch-centres",nargs=2,type=float,required=True,help="Two source-observed longitudinal arch centre starting values, not guessed vehicle identity")
parser.add_argument("--center-height",type=float,default=None,help="Interior polar section origin above input min y (m)")
parser.add_argument("--station-controls",type=int,default=101)
parser.add_argument("--angle-controls",type=int,default=65)
parser.add_argument("--mesh-stations",type=int,default=401)
parser.add_argument("--mesh-angles",type=int,default=193)
parser.add_argument("--end-rows",type=int,default=101)
parser.add_argument("--end-columns",type=int,default=121)
parser.add_argument("--chart-mode",choices=("overlap","stitch"),default="overlap",help="keep overlapping reference charts, or experimental close-gap boundary stitch")
parser.add_argument("--feature-refine",action="store_true",help="add source-arch boundary stations to lower tessellation")
parser.add_argument("--join-gap",type=float,default=.040,help="maximum permitted local stitch gap in metres; unresolved larger gaps remain open")
args=parser.parse_args()
if not (21<=args.mesh_stations<=500 and 21<=args.mesh_angles<=300 and 15<=args.end_rows<=160 and 15<=args.end_columns<=160):
 raise SystemExit("mesh tessellation sizes outside bounded limits")
if not (0.0<=args.join_gap<=.075):raise SystemExit("join gap outside bounded limit")
P=args.output_dir
P.mkdir(parents=True,exist_ok=True)
p=np.load(args.points,allow_pickle=False).astype(np.float64)
if p.ndim!=2 or p.shape[1]!=3 or len(p)<1000 or not np.isfinite(p).all():
 raise SystemExit("expected finite N×3 metric scan points")
xmin,xmax=float(np.min(p[:,0])),float(np.max(p[:,0]))
height=float(np.ptp(p[:,1]));width=float(np.ptp(p[:,2]));length=xmax-xmin
if not(1.5<length<8 and .5<height<3 and 1<width<3 and abs(p[:,1].min())<.02 and abs((p[:,2].min()+p[:,2].max())/2)<.05):
 raise SystemExit("normalize scan axes/units and vertical origin first")
train=p[p[:,2]>.002];heldout=p[p[:,2]<-.002]
if min(len(train),len(heldout))<500:raise SystemExit("need both side measurements for independent check")
yr=args.center_height if args.center_height is not None else height*.335
# Low side sill and measured arch circle using only positive side.
xobs=np.arange(xmin+.20,xmax-.19,.025); low=[]
for x in xobs:
 q=train[(abs(train[:,0]-x)<.015)&(train[:,2]>width*.375),1]
 low.append(float(np.quantile(q,.01)) if len(q)>20 else np.nan)
low=np.array(low)
arches=[]
for cx in args.arch_centres:
 sel=(abs(xobs-cx)<.43)&(low>.2)&np.isfinite(low)
 x=xobs[sel];y=low[sel]
 def err(q):
  a,b,r=q;return np.sqrt((x-a)**2+(y-b)**2)-r
 q=least_squares(err,[cx,.105,.37],bounds=([cx-.15,-.2,.25],[cx+.15,.3,.55]),loss='soft_l1',f_scale=.012).x
 arches.append(q.tolist())
print('source arches centre_x,centre_y,r',arches)
# 63 longitudinal control stations and 37 polar radial controls.
# Each radius is a robust percentile of local reference evidence; this is
# independent analytic parameter table, not triangulated source mesh.
NX=args.station_controls;NT=args.angle_controls
if not (15<=NX<=150 and 17<=NT<=100):raise SystemExit("control counts outside bounded range")
xs=np.linspace(xmin+.008,xmax-.008,NX);ts=np.linspace(-np.pi/2,np.pi/2,NT)
theta=np.arctan2(train[:,1]-yr,train[:,2]);rad=np.hypot(train[:,1]-yr,train[:,2])
radius=np.full((NX,NT),np.nan);support=np.zeros((NX,NT),int)
for i,x in enumerate(xs):
 ix=np.abs(train[:,0]-x)<(xs[1]-xs[0])*.60
 for j,t in enumerate(ts):
  mask=ix&(abs(theta-t)<(ts[1]-ts[0])*.62)
  v=rad[mask];support[i,j]=len(v)
  if len(v)>=10:radius[i,j]=np.quantile(v,.65)
# At missing arch sectors, use neighboring parameter controls but no faces
# below evidence-supported lower side contour. Top branch roof end can need
# extra interpolation; keep unresolved unsupported sections tracked.
valid=np.isfinite(radius)
# Nearest measured control in index space for unsupported placeholders;
# only used in generated surface if supported by adjacent measured sections.
xy=np.argwhere(valid); vals=radius[valid]
near=cKDTree(xy).query(np.argwhere(~valid))[1];radius[~valid]=vals[near]
radius=gaussian_filter(radius,sigma=(.48,.43),mode='nearest')
spl=RectBivariateSpline(xs,ts,radius,kx=3,ky=3,s=0)
# Physical section interpolation at independent output tessellation.
gx=np.linspace(xs[0],xs[-1],args.mesh_stations);gt=np.linspace(ts[0],ts[-1],args.mesh_angles)
if args.feature_refine:
 extra=[a+r*t for a,b,r in arches for t in np.linspace(-1,1,15)]
 gx=np.unique(np.clip(np.r_[gx,extra],xs[0],xs[-1]))
rr=spl(gx,gt)
y=yr+rr*np.sin(gt[None,:]);z=rr*np.cos(gt[None,:]);x=np.broadcast_to(gx[:,None],rr.shape)
v=np.stack((x,y,z),axis=-1)
# Measured shell excludes wheel wells' open bottom. Cut the circles from
# external lower surfaces only, and never construct guessed underside.
sill=np.interp(gx,xobs[np.isfinite(low)],low[np.isfinite(low)])
# low angular limits from neighboring control support, not extrapolation
avail=RectBivariateSpline(xs,ts,(support>=10).astype(float),kx=1,ky=1,s=0)(gx,gt)
allowed=(avail>.15)&(v[:,:,1]>=.015)
for a,b,r in arches:
 cut=((v[:,:,0]-a)**2+(v[:,:,1]-b)**2<r*r)&(v[:,:,1]<b+r)&(v[:,:,2]>.48)
 allowed&=~cut
# Avoid unobserved underbody: keep lower centre region only where actual support.
allowed&=~((v[:,:,2]<.32)&(v[:,:,1]<.17))
# Construct both sides from analytic loft; retain source station order.
verts=np.concatenate([v.reshape(-1,3),v.reshape(-1,3)*[1,1,-1]])
faces=[]
for i in range(len(gx)-1):
 for j in range(len(gt)-1):
  a=i*len(gt)+j;b=a+len(gt);c=b+1;d=a+1
  if allowed[i,j] and allowed[i+1,j] and allowed[i+1,j+1]:faces.append((a,c,b))
  if allowed[i,j] and allowed[i+1,j+1] and allowed[i,j+1]:faces.append((a,d,c))
n=v.shape[0]*v.shape[1]
faces=np.array(faces,dtype=np.int32);faces=np.concatenate([faces,faces[:,::-1]+n])
# Orient normals outward by checking positive side centre radial.
def norms(v,f):
 n=np.cross(v[f[:,1]]-v[f[:,0]],v[f[:,2]]-v[f[:,0]])
 vv=np.zeros_like(v)
 for k in range(3):np.add.at(vv,f[:,k],n)
 vv/=np.maximum(np.linalg.norm(vv,axis=1,keepdims=True),1e-8)
 return vv
nrm=norms(verts,faces)
q=(verts[:,1]-yr)*nrm[:,1]+verts[:,2]*nrm[:,2]
if np.nanmedian(q[q!=0])<0:
 faces=faces[:,::-1]
# The side loft has x=station, which cannot describe wraparound end faces.
# Fit separately as axial displacement x(y,z) from positive-half source
# measurements, preserving actual complex nose/tail silhouette coverage.
cap_reports=[]
for sign in (1,-1):
 end_x=xmax if sign==1 else -xmin
 endtrain=train[sign*train[:,0]>end_x-length*.086]
 cz=np.linspace(0,width*.48,57);cy=np.linspace(.015,height*.622,60)
 grid=np.full((len(cy),len(cz)),np.nan);cnt=np.zeros_like(grid,dtype=int)
 for i,yv in enumerate(cy):
  ysel=np.abs(endtrain[:,1]-yv)<.0125
  for j,zv in enumerate(cz):
   sel=ysel&(np.abs(endtrain[:,2]-zv)<.014)
   v0=endtrain[sel,0];cnt[i,j]=len(v0)
   if len(v0)>=5:grid[i,j]=sign*np.quantile(sign*v0,.83)
 measured=np.isfinite(grid)
 xy=np.argwhere(measured);vals0=grid[measured]
 grid[~measured]=vals0[cKDTree(xy).query(np.argwhere(~measured))[1]]
 grid=gaussian_filter(grid,sigma=.40,mode='nearest')
 py=np.linspace(cy[0],cy[-1],args.end_rows);pz=np.linspace(cz[0],cz[-1],args.end_columns)
 xx=RectBivariateSpline(cy,cz,grid,kx=3,ky=3,s=0)(py,pz)
 yy,zz=np.meshgrid(py,pz,indexing='ij')
 cp=np.stack((xx,yy,zz),axis=-1)
 supportc=RectBivariateSpline(cy,cz,measured.astype(float),kx=1,ky=1,s=0)(py,pz)>.22
 # only close the source-supported face proper, don't overlay upstream hood
 supportc&=(sign*xx>end_x-length*.07)
 cfaces=[]
 for i in range(len(py)-1):
  for j in range(len(pz)-1):
   a=i*len(pz)+j;b=a+len(pz);c=b+1;d=a+1
   if supportc[i,j] and supportc[i+1,j] and supportc[i+1,j+1]:cfaces.append((a,b,c))
   if supportc[i,j] and supportc[i+1,j+1] and supportc[i,j+1]:cfaces.append((a,c,d))
 cf=np.array(cfaces,dtype=np.int32)
 if sign<0:cf=cf[:,::-1]
 # Replace overlapping polar faces with the measured axial patch instead of
 # stacking two independently fitted surfaces at the nose and tail.
 centers=verts[faces].mean(axis=1)
 inside=(sign*centers[:,0]>end_x-length*.105)&(centers[:,1]>=py[0])&(centers[:,1]<=py[-1])&(np.abs(centers[:,2])<=pz[-1])
 at=np.flatnonzero(inside);drop=np.zeros(len(faces),dtype=bool)
 if len(at):
  uv=centers[at][:,[1,2]].copy();uv[:,1]=np.abs(uv[:,1])
  covered=RectBivariateSpline(py,pz,supportc.astype(float),kx=1,ky=1,s=0).ev(uv[:,0],uv[:,1])>.65
  axial=RectBivariateSpline(py,pz,xx,kx=1,ky=1,s=0).ev(uv[:,0],uv[:,1])
  drop[at]=covered&(np.abs(centers[at,0]-axial)<length*.030)
 if args.chart_mode=="overlap":drop[:]=False
 removed=int(drop.sum());faces=faces[~drop]
 cv=cp.reshape(-1,3);cn=len(cv);off=len(verts)
 # Stitch only close boundary edges between the two independently fitted,
 # evidence-covered generated charts. No large missing region is filled.
 def boundary_edges(fs):
  ed=np.sort(np.concatenate([fs[:,[0,1]],fs[:,[1,2]],fs[:,[2,0]]]),axis=1)
  uniq,counts=np.unique(ed,axis=0,return_counts=True)
  return uniq[counts==1]
 edges=boundary_edges(faces)
 capedge=boundary_edges(cf);capverts=np.unique(capedge)
 bridges=[]
 for side in ((1,-1) if args.chart_mode=="stitch" else ()):
  local=cv*[1,1,side];base=off+(cn if side<0 else 0)
  # Existing boundary endpoints close to the cap's measured seam.
  v0=verts[edges[:,0]];v1=verts[edges[:,1]]
  es=edges[(sign*v0[:,0]>end_x-length*.12)&(sign*v1[:,0]>end_x-length*.12)&(side*v0[:,2]>.002)&(side*v1[:,2]>.002)]
  if not len(es):continue
  dist,near=cKDTree(local[capverts]).query(verts[es])
  match=capverts[near]
  for (a,b),(c,d),ds in zip(es,match,dist):
   if np.max(ds)>args.join_gap:continue
   dp=local[d]-local[c]
   if np.linalg.norm(dp)>args.join_gap*2.0:continue
   if c!=d:bridges.append((int(a),int(base+d),int(base+c)))
   bridges.append((int(a),int(b),int(base+d)))
 verts=np.concatenate([verts,cv,cv*[1,1,-1]])
 if bridges:
  bf=np.array(bridges,dtype=np.int32)
  # Orient transition faces to the corresponding end normal.
  q=np.cross(verts[bf[:,1]]-verts[bf[:,0]],verts[bf[:,2]]-verts[bf[:,0]])
  bad=q[:,0]*sign<0;bf[bad]=bf[bad][:,::-1]
  faces=np.concatenate([faces,cf+off,cf[:,::-1]+off+cn,bf])
 else:faces=np.concatenate([faces,cf+off,cf[:,::-1]+off+cn])
 cap_reports.append({'end':sign,'measured_controls':int(measured.sum()),'total_controls':int(measured.size),'new_triangles':int(len(cf)*2),'removed_overlapping_polar_triangles':removed,'local_stitch_triangles':len(bridges)})
nrm=norms(verts,faces)
used=np.unique(faces); remap=np.full(len(verts),-1,np.int32);remap[used]=np.arange(len(used));vv=verts[used];nn=nrm[used];ff=remap[faces]
# train/holdout distance to independently generated vertex sample. Holdout
# excludes exactly no mirror/rail/edge: all negative-side source points count.
kt=cKDTree(vv)
metrics={}
for name,q in [('train_positive_side',train),('holdout_negative_side',heldout)]:
 dist=kt.query(q[::3])[0]
 metrics[name]={'distance_metric':'nearest_generated_vertex_upper_bound','sampled_count':len(dist),'median_mm':float(np.median(dist)*1000),'p95_mm':float(np.quantile(dist,.95)*1000),'max_mm':float(np.max(dist)*1000)}
# Reverse coverage on holdout side avoids declaring source fit when excessive
# unobserved surface is generated.
qr=vv[vv[:,2]<-.002];dist=cKDTree(heldout).query(qr)[0]
metrics['generated_to_holdout']={'distance_metric':'nearest_source_sample_upper_bound','count':len(dist),'median_mm':float(np.median(dist)*1000),'p95_mm':float(np.quantile(dist,.95)*1000),'max_mm':float(np.max(dist)*1000)}
print('source/generation',len(p),len(vv),len(ff),metrics,'supported controls',int(valid.sum()),'of',valid.size)
# Actual private harness contract; one neutral paint surface only, no copied mesh.
mesh={'variants':1,'tints':[{'body':[.55,.60,.68]}],'meshes':{'car/body':{'p':np.round(vv,6).ravel().tolist(),'n':np.round(nn,5).ravel().tolist(),'i':ff.ravel().tolist()}}}
(P/'generated-section-loft.json').write_text(json.dumps(mesh,separators=(',',':')))
(P/'section-fit.json').write_text(json.dumps({'axis':'x longitudinal, y vertical relative scan floor, z transverse; no wheel/ground reference','training':'positive transverse half, no source face topology','heldout':'all negative half, reflected geometry prediction','controls':{'x':xs.tolist(),'theta':ts.tolist(),'radii':radius.tolist(),'measured_support':support.tolist()},'arch_circles':arches,'end_face_patches':cap_reports,'metrics':metrics,'nverts':len(vv),'nfaces':len(ff),'tessellation':{'stations':args.mesh_stations,'angles':args.mesh_angles,'end_rows':args.end_rows,'end_columns':args.end_columns,'chart_mode':args.chart_mode,'feature_refine':args.feature_refine,'actual_stations':len(gx)},'status':'not accepted; source mirrors/rail/recess/underbody may be unresolved'},indent=2))
