"""Neutral numerical regression: no third-party reference data."""
import json, os, shutil, struct, subprocess, sys, tempfile, unittest
from pathlib import Path
import numpy as np

SCRIPT=Path(__file__).with_name("fit_reference_vehicle.py")
class BodyFitTests(unittest.TestCase):
    def test_generated_mesh_and_independent_holdout(self):
        x,t=np.meshgrid(np.linspace(-2.2,2.2,181),np.linspace(-np.pi,np.pi,361),indexing='ij')
        # Smooth authored analytic shell. Distinct ends and open wheel arches.
        taper=1-.15*(np.abs(x)/2.2)**8
        y=.55+.55*taper*np.sin(t);z=.90*taper*np.cos(t)
        a=np.stack((x,y,z),axis=-1).reshape(-1,3)
        a[:,1]-=a[:,1].min()
        for cx in (-1.15,1.15):
            cut=((a[:,0]-cx)**2+(a[:,1]-.09)**2<.40**2)&(np.abs(a[:,2])>.48)
            a=a[~cut]
        with tempfile.TemporaryDirectory() as tmp:
            p=Path(tmp);np.save(p/'neutral.npy',a)
            run=subprocess.run([sys.executable,str(SCRIPT),str(p/'neutral.npy'),str(p/'out'),
                '--arch-centres','-1.15','1.15','--center-height','.55',
                '--station-controls','31','--angle-controls','25'],capture_output=True,text=True,
                env={**os.environ,'OPENBLAS_NUM_THREADS':'1','OMP_NUM_THREADS':'1'},timeout=100)
            self.assertEqual(run.returncode,0,run.stderr)
            d=json.loads((p/'out'/'section-fit.json').read_text());mesh=json.loads((p/'out'/'generated-section-loft.json').read_text())['meshes']['car/body']
            v=np.asarray(mesh['p']).reshape(-1,3);n=np.asarray(mesh['n']).reshape(-1,3);f=np.asarray(mesh['i']).reshape(-1,3)
            self.assertGreater(len(v),1000)
            self.assertTrue(np.isfinite(v).all() and np.isfinite(n).all())
            self.assertGreaterEqual(f.min(),0);self.assertLess(f.max(),len(v))
            self.assertEqual(d['nfaces'],len(f));self.assertEqual(d['nverts'],len(v))
            self.assertEqual(len(d['arch_circles']),2)
            self.assertAlmostEqual(d['arch_circles'][0][0],-1.15,delta=.12)
            self.assertAlmostEqual(d['arch_circles'][1][0],1.15,delta=.12)
            self.assertGreater(d['metrics']['holdout_negative_side']['sampled_count'],1000)
            self.assertLess(d['metrics']['holdout_negative_side']['median_mm'],30)
            self.assertIn('not accepted',d['status'])
            self.assertTrue((v[:,2]<-.2).any() and (v[:,2]>.2).any())
            # Different tesselation and novel positions, no input faces existed.
            self.assertNotEqual(len(v),len(a))
            # Same measured coefficients, genuinely lower output tessellation.
            lod=subprocess.run([sys.executable,str(SCRIPT),str(p/'neutral.npy'),str(p/'lod'),
                '--arch-centres','-1.15','1.15','--center-height','.55',
                '--station-controls','31','--angle-controls','25','--mesh-stations','81','--mesh-angles','41',
                '--end-rows','25','--end-columns','29','--chart-mode','overlap','--feature-refine'],
                capture_output=True,text=True,env={**os.environ,'OPENBLAS_NUM_THREADS':'1','OMP_NUM_THREADS':'1'},timeout=100)
            self.assertEqual(lod.returncode,0,lod.stderr)
            low=json.loads((p/'lod'/'section-fit.json').read_text())
            self.assertEqual(d['controls'],low['controls'])
            self.assertLess(low['nfaces'],d['nfaces']*.20)
            self.assertGreater(low['nfaces'],100)
            self.assertGreater(low['tessellation']['actual_stations'],81)
    @unittest.skipUnless(shutil.which("c++"),"requires C++ compiler")
    def test_exact_triangle_distance_interior_not_nearest_vertex(self):
        with tempfile.TemporaryDirectory() as tmp:
            p=Path(tmp);v=np.array([[0,0,0],[1,0,0],[0,1,0]],dtype='<f4')
            with open(p/'triangle.bin','wb')as f:
                f.write(struct.pack('<II',3,1));f.write(v.tobytes());f.write(np.array([0,1,2],dtype='<u4').tobytes())
            np.array([[.3,.3,0],[.3,.3,.01],[.3,.3,.02]],dtype='<f4').tofile(p/'q.bin')
            subprocess.run(['c++','-O2',str(SCRIPT.with_name('reference_triangle_distance.cpp')),'-o',str(p/'metric')],check=True,timeout=30)
            r=subprocess.run([str(p/'metric'),str(p/'triangle.bin'),str(p/'q.bin')],capture_output=True,text=True,check=True)
            self.assertIn('median 10',r.stdout)
            self.assertIn('max 20',r.stdout)

    def test_reject_unscaled_input(self):
        with tempfile.TemporaryDirectory() as tmp:
            p=Path(tmp);np.save(p/'bad.npy',np.zeros((2000,3)))
            run=subprocess.run([sys.executable,str(SCRIPT),str(p/'bad.npy'),str(p/'out'),'--arch-centres','-1','1'],capture_output=True,text=True,timeout=20)
            self.assertNotEqual(run.returncode,0)
            self.assertIn('normalize',run.stderr)
if __name__=='__main__': unittest.main()
