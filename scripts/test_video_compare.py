import math
import unittest

import numpy as np
from video_compare import aggregate, landmarks, metrics, motion, projection


class VideoComparison(unittest.TestCase):
    def setUp(self):
        self.a = np.zeros((72,128,3),np.uint8)
        self.b = self.a + 10

    def test_known_constant_shift_and_identical_images(self):
        exact = metrics(self.a,self.a)
        self.assertEqual(exact["rgbPSNRdB"],"infinite")
        self.assertEqual(exact["lumaSSIM"],1.0)
        changed = metrics(self.a,self.b)
        self.assertAlmostEqual(changed["rgbPSNRdB"],20*math.log10(25.5))
        self.assertAlmostEqual(changed["lumaSSIM"],2.55**2/(100+2.55**2))
        avg = aggregate([exact,changed])
        self.assertAlmostEqual(avg["lumaPSNRdB"],10*math.log10(255**2/50))

    def test_masked_area_and_bad_sizes(self):
        keep = np.ones(self.a.shape[:2],bool)
        keep[:36] = False
        self.b[36:] = 0
        self.assertEqual(metrics(self.a,self.b,keep)["rgbPSNRdB"],"infinite")
        self.assertAlmostEqual(metrics(self.a,self.b)["rgbMSE"],50.)
        self.assertRaises(ValueError,metrics,self.a,self.b[1:])
        self.assertRaises(ValueError,metrics,self.a,self.b,keep & False)

    def test_camera_convention_and_reprojection(self):
        view = {"eye":[0,1.5,0],"target":[0,1.5,5],"width":128,"height":72,"fov":90.}
        np.testing.assert_allclose(projection(view,[-1,0,3]), [76,54])
        marks = [{"pixel":[66,36],"xyz":[0,1.5,5],"fit":True},
                 {"pixel":[73,58],"xyz":[-1,0,3]}]
        scores = landmarks(view,marks)
        self.assertEqual(scores["fit"]["rmsPx"],2.)
        self.assertEqual(scores["holdout"]["rmsPx"],5.)
        self.assertRaises(ValueError,projection,view,[0,0,-1])

    def test_pairwise_motion(self):
        x = np.random.default_rng(42).integers(0,255,self.a.shape,dtype=np.uint8)
        y = np.roll(x,1,axis=1)
        keep = np.ones(x.shape[:2],bool)
        same = motion((x,x),(y,y),keep)
        self.assertEqual(same["meanFlowDifferencePx"],0.)
        self.assertGreater(motion((x,x),(y,x),keep)["meanFlowDifferencePx"],0.5)


if __name__ == "__main__":
    unittest.main()
