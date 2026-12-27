#!/usr/bin/env python3
"""The first picture of all: the logo, the scene behind the loading bar, and
the icon. Nothing but this file and numbers: no pictures go in.

    python3 tools/title/paint.py          # writes web/title/*.png

They are pictures and not wasm because they are looked at while the wasm is
still on its way. (Python with numpy and Pillow.)"""
import os
import numpy as np
from PIL import Image

OUT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "../../web/title")
BAYER = np.array([[0, 8, 2, 10], [12, 4, 14, 6], [3, 11, 1, 9], [15, 7, 13, 5]]) / 16.0


def rgb(h):
    return np.array([h >> 16, h >> 8 & 255, h & 255], float)


def ramp(*hs):
    return np.array([rgb(h) for h in hs])


SKY = ramp(0x090B1A, 0x0E1126, 0x151833, 0x1F2042, 0x2F2950, 0x47345E, 0x674066, 0x8C4F66, 0xB26560, 0xD0855E, 0xE8AC6C)
MOON = ramp(0xC89A78, 0xDCB890, 0xEED4AC, 0xF9EAC8, 0xFFF8E4)
FAR = ramp(0x2C2648, 0x3A2F55, 0x4F3C60, 0x6C4C68, 0x92646C)
MID = ramp(0x171631, 0x201D3C, 0x2C2748, 0x423655, 0x65495F)
STONE = ramp(0x0E0E1C, 0x181729, 0x252237, 0x393147, 0x574657, 0x86665F, 0xC09070)
LAKE = ramp(0x10132A, 0x191B38, 0x282748, 0x44365A, 0x6E4A66, 0xA8685F, 0xE0A46C, 0xFCDCA4)
GRASS = ramp(0x07090E, 0x0C1016, 0x12191C, 0x1A2624, 0x27372B, 0x3E4C33, 0x66663E)
ROAD = ramp(0x1A1518, 0x2B2224, 0x403130, 0x5C4740, 0x84675A)
PINE = ramp(0x05070C, 0x090D14, 0x0F171C, 0x182626, 0x2C3C34)
GATE = ramp(0x0B1C48, 0x123A80, 0x1C68B8, 0x3CA0E0, 0x88D4F8, 0xE4FAFF)
GOLD = ramp(0x2A1408, 0x542C10, 0x84501C, 0xB47C2C, 0xDCAC48, 0xF6D880, 0xFFF6CC)


def hash2(x, y, s=0):
    v = np.sin(np.asarray(x) * 127.1 + np.asarray(y) * 311.7 + s * 74.7) * 43758.5453
    return v - np.floor(v)


def noise(x, y, s=0):
    x, y = np.asarray(x, float), np.asarray(y, float)
    i, j = np.floor(x), np.floor(y)
    u, v = x - i, y - j
    u, v = u * u * (3 - 2 * u), v * v * (3 - 2 * v)
    a = hash2(i, j, s) * (1 - u) + hash2(i + 1, j, s) * u
    b = hash2(i, j + 1, s) * (1 - u) + hash2(i + 1, j + 1, s) * u
    return a * (1 - v) + b * v


def fbm(x, y, s=0, o=4):
    v, a, t = 0, 0.5, 0
    for k in range(o):
        v, t = v + a * noise(x, y, s + k), t + a
        x, y, a = np.asarray(x) * 2.03, np.asarray(y) * 2.03, a / 2
    return v / t


class Pic:
    def __init__(self, w, h):
        self.w, self.h = w, h
        self.px = np.zeros((h, w, 3))
        self.y, self.x = np.mgrid[0:h, 0:w].astype(float)
        self.b = np.tile(BAYER, (h // 4 + 1, w // 4 + 1))[:h, :w]

    def lay(self, mask, r, v, dither=1.0):
        """Where `mask` is: the colour of `r` at `v` (0 to 1), dithered."""
        q = np.clip(v, 0, 1) * (len(r) - 1) + (self.b - 0.5) * dither + 0.5
        self.px[mask] = r[np.clip(np.floor(q), 0, len(r) - 1).astype(int)][mask]

    def dot(self, x, y, h):
        x, y = int(x), int(y)
        if 0 <= x < self.w and 0 <= y < self.h:
            self.px[y, x] = rgb(h)

    def sprite(self, x, y, rows, pal):
        for j, r in enumerate(rows):
            for i, ch in enumerate(r):
                if ch in pal:
                    self.dot(x + i, y + j, pal[ch])

    def save(self, name, colours=255):
        im = Image.fromarray(np.clip(self.px, 0, 255).astype("uint8"))
        im = im.quantize(colours, method=Image.Quantize.MEDIANCUT, dither=Image.Dither.NONE)
        im.save(os.path.join(OUT, name), optimize=True)


# ------------------------------------------------------------------ the scene
WANDERER = [
    "......kkkk......",
    ".....kHHhhk.....",
    "....kHHhhhhk....",
    "....kHhhhhhk....",
    "....kHhhhhhk.s..",
    ".....khhhhk..s..",
    "....kCcccccks...",
    "...kCCcccccdkk..",
    "..kCCccccccddks.",
    "..kCcccccccddfs.",
    "..kCcccbcccddks.",
    ".kCCccbbbccddk..",
    ".kCcccbBbccddk..",
    ".kCccccbcccddk..",
    ".kCcccccccdddk..",
    ".fkCccccccdddk..",
    ".gkCccccccdddk..",
    "gGgkccccccddk...",
    "GWGkCcccccddk...",
    "GWGkCcccccddk...",
    "gGg.kccccddk....",
    ".g..kcccdddk....",
    "....kccddddk....",
    ".....klk.llk....",
    ".....klk.llk....",
    "....klllkllk....",
    "....kkk.kkkk....",
]
W_PAL = {
    "k": 0x07070C, "H": 0x8A5A4A, "h": 0x3A2530, "C": 0xA8604C, "c": 0x5C2C34, "d": 0x331A28,
    "b": 0x4A3426, "B": 0x9C7440, "s": 0x9C7C58, "f": 0xD09C74, "l": 0x241A20,
    "g": 0x9C6420, "G": 0xF0B040, "W": 0xFFF8D0,
}
DOG = [
    "..........kk..",
    "k........kDDk.",
    "kk.......kDddk",
    ".kk.kkkkkkddkk",
    "..kkDDDddddk..",
    "..kDddddddk...",
    "..kdddddddk...",
    "..kdkk.kkdk...",
    "..kdk...kdk...",
    "..kk....kk....",
]
D_PAL = {"k": 0x07070C, "D": 0x8C6450, "d": 0x40302E}


def scene(w, h, moon, hor, gate, man, castle, scale):
    p = Pic(w, h)
    x, y = p.x, p.y
    mx, my, mr = moon
    # --- sky: night above, the last of the day along the hills
    far = np.hypot(x - mx, (y - my) * 1.05)
    v = (y / hor) ** 1.7 * 0.86 + np.exp(-far / (mr * 1.9)) * 0.34
    cl = fbm(x / 46, y / 11, 3)
    band = np.clip((cl - 0.52) * 4.2, 0, 1) * np.clip(y / hor * 1.5 - 0.15, 0, 1)
    under = fbm(x / 46, (y + 2.5) / 11, 3)  # (lit from below)
    v = v + band * np.clip(0.03 + (cl - under) * 2.6, -0.1, 0.17)
    p.lay(y < h, SKY, v)
    # stars
    n = int(w * hor / 260)
    for k in range(n):
        sx, sy = hash2(k, 1.5) * w, hash2(k, 7.5) ** 1.5 * hor * 0.72
        if np.hypot(sx - mx, sy - my) > mr * 1.5:
            p.dot(sx, sy, [0x5C5C8C, 0x9C98BC, 0xF0ECE0][int(hash2(k, 3.3) * 2.99)])
            if hash2(k, 9.1) > 0.93:
                for d in ((1, 0), (-1, 0), (0, 1), (0, -1)):
                    p.dot(sx + d[0], sy + d[1], 0x5C5C8C)
    # --- the moon
    m = far < mr
    u, t = (x - mx) / mr, (y - my) / mr
    cr = 0.62 + 0.3 * np.sqrt(np.clip(1 - u * u - t * t, 0, 1)) - 0.12 * u - 0.1 * t
    sea = fbm(x / 13 + 4, y / 13 + 9, 12)
    cr = cr - np.clip((sea - 0.5) * 3.2, 0, 0.42)
    for cx, cy, r in [(-0.4, 0.35, 0.16), (0.35, -0.45, 0.12), (0.1, 0.62, 0.1), (-0.55, -0.25, 0.09), (0.55, 0.2, 0.14)]:
        d = np.hypot(u - cx, t - cy)
        cr = np.where(d < r, cr - 0.12 + 0.24 * ((u - cx) + (t - cy)) / r * 0.7, cr)
    p.lay(m, MOON, cr, 0.8)
    veil = m & (fbm(x / 30, y / 4, 21) > 0.62) & (y > my)
    p.px[veil] = p.px[veil] * 0.62 + rgb(0xB26560) * 0.38
    # --- mountains: two ranges
    def range_(base, amp, s, r, wide, seed, snow=False):
        line = base - amp * (1 - np.abs(2 * fbm(x[0] / wide, 0 * x[0], seed, 5) - 1) * 1.9)
        line = line - amp * 0.3 * noise(x[0] / 9, 0 * x[0], seed + 5)
        d = y - line[None, :]
        # facets: each spur has a side to the light and a side away from it
        skew = np.where(x < mx, 1, -1)
        f = fbm((x + skew * d * 0.75) / (wide * 0.2), d / 60, seed + 9, 3)
        f2 = fbm((x + skew * (d + 2) * 0.75 + 2 * skew) / (wide * 0.2), d / 60, seed + 9, 3)
        lit = 0.3 + (f - f2) * 9 + np.clip(1 - d / 34, 0, 1) * 0.28 + np.exp(-np.abs(x - mx) / 60) * 0.12
        lit = lit + np.clip(d / 70, 0, 1) * (0.34 if snow else 0.1)
        p.lay(d >= 0, r, lit, 0.7)
        return line
    range_(hor - 4, 50 * scale, 1, FAR, 74, 31, True)
    range_(hor + 6, 24 * scale, 1, MID, 52, 57)
    # mist over the water
    # --- the lake
    lk = y >= hor
    q = (y - hor) / 60
    rip = noise(x / 9, y * 0.9, 40) * 0.6 + noise(x / 3.5, y * 1.0, 41) * 0.4
    v = 0.5 - q * 0.42 + (rip - 0.5) * 0.3
    width = 5 + (y - hor) * 0.34
    path = np.clip(1.25 - np.abs(x - mx + (rip - 0.5) * 16) / width, 0, 1)
    v = v + np.where(rip > 0.42, path * 0.62, path * 0.1)
    p.lay(lk, LAKE, v, 0.7)
    shore = (y >= hor - 1) & (y < hor + 1)
    p.px[shore] = p.px[shore] * 0.5 + rgb(0xD0855E) * 0.3
    # --- the crag, and the castle that was the king's
    cx, cy = castle
    top = cy + 1.0 * np.abs(x[0] - cx) ** 1.18 * 0.34 + (fbm(x[0] / 7, 0 * x[0], 71, 3) - 0.5) * 9
    top = np.where(np.abs(x[0] - cx) < 27 * scale, cy + (noise(x[0] / 3, 0 * x[0], 72) - 0.5) * 2, top)
    foot = hor + 9 + 3 * noise(x[0] / 5, 0 * x[0], 73)
    d = y - top[None, :]
    side = 1 if mx > cx else -1
    f = fbm(x / 5 + d / 14 * side, d / 11, 75, 3)
    f2 = fbm((x + side * 1.6) / 5 + d / 14 * side, d / 11, 75, 3)
    lit = 0.24 + (f - f2) * 3.4 - np.clip(d / 60, 0, 1) * 0.1 + np.where(d < 1.5, 0.3, 0)
    p.lay((d >= 0) & (y < foot[None, :]), STONE, lit, 0.6)
    for c in range(w):  # and it stands in the water upside down
        if foot[c] - top[c] > 3:
            for k in range(int(26 * scale)):
                yy = int(foot[c]) + k
                if yy < h and (yy * 7 + c // 5) % 5 > 0 and top[c] + k * 2 < foot[c]:
                    p.px[yy, c] = p.px[yy, c] * 0.45 + rgb(0x181729) * 0.55

    def tower(tx, base, tw, th, roof, broken=False):
        for i in range(tw):
            u = i / max(1, tw - 1)
            tone = 0.66 - 0.6 * abs(u - (0.86 if side > 0 else 0.14)) * 1.15
            cut = int(3.2 * noise(i / 2.2, tx, 80)) + (abs(i - tw // 3)) if broken else 0
            for j in range(cut, th + 8):
                X, Y = int(tx + i), int(base - th + j)
                if not (0 <= X < w and 0 <= Y < h):
                    continue
                brick = 0.07 * ((j % 3 == 0) or ((i + (j // 3) * 2) % 5 == 0))
                k = tone - brick - 0.1 * (j == 3) + (0.12 if j == 2 and not broken else 0)
                n = len(STONE) - 1
                p.px[Y, X] = STONE[int(np.clip(np.floor(k * n + BAYER[Y % 4, X % 4] * 0.8), 0, n))]
        if roof == 0 and not broken:
            for i in range(-1, tw + 1):
                for j in range(-2, 2):
                    if j >= 0 or (i + 1) % 3 != 2:
                        lit_ = (i > tw * 0.6) == (side > 0)
                        p.dot(tx + i, base - th + j, 0x86665F if lit_ and j < 0 else 0x393147 if lit_ else 0x181729)
        for j in range(roof):
            half = (tw / 2 + 1.5) * j / roof
            for i in range(int(-half), int(half) + 1):
                e = i / max(1, half) * side
                c = 0xA05848 if e > 0.72 else 0x5A3040 if e > 0.15 else 0x2A1A2C if e > -0.5 else 0x17101E
                p.dot(tx + tw / 2 + i, base - th - roof + j, c)

    def window(X, Y, tall=2):
        for j in range(tall):
            p.dot(X, Y + j, 0xFFD070 if j else 0xF09838)
        for dx, dy in ((1, 0), (-1, 0), (0, tall), (0, -1)):
            X2, Y2 = int(X + dx), int(Y + dy)
            if 0 <= X2 < w and 0 <= Y2 < h:
                p.px[Y2, X2] = p.px[Y2, X2] * 0.7 + rgb(0xC06828) * 0.3
    s = scale
    I = lambda v: int(round(v * s))
    tower(cx - I(26), cy, I(9), I(15), 0, True)
    tower(cx + I(17), cy, I(8), I(20), I(9))
    tower(cx - I(18), cy, I(36), I(13), 0)
    tower(cx - I(13), cy, I(8), I(32), I(12))
    tower(cx - I(4), cy, I(13), I(44), 0)
    tower(cx - I(1), cy - I(44), I(7), I(9), I(13))
    tower(cx + I(9), cy, I(6), I(27), I(8))
    for a, b in ((-9, 24), (2, 36), (2, 27), (12, 20), (20, 13), (-6, 7), (6, 7)):
        window(cx + I(a), cy - I(b))
    # a pennant at the top of it
    fx, fy = cx + I(-1) + I(7) // 2, cy - I(44) - I(9) - I(13)
    for j in range(5):
        p.dot(fx, fy - j, 0x181729)
    for i in range(7):
        for j in range(3 - i // 3):
            p.dot(fx - side * (1 + i), fy - 5 + j + int(1.2 * np.sin(i)), 0xB03838 if j else 0xE06850)
    # birds about it
    for bx, by in ((-34, -44), (-28, -50), (-41, -52), (28, -56), (35, -50)):
        X, Y = cx + I(bx), cy + I(by)
        for i, j in ((-2, -1), (-1, 0), (0, 0), (1, 0), (2, -1)):
            p.dot(X + i, Y + j, 0x17101E)
    # --- the near hill, and the road over it
    gx, gy = gate
    ax, ay = man
    hill = ay - 2 + 0.0011 * (x[0] - ax * 0.9) ** 2 * (216 / w) + (fbm(x[0] / 26, 0 * x[0], 91, 3) - 0.5) * 9
    lip = gy + 3 + 0.012 * np.clip(np.abs(x[0] - gx) - 15, 0, None) ** 2 + (noise(x[0] / 5, 0 * x[0], 92) - 0.5) * 2
    hill = np.minimum(hill, lip)
    d = y - hill[None, :]
    tuft = noise(x / 1.6, y / 2.6, 95)
    v = 0.34 - d / (h - ay) * 0.36 + (tuft - 0.5) * 0.34 + np.exp(-d / 3) * 0.4
    v = v + 0.3 * np.exp(-np.hypot(x - ax + 7, (y - ay - 24) * 1.7) / 17)
    p.lay(d >= 0, GRASS, v, 0.7)
    for c in range(w):  # blades along the edge
        for j in range(int(hash2(c, 5) * 4)):
            p.dot(c, hill[c] - j, 0x3E4C33 if j == 0 else 0x27372B)
    t = np.clip((y - hill.min()) / (h - hill.min()), 0, 1)
    rx = ax + 8 + (gx - ax - 8) * np.clip(1 - (y - gy) / max(1, (ay + 27 - gy)), 0, 1) ** 1.6 + np.sin(t * 5.2) * 14 * np.clip((y - ay - 27) / 40, 0, 1)
    rw = 3 + np.clip(y - gy, 0, 400) ** 1.12 * 0.17
    e = np.abs(x - rx) + (noise(x / 3, y / 3, 97) - 0.5) * 4
    on = (d > 1) & (e < rw)
    st = noise(x / 3.2, y / 1.9, 98)
    v = 0.4 + (st - 0.5) * 0.7 - t * 0.35 + 0.42 * np.exp(-np.hypot(x - ax + 7, (y - ay - 25) * 1.7) / 17)
    p.lay(on, ROAD, v, 0.6)
    # --- the moongate, between its stones
    gh, gw = I(30), I(11)
    U, V = (x - gx) / gw, (y - (gy - gh * 0.42)) / (gh * 0.55)
    r = np.hypot(U, V)
    halo = np.exp(-np.clip(r - 1, 0, 9) * 1.5) * (r >= 1)
    for c in range(3):
        p.px[..., c] += halo * np.array([10, 46, 92])[c] * (0.8 + 0.4 * (p.b > 0.5))
    sw = np.sin(np.arctan2(V, U) * 2 + r * 6.5) * 0.17
    p.lay((r < 1) & (y <= gy + 2), GATE, 1.0 - r * 0.86 + sw, 0.9)
    for sd in (-1, 1):
        for j in range(gh + 5):
            ww = 4 + (j > gh - 3) + (j % 9 == 4) * 0
            lean = int(sd * -0.05 * (gh - j))
            for i in range(ww + 1):
                X, Y = int(gx + sd * (gw + 1) + lean + (i if sd > 0 else -i)), int(gy - gh - 1 + j)
                if 0 <= X < w and 0 <= Y < h:
                    inner = i == 0
                    c = 0x5CB4E0 if inner and j > 2 else [0x34405C, 0x252A42, 0x181A2C, 0x101220, 0x0C0E18, 0x0C0E18][min(i, 5)]
                    if not inner and hash2(X, Y // 2, 3) > 0.8:
                        c = 0x3E4A66
                    p.dot(X, Y, c)
    for i in range(-gw - 6, gw + 7):
        for j in range(5):
            if abs(i) == gw + 6 and j in (0, 4):
                continue
            c = 0x4E5470 if j == 0 else 0x5CB4E0 if j == 4 and abs(i) < gw else 0x252A42 if hash2(i // 3, j, 8) > 0.3 else 0x181A2C
            p.dot(gx + i, gy - gh - 5 + j, c)
    for k, rx_ in enumerate((-6, 0, 6)):
        p.dot(gx + rx_, gy - gh - 3, 0x88D4F8)
        p.dot(gx + rx_ + (k % 2), gy - gh - 2, 0x3CA0E0)

    # --- pines on either hand
    def pine(px_, base, ht, near):
        n = max(5, ht // 7)
        for j in range(ht):
            tier = j / ht * n
            f = tier - int(tier)
            half = (0.6 + 0.4 * f) * (j / ht) ** 0.85 * ht * 0.27 + 0.6
            half += (hash2(j, px_, 4) - 0.5) * 2.2
            Y = base - ht + j
            for i in range(int(-half), int(half) + 1):
                e = i / max(1.0, half) * (1 if mx > px_ else -1)
                k = 0.2 + 0.32 * (hash2(px_ + i, Y, 6) > 0.6) - 0.24 * f + (0.5 if e > 0.72 and hash2(i, Y, 2) > 0.35 else 0)
                k *= 0.6 if near else 1
                X = int(px_ + i)
                if 0 <= X < w and 0 <= Y < h:
                    p.px[int(Y), X] = PINE[int(np.clip(k * 4.99, 0, 4))]
        for j in range(ht // 9 + 2):
            for i in (-1, 0, 1):
                p.dot(px_ + i, base + j, 0x120E12)
    trees = []
    for k in range(int(w / 5)):
        X = hash2(k, 60) * w
        away = min(abs(X - ax) / w, abs(X - gx) / w * 1.2)
        edge = min(X, w - X) / w
        if away < 0.13 or edge > 0.2 or abs(X - gx) < 24:
            continue
        dd = hash2(k, 61) * 0.45 * (h - ay)
        trees.append((hill[int(min(X, w - 1))] + dd + 3, X, int((26 + dd * 0.85 + hash2(k, 62) * 16) * (0.75 + 0.35 * s))))
    for b, X, ht in sorted(trees):
        pine(int(X), int(b), ht, b > ay + 34)
    # the light of his lantern
    g = np.exp(-np.hypot(x - ax + 7, (y - ay - 21) * 1.35) / 13) * (y > ay - 6)
    g = np.floor(g * 7 + p.b * 0.9) / 7
    p.px += g[..., None] * np.array([150, 84, 26])
    # --- fireflies over the grass; and he who walks, with his dog
    p.sprite(ax - 8, ay, WANDERER, W_PAL)
    p.sprite(ax + 13, ay + 18, DOG, D_PAL)
    for k in range(9):
        X, Y = hash2(k, 44) * w, ay + 10 + hash2(k, 45) * (h - ay) * 0.4
        if abs(X - ax) > 22:
            p.dot(X, Y, 0xD8D070 if k % 2 else 0x7C8440)
    # the dark comes in at the bottom, where the bar is
    dim = np.clip((y - (h - (h - ay) * 0.45)) / ((h - ay) * 0.4), 0, 1)
    dim = np.floor(dim * 5 + p.b * 0.99) / 5
    p.px = p.px * (1 - 0.72 * np.clip(dim, 0, 1))[..., None] + rgb(0x08070C) * (0.72 * np.clip(dim, 0, 1))[..., None]
    return p


# ------------------------------------------------------------------- the logo
def poly(pts, w, h, s=6):
    from PIL import ImageDraw
    im = Image.new("L", (w * s, h * s))
    ImageDraw.Draw(im).polygon([(x * s, y * s) for x, y in pts], fill=255)
    return np.array(im) > 0


def flared(x0, y0, x1, y1, w0, w1, n=16):
    """A stroke, waisted: broad where it begins and ends, as a chisel leaves it."""
    dx, dy = x1 - x0, y1 - y0
    ln = np.hypot(dx, dy)
    nx, ny = -dy / ln, dx / ln
    a, b = [], []
    for k in range(n + 1):
        t = k / n
        q = w1 + (w0 - w1) * abs(2 * t - 1) ** 2.6
        a.append((x0 + dx * t + nx * q / 2, y0 + dy * t + ny * q / 2))
        b.append((x0 + dx * t - nx * q / 2, y0 + dy * t - ny * q / 2))
    return a + b[::-1]


def bowl(cx, cy, rx, ry, tx, ty, a0=-90, a1=90, n=28):
    """A bent stroke, thickest at its side."""
    A = np.radians(np.linspace(a0, a1, n))
    o = [(cx + np.cos(a) * rx, cy + np.sin(a) * ry) for a in A]
    i = [(cx + np.cos(a) * (rx - tx), cy + np.sin(a) * (ry - ty)) for a in A]
    return o + i[::-1]


def letters(H):
    """Each: how wide, and its strokes; `H` high."""
    S, T = H * 0.27, H * 0.185
    stem = lambda x: flared(x, 0, x, H, S * 1.3, S * 0.9)
    return {
        "B": (H * 0.66, [stem(S * 0.65), bowl(S * 0.7, H * 0.255, H * 0.36, H * 0.255, S * 0.82, H * 0.1), bowl(S * 0.7, H * 0.735, H * 0.44, H * 0.265, S * 0.92, H * 0.11)]),
        "R": (H * 0.76, [stem(S * 0.65), bowl(S * 0.7, H * 0.28, H * 0.4, H * 0.28, S * 0.88, H * 0.105), flared(H * 0.3, H * 0.5, H * 0.72, H * 1.07, S * 0.7, S * 0.86)]),
        "D": (H * 0.78, [stem(S * 0.65), bowl(S * 0.7, H * 0.5, H * 0.56, H * 0.5, S * 0.98, H * 0.11)]),
        "I": (S * 1.3, [stem(S * 0.65)]),
        "L": (H * 0.58, [stem(S * 0.65), [(S * 0.6, H * 0.86), (H * 0.42, H * 0.86), (H * 0.52, H * 0.7), (H * 0.6, H * 0.7), (H * 0.56, H), (S * 0.6, H)]]),
        "K": (H * 0.76, [stem(S * 0.65), flared(H * 0.68, -H * 0.02, H * 0.2, H * 0.58, S * 0.86, T * 0.8), flared(H * 0.32, H * 0.4, H * 0.74, H * 1.07, S * 0.6, S * 0.9)]),
        "A": (H * 0.86, [flared(H * 0.4, -H * 0.03, H * 0.1, H * 1.0, T * 0.8, T * 0.72), flared(H * 0.42, -H * 0.03, H * 0.74, H * 1.0, S * 1.0, S * 0.96), [(H * 0.22, H * 0.6), (H * 0.62, H * 0.6), (H * 0.62, H * 0.71), (H * 0.2, H * 0.71)]]),
    }


def dist(m, most):
    """How deep in the mask each place is, up to `most`."""
    d = np.zeros(m.shape)
    r = int(np.ceil(most))
    off = sorted((np.hypot(i, j), i, j) for i in range(-r, r + 1) for j in range(-r, r + 1) if 0 < np.hypot(i, j) <= most)
    d[m] = most
    P = np.pad(m, r)
    hh, ww = m.shape
    done = ~m
    for q, i, j in off:
        out = ~P[r + j:r + j + hh, r + i:r + i + ww]
        new = out & ~done
        d[new] = q
        done |= new
    return d


def chisel(p, m, r=GOLD, deep=4.0, edge=True):
    """Cut it out of metal: bevelled, lit from above on the left."""
    d = dist(m, deep)
    g = np.pad(d, 1, mode="edge")
    gx = (g[1:-1, 2:] - g[1:-1, :-2]) / 2
    gy = (g[2:, 1:-1] - g[:-2, 1:-1]) / 2
    flat = d >= deep - 0.01
    rows = np.where(m.any(1))[0]
    t = (p.y - rows[0]) / max(1, rows[-1] - rows[0])
    v = np.where(flat, 0.72 - 0.34 * t, 0.5 + (gx * 0.36 + gy * 0.52))
    v = v + np.where((np.abs(t - 0.5) < 0.03) & flat, 0.16, 0)
    out = np.zeros(m.shape + (4,))
    dark = m.copy()
    for i, j in ((1, 0), (-1, 0), (0, 1), (0, -1), (1, 1), (-1, 1), (1, -1), (-1, -1), (0, 2), (1, 2), (2, 2), (2, 1), (2, 3), (1, 3)):
        dark |= np.roll(np.roll(m, i, 1), j, 0)
    if edge:
        out[dark] = [8, 5, 6, 255]
    q = Pic(p.w, p.h)
    q.lay(m, r, v, 0.35)
    out[m, :3], out[m, 3] = q.px[m], 255
    return out


SMALL = {
    "T": "11111 00100 00100 00100 00100 00100", "H": "10001 10001 11111 10001 10001 10001",
    "E": "1111 1000 1110 1000 1000 1111", "W": "10001 10001 10101 10101 11011 10001",
    "A": "01110 10001 10001 11111 10001 10001", "N": "10001 11001 10101 10011 10001 10001",
    "I": "111 010 010 010 010 111", "G": "01111 10000 10011 10001 10001 01110",
    "O": "01110 10001 10001 10001 10001 01110", "R": "11110 10001 10001 11110 10010 10001",
    " ": "000 000 000 000 000 000",
}
# the wanderer again, very small, as he is seen in the gate
TINY = [
    "...kk....",
    "..kkkk...",
    "..kkkk...",
    "...kk..k.",
    "..kkkk.k.",
    ".kkkkkkk.",
    ".kkkkkkk.",
    ".kkkkk.k.",
    "gkkkkk.k.",
    "Wkkkkk.k.",
    "g.kkkkkk.",
    "..kkkk.k.",
    "..kkkk.k.",
    "..k.kk.k.",
    "..k..k.k.",
    ".kk..kkk.",
]


def gate_o(p, out, cx, cy, r):
    """The O: a ring of gold about a moongate, and somebody on the way in."""
    d = np.hypot(p.x - cx, p.y - cy)
    ring = (d <= r) & (d > r * 0.66)
    lit = chisel(p, ring, deep=r * 0.16)
    m = lit[..., 3] > 0
    out[m] = lit[m]
    q = Pic(p.w, p.h)
    a = np.arctan2(p.y - cy, p.x - cx)
    u = d / (r * 0.66)
    inn = d <= r * 0.66
    q.lay(inn, GATE, 1.08 - u * 0.95 + 0.13 * np.sin(a * 3 + u * 6), 0.7)
    out[inn, :3], out[inn, 3] = q.px[inn], 255
    # four studs, for the four winds
    for k in range(4):
        X, Y = cx + np.cos(k * np.pi / 2) * r * 0.84, cy + np.sin(k * np.pi / 2) * r * 0.84
        s = p.x * 0 + np.hypot(p.x - X, p.y - Y)
        out[s < r * 0.09, :3] = rgb(0x8C1C24)
        out[int(Y - 0.5), int(X - 0.5), :3] = rgb(0xFF9070)
    return inn


def put(out, x, y, rows, pal, z=1):
    for j, r in enumerate(rows):
        for i, ch in enumerate(r):
            if ch in pal:
                out[int(y) + j * z:int(y) + j * z + z, int(x) + i * z:int(x) + i * z + z] = [*rgb(pal[ch]), 255]


T_PAL = {"k": 0x0A0E20, "g": 0xF0A030, "W": 0xFFF4C0}


def logo(H=38):
    L = letters(H)
    gap = 2.4
    kern = {"LK": 0, "KA": -H * 0.09, "BR": 0.4, "RO": -H * 0.03}
    x, spots = 8.0, []
    word = "BRODILKA"
    for k, ch in enumerate(word):
        if k:
            x += gap + kern.get(word[k - 1] + ch, 0)
        wd = H * 1.12 if ch == "O" else L[ch][0]
        spots.append((ch, x))
        x += wd
    W, HH = int(x + 9), H + 30
    p = Pic(W, HH)
    top = 7
    s = 6
    big = np.zeros((HH * s, W * s), bool)
    for ch, X in spots:
        if ch != "O":
            for st in L[ch][1]:
                big |= poly([(X + a, top + b) for a, b in st], W, HH, s)
    m = big.reshape(HH, s, W, s).mean((1, 3)) > 0.5
    out = chisel(p, m, deep=3.4)
    ox = next(X for ch, X in spots if ch == "O")
    r = H * 0.56
    cx, cy = round(ox + r) + 0.0, top + H / 2
    gate_o(p, out, cx, cy, r)
    put(out, cx - 4, cy - 6, TINY, T_PAL)
    # below: the name of the world, between two lines that taper
    text = "THE WANING NORTH"
    rows = ["".join(SMALL[c].split()[j] + "0" for c in text) for j in range(6)]
    tw = len(rows[0])
    tx, ty = W // 2 - tw // 2, top + H + 11
    ink = np.zeros((HH, W), bool)
    for j, rr in enumerate(rows):
        for i, c in enumerate(rr):
            ink[ty + j, tx + i] = c == "1"
    for i in range(10, W - 10):
        if i < tx - 6 or i > tx + tw + 4:
            ink[ty + 3, i] = True
            away = min(i - 10, W - 11 - i)
            if away > 14 and abs((i < W / 2) * (tx - 12) + (i > W / 2) * (tx + tw + 10) - i) < 2:
                ink[ty + 2:ty + 5, i] = True
    dark = ink.copy()
    for i, j in ((1, 0), (-1, 0), (0, 1), (0, -1), (1, 1), (-1, 1), (1, -1), (-1, -1)):
        dark |= np.roll(np.roll(ink, i, 1), j, 0)
    dark &= out[..., 3] == 0
    out[dark] = [8, 5, 6, 255]
    t = np.clip((p.y - ty) / 5, 0, 1)
    out[ink, :3] = np.where(t[ink][:, None] < 0.5, rgb(0xF6D880), rgb(0xC08C3C))
    out[ink, 3] = 255
    return out


def icon(z=1):
    """The O by itself, on the night: 64 by 64."""
    n = 64
    p = Pic(n, n)
    d = np.hypot(p.x - 31.5, p.y - 31.5)
    p.lay(p.x >= 0, SKY, 0.36 + (p.y / n) * 0.34 - d / 150)
    for k in range(22):
        X, Y = hash2(k, 5) * n, hash2(k, 6) * n
        p.dot(X, Y, 0x9C98BC if k % 3 else 0xF0ECE0)
    out = np.dstack([p.px, np.full((n, n), 255.0)])
    gate_o(p, out, 31.5, 31.5, 28)
    put(out, 31 - 8, 31 - 14, TINY, T_PAL, 2)
    return out


def main():
    os.makedirs(OUT, exist_ok=True)
    tall = scene(216, 468, moon=(128, 196, 44), hor=292, gate=(172, 338), man=(92, 356), castle=(84, 262), scale=1.12)
    tall.save("tall.png")
    wide = scene(480, 270, moon=(322, 130, 38), hor=186, gate=(376, 212), man=(196, 212), castle=(270, 164), scale=0.92)
    wide.save("wide.png")
    # (the small one is for a phone held upright: its pixels are the scene's)
    for name, high in (("logo.png", 38), ("logo-small.png", 29)):
        Image.fromarray(np.clip(logo(high), 0, 255).astype("uint8")).save(os.path.join(OUT, name), optimize=True)
    # (what a chat shows when somebody sends the link)
    with Image.open(os.path.join(OUT, "wide.png")) as a, Image.open(os.path.join(OUT, "logo.png")) as b:
        a = a.convert("RGB")
        a.paste(b, ((480 - b.width) // 2, 12), b)
        a.crop((0, 5, 480, 257)).resize((1200, 630), 0).quantize(128).save(os.path.join(OUT, "share.png"), optimize=True)
    ic = Image.fromarray(np.clip(icon(), 0, 255).astype("uint8")).convert("RGB")
    ic.save(os.path.join(OUT, "icon.png"), optimize=True)
    ic.resize((192, 192), 0).save(os.path.join(OUT, "icon-192.png"), optimize=True)
    for f in sorted(os.listdir(OUT)):
        print(f, Image.open(os.path.join(OUT, f)).size, os.path.getsize(os.path.join(OUT, f)))


if __name__ == "__main__":
    main()
