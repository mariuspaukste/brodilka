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
        # (a few warm lights in a blue picture count for more than they cover)
        a = np.array(im)
        warm = a[(a[..., 0].astype(int) - a[..., 2] > 40)]
        rare = len(warm) < a.shape[0] * a.shape[1] * 0.05
        if rare:
            many = np.concatenate([a.reshape(-1, 3)] + [warm] * 12)
            many = many[:len(many) // a.shape[1] * a.shape[1]].reshape(-1, a.shape[1], 3)
            pal = Image.fromarray(many).quantize(colours, method=Image.Quantize.MEDIANCUT)
            im = im.quantize(palette=pal, dither=Image.Dither.NONE)
        else:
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


def castle_(p, castle, scale, hor, mx):
    w, h, x, y = p.w, p.h, p.x, p.y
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


def onion(p, cx, base, half, high, side, r):
    """An Indian dome: it swells, and comes to a point."""
    for j in range(high):
        t = j / (high - 1)  # from the top
        prof = 0.05 + 0.98 * t ** 0.75 if t < 0.22 else 0.36 + 0.68 * np.sin(min(1, (t - 0.22) / 0.52) * np.pi / 2)
        prof -= max(0, t - 0.8) * 0.9
        ww = prof * half
        for i in range(int(round(-ww)), int(round(ww)) + 1):
            e = i / max(1, ww) * side
            k = 0.45 + 0.42 * e - 0.25 * max(0, e - 0.75) * 4 * 0.3 + (0.1 if (i + 40) % 3 == 0 else 0)
            X, Y = int(cx + i), int(base - high + j)
            if 0 <= X < p.w and 0 <= Y < p.h:
                p.px[Y, X] = r[int(np.clip(k * (len(r) - 1) + BAYER[Y % 4, X % 4], 0, len(r) - 1))]
    for j in range(4):
        p.dot(cx, base - high - j, 0xF6D880 if j < 3 else 0xFFF6CC)


def block(p, x0, x1, top, base, side, r, seed=0):
    n = max(1, x1 - x0 - 1)
    for X in range(int(x0), int(x1)):
        for Y in range(int(top), int(base)):
            if 0 <= X < p.w and 0 <= Y < p.h:
                e = ((X - x0) / n * 2 - 1) * side
                k = 0.48 + 0.26 * e + (0.2 if Y == int(top) else 0) - (0.14 if (Y - int(top)) % 6 == 5 else 0)
                p.px[Y, X] = r[int(np.clip(k * (len(r) - 1) + BAYER[Y % 4, X % 4], 0, len(r) - 1))]


def lit_arch(p, X, base, half, high):
    for j in range(high):
        ww = half if j >= half else int(half * np.sqrt(max(0, 1 - ((half - j) / (half + 0.5)) ** 2)))
        for i in range(-ww, ww + 1):
            p.dot(X + i, base - high + j, 0xFFE090 if j > high * 0.5 else 0xE89038)


def mirrored(p, x0, x1, foot, high, dark, keep=0.55):
    """What stands by the water stands in it too, upside down and shaken."""
    src = p.px.copy()
    for k in range(int(high)):
        Y, F = int(foot + k), int(foot - 1 - k)
        if Y >= p.h or F < 0:
            break
        sh = int(round(np.sin(k * 1.7) * (0.6 + k * 0.05)))
        a, b = max(2, int(x0)), min(p.w - 2, int(x1))
        fade = keep * (1 - k / high) * (0.35 if k % 4 == 3 else 1)
        cols = np.arange(a, b)
        p.px[Y, a:b] = src[Y, a:b] * (1 - fade) + (src[F, np.clip(cols + sh, 0, p.w - 1)] * 0.7 + dark * 0.3) * fade


MARBLE = ramp(0x2E1C40, 0x4C2C54, 0x764468, 0xA8647C, 0xD48C8C, 0xF2B8A0, 0xFFE4C8)
DOME = ramp(0x3A1838, 0x6A2848, 0xA04454, 0xD47050, 0xF0A458, 0xFFDC90)


def lotus_there(p, at, s, hor, mx):
    """The empress's palace on the water, and lotuses about it."""
    cx, cy = at
    I = lambda v: int(round(v * s))
    side = 1 if mx > cx else -1
    foot = hor + 9
    # the isle, low and green, with steps down to the water
    for X in range(cx - I(62), cx + I(62)):
        u = abs(X - cx) / I(62)
        t = foot - I(9) * np.sqrt(max(0, 1 - u ** 3)) - 2 * noise(X / 3.0, 0, 5)
        for Y in range(int(t), foot):
            if 0 <= X < p.w:
                p.px[Y, X] = LANDS["lotus"]["grass"][int(np.clip(5.4 - (Y - t) * 0.6 + hash2(X, Y, 4) * 1.4, 1, 6))]
    base = foot - I(7)
    for k in range(4):
        block(p, cx - I(38) - k * 2, cx + I(38) + k * 2, base - 1 + k * 2, base + 1 + k * 2, side, MARBLE)
    # the wings, the hall, the great drum
    block(p, cx - I(36), cx + I(36), base - I(17), base, side, MARBLE)
    block(p, cx - I(20), cx + I(20), base - I(27), base, side, MARBLE)
    block(p, cx - I(11), cx + I(11), base - I(33), base - I(27), side, MARBLE)
    for X in range(cx - I(36), cx + I(36), 3):
        p.dot(X, base - I(17) - 1, 0xF2B8A0)
    onion(p, cx, base - I(33), I(13), I(26), side, DOME)
    for sd in (-1, 1):
        block(p, cx + sd * I(16) - 3, cx + sd * I(16) + 4, base - I(32), base - I(27), side, MARBLE)
        onion(p, cx + sd * I(16), base - I(32), I(5), I(11), side, DOME)
        block(p, cx + sd * I(31) - 3, cx + sd * I(31) + 4, base - I(22), base - I(17), side, MARBLE)
        onion(p, cx + sd * I(31), base - I(22), I(5), I(11), side, DOME)
        # a tower at either end
        q = cx + sd * I(46)
        block(p, q - 2, q + 3, base - I(38), base + 3, side, MARBLE)
        for j in (I(14), I(27), I(38)):
            block(p, q - 4, q + 5, base - j, base - j + 2, side, MARBLE)
        onion(p, q, base - I(38), I(4), I(9), side, DOME)
        p.dot(q, base - I(33), 0xFFE090)
        p.dot(q, base - I(32), 0xE89038)
    lit_arch(p, cx, base, I(6), I(18))
    for d in (12, 25, 31):
        for sd in (-1, 1):
            lit_arch(p, cx + sd * I(d), base - I(2), max(1, I(2)), I(9))
    mirrored(p, cx - I(64), cx + I(64), foot, I(44), LANDS["lotus"]["lake"][1])
    # the lotuses, larger as they are nearer
    for k in range(64):
        Y = hor + 14 + hash2(k, 21) ** 0.8 * 74 * (p.h / 468 if p.h > 300 else 0.55)
        X = hash2(k, 22) * p.w
        z = 1 + int((Y - hor) / 26)
        for i in range(-2 * z, 2 * z + 1):
            for j in range(-(z // 2), z // 2 + 1):
                if (i / (2 * z + 0.3)) ** 2 + (j / (z / 2 + 0.6)) ** 2 <= 1 and not (i > 0 and j == 0 and i > z):
                    p.dot(X + i, Y + j, 0x3C7C64 if j <= 0 and i * side > 0 else 0x1E4C50)
        if hash2(k, 23) > 0.45:
            for i in range(-z, z + 1):
                hi = z + 1 - abs(i) // 2 + (i % 2 == 0)
                for j in range(hi):
                    p.dot(X + i, Y - j, 0xFFE8E0 if j == hi - 1 else 0xF090A8 if i * side >= 0 else 0xB8507C)
            p.dot(X, Y - 1, 0xF6D060)
    # an elephant come down to drink
    E = [
        "....kkkkkk......",
        "...kDDDDDDkkkk..",
        "..kDDDDDDDkDDDk.",
        ".kDDDDDDDkDDeDDk",
        ".kDDdDDDDkdDDDDk",
        "kkDDDDDDDDkddkDk",
        "k.kDDDDDDDDkk.Dk",
        "..kDdDDDDDDk.kDk",
        "..kDDkkkkDDk.kDk",
        "..kDDk..kDDk..k.",
        "..kddk..kddk....",
        "..kkkk..kkkk....",
    ]
    ex = cx - side * I(80)
    if p.w < 300:  # (upright, there is only room for it in front)
        ex, foot = 112, hor + 38
    for X in range(ex - 22, ex + 30):
        u = (X - ex - 4) / 26
        for Y in range(int(foot + 5 - 5 * np.sqrt(max(0, 1 - u * u))), foot + 7):
            if 0 <= X < p.w and abs(u) < 1:
                p.px[Y, X] = LANDS["lotus"]["grass"][int(np.clip(4 - (Y - foot) * 0.4 + hash2(X, Y, 4), 1, 6))]
    p.sprite(ex - 4, foot - 9, E, {"k": 0x1C1428, "D": 0xA88898, "d": 0x6C566E, "e": 0x100810})


DUNE = ramp(0x1C1830, 0x33243C, 0x573648, 0x885048, 0xB87850, 0xE0A864, 0xFCDC98)


def dunes(p, hor, mx):
    """One dune behind another, sharp where the wind has cut it."""
    n, deep = 7, p.h - hor
    for k in range(n):
        q = k / n
        base = hor + 2 + deep * 0.42 * q ** 1.4
        amp, wide = 3 + 15 * q, 40 + 70 * q
        f = (p.x[0] / wide + hash2(k, 9) * 7) % 1.0
        up = np.where(f < 0.68, (f / 0.68) ** 1.4, (1 - (f - 0.68) / 0.32) ** 1.7)
        line = base - amp * up
        d = p.y - line[None, :]
        crest = base - amp * 1.0
        lee = f[None, :] > 0.68 - np.clip(d / (amp * 2.4), 0, 0.3)
        ripple = np.sin(p.y * 1.9 + p.x * 0.22 + 3 * noise(p.x / 14, p.y / 5, k)) * 0.06
        light = 0.72 - 0.12 * q - np.where(lee, 0.38, 0) + ripple - np.clip(d / 60, 0, 0.25)
        light = light + np.exp(-np.abs(p.x - mx) / 46) * 0.14 + np.where(d < 1.2, 0.16, 0)
        p.lay(d >= 0, DUNE, light, 0.6)


def pyramid(p, cx, base, half, high, side, seed, cap=False):
    for j in range(int(high)):
        ww = half * (j + 1) / high
        step = int(noise(j / 2.0, seed, 7) * 1.6)
        for i in range(int(-ww) + step, int(ww) - step + 1):
            X, Y = int(cx + i), int(base - high + j)
            if not (0 <= X < p.w and 0 <= Y < p.h):
                continue
            ridge = -side * 0.22 * ww + (hash2(j // 2, seed) - 0.5)
            light = (i > ridge) if side > 0 else (i < ridge)
            k = (0.76 if light else 0.24) - 0.12 * (j % 4 == 3) - 0.1 * (hash2(X // 3, Y // 4, seed) > 0.8) - 0.16 * j / high
            if cap and j < high * 0.16:
                p.px[Y, X] = GOLD[5 if light else 3]
                continue
            p.px[Y, X] = DUNE[int(np.clip(k * 6 + BAYER[Y % 4, X % 4] * 0.9, 0, 6))]


def desert_there(p, at, s, hor, mx):
    """The kings' tombs, a caravan, and what the caravan is afraid of."""
    cx, cy = at
    I = lambda v: int(round(v * s))
    side = 1 if mx > cx else -1
    keep = p.px.copy()
    pyramid(p, cx - I(46), hor + 5, I(28), I(34), side, 3)
    pyramid(p, cx + I(40), hor + 4, I(22), I(26), side, 4)
    pyramid(p, cx, hor + 9, I(50), I(68), side, 5, True)
    # a door in it, and somebody has a light there
    lit_arch(p, cx + side * I(6), hor + 6, max(1, I(2)), I(7))
    # the foot of them is under the sand
    for X in range(p.w):
        t = hor + 4 + 3 * noise(X / 9.0, 0, 14)
        p.px[int(t):hor + 12, X] = keep[int(t):hor + 12, X]
    # the worm: it comes up out of one dune and goes down into the next
    wx, wy, R = (cx + side * I(34), hor + I(27), I(16)) if p.w > 300 else (cx + side * I(26), hor + I(42), I(17))
    for a in np.linspace(np.pi * 1.02, -0.05, 220):
        X0, Y0 = wx + np.cos(a) * R * 1.25, wy - np.sin(a) * R
        th = I(6) * (0.72 + 0.28 * np.sin(max(a, 0)))
        seg = int(a * 7.5) % 2
        for e in np.linspace(-1, 1, int(th * 2.4)):
            X, Y = X0 + np.cos(a) * e * th, Y0 - np.sin(a) * e * th
            if Y > wy:
                continue
            if abs(e) > 0.86:  # an edge, to stand out from the sand
                p.dot(X, Y, 0xFCD0A0 if e > 0 and np.cos(a) * side > -0.5 else 0x1C1024)
                continue
            k = 0.5 + 0.34 * e * (0.5 + 0.5 * np.sin(a)) + 0.2 * np.cos(a) * side - 0.22 * seg
            p.px[int(np.clip(Y, 0, p.h - 1)), int(np.clip(X, 0, p.w - 1))] = WORM[int(np.clip(k * 5, 0, 5))]
    for sd in (-1, 1):  # sand thrown up where it goes in and out
        for k in range(70):
            a, q = hash2(k, sd + 3) * np.pi, hash2(k, sd + 8) ** 1.5
            X, Y = wx + sd * R * 1.25 + np.cos(a) * I(15) * q, wy + 2 - np.sin(a) * I(11) * q
            p.dot(X, Y, 0xE0A864 if k % 3 else 0xFCDC98)
        for i in range(-I(11), I(11) + 1):
            p.dot(wx + sd * R * 1.25 + i, wy + 1 + (abs(i) > I(7)), 0xB87850)
    # the caravan, very small, going the other way
    C = ["..kk....", ".kkkk.k.", "kkkkkkkk", "kkkkkkk.", "k.k.kk..", "k.k.kk.."]
    for k in range(5):
        X = (cx - side * I(118) if p.w > 300 else cx - side * I(4)) + side * (k * 12)
        Y = hor + 13 + int(2 * np.sin(k * 0.9))
        p.sprite(X, Y, [q[::-1] for q in C] if side < 0 else C, {"k": 0x2A1A30})
        p.dot(X + 3, Y - 1, 0xA83C3C if k % 2 else 0x3C6C8C)


WORM = ramp(0x1C1024, 0x40203C, 0x74384C, 0xA85C54, 0xD8906C, 0xFCD0A0)
WOOD = ramp(0x0E0A12, 0x1E141C, 0x36222A, 0x5A3A34, 0x8A5E46, 0xBC8C64)
SNOW = ramp(0x1A2444, 0x30406C, 0x54709C, 0x8CACC8, 0xC4DCEC, 0xF4FCFF)


def aurora(p, hor):
    """The lights that hang in the north."""
    x, y = p.x, p.y
    for k, (at, col, tall) in enumerate([(0.30, (50, 60, 150), 0.30), (0.62, (110, 60, 170), 0.20), (0.50, (40, 190, 130), 0.30)]):
        # a curtain: it hangs in folds, and its hem is the brightest of it
        u = x / p.w
        foot = hor * at + np.sin(u * 7 + k * 2.4) * hor * 0.045 + np.sin(u * 17 + k * 1.3) * hor * 0.022
        fold = 0.55 + 0.45 * np.sin(u * 17 + k * 1.3 + 1.2)
        up = (foot - y) / hor
        ray = (0.35 + 0.65 * noise(x / 2.6 + up * 9, x * 0 + k, 61)) * (0.45 + 0.55 * fold) * np.clip(noise(u * 4, x * 0 + k, 62) * 1.7, 0.25, 1)
        v = np.where(up >= 0, np.exp(-up / (tall * 0.42)), np.exp(up / 0.035)) * ray
        v = np.floor(np.clip(v, 0, 1) * 8 + p.b) / 8
        p.px = np.minimum(p.px + v[..., None] * np.array(col) * 0.9, 245)


def hrimland_there(p, at, s, hor, mx):
    """A great hall on a rock with its door open, and a ship coming home."""
    cx, cy = at
    x, y = p.x, p.y
    I = lambda v: int(round(v * s))
    side = 1 if mx > cx else -1
    foot = hor + 10
    # the rock, with snow on it
    top = cy + 6 + np.clip(np.abs(x[0] - cx) - I(34), 0, None) ** 1.25 * 0.55 + (fbm(x[0] / 6, 0 * x[0], 71, 3) - 0.5) * 7
    d = y - top[None, :]
    f = fbm(x / 6 + d / 15 * side, d / 10, 75, 3)
    f2 = fbm((x + side * 1.6) / 6 + d / 15 * side, d / 10, 75, 3)
    on = (d >= 0) & (y < foot + 2 * noise(x / 5, x * 0, 73))
    p.lay(on, STONE_N, 0.24 + (f - f2) * 3.2, 0.6)
    p.lay(on & ((d < 4 + 5 * noise(x / 4, x * 0, 78)) | ((f - f2) > 0.075)), SNOW, 0.62 + (f - f2) * 2.5 - d / 60, 0.6)
    # the hall: three roofs, one over another, and beasts' heads at the ends
    base = cy + 9
    def roof(half, y0, high, over):
        for j in range(high):
            t = j / (high - 1)
            ww = half * (0.42 + 0.58 * t ** 1.4) + over * t
            sag = lambda i: int(1.5 * (1 - (i / max(1, ww)) ** 2))
            for i in range(int(-ww), int(ww) + 1):
                Y = y0 + j + sag(i)
                e = i / ww * side
                shingle = (j % 3 == 2) * 0.16 + ((i + (j // 3) * 2) % 4 == 0) * 0.08
                k = 0.52 + 0.2 * e - shingle
                c = WOOD[int(np.clip(k * 5, 0, 5))]
                if j < high * 0.5 + 3 * noise(i / 3.0, y0, 6):
                    c = SNOW[int(np.clip(2.6 + e * 1.5 - t * 0.5 + BAYER[int(Y) % 4, (cx + i) % 4] * 0.8, 1, 5))]
                elif j == high - 1:
                    c = WOOD[0]
                X = cx + i
                if 0 <= X < p.w and 0 <= Y < p.h:
                    p.px[int(Y), X] = c
        for sd in (-1, 1):  # the heads
            hx = cx + sd * int(half * 0.42)
            for i, j in ((0, 0), (0, -1), (1, -1), (1, -2), (2, -3), (3, -3)):
                p.dot(hx + sd * i, y0 + j, 0x5A3A34 if sd == side else 0x36222A)
    block(p, cx - I(30), cx + I(30), base - I(12), base, side, WOOD)
    roof(I(33), base - I(25), I(14), 3)
    block(p, cx - I(15), cx + I(15), base - I(32), base - I(25), side, WOOD)
    roof(I(17), base - I(42), I(11), 3)
    block(p, cx - I(6), cx + I(6), base - I(47), base - I(42), side, WOOD)
    roof(I(7), base - I(55), I(9), 2)
    for j in range(I(6)):
        p.dot(cx, base - I(55) - j, 0x36222A)
    for i in range(-I(30), I(30), 5):
        for j in range(I(11)):
            p.dot(cx + i, base - j, 0x5A3A34 if (i > 0) == (side > 0) else 0x36222A)
    lit_arch(p, cx, base, I(4), I(11))
    for X in (-24, -14, 14, 24):
        lit_arch(p, cx + I(X), base - I(4), 1, I(4))
    for X in (-9, 9):
        p.dot(cx + I(X), base - I(29), 0xFFD070)
    for i in range(-I(8), I(8) + 1):  # its light on the snow
        for j in range(5):
            if abs(i) < I(4) + j and 0 <= base + j < p.h:
                p.px[base + j, cx + i] = p.px[base + j, cx + i] * 0.6 + rgb(0xF0A040) * 0.45
    for k in range(26):  # smoke
        X = cx - side * (I(16) + int(k * 0.55 + 3 * np.sin(k / 4)))
        for i in range(-1 - k // 9, 2 + k // 9):
            Y = base - I(34) - k
            if hash2(X + i, Y, 3) > 0.3 and 0 <= Y and 0 <= X + i < p.w:
                p.px[Y, X + i] = p.px[Y, X + i] * 0.7 + rgb(0xB8C8D8) * 0.3
    mirrored(p, cx - I(62), cx + I(62), foot + 1, I(34), LANDS["hrimland"]["lake"][1], 0.5)
    # the ship
    sx, sy = (cx - side * I(46), hor + 21) if p.w > 300 else (cx + side * I(12), hor + 40)
    z = I(1.0 * 21)
    for i in range(-z, z + 1):
        u = i / z
        t = sy - 7 * abs(u) ** 3.2 - (9 * max(0, abs(u) - 0.86) / 0.14)
        for Y in range(int(t), int(sy + 5 * (1 - u * u) ** 0.5) + 1):
            p.dot(sx + i, Y, [0xBC8C64, 0x5A3A34, 0x8A5E46, 0x36222A, 0x5A3A34, 0x1E141C][min(5, int((Y - t) / 2))])
        if abs(i) < z * 0.72 and i % 4 != 0:
            c = [0xB03838, 0xE0C070, 0x3C6C9C][(i // 4) % 3]
            for j in (0, 1, 2):
                p.dot(sx + i, sy + j, c)
    for i, j in ((0, 0), (1, -1), (2, -1), (3, 0), (1, 0), (2, 0)):
        p.dot(sx + side * (z + i - 1), sy - 16 + j, 0xBC8C64)
    for j in range(I(30)):
        p.dot(sx, sy - 2 - j, 0x36222A)
    for j in range(I(19)):
        belly = 2.5 * np.sin(j / I(19) * np.pi)
        for i in range(-I(12), I(12) + 1):
            red = ((i + I(12)) // max(2, I(4))) % 2 == 0
            sh = (i * side) < -I(6)
            p.dot(sx + i + side * belly, sy - I(28) + j, (0x742434 if sh else 0xB83C3C) if red else (0x8C8494 if sh else 0xE4DCD0))
    p.dot(sx + side * (z - 2), sy - 6, 0xFFD070)
    for i in range(-z - 6, z + 4):
        for j in range(3):
            if hash2(i // 3, j, 17) > 0.45:
                p.dot(sx + i, sy + 6 + j, 0x8CACC8 if j == 0 else 0x30406C)


STONE_N = ramp(0x0A0E1C, 0x141B30, 0x222D48, 0x384866, 0x5C7090, 0x90A8C0)


def palm(p, X, base, ht, lit, leaf):
    """A date palm: a stem that leans and a head of feathers."""
    lean = (hash2(X, 2) - 0.5) * 0.5
    tx = ty = 0
    for j in range(ht):
        t = j / ht
        tx, ty = X + lean * ht * t * t, base - j
        for i in range(-1, 2 if t < 0.5 else 1):
            p.dot(tx + i, ty, 0x5C4038 if i * lit > 0 or (i == 0 and lit < 0 and t > 0.5) else 0x2A1C24 if j % 3 else 0x1A1218)
    for k in range(11):
        a = np.pi * (-0.12 + 1.24 * k / 10) + (hash2(k, X) - 0.5) * 0.2
        ln = ht * 0.42 * (0.85 + 0.3 * hash2(k, X, 2))
        for q in np.linspace(0, 1, int(ln * 1.3)):
            fx = tx + np.cos(a) * ln * q
            fy = ty - np.sin(a) * ln * 0.62 * q + ln * 0.62 * q ** 2.2
            for j in range(int(1 + 4.2 * np.sin(np.pi * min(1, q * 1.05 + 0.08)) * ht / 44) + 1):
                kk = 3.2 - j * 0.9 + (1.2 if np.cos(a) * lit > 0.1 else -0.6) + hash2(fx, fy + j, 3) - 0.5
                if hash2(int(fx), j, 8) > 0.12 * j:
                    X2, Y2 = int(fx), int(fy + j)
                    if 0 <= X2 < p.w and 0 <= Y2 < p.h:
                        p.px[Y2, X2] = leaf[int(np.clip(kk, 0, 4))]


LANDS = {
    "ardun": dict(sky=SKY, moon=MOON, far=FAR, mid=MID, lake=LAKE, grass=GRASS, road=ROAD),
    "lotus": dict(
        sky=ramp(0x15163C, 0x231F52, 0x382A68, 0x54387A, 0x764886, 0x9C5A8A, 0xC06E88, 0xDC8884, 0xF0A684, 0xFAC48C, 0xFFE2A8),
        moon=ramp(0xF0A080, 0xF8BC90, 0xFFD4A4, 0xFFE8BE, 0xFFF8E0),
        far=ramp(0x4C3A72, 0x62457E, 0x7E5486, 0x9E688C, 0xC08490), mid=ramp(0x2C2A54, 0x383462, 0x4C406E, 0x685078, 0x8C6480),
        lake=ramp(0x1A2450, 0x283468, 0x40467C, 0x68588C, 0x9C6E90, 0xD08C8C, 0xF4B48C, 0xFFE4B0),
        grass=ramp(0x08101A, 0x0C1A22, 0x12282A, 0x1C3C34, 0x2E583E, 0x50804C, 0x90A858),
        road=ramp(0x2A1C28, 0x443038, 0x684848, 0x946A5C, 0xC89878), leaf=ramp(0x081018, 0x0E2024, 0x183830, 0x2C5C40, 0x5C9050), there=lotus_there),
    "desert": dict(
        sky=ramp(0x071426, 0x0A1E36, 0x0F2C48, 0x183E58, 0x2A5464, 0x4A6A6A, 0x78806A, 0xAC9468, 0xD8A864, 0xF0C070, 0xFFDC90),
        moon=ramp(0xD8B888, 0xE8CCA0, 0xF4DEB8, 0xFCEED0, 0xFFFAEC),
        far=ramp(0x2C2C48, 0x44384E, 0x644854, 0x8C6058, 0xB48060), mid=MID, lake=LAKE,
        grass=ramp(0x140F1C, 0x241A2A, 0x3C2834, 0x603C3C, 0x8C5C48, 0xBC8858, 0xE8BC7C),
        road=ramp(0x2C1E2C, 0x4C3038, 0x74483E, 0xA47050, 0xD4A06C), leaf=ramp(0x0A1016, 0x12201E, 0x203828, 0x3C5834, 0x788448), there=desert_there),
    "hrimland": dict(
        sky=ramp(0x040814, 0x060D1E, 0x09142C, 0x0D1D3C, 0x13294C, 0x1B385C, 0x284A6C, 0x3A607E, 0x527A92, 0x7498A8, 0xA0BCC4),
        moon=ramp(0x8CA4BC, 0xACC0D0, 0xCCDCE4, 0xE8F2F4, 0xFFFFFF),
        far=ramp(0x1C2A4C, 0x2E4268, 0x4C6890, 0x84A4C0, 0xD4E8F4), mid=ramp(0x101A34, 0x1A2846, 0x2C4062, 0x54708E, 0xA0BCD0),
        lake=ramp(0x060E20, 0x0A1830, 0x122644, 0x1C3C58, 0x30606C, 0x5C949C, 0xA4CCD0, 0xF0FCFC),
        grass=ramp(0x121C34, 0x1C2A48, 0x2A3E62, 0x426084, 0x6C8CAC, 0xA0BED2, 0xE4F2F8),
        road=ramp(0x141C30, 0x243048, 0x3C4C68, 0x5C708C, 0x90A4B8), there=hrimland_there),
}

def scene(w, h, moon, hor, gate, man, castle, scale, land="ardun"):
    L = LANDS[land]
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
    p.lay(y < h, L["sky"], v)
    if land == "hrimland":
        aurora(p, hor)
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
    p.lay(m, L["moon"], cr, 0.8)
    veil = m & (fbm(x / 30, y / 4, 21) > 0.62) & (y > my)
    p.px[veil] = p.px[veil] * 0.62 + L["sky"][8] * 0.38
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
    if land == "desert":
        range_(hor - 2, 22 * scale, 1, L["far"], 60, 34)
    elif land == "lotus":
        range_(hor + 2, 30 * scale, 1, L["far"], 90, 31)
        range_(hor + 8, 15 * scale, 1, L["mid"], 60, 57)
    else:
        range_(hor - 4, 50 * scale, 1, L["far"], 74, 31, True)
        range_(hor + 6, 24 * scale, 1, L["mid"], 52, 57)
    # mist over the water
    # --- the lake
    lk = y >= hor
    q = (y - hor) / 60
    rip = noise(x / 9, y * 0.9, 40) * 0.6 + noise(x / 3.5, y * 1.0, 41) * 0.4
    v = 0.5 - q * 0.42 + (rip - 0.5) * 0.3
    width = 5 + (y - hor) * 0.34
    path = np.clip(1.25 - np.abs(x - mx + (rip - 0.5) * 16) / width, 0, 1)
    v = v + np.where(rip > 0.42, path * 0.62, path * 0.1)
    if land == "desert":
        dunes(p, hor, mx)
    else:
        p.lay(lk, L["lake"], v, 0.7)
    shore = (y >= hor - 1) & (y < hor + 1)
    p.px[shore] = p.px[shore] * 0.5 + L["sky"][9] * 0.3
    if land == "ardun":
        castle_(p, castle, scale, hor, mx)
    else:
        L["there"](p, castle, scale, hor, mx)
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
    p.lay(d >= 0, L["grass"], v, 0.7)
    for c in range(w):  # blades along the edge
        for j in range(int(hash2(c, 5) * 4) if land in ("ardun", "lotus") else 0):
            p.px[int(np.clip(hill[c] - j, 0, h - 1)), c] = L["grass"][5 if j == 0 else 4]
    t = np.clip((y - hill.min()) / (h - hill.min()), 0, 1)
    rx = ax + 8 + (gx - ax - 8) * np.clip(1 - (y - gy) / max(1, (ay + 27 - gy)), 0, 1) ** 1.6 + np.sin(t * 5.2) * 14 * np.clip((y - ay - 27) / 40, 0, 1)
    rw = 3 + np.clip(y - gy, 0, 400) ** 1.12 * 0.17
    e = np.abs(x - rx) + (noise(x / 3, y / 3, 97) - 0.5) * 4
    on = (d > 1) & (e < rw)
    st = noise(x / 3.2, y / 1.9, 98)
    v = 0.4 + (st - 0.5) * 0.7 - t * 0.35 + 0.42 * np.exp(-np.hypot(x - ax + 7, (y - ay - 25) * 1.7) / 17)
    p.lay(on, L["road"], v, 0.6)
    # --- the moongate, between its stones
    I = lambda v: int(round(v * scale))
    s = scale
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
                    c = PINE[int(np.clip(k * 4.99, 0, 4))]
                    if land == "hrimland" and f < 0.5 and hash2(X, Y // 2, 9) > 0.3 + f * 0.8:
                        c = rgb(0xB8D0E4 if e > 0.1 else 0x5C7698)
                    p.px[int(Y), X] = c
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
        if land in ("ardun", "hrimland"):
            pine(int(X), int(b), ht, b > ay + 34)
        elif hash2(X, 3) > (0.3 if land == "lotus" else 0.5):
            palm(p, int(X), int(b), int(ht * 1.15), 1 if mx > X else -1, L["leaf"])
    if land == "hrimland":  # it snows, a little
        for k in range(int(w * h / 900)):
            p.dot(hash2(k, 81) * w, hash2(k, 82) * h, 0xE8F4FC if k % 3 == 0 else 0x7C98B8)
    # the light of his lantern
    g = np.exp(-np.hypot(x - ax + 7, (y - ay - 21) * 1.35) / 13) * (y > ay - 6)
    g = np.floor(g * 7 + p.b * 0.9) / 7
    p.px += g[..., None] * np.array([150, 84, 26])
    # --- fireflies over the grass; and he who walks, with his dog
    p.sprite(ax - 8, ay, WANDERER, W_PAL)
    p.sprite(ax + 13, ay + 18, DOG, D_PAL)
    for k in range(9 if land in ("ardun", "lotus") else 0):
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
    tall = dict(moon=(128, 196, 44), hor=292, gate=(172, 338), man=(92, 356), castle=(84, 262), scale=1.12)
    wide = dict(moon=(322, 130, 38), hor=186, gate=(376, 212), man=(196, 212), castle=(270, 164), scale=0.92)
    for land in LANDS:  # (the lights over them, in style.css, are in the same places in all)
        end = "" if land == "ardun" else "-" + land
        scene(216, 468, land=land, **tall).save(f"tall{end}.png")
        scene(480, 270, land=land, **wide).save(f"wide{end}.png")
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
