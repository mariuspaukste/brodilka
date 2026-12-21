#!/usr/bin/env python3
"""The Dragon of the Crag: the first picture in the Library of Velaquara.

    python3 tools/art/dragon.py            # writes web/library/art/dragon.png

Painted in code, the way the game's own art is: a dragon on a crag of black
rock at moonrise, roaring fire out over the sea. Its body is built of tubes
(a spine of circles that swell and taper), so every scale knows which way it
faces and takes two lights: the cold moon behind it, which rims its edges and
glows red through the skin of its wings, and its own fire, which lights it
warm from the front. Painted at three times the size and brought down to
art pixels, then put into the game's own 256 colours (src/tex.rs) with a
light ordered dither, so the picture hangs in the same world as the rest.
"""
import os
import re
import sys

import numpy as np
from PIL import Image

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.join(HERE, "..", "..")
OUT = os.path.join(ROOT, "web", "library", "art", "dragon.png")

W, H = 256, 160  # art pixels
S = 3  # painted at S times the size
SW, SH = W * S, H * S

rng = np.random.default_rng(1997)

yy, xx = np.mgrid[0:SH, 0:SW].astype(np.float32)
X = (xx + 0.5) / S  # coordinates in art pixels
Y = (yy + 0.5) / S


def hexc(h):
    return np.array([(h >> 16) & 255, (h >> 8) & 255, h & 255], np.float32) / 255.0


def mix(a, b, t):
    t = np.asarray(t, np.float32)
    if t.ndim:
        t = t[..., None]
    return a * (1 - t) + b * t


def smooth(e0, e1, x):
    t = np.clip((x - e0) / (e1 - e0), 0, 1)
    return t * t * (3 - 2 * t)


# ------------------------------------------------------------------ noise
def _vnoise(x, y, seed):
    xi, yi = np.floor(x).astype(np.int64), np.floor(y).astype(np.int64)
    xf, yf = x - xi, y - yi
    u, v = xf * xf * (3 - 2 * xf), yf * yf * (3 - 2 * yf)

    def h(i, j):
        n = (i * 374761393 + j * 668265263 + seed * 2246822519) & 0xFFFFFFFF
        n = ((n ^ (n >> 13)) * 1274126177) & 0xFFFFFFFF
        return ((n ^ (n >> 16)) & 0xFFFF).astype(np.float32) / 65535.0

    a, b = h(xi, yi), h(xi + 1, yi)
    c, d = h(xi, yi + 1), h(xi + 1, yi + 1)
    return (a * (1 - u) + b * u) * (1 - v) + (c * (1 - u) + d * u) * v


def fbm(x, y, oct=5, seed=0):
    s, amp, tot = 0.0, 0.5, 0.0
    for o in range(oct):
        s = s + amp * _vnoise(x, y, seed + o * 17)
        tot += amp
        x, y, amp = x * 2.03, y * 2.03, amp * 0.5
    return s / tot


# ------------------------------------------------------------------ shapes
def bezier(pts, n):
    """Points along a Catmull-Rom curve through pts."""
    pts = [np.array(p, np.float32) for p in pts]
    pts = [pts[0]] + pts + [pts[-1]]
    out = []
    segs = len(pts) - 3
    for k in range(segs):
        p0, p1, p2, p3 = pts[k : k + 4]
        for t in np.linspace(0, 1, n // segs, endpoint=False):
            t2, t3 = t * t, t * t * t
            out.append(
                0.5
                * (
                    2 * p1
                    + (-p0 + p2) * t
                    + (2 * p0 - 5 * p1 + 4 * p2 - p3) * t2
                    + (-p0 + 3 * p1 - 3 * p2 + p3) * t3
                )
            )
    out.append(pts[-2])
    return np.array(out)


class Tube:
    """A limb or body: circles along a curve, radius r(t). Per pixel inside:
    the outward normal (nx, ny, nz) and how far along it is (t)."""

    def __init__(self, pts, r0, r1, n=160, prof=None):
        c = bezier(pts, n)
        t = np.linspace(0, 1, len(c))
        r = r0 + (r1 - r0) * (t if prof is None else prof(t))
        x0, x1 = (c[:, 0] - r).min() - 1, (c[:, 0] + r).max() + 1
        y0, y1 = (c[:, 1] - r).min() - 1, (c[:, 1] + r).max() + 1
        best = np.full(X.shape, 1e9, np.float32)
        dx = np.zeros(X.shape, np.float32)
        dy = np.zeros(X.shape, np.float32)
        rr = np.ones(X.shape, np.float32)
        tt = np.zeros(X.shape, np.float32)
        box = (X > x0) & (X < x1) & (Y > y0) & (Y < y1)
        bx, by = X[box], Y[box]
        b_best = np.full(bx.shape, 1e9, np.float32)
        b_dx, b_dy = np.zeros_like(bx), np.zeros_like(bx)
        b_r, b_t = np.ones_like(bx), np.zeros_like(bx)
        for (cx, cy), ri, ti in zip(c, r, t):
            ex, ey = bx - cx, by - cy
            sd = np.sqrt(ex * ex + ey * ey) - ri
            m = sd < b_best
            b_best[m], b_dx[m], b_dy[m], b_r[m], b_t[m] = sd[m], ex[m], ey[m], ri, ti
        best[box], dx[box], dy[box], rr[box], tt[box] = b_best, b_dx, b_dy, b_r, b_t
        self.mask = best < 0
        self.nx = np.clip(dx / rr, -1, 1)
        self.ny = np.clip(dy / rr, -1, 1)
        self.nz = np.sqrt(np.clip(1 - self.nx**2 - self.ny**2, 0, 1))
        self.t = tt
        self.sd = best
        self.curve, self.r = c, r


def poly_mask(pts):
    from PIL import ImageDraw

    im = Image.new("L", (SW, SH), 0)
    ImageDraw.Draw(im).polygon([(x * S, y * S) for x, y in pts], fill=255)
    return np.asarray(im) > 127


# ------------------------------------------------------------------ the scene
img = np.zeros((SH, SW, 3), np.float32)

# the sky: night at the top, embers at the sea's edge
HORIZON = 118.0
sky_top, sky_mid, sky_low = hexc(0x07060E), hexc(0x24122A), hexc(0x7A2C1C)
k = np.clip(Y / HORIZON, 0, 1)
img[:] = mix(mix(sky_top, sky_mid, smooth(0.0, 0.62, k)), sky_low, smooth(0.55, 1.0, k))
# drifts of cloud, lit from below
cl = fbm(X / 38, Y / 9, 5, 3)
cloud = smooth(0.52, 0.72, cl) * smooth(20, 70, Y) * (1 - smooth(100, 118, Y))
img = mix(img, hexc(0x3A1622), cloud * 0.7)
img = img + hexc(0x5A2016)[None, None] * (smooth(0.6, 0.78, cl) * smooth(60, 112, Y) * 0.35)[..., None]
# stars, few, in the dark of the sky
st = rng.random((H, W))
stars = np.kron((st > 0.992).astype(np.float32), np.ones((S, S), np.float32))
stars *= 1 - smooth(20, 70, Y)
img = mix(img, hexc(0xE8E0D0), stars * 0.8)

# the moon, big and low, rising out of the cloud
MX, MY, MR = 176.0, 58.0, 38.0
md = np.sqrt((X - MX) ** 2 + (Y - MY) ** 2)
moon = md < MR
glow = np.exp(-np.maximum(md - MR, 0) / 22.0) * (~moon)
img = img + glow[..., None] * hexc(0x6A3424) * 0.55
mn = fbm(X / 9 + 3, Y / 9, 4, 11)
mface = mix(hexc(0xF2E2C0), hexc(0xC8A880), smooth(0.45, 0.7, mn))
mface = mix(mface, hexc(0xA88866), smooth(0.62, 0.75, fbm(X / 5, Y / 5, 3, 21)) * 0.7)
limb = smooth(MR * 0.55, MR, md)
mface = mix(mface, hexc(0xD89060), limb * 0.45)  # reddened toward its rim
img[moon] = mface[moon]
# a bar of cloud across its lower face
bar = smooth(0.5, 0.62, fbm(X / 30, Y / 3.2, 4, 5)) * smooth(68, 74, Y) * (1 - smooth(82, 88, Y))
img = mix(img, hexc(0x2A1220), bar * 0.85 * (X > 110))

# the far mountains, two ranges, paler with distance
for k, (base, amp, col, seed) in enumerate(
    [(104.0, 14.0, 0x3A1A22, 41), (112.0, 10.0, 0x22101A, 42)]
):
    xs = np.arange(SW, dtype=np.float32) / S
    hgt = base - amp * fbm(xs / 26 + k * 7, np.full_like(xs, 0.5 + k), 5, seed) * 1.6 + amp * 0.4
    img = mix(img, hexc(col), (Y > hgt[None, :]).astype(np.float32) * (Y < HORIZON + 2))
# a ruined tower on the far ridge
tw = (np.abs(X - 214) < 2.6) & (Y > 86) & (Y < 106)
tw |= (np.abs(X - 214) < 3.4) & (Y > 84) & (Y < 87.5) & ((np.floor(X) % 2) == 0)
tw &= ~((X > 212.5) & (X < 216) & (Y > 84) & (Y < 92) & (X + Y > 302))  # broken top
img[tw] = hexc(0x1A0C14)
img[tw & (np.abs(X - 214.5) < 0.6) & (Y > 94) & (Y < 96.5)] = hexc(0xE8A040)  # a lit window

# the sea, under the moon
sea = Y >= HORIZON
sk = np.clip((Y - HORIZON) / (H - HORIZON), 0, 1)
seacol = mix(hexc(0x2A1220), hexc(0x0A0810), sk)
img[sea] = seacol[sea]
wav = fbm(X / 14, Y * 1.4, 3, 9)
ripple = (np.sin(Y * 3.1 + wav * 9) > 0.55) & sea
trail = np.exp(-((X - MX) / (6 + (Y - HORIZON) * 0.9)) ** 2) * sea
img = mix(img, hexc(0xE8B880), (ripple * trail * 0.85).astype(np.float32))
img = mix(img, hexc(0x6A2A1C), ((~ripple) & sea) * trail * 0.35)
img = mix(img, hexc(0x3A1A24), (ripple * (1 - trail) * 0.4 * (1 - sk)).astype(np.float32))

# ------------------------------------------------------------------ the dragon
MOUTH = np.array([96.0, 49.0])
FIRE_END = np.array([6.0, 74.0])
# its fire lights it from in front
FL = np.array([72.0, 56.0])

SCALE_D, SCALE_M, SCALE_L = hexc(0x07090A), hexc(0x141C18), hexc(0x2A3626)
BELLY = hexc(0x4A3826)
FIRELIGHT = hexc(0xFF8A2A)
MOONLIGHT = hexc(0xF8D8A8)


def light(nx, ny, nz, px, py, rim_k=1.0, fire_k=1.0):
    """Light a surface: dark ambient, the fire's warm light from in front and
    the left (falling off with distance), the moon's cold rim from behind."""
    # the fire
    lx, ly, lz = FL[0] - px, FL[1] - py, 26.0
    ln = np.sqrt(lx * lx + ly * ly + lz * lz)
    fd = np.clip((nx * lx + ny * ly + nz * lz) / ln, 0, 1)
    fall = 1.0 / (1 + (ln / 40.0) ** 2)
    fire = fd * fall * fire_k
    # the moon behind, up and to the right: edges facing it catch it
    mx, my = MX - px, MY - py
    mn = np.sqrt(mx * mx + my * my) + 1e-3
    facing = np.clip((nx * mx + ny * my) / mn, 0, 1)
    rim = smooth(0.3, 0.9, facing) * smooth(0.6, 0.08, nz) * rim_k * 1.2
    return fire, rim


def paint_scales(tube, base_d, base_m, base_l, belly_side=None, scale=2.2, seed=0):
    nx, ny, nz = tube.nx, tube.ny, tube.nz
    fire, rim = light(nx, ny, nz, X, Y)
    # form: lit a little from above as well, so it reads as round
    form = np.clip(0.35 + 0.65 * (-ny * 0.5 + nz * 0.7), 0, 1)
    col = mix(base_d, base_m, form)
    col = mix(col, base_l, smooth(0.75, 1.0, form) * 0.6)
    # scales: a staggered grid along and around the tube
    L = len(tube.curve) * 0.5
    u = tube.t * L / scale
    v = np.arcsin(np.clip(nx * 0.0 + ny, -1, 1)) * 3.0
    row = np.floor(v)
    uu = u + row * 0.5
    fu, fv = uu - np.floor(uu), v - row
    edge = (fv > 0.78) | (fu < 0.12)
    col = col * np.where(edge, 0.62, 1.0)[..., None]
    if belly_side is not None:
        b = smooth(0.25, 0.55, belly_side(nx, ny))
        bands = ((tube.t * L / 2.6) % 1) < 0.22
        bc = mix(BELLY * 0.55, BELLY, form) * np.where(bands, 0.6, 1.0)[..., None]
        col = mix(col, bc, b)
    col = col + FIRELIGHT * (fire * 0.75)[..., None] * (0.35 + 2.5 * col.mean(-1, keepdims=True))
    col = mix(col, MOONLIGHT, np.clip(rim * 0.9, 0, 1))
    return col


def put(mask, col):
    global img
    img[mask] = col[mask]


# --- the far wing (behind everything, in shade) ---
FW_SH = (114.0, 80.0)
FW_EL = (98.0, 46.0)
FW_WR = (84.0, 18.0)
far_tips = [(44.0, 6.0), (26.0, 30.0), (40.0, 52.0), (70.0, 66.0)]
far_mem = [FW_SH, FW_EL, FW_WR]
prev = FW_WR
for tip in far_tips:
    far_mem.append(tip)
far_mem += [(96.0, 74.0), (108.0, 86.0)]
fwm = poly_mask(far_mem)
# scallops between the fingers: bite out arcs
for a, b in zip(far_tips[:-1], far_tips[1:]):
    cx, cy = (a[0] + b[0]) / 2, (a[1] + b[1]) / 2
    vx, vy = cx - FW_WR[0], cy - FW_WR[1]
    vl = np.hypot(vx, vy)
    rr = np.hypot(b[0] - a[0], b[1] - a[1]) * 0.42
    ox, oy = cx + vx / vl * rr * 0.55, cy + vy / vl * rr * 0.55
    fwm &= ~((X - ox) ** 2 + (Y - oy) ** 2 < rr * rr)
mem_col = mix(hexc(0x0E0508), hexc(0x240C10), fbm(X / 6, Y / 6, 3, 31))
# veins of shade along the fingers
put(fwm, mem_col)
far_bones = [Tube([FW_SH, FW_EL, FW_WR], 3.0, 2.0, 80)]
for tip in far_tips:
    far_bones.append(Tube([FW_WR, tip], 1.5, 0.5, 60))
for b in far_bones:
    c = paint_scales(b, SCALE_D * 0.7, SCALE_M * 0.6, SCALE_L * 0.5)
    put(b.mask, c)

# --- the tail, round the front of the crag later; first its root behind ---
tail = Tube(
    [(86.0, 104.0), (62.0, 110.0), (42.0, 124.0), (46.0, 142.0), (70.0, 150.0), (98.0, 146.0), (112.0, 138.0)],
    10.0,
    0.8,
    220,
    prof=lambda t: t**0.8,
)

# --- the crag ---
crag_pts = [
    (30.0, 160.0), (44.0, 140.0), (52.0, 128.0), (60.0, 122.0), (66.0, 116.0), (74.0, 114.0),
    (82.0, 116.0), (96.0, 117.0), (108.0, 114.0), (120.0, 115.0), (134.0, 112.0), (142.0, 116.0),
    (150.0, 124.0), (158.0, 134.0), (170.0, 146.0), (176.0, 160.0),
]
crag = poly_mask(crag_pts)
rn = fbm(X / 7, Y / 7, 5, 51)
# a height field of broken rock: ridged noise, stepped into ledges, its
# slopes lit by the fire on the left and the moon's edge on the right
hf = 1 - np.abs(fbm(X / 14, Y / 10, 5, 52) * 2 - 1)
hf = np.floor(hf * 7 + fbm(X / 4, Y / 4, 2, 54) * 0.8) / 7 + Y / 160 * 0.6
gy, gx = np.gradient(hf * S * 6)
gl = np.sqrt(gx * gx + gy * gy + 1)
nxr, nyr, nzr = -gx / gl, -gy / gl, 1 / gl
fire_r = np.clip(nxr * -0.75 + nyr * -0.45 + nzr * 0.5, 0, 1) * smooth(170, 70, X) * smooth(165, 112, Y)
moon_r = np.clip(nxr * 0.8 + nyr * -0.5, 0, 1) * smooth(120, 165, X)
rock = mix(hexc(0x0A0709), hexc(0x221A20), smooth(0.25, 0.85, rn) * 0.7 + nzr * 0.3)
rock = rock + FIRELIGHT[None, None] * (fire_r * 0.4)[..., None] * 0.6
rock = mix(rock, hexc(0xA0705A), np.clip(moon_r * 0.7, 0, 1))
# the rim of the crag's top, where it meets the sky, catches both lights
top = crag & ~np.roll(crag, 2 * S, axis=0)
rock = mix(rock, hexc(0x7A4A32), top * 0.6)
put(crag, rock)
# cracks
crk = (np.abs(fbm(X / 10, Y / 18, 4, 55) - 0.5) < 0.012) & crag
img[crk] = img[crk] * 0.45

# --- far legs, in shade ---
far_fore = Tube([(132.0, 96.0), (142.0, 106.0), (140.0, 114.0)], 4.2, 2.2, 60)
far_hind = Tube([(80.0, 104.0), (72.0, 110.0), (76.0, 116.0)], 5.0, 2.4, 60)
for b in (far_fore, far_hind):
    put(b.mask, paint_scales(b, SCALE_D * 0.6, SCALE_M * 0.55, SCALE_L * 0.5))

put(tail.mask, paint_scales(tail, SCALE_D, SCALE_M, SCALE_L, belly_side=lambda nx, ny: ny, scale=1.8, seed=3))

# --- the body ---
body = Tube([(80.0, 102.0), (96.0, 98.0), (112.0, 94.0), (128.0, 92.0)], 11.0, 13.0, 120, prof=lambda t: smooth(0, 1, t))
put(body.mask, paint_scales(body, SCALE_D, SCALE_M, SCALE_L, belly_side=lambda nx, ny: ny, scale=2.6))

# --- the near wing, over the moon ---
NW_SH = (122.0, 84.0)
NW_EL = (150.0, 60.0)
NW_WR = (170.0, 26.0)
near_tips = [(232.0, 8.0), (250.0, 42.0), (232.0, 76.0), (196.0, 92.0)]
near_mem = [(112.0, 88.0), NW_SH, NW_EL, NW_WR] + near_tips + [(150.0, 96.0), (126.0, 98.0)]
nwm = poly_mask(near_mem)
for a, b in zip(near_tips[:-1], near_tips[1:]):
    cx, cy = (a[0] + b[0]) / 2, (a[1] + b[1]) / 2
    vx, vy = cx - NW_WR[0], cy - NW_WR[1]
    vl = np.hypot(vx, vy)
    rr = np.hypot(b[0] - a[0], b[1] - a[1]) * 0.42
    ox, oy = cx + vx / vl * rr * 0.6, cy + vy / vl * rr * 0.6
    nwm &= ~((X - ox) ** 2 + (Y - oy) ** 2 < rr * rr)
# the last scallop, down to the body
nwm &= ~((X - 172) ** 2 + (Y - 104) ** 2 < 16**2)
# the skin is thin: where the moon is behind it, it glows blood red
behind = np.exp(-np.maximum(md - MR, 0) / 7.0)
mtex = fbm(X / 5, Y / 7, 4, 61)
skin = mix(hexc(0x100508), hexc(0x2A0C10), mtex * 0.8)
skin = mix(skin, hexc(0x8A2014), behind * (0.5 + 0.4 * mtex))
skin = mix(skin, hexc(0xD8502A), (moon & (md < MR * 0.85)) * (0.15 + 0.3 * mtex))
# folds: the membrane sags between the fingers, darker near them
for tip in near_tips + [NW_EL]:
    ax, ay = tip[0] - NW_WR[0], tip[1] - NW_WR[1]
    al = np.hypot(ax, ay)
    px_, py_ = X - NW_WR[0], Y - NW_WR[1]
    along = (px_ * ax + py_ * ay) / al
    perp = np.abs(px_ * ay - py_ * ax) / al
    near = np.exp(-perp / 2.2) * (along > 0) * (along < al)
    skin = skin * (1 - 0.35 * near)[..., None]
put(nwm, skin)
near_bones = [Tube([NW_SH, NW_EL, NW_WR], 4.2, 2.6, 100)]
for tip in near_tips:
    near_bones.append(Tube([NW_WR, tip], 1.9, 0.6, 90))
for b in near_bones:
    put(b.mask, paint_scales(b, SCALE_D, SCALE_M, SCALE_L, scale=1.6))
# the claw at the wrist
wc = Tube([NW_WR, (166.0, 18.0), (160.0, 16.0)], 1.6, 0.3, 30)
img[wc.mask] = hexc(0xD8C8A0)[None] * 0.8

# --- the neck ---
neck = Tube([(124.0, 92.0), (140.0, 76.0), (140.0, 58.0), (128.0, 44.0), (118.0, 40.0)], 9.5, 5.6, 160, prof=lambda t: t)
put(neck.mask, paint_scales(neck, SCALE_D, SCALE_M, SCALE_L, belly_side=lambda nx, ny: -nx * 0.8 + ny * 0.4, scale=1.7))

# --- the head: skull, open jaw, horns ---
jaw = Tube([(118.0, 46.0), (108.0, 52.0), (98.0, 55.0)], 3.4, 1.4, 60)
skull = Tube([(122.0, 40.0), (112.0, 41.0), (102.0, 44.0), (95.0, 46.5)], 6.2, 2.6, 80, prof=lambda t: t**0.8)
# the mouth's inside, glowing
mouth_in = poly_mask([(116.0, 43.0), (96.0, 47.5), (97.0, 53.0), (112.0, 49.0)])
img[mouth_in] = mix(hexc(0x7A1408), hexc(0xFFC040), smooth(112, 96, X))[mouth_in]
put(jaw.mask, paint_scales(jaw, SCALE_D, SCALE_M, SCALE_L, scale=1.2))
put(skull.mask, paint_scales(skull, SCALE_D, SCALE_M, SCALE_L, scale=1.3))
# teeth
for tx in (99.0, 102.0, 105.0, 108.0):
    img[(np.abs(X - tx) < 0.5) & (Y > 47.2) & (Y < 49.4 + (tx < 103))] = hexc(0xF0E4C8)
for tx in (100.5, 104.0, 107.5):
    img[(np.abs(X - tx) < 0.5) & (Y > 51.0 - (tx - 100) * 0.35) & (Y < 53.0 - (tx - 100) * 0.35)] = hexc(0xE0D0B0)
# horns, swept back, pale bone
for pts, r0 in (
    ([(120.0, 36.0), (130.0, 30.0), (142.0, 28.0), (150.0, 31.0)], 2.6),
    ([(116.0, 37.0), (122.0, 30.0), (132.0, 24.0), (140.0, 23.0)], 2.0),
    ([(124.0, 44.0), (132.0, 44.0), (138.0, 47.0)], 1.6),
):
    hb = Tube(pts, r0, 0.3, 80)
    fire, rim = light(hb.nx, hb.ny, hb.nz, X, Y)
    hc = mix(hexc(0x3A2E22), hexc(0xC8B890), np.clip(0.3 + 0.7 * (-hb.ny * 0.5 + hb.nz * 0.5), 0, 1))
    hc = hc * (0.8 + 0.2 * ((hb.t * 14) % 1 < 0.5))[..., None]
    hc = hc + FIRELIGHT * (fire * 0.8)[..., None]
    hc = mix(hc, MOONLIGHT, np.clip(rim, 0, 1))
    put(hb.mask, hc)
# the brow ridge and the eye, an ember
brow = Tube([(116.0, 37.6), (110.0, 38.8)], 1.6, 1.0, 20)
put(brow.mask, paint_scales(brow, SCALE_D, SCALE_M * 1.3, SCALE_L * 1.3, scale=1))
eye = ((X - 112.6) ** 2 / 4.0 + (Y - 40.3) ** 2 / 1.2) < 1
img[eye] = hexc(0xFFD040)
img[eye & (X > 113.4)] = hexc(0xFF7A1A)
# nostril
img[((X - 96.8) ** 2 + (Y - 44.6) ** 2) < 0.5] = hexc(0x080404)
# spines down the neck and back: a row of thorns on the top line
spine_curve = np.concatenate([neck.curve[::-1], body.curve[::-1], tail.curve[:120]])
spine_r = np.concatenate([neck.r[::-1], body.r[::-1], tail.r[:120]])
for k in range(4, len(spine_curve) - 4, 9):
    cx, cy = spine_curve[k]
    tx, ty = spine_curve[k + 1] - spine_curve[k - 1]
    tl = np.hypot(tx, ty) + 1e-6
    # outward: the side away from the belly (up and to the right of travel)
    ox, oy = ty / tl, -tx / tl
    if oy > 0:
        ox, oy = -ox, -oy
    r = spine_r[k]
    base = (cx + ox * r * 0.8, cy + oy * r * 0.8)
    h = 2.0 + r * 0.38
    tipp = (base[0] + ox * h - tx / tl * h * 0.7, base[1] + oy * h - ty / tl * h * 0.7)
    a = (base[0] + tx / tl * 1.6, base[1] + ty / tl * 1.6)
    b = (base[0] - tx / tl * 1.6, base[1] - ty / tl * 1.6)
    m = poly_mask([a, b, tipp])
    lit = behind > 0.4
    img[m] = np.where(lit[m][:, None], hexc(0x8A5A3A), hexc(0x1A1A14))

# --- the near legs, gripping the rock ---
fore = Tube([(124.0, 98.0), (132.0, 106.0), (126.0, 115.0)], 5.6, 2.6, 80)
hind = Tube([(90.0, 100.0), (102.0, 106.0), (96.0, 114.0), (98.0, 116.0)], 7.5, 2.6, 80)
for b in (hind, fore):
    put(b.mask, paint_scales(b, SCALE_D, SCALE_M, SCALE_L, scale=1.5))
for fx, fy in ((126.0, 115.0), (98.0, 116.0)):
    for k, ang in enumerate((-0.9, -0.2, 0.5)):
        cl_ = Tube([(fx, fy), (fx + np.cos(ang + 1.2) * 4.5 - 1.5, fy + 1.8), (fx + np.cos(ang + 1.2) * 6 - 1.5, fy + 3.2)], 1.0, 0.2, 20)
        img[cl_.mask] = hexc(0xC8B890)

# --- the fire ---
ax, ay = FIRE_END - MOUTH
al = np.hypot(ax, ay)
px_, py_ = X - MOUTH[0], Y - MOUTH[1]
s = np.clip((px_ * ax + py_ * ay) / (al * al), -0.1, 1.2)
lat = (px_ * ay - py_ * ax) / al
turb = fbm(X / 7 - Y / 20, Y / 7, 5, 71)
turb2 = fbm(X / 3, Y / 3, 3, 72)
width = 1.5 + 22 * np.clip(s, 0, 1) ** 0.85
lat2 = lat + (turb - 0.5) * 16 * np.clip(s, 0, 1)
core = np.clip(1 - np.abs(lat2) / width, 0, 1)
heat = core * (s > 0) * smooth(1.15, 0.55, s) * (0.6 + 0.8 * turb2)
heat = np.clip(heat * 1.4, 0, 1.4)
fire_col = np.zeros_like(img)
ramp = [
    (0.10, hexc(0x3A0806)),
    (0.30, hexc(0x9A1A08)),
    (0.55, hexc(0xE0501A)),
    (0.80, hexc(0xFFA02A)),
    (1.05, hexc(0xFFE070)),
    (1.30, hexc(0xFFFBE0)),
]
fire_col[:] = ramp[0][1]
for (a0, c0), (a1, c1) in zip(ramp[:-1], ramp[1:]):
    fire_col = mix(fire_col, np.broadcast_to(c1, fire_col.shape), smooth(a0, a1, heat))
alpha = smooth(0.05, 0.35, heat)
# smoke at its fringe
smoke = smooth(0.0, 0.1, heat) * (1 - alpha) * smooth(0.3, 1.0, s) * 0.7
img = mix(img, hexc(0x1A1012), smoke)
img = mix(img, fire_col, alpha)
# its glow on the air about it
fg = np.exp(-np.maximum(np.abs(lat) - width * 0.6, 0) / 10) * (s > 0) * smooth(1.2, 0.3, s)
img = img + hexc(0x7A2A0A) * (fg * 0.35)[..., None]
# sparks
sp = rng.random((H, W))
spk = np.kron((sp > 0.985).astype(np.float32), np.ones((S, S), np.float32)) * smooth(0.25, 0.9, s) * smooth(30, 6, np.abs(lat))
img = mix(img, hexc(0xFFC860), np.clip(spk, 0, 1))

# a few bats against the moon
for bx_, by_ in ((206.0, 40.0), (196.0, 52.0), (214.0, 60.0)):
    m = (np.abs(X - bx_) < 2.6) & (np.abs(Y - by_ - np.abs(X - bx_) * -0.45) < 0.55)
    img[m] = hexc(0x140A10)

# ------------------------------------------------------------------ to art pixels
img = np.clip(img, 0, 1)
low = img.reshape(H, S, W, S, 3).mean(axis=(1, 3))


def to_oklab(c):
    lin = np.where(c <= 0.04045, c / 12.92, ((c + 0.055) / 1.055) ** 2.4)
    M1 = np.array([[0.4122214708, 0.5363325363, 0.0514459929],
                   [0.2119034982, 0.6806995451, 0.1073969566],
                   [0.0883024619, 0.2817188376, 0.6299787005]])
    M2 = np.array([[0.2104542553, 0.7936177850, -0.0040720468],
                   [1.9779984951, -2.4285922050, 0.4505937099],
                   [0.0259040371, 0.7827717662, -0.8086757660]])
    lms = np.cbrt(lin @ M1.T)
    return lms @ M2.T


def game_palette():
    s = open(os.path.join(ROOT, "src", "tex.rs")).read()
    i = s.index("pub const PALETTE: [u32; 256] = [")
    j = s.index("];", i)
    vals = [int(v, 16) for v in re.findall(r"0x([0-9a-fA-F]{6})", s[i:j])]
    return np.array([hexc(v) for v in vals], np.float32)


pal = game_palette()
pal_lab = to_oklab(pal)
bayer = np.array([[0, 8, 2, 10], [12, 4, 14, 6], [3, 11, 1, 9], [15, 7, 13, 5]], np.float32) / 16 - 0.47
dith = np.tile(bayer, (H // 4, W // 4))[..., None] * 0.035
lab = to_oklab(np.clip(low + dith, 0, 1))
d = ((lab[:, :, None, :] - pal_lab[None, None]) ** 2).sum(-1)
out = (pal[d.argmin(-1)] * 255 + 0.5).astype(np.uint8)

os.makedirs(os.path.dirname(OUT), exist_ok=True)
Image.fromarray(out).save(OUT)
if len(sys.argv) > 1:
    Image.fromarray(out).resize((W * 4, H * 4), Image.NEAREST).save(sys.argv[1])
print("wrote", os.path.relpath(OUT, ROOT))
