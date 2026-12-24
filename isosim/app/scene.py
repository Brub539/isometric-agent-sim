"""The map view: camera, island, everything that moves, and the overlays that explain a mind."""
import math

import pygame

from .. import heuristics
from ..rules import DX, DY, SIGHT, WATER, WINDOW, can_see
from . import sprites
from .terrain import Island, sea_depth
from .theme import ACCENT, BAD, FOOD, GOOD, SKY_LOW, SKY_TOP, TEAMS, TEXT, mix, text

ZOOMS = (16, 20, 24, 28, 32, 38, 46, 56, 70, 88)


class Scene:
    def __init__(self, rect):
        self.rect = pygame.Rect(rect)
        self.zoom = 4
        self.islands = {}
        self.match = None
        self.clock = 0.0
        self.facing, self.effects, self.sprouting = {}, [], {}
        self.selected, self.show_senses, self.follow = None, True, False
        self._still = self._still_key = None
        self._sight_key = self._sight = None

    # --- set-up and camera -----------------------------------------------------
    def show(self, match):
        self.match = match
        self.islands.clear()
        self.depth = sea_depth(match.world)
        self.effects.clear()
        self.sprouting.clear()
        self.facing = {i: 0 for i in range(match.world.agents)}
        self._still_key = self._sight_key = None
        self.fit()

    def fit(self):
        """Largest zoom at which the whole island is in view, centred."""
        w = self.match.world
        for self.zoom in range(len(ZOOMS) - 1, -1, -1):
            isl = self.island
            if isl.size[0] <= self.rect.w * 1.16 and isl.size[1] <= self.rect.h - 40:
                break
        self.look = [w.w / 2, w.h / 2]
        self.nudge = [0.0, -10.0]

    @property
    def island(self):
        tile = ZOOMS[self.zoom]
        if tile not in self.islands:
            if len(self.islands) > 3:
                self.islands.pop(next(iter(self.islands)))
            self.islands[tile] = Island(self.match.world, tile, self.depth)
        return self.islands[tile]

    @property
    def origin(self):
        cx, cy = self.island.point(*self.look, 1.5)
        return self.rect.centerx - cx + self.nudge[0], self.rect.centery - cy + self.nudge[1]

    def resize(self, rect):
        self.rect = pygame.Rect(rect)
        self._still_key = None

    def zoom_by(self, step, at=None):
        old = ZOOMS[self.zoom]
        new = max(0, min(len(ZOOMS) - 1, self.zoom + step))
        if new == self.zoom:
            return
        at = at or self.rect.center
        ox, oy = self.origin
        # Keep whatever is under the pointer under the pointer.
        px, py = at[0] - ox - self.island.ox, at[1] - oy - self.island.oy
        self.zoom = new
        k = ZOOMS[new] / old
        ox2, oy2 = self.origin
        self.nudge[0] += at[0] - ox2 - self.island.ox - px * k
        self.nudge[1] += at[1] - oy2 - self.island.oy - py * k
        self._limit()

    def pan(self, dx, dy):
        self.nudge[0] += dx
        self.nudge[1] += dy
        self.follow = False
        self._limit()

    def _limit(self):
        """The island can leave the middle but never the window."""
        isl = self.island
        ox, oy = self.origin
        for k, (o, size, low, high) in enumerate(((ox, isl.size[0], self.rect.left, self.rect.right),
                                                  (oy, isl.size[1], self.rect.top, self.rect.bottom))):
            margin = min(size, high - low) * 0.35
            if o + size < low + margin:
                self.nudge[k] += low + margin - (o + size)
            elif o > high - margin:
                self.nudge[k] -= o - (high - margin)

    def screen(self, x, y, z):
        ox, oy = self.origin
        px, py = self.island.point(x, y, z)
        return px + ox, py + oy

    def height(self, x, y):
        w = self.match.world
        tx, ty = min(w.w - 1, max(0, int(x))), min(w.h - 1, max(0, int(y)))
        return self.island.ground(ty * w.w + tx)

    def agent_at(self, pos, blend):
        """The agent whose picture is under the pointer, front-most first."""
        best, tile = None, ZOOMS[self.zoom]
        for i in range(self.match.world.agents):
            x, y = self.match.position(i, blend)
            sx, sy = self.screen(x, y, self.height(x, y))
            reach = max(14, tile * 0.55)
            d = math.hypot(pos[0] - sx, pos[1] - (sy - tile * 0.4))
            if d < reach and (best is None or d < best[0]):
                best = (d, i)
        return best[1] if best else None

    # --- drawing ---------------------------------------------------------------
    def draw(self, target, blend, dt):
        self.clock += dt
        match, world = self.match, self.match.world
        if self.follow and self.selected is not None:
            x, y = match.position(self.selected, blend)
            k = 1 - math.exp(-dt * 4)
            self.look[0] += (x - self.look[0]) * k
            self.look[1] += (y - self.look[1]) * k
            self.nudge = [v * (1 - k) for v in self.nudge]
        clip = target.get_clip()
        target.set_clip(self.rect)
        self._backdrop(target)
        self._water(target)
        self._collect()
        if self.selected is not None and self.show_senses:
            self._senses(target, blend)
        self._bodies(target, blend)
        self._float(target, dt)
        target.set_clip(clip)

    def _backdrop(self, target):
        """Sky and island as one opaque picture, repainted only when the camera moves."""
        ox, oy = self.origin
        key = (int(ox), int(oy), self.zoom, tuple(self.rect), id(self.match))
        if key != self._still_key:
            if self._still is None or self._still.get_size() != self.rect.size:
                self._still = pygame.Surface(self.rect.size).convert()
                self._sky = pygame.Surface(self.rect.size).convert()
                for y in range(self.rect.h):
                    pygame.draw.line(self._sky, mix(SKY_TOP, SKY_LOW, y / self.rect.h), (0, y), (self.rect.w, y))
            self._still.blit(self._sky, (0, 0))
            isl = self.island
            glow = pygame.Surface((isl.size[0] // 16, isl.size[1] // 16), pygame.SRCALPHA)
            box = glow.get_rect()
            for k in range(12):                      # soft shadow the island casts on the haze
                ring = pygame.Surface(box.size, pygame.SRCALPHA)
                pygame.draw.ellipse(ring, (6, 12, 26, 11), box.inflate(-box.w * k * 0.05, -box.h * k * 0.05))
                glow.blit(ring, (0, 0))
            glow = pygame.transform.smoothscale(glow, isl.size)
            at = (int(ox) - self.rect.x, int(oy) - self.rect.y)
            self._still.blit(glow, (at[0], at[1] + isl.tile * 1.6))
            self._still.blit(isl.image, at)
            self._still_key = key
        target.blit(self._still, self.rect)

    def _water(self, target):
        """Glints on the sea, foam at the shore, and strokes that run with the rivers."""
        isl, w, tile = self.island, self.match.world, ZOOMS[self.zoom]
        ox, oy = self.origin
        view = self.rect.inflate(tile, tile)
        if getattr(isl, "wet", None) is None:
            isl.wet, isl.shore = [], []
            for t in range(w.w * w.h):
                if w.ttype[t] != WATER:
                    continue
                x, y = t % w.w, t // w.w
                run = (float(w.flowx[t]), float(w.flowy[t]))
                isl.wet.append((x, y, isl.ground(t), run, (x * 37 + y * 91) % 100 / 100.0))
                if w.level[t] == 0:
                    for sx, sy, a, b in ((-1, 0, (0, 0), (0, 1)), (0, -1, (0, 0), (1, 0)), (1, 0, (1, 0), (1, 1)), (0, 1, (0, 1), (1, 1))):
                        nx, ny = x + sx, y + sy
                        if 0 <= nx < w.w and 0 <= ny < w.h and w.level[ny * w.w + nx] > 0 and (sx + sy) < 0:
                            isl.shore.append((x, y, a, b, sx, sy, (x * 13 + y * 7) % 10 / 10.0))
        for x, y, z, run, seed in isl.wet:
            if run != (0.0, 0.0):
                for k in (0.0, 0.5):
                    p = (self.clock * 0.9 + seed + k) % 1.0
                    side = 0.32 + 0.36 * ((seed * 7 + k * 2) % 1.0)
                    a = (x + (p if run[0] > 0 else 1 - p if run[0] < 0 else side), y + (p if run[1] > 0 else 1 - p if run[1] < 0 else side))
                    b = (a[0] - run[0] * 0.24, a[1] - run[1] * 0.24)
                    p0, p1 = isl.point(*a, z), isl.point(*b, z)
                    if view.collidepoint(p0[0] + ox, p0[1] + oy):
                        pygame.draw.aaline(target, (214, 246, 252), (p0[0] + ox, p0[1] + oy), (p1[0] + ox, p1[1] + oy))
            elif seed < 0.30:
                p = math.sin(self.clock * 0.9 + seed * 60)
                if p > 0.2:
                    cx, cy = isl.point(x + 0.5, y + 0.5, z)
                    cx, cy, r = cx + ox, cy + oy, tile * 0.16 * p
                    if view.collidepoint(cx, cy):
                        pygame.draw.aaline(target, (118, 200, 222), (cx - r, cy), (cx + r, cy))
        for x, y, a, b, sx, sy, seed in isl.shore:
            off = 0.10 + 0.07 * math.sin(self.clock * 1.5 + seed * 6)
            z = -0.38
            p0, p1 = isl.point(x + a[0] - sx * off, y + a[1] - sy * off, z), isl.point(x + b[0] - sx * off, y + b[1] - sy * off, z)
            if view.collidepoint(p0[0] + ox, p0[1] + oy):
                pygame.draw.aaline(target, (206, 240, 246), (p0[0] + ox, p0[1] + oy), (p1[0] + ox, p1[1] + oy))

    def _collect(self):
        """Turn what happened in the simulation into short-lived effects."""
        for kind, i, x, y, amount in self.match.events:
            if kind == "grew":
                self.sprouting[(int(x), int(y))] = self.clock
            elif len(self.effects) < 60:
                self.effects.append([kind, i, x, y, amount, 0.0])
        self.match.events.clear()
        if len(self.sprouting) > 200:
            self.sprouting.clear()

    def _bodies(self, target, blend):
        world, match, isl, tile = self.match.world, self.match, self.island, ZOOMS[self.zoom]
        ox, oy = self.origin
        things = []
        for x, y in zip(world.foodx, world.foody):
            if x >= 0:
                things.append((x + y + 1.0, 0, int(x), int(y), None))
        for i in range(world.agents):
            x, y = match.position(i, blend)
            things.append((x + y, 1, x, y, i))
        things.sort(key=lambda t: t[:2])
        for _, _, x, y, i in things:
            if i is None:
                cx, cy = x + 0.5, y + 0.5
                age = self.clock - self.sprouting.get((x, y), -9.0)
                size = 1.0 if age > 0.5 else round(0.2 + 0.8 * math.sin(min(1.0, age / 0.5) * math.pi * 0.62) / 0.93, 1)
                image = sprites.bush(tile, min(1.1, size))
                sx, sy = isl.point(cx, cy, self.height(x, y))
                rect = image.get_rect(midbottom=(round(sx + ox), round(sy + oy + tile * 0.10)))
                pad = sprites.shadow(int(tile * 0.5))
                target.blit(pad, pad.get_rect(center=(round(sx + ox + tile * 0.04), round(sy + oy + tile * 0.03))))
                target.blit(image, rect)
                self._hide(target, rect, x, y, ox, oy)
                continue
            tx, ty = min(world.w - 1, int(x)), min(world.h - 1, int(y))
            t = ty * world.w + tx
            z = isl.ground(t)
            sx, sy = isl.point(x, y, z)
            sx, sy = sx + ox, sy + oy
            act = int(world.last_action[i])
            moving = match.before[0][i] != world.px[i] or match.before[1][i] != world.py[i]
            if act:
                self.facing[i] = act
            wet = world.ttype[t] == WATER
            still = not moving or not act
            frame = 0 if still else int(self.clock * 11 + i * 1.7) % sprites.FRAMES
            image = sprites.forager(TEAMS[match.minds[i]], tile, self.facing[i], frame, wet)
            rect = image.get_rect(midbottom=(round(sx), round(sy + tile * 0.10)))
            if not wet:
                pad = sprites.shadow(int(tile * 0.56))
                target.blit(pad, pad.get_rect(center=(round(sx + tile * 0.05), round(sy + tile * 0.02))))
            if i == self.selected:
                box = pygame.Rect(0, 0, tile * 0.86, tile * 0.43)
                box.center = (sx, sy)
                pygame.draw.ellipse(target, (255, 255, 255), box, 2)
            target.blit(image, rect)
            self._hide(target, rect, tx, ty, ox, oy)
            self._energy(target, i, sx, rect.top, tile)

    def _hide(self, target, rect, x, y, ox, oy):
        """Redraw higher ground that stands between this sprite and the viewer."""
        w, isl = self.match.world, self.island
        here = isl.ground(y * w.w + x)
        for a in range(0, 5):
            for b in range(0, 5):
                if a + b == 0 or abs(a - b) > 1 or x + a >= w.w or y + b >= w.h:
                    continue
                up = isl.ground((y + b) * w.w + x + a) - here
                if up * isl.rise > (a + b - 1) * isl.quarter and up > 0.5:
                    box, piece = isl.cut(x + a, y + b)
                    at = box.move(int(ox), int(oy))
                    both = at.clip(rect)
                    if both:
                        target.blit(piece, both, both.move(-at.x, -at.y))

    def _energy(self, target, i, x, top, tile):
        if tile < 24 and i != self.selected:
            return
        share = float(self.match.world.energy[i]) / 100.0
        w, h = max(12, int(tile * 0.52)), max(3, tile // 12)
        box = pygame.Rect(round(x - w / 2), round(top - h - 2), w, h)
        pygame.draw.rect(target, (12, 18, 34), box.inflate(2, 2), border_radius=h)
        fill = box.copy()
        fill.w = max(1, round(w * share))
        pygame.draw.rect(target, mix(BAD, GOOD, (share - 0.1) / 0.35), fill, border_radius=h)

    def _float(self, target, dt):
        """Bites, deaths and births, drifting up and fading."""
        tile = ZOOMS[self.zoom]
        for e in self.effects:
            kind, i, x, y, amount, age = e
            e[5] += dt
            sx, sy = self.screen(x, y, self.height(x, y))
            colour = TEAMS[self.match.minds[i]]
            if kind == "ate":
                for k in range(5):
                    a = k * math.tau / 5 + i
                    r = tile * (0.12 + 0.55 * age)
                    q = (sx + math.cos(a) * r, sy - tile * 0.4 + math.sin(a) * r * 0.6 + tile * 1.1 * age * age)
                    pygame.draw.circle(target, FOOD, q, max(1.0, tile * 0.06 * (1 - age)))
            elif kind == "starved" or kind == "old":
                r = tile * (0.2 + 0.5 * age)
                c = mix(colour, (255, 255, 255), 0.4)
                ghost = pygame.Rect(0, 0, 2 * r, r)
                ghost.center = (sx, sy)
                pygame.draw.ellipse(target, c, ghost, max(1, int(3 * (1 - age))))
                if tile >= 28:
                    text(target, "starved" if kind == "starved" else "old age", (sx, sy - tile * (0.7 + 0.7 * age)), 12, TEXT, True, "center")
            elif kind == "born":
                r = tile * 0.7 * (1 - age)
                ring = pygame.Rect(0, 0, 2 * r, r)
                ring.center = (sx, sy)
                if r > 2:
                    pygame.draw.ellipse(target, colour, ring, 2)
        self.effects = [e for e in self.effects if e[5] < 1.0]

    # --- what a mind perceives and decides ---------------------------------------
    def _senses(self, target, blend):
        world, isl, i, tile = self.match.world, self.island, self.selected, ZOOMS[self.zoom]
        ox, oy = self.origin
        x0, y0 = int(world.px[i]), int(world.py[i])
        key = (x0, y0, tile, id(self.match))
        if key != self._sight_key:
            self._sight_key, self._sight = key, self._paint_sight(x0, y0)
        at, image = self._sight
        target.blit(image, (at[0] + ox, at[1] + oy))

        # Where it has been.
        trail = list(self.match.trail[i])[::4]
        if len(trail) > 1:
            pts = [self.screen(x, y, self.height(x, y) + 0.05) for x, y in trail]
            for k, (a, b) in enumerate(zip(pts, pts[1:])):
                pygame.draw.line(target, mix((60, 84, 90), (255, 255, 255), k / len(pts)), a, b, 2)

        x, y = self.match.position(i, blend)
        me = self.screen(x, y, self.height(x, y) + 0.1)
        colour = TEAMS[self.match.minds[i]]
        # Food in sight.
        for fx, fy in zip(world.foodx, world.foody):
            if fx < 0:
                continue
            ex, ey = fx + 0.5 - world.px[i], fy + 0.5 - world.py[i]
            if ex * ex + ey * ey <= SIGHT * SIGHT and can_see(world.w, world.level, x0, y0, int(fx), int(fy)):
                spot = self.screen(fx + 0.5, fy + 0.5, self.height(fx, fy))
                ring = pygame.Rect(0, 0, tile * 0.8, tile * 0.4)
                ring.center = spot
                pygame.draw.ellipse(target, (255, 214, 120), ring, 2)
        # The nine options, as long as they are likely.
        for a in range(1, 9):
            p = float(self.match.probs[i][a])
            if p < 0.02:
                continue
            reach = 0.55 + 1.5 * p
            tip = (x + DX[a] * reach, y + DY[a] * reach)
            z = self.height(x, y) + 0.1
            end = self.screen(*tip, z)
            self._arrow(target, me, end, mix((40, 48, 80), (255, 255, 255), 0.35 + 0.65 * p), max(2, int(tile * 0.05 + 4 * p)))
        if self.match.probs[i][0] > 0.02:
            r = tile * (0.10 + 0.32 * float(self.match.probs[i][0]))
            spot = pygame.Rect(0, 0, 2 * r, r)
            spot.center = me
            pygame.draw.ellipse(target, colour, spot)
            pygame.draw.ellipse(target, (255, 255, 255), spot, 1)

    def _arrow(self, target, a, b, colour, width):
        dx, dy = b[0] - a[0], b[1] - a[1]
        n = math.hypot(dx, dy)
        if n < 4:
            return
        ux, uy = dx / n, dy / n
        head = width * 1.9
        neck = (b[0] - ux * head, b[1] - uy * head)
        pygame.draw.line(target, colour, a, neck, width)
        pygame.draw.polygon(target, colour, [b, (neck[0] - uy * head * 0.7, neck[1] + ux * head * 0.7),
                                             (neck[0] + uy * head * 0.7, neck[1] - ux * head * 0.7)])

    def _paint_sight(self, x0, y0):
        """Darken what agent cannot see within its range; outline the close-up it gets in detail."""
        w, isl = self.match.world, self.island
        seen, hidden = [], []
        for dy in range(-SIGHT, SIGHT + 1):
            for dx in range(-SIGHT, SIGHT + 1):
                x, y = x0 + dx, y0 + dy
                if 0 <= x < w.w and 0 <= y < w.h and dx * dx + dy * dy <= SIGHT * SIGHT:
                    (seen if can_see(w.w, w.level, x0, y0, x, y) else hidden).append((x, y))
        def corners(x, y):
            z = isl.ground(y * w.w + x)
            return [isl.point(a, b, z) for a, b in ((x, y), (x + 1, y), (x + 1, y + 1), (x, y + 1))]
        every = [p for x, y in seen + hidden for p in corners(x, y)]
        left, top = min(p[0] for p in every) - 2, min(p[1] for p in every) - 2
        size = (int(max(p[0] for p in every) - left) + 4, int(max(p[1] for p in every) - top) + 4)
        image = pygame.Surface(size, pygame.SRCALPHA)
        for group, colour in ((hidden, (8, 14, 34, 96)), (seen, (255, 255, 255, 30))):
            for x, y in group:
                pygame.draw.polygon(image, colour, [(a - left, b - top) for a, b in corners(x, y)])
        for x, y in seen + hidden:
            c = [(a - left, b - top) for a, b in corners(x, y)]
            dx, dy = x - x0, y - y0
            if abs(dx) <= WINDOW and abs(dy) <= WINDOW:
                for hit, a, b in ((dy == -WINDOW, 0, 1), (dx == WINDOW, 1, 2), (dy == WINDOW, 3, 2), (dx == -WINDOW, 0, 3)):
                    if hit:
                        pygame.draw.line(image, (*ACCENT, 230), c[a], c[b], 2)
        return (left, top), image
