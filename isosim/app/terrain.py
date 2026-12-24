"""Paints the island once per zoom level; everything that moves is drawn on top of it."""
import math
import random

import pygame

from ..rules import GRASS, SAND, SNOW, STONE, WATER
from .theme import mix

SMOOTH = 2            # painted this much larger, then scaled down
RISE = 0.34           # height of one level, in tile widths
BASE = 2.2            # thickness of the slab under the sea, in levels
SEA_DROP = 0.38       # water lies a little below its banks

SHALLOW, DEEP = (72, 190, 205), (28, 98, 150)
SOIL, SOIL_DARK = (134, 96, 70), (98, 69, 54)
ROCK, ROCK_DARK = (118, 126, 140), (84, 91, 106)
ICE, ICE_DARK = (206, 220, 234), (160, 178, 200)


class Island:
    """Geometry and pictures of one world at one tile width."""

    def __init__(self, world, tile, sea_depth):
        self.w, self.h, self.tile = world.w, world.h, tile
        self.level, self.kind = world.level, world.ttype
        self.half = tile / 2
        self.quarter = tile / 4
        self.rise = tile * RISE
        self.depth = sea_depth
        top = int(max(self.level)) + 2
        self.ox = self.h * self.half + 4
        self.oy = top * self.rise
        self.size = (int((self.w + self.h) * self.half) + 8,
                     int((self.w + self.h) * self.quarter + (top + BASE) * self.rise) + 8)
        self.image = self._paint()
        self._cut = {}

    def ground(self, t):
        """Height of tile t's surface, in levels."""
        return self.level[t] - (SEA_DROP if self.kind[t] == WATER else 0.0)

    def point(self, x, y, z=0.0):
        """World to picture. (x, y) are continuous tile coordinates, z is in levels."""
        return self.ox + (x - y) * self.half, self.oy + (x + y) * self.quarter - z * self.rise

    # --- painting ------------------------------------------------------------
    def _paint(self):
        s = SMOOTH
        big = pygame.Surface((self.size[0] * s, self.size[1] * s), pygame.SRCALPHA)
        for d in range(self.w + self.h - 1):
            for x in range(max(0, d - self.h + 1), min(self.w, d + 1)):
                self._paint_tile(big, x, d - x)
        return pygame.transform.smoothscale(big, self.size).convert_alpha()

    def _corners(self, x, y, z, s):
        return [tuple(v * s for v in self.point(a, b, z)) for a, b in ((x, y), (x + 1, y), (x + 1, y + 1), (x, y + 1))]

    def _shade(self, x, y, z):
        """Is the sun, low on the left of the picture, hidden by higher ground?"""
        for k in range(1, 8):
            a, b = x - k, y + k
            if a < 0 or b >= self.h:
                return 0.0
            if self.ground(b * self.w + a) > z + 0.75 * k + 0.2:
                return 1.0
        return 0.0

    def _top_colour(self, t, z, grain):
        kind, level = self.kind[t], self.level[t]
        if kind == WATER:
            return mix(SHALLOW, DEEP, self.depth[t] / 4.0) if level == 0 else mix(SHALLOW, (255, 255, 255), 0.08)
        base = {SAND: (238, 217, 160),
                GRASS: mix((146, 203, 98), (74, 150, 84), (level - 2) / 3.0),
                STONE: mix((158, 167, 178), (130, 139, 153), (level - 6) / 1.0),
                SNOW: (244, 248, 253)}[int(kind)]
        return mix(base, (0, 0, 0), 0.045 * grain)

    def _paint_tile(self, big, x, y):
        s, W, H = SMOOTH, self.w, self.h
        t = y * W + x
        kind, z = self.kind[t], self.ground(t)
        rnd = random.Random(t * 7919 + int(self.level[t]))
        top = self._corners(x, y, z, s)

        # The two faces that look at us: +y on the left, +x on the right.
        for nx, ny, a, b, light in ((x, y + 1, 3, 2, 1.0), (x + 1, y, 1, 2, 0.0)):
            edge = nx >= W or ny >= H
            low = -BASE if edge else self.ground(ny * W + nx)
            if low >= z:
                continue
            drop = (z - low) * self.rise * s
            p, q = top[a], top[b]
            if kind == WATER and self.level[t] == 0:
                face = mix((38, 120, 168), (24, 84, 132), 1 - light)
                pygame.draw.polygon(big, face, [p, q, (q[0], q[1] + drop), (p[0], p[1] + drop)])
                bed = 0.45 * drop
                pygame.draw.polygon(big, mix(SOIL, SOIL_DARK, 1 - light),
                                    [(p[0], p[1] + drop - bed), (q[0], q[1] + drop - bed), (q[0], q[1] + drop), (p[0], p[1] + drop)])
                continue
            bright, dark = (ICE, ICE_DARK) if kind == SNOW else (ROCK, ROCK_DARK) if kind == STONE else (SOIL, SOIL_DARK)
            if kind == SAND:
                bright, dark = (214, 186, 130), (178, 148, 104)
            elif kind == WATER:
                bright, dark = (150, 220, 232), (104, 186, 208)       # a waterfall
            face = mix(dark, bright, light * 0.9 + 0.05)
            pygame.draw.polygon(big, face, [p, q, (q[0], q[1] + drop), (p[0], p[1] + drop)])
            # Strata, so tall cliffs read as several levels.
            for k in range(1, int(math.ceil(z - low))):
                yk = k * self.rise * s
                pygame.draw.line(big, mix(face, (0, 0, 0), 0.13), (p[0], p[1] + yk), (q[0], q[1] + yk), s)
            if kind in (GRASS, SNOW):
                lip = min(drop, 0.26 * self.rise * s)
                cap = self._top_colour(t, z, 0)
                cap = mix(cap, (0, 0, 0), 0.10 if light else 0.30)
                m = ((p[0] + q[0]) / 2, (p[1] + q[1]) / 2)
                pygame.draw.polygon(big, cap, [p, q, (q[0], q[1] + lip), (m[0], m[1] + lip * 1.5), (p[0], p[1] + lip)])
            # Contact shade at the foot of the wall.
            pygame.draw.line(big, mix(face, (0, 0, 0), 0.25), (p[0], p[1] + drop - s), (q[0], q[1] + drop - s), s)

        colour = self._top_colour(t, z, rnd.random())
        shade = self._shade(x, y, z)
        if shade:
            colour = mix(colour, (22, 38, 78), 0.26)
        pygame.draw.polygon(big, colour, top)

        if kind != WATER:
            # Light catches edges that stand proud; corners below a wall fall into shade.
            for nx, ny, a, b in ((x, y - 1, 0, 1), (x - 1, y, 3, 0)):
                if nx < 0 or ny < 0:
                    continue
                dz = self.ground(ny * W + nx) - z
                if dz > 0.5:
                    p, q = top[a], top[b]
                    c = ((top[0][0] + top[2][0]) / 2, (top[0][1] + top[2][1]) / 2)
                    k = 0.30
                    inner = [(p[0] + (c[0] - p[0]) * k, p[1] + (c[1] - p[1]) * k), (q[0] + (c[0] - q[0]) * k, q[1] + (c[1] - q[1]) * k)]
                    pygame.draw.polygon(big, mix(colour, (12, 24, 48), 0.20), [p, q, inner[1], inner[0]])
                elif dz < -0.2 and not shade:
                    pygame.draw.line(big, mix(colour, (255, 255, 255), 0.38), top[a], top[b], s)
            self._dress(big, x, y, z, kind, colour, rnd)

    def _dress(self, big, x, y, z, kind, colour, rnd):
        """Tufts, flowers and pebbles. Scenery only: nothing here touches the simulation."""
        s, u = SMOOTH, self.tile * SMOOTH
        for _ in range(rnd.choice((0, 0, 1, 2, 3))):
            px, py = self.point(x + rnd.uniform(0.18, 0.82), y + rnd.uniform(0.18, 0.82), z)
            px, py = px * s, py * s
            if kind == GRASS:
                if rnd.random() < 0.16:
                    c = rnd.choice(((255, 255, 255), (255, 226, 120), (244, 170, 205)))
                    pygame.draw.circle(big, c, (px, py), max(1, u * 0.022))
                else:
                    for k in (-1, 0, 1):
                        pygame.draw.line(big, mix(colour, (12, 60, 40), 0.34), (px + k * u * 0.018, py), (px + k * u * 0.036, py - u * 0.06), max(1, s // 2))
            elif kind == SAND:
                pygame.draw.circle(big, mix(colour, (120, 90, 50), 0.22), (px, py), max(1, u * 0.011))
            elif kind == STONE:
                r = u * rnd.uniform(0.025, 0.05)
                pygame.draw.ellipse(big, mix(colour, (30, 36, 50), 0.35), (px - r, py - r * 0.4, 2 * r, 1.3 * r))
                pygame.draw.ellipse(big, mix(colour, (255, 255, 255), 0.18), (px - r, py - r * 0.8, 2 * r, 1.3 * r))

    # --- things in front -------------------------------------------------------
    def cut(self, x, y):
        """The visible column of one tile, cut out of the picture, for drawing over sprites behind it."""
        key = (x, y)
        if key not in self._cut:
            z = self.ground(y * self.w + x)
            a, b, c, d = self._corners(x, y, z, 1)
            foot = 9 * self.rise
            box = pygame.Rect(int(d[0]), int(a[1]) - 1, int(self.tile) + 2, int(c[1] - a[1] + foot) + 2)
            box = box.clip(self.image.get_rect())
            piece = self.image.subsurface(box).copy()
            mask = pygame.Surface(box.size, pygame.SRCALPHA)
            shape = [a, b, (b[0], b[1] + foot), (c[0], c[1] + foot), (d[0], d[1] + foot), d]
            pygame.draw.polygon(mask, (255, 255, 255, 255), [(p[0] - box.x, p[1] - box.y) for p in shape])
            piece.blit(mask, (0, 0), special_flags=pygame.BLEND_RGBA_MULT)
            self._cut[key] = (box, piece)
        return self._cut[key]


def sea_depth(world):
    """Steps from each sea tile to the nearest land, for the colour of the water."""
    W, H = world.w, world.h
    dist = [0 if world.level[t] else -1 for t in range(W * H)]
    ring = [t for t in range(W * H) if world.level[t]]
    while ring:
        new = []
        for t in ring:
            for sx, sy in ((1, 0), (-1, 0), (0, 1), (0, -1)):
                x, y = t % W + sx, t // W + sy
                if 0 <= x < W and 0 <= y < H and dist[y * W + x] < 0:
                    dist[y * W + x] = dist[t] + 1
                    new.append(y * W + x)
        ring = new
    return dist
