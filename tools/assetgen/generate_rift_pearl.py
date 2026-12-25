"""Draws the icon of the rift pearl, assets/graphics/base_textures/items/RiftPearl.png: a deep teal
pearl 11 pixels wide with a pale glint and a dark rift across. Pixel Perfection has no such item
(its ender pearl is another design), so it is drawn here.

Usage:
  python3 tools/assetgen/generate_rift_pearl.py
"""

import math
from pathlib import Path

from generate_village_textures import write

W=H=16
def color(x,y):
    cx,cy=7.5,7.5
    d=math.hypot(x-cx,y-cy)
    if d>5.6: return (0,0,0,0)
    if d>4.7: return (12,52,56,255)          # rim
    # a dark rift across, slanted
    if abs((x-cx)-(y-cy)*0.35)<0.7 and abs(y-cy)<3.2: return (20,30,60,255)
    hx,hy=5.5,5.5
    if math.hypot(x-hx,y-hy)<1.2: return (200,250,240,255)  # highlight
    t=d/4.7
    a=(70,200,180); b=(24,110,110)
    return tuple(int(a[i]*(1-t)+b[i]*t) for i in range(3))+(255,)
OUT = Path(__file__).resolve().parents[2] / 'assets/graphics/base_textures/items/RiftPearl.png'
write(OUT, [[color(x, y) for x in range(W)] for y in range(H)])
