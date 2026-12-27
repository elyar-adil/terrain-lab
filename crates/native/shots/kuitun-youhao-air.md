# Youhao south elevation

`kuitun-youhao-air.json` estimates the camera in frame 1800 of
`【奎屯】城市风景.mp4` (60 s at 30 fps, 1280 × 720). A least-squares fit
uses manually marked corners, a centred pinhole camera, square pixels,
and a weak preference for level roll and 40° vertical field of view.
The fitted vertical field of view is 37.24° and the eye is 55.16 m
above the local datum.

The controls use the 120 m × 68 m model centred at [353, −38] m, yaw
4.8°, 27 m occupied height and 12.6 m roof screen. Coordinates are pixels
from the upper left. The root mean square distance is 24.2 px on the
same ten points used for fitting. These nearly coplanar controls leave
uncertainty in camera distance, focal length and building dimensions.

| Landmark | Video | Projection |
| --- | --- | --- |
| West end of roof screen, top | 53, 52 | 41, 29 |
| West roof corner | 65, 159 | 64, 149 |
| West base | 96, 345 | 115, 373 |
| First vertical fin, top | 578, 205 | 597, 215 |
| First vertical fin, bottom | 581, 421 | 601, 438 |
| Base below first fin | 585, 477 | 606, 472 |
| Display upper left | 780, 291 | 748, 280 |
| Display upper right | 1003, 324 | 1010, 314 |
| Display lower left | 774, 401 | 742, 402 |
| Display lower right | 990, 445 | 989, 444 |

The visible parking rows between storefronts and street trees inform
the estimated forecourt depth. Stall and vehicle locations are procedural.
