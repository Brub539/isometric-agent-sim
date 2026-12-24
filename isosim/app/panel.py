"""The right-hand panel: how the network learned, who is winning, and one mind in detail."""
import math

import pygame

from .. import heuristics
from ..rules import (CELLS, MAX_AGE, SEEN_AGENTS, SEEN_FOOD, SEEN_HEIGHT, SEEN_SLOW, SIDE, TERRAIN_NAMES,
                     WATER, capacity)
from .theme import (ACCENT, BAD, CARD, CARD_HI, FAINT, FOOD, GOOD, INK, LINE, MUTED, PANEL, TEAMS, TEXT,
                    mix, text)

WIDTH = 372
PAD = 14


def short(n):
    n = float(n)
    for unit, size in (("B", 1e9), ("M", 1e6), ("k", 1e3)):
        if n >= size * 0.9995:
            v = n / size
            return f"{v:.0f}{unit}" if v >= 10 or abs(v - round(v)) < 0.05 else f"{v:.1f}{unit}"
    return f"{n:.0f}"


class Panel:
    def __init__(self):
        self.hot = []          # (rectangle, action, argument), rebuilt with every repaint

    def card(self, s, x, y, w, h, title, note=None):
        pygame.draw.rect(s, CARD, (x, y, w, h), border_radius=10)
        text(s, title, (x + PAD, y + 11), 13, TEXT, True)
        if note:
            text(s, note, (x + w - PAD, y + 12), 12, MUTED, align="right")
        return pygame.Rect(x + PAD, y + 36, w - 2 * PAD, h - 36 - PAD)

    def paint(self, s, app):
        self.hot = []
        s.fill(PANEL)
        w = s.get_width()
        text(s, "Isosim", (16, 12), 20, TEXT, True)
        text(s, f"Island {app.match.seed_name}", (w - 16, 11), 12, MUTED, align="right")
        text(s, f"tick {app.match.world.tick:,}", (w - 16, 27), 12, FAINT, align="right")
        y, x, inner = 52, 10, w - 20
        y = self.learning(s, app, x, y, inner) + 8
        y = self.score(s, app, x, y, inner) + 8
        self.mind(s, app, x, y, inner, s.get_height() - y - 10)

    # --- how it learned --------------------------------------------------------
    def learning(self, s, app, x, y, w):
        live = app.trainer
        h = 196
        if live:
            box = self.card(s, x, y, w, h, "Training now, from scratch", f"{short(live.steps)} decisions")
            points, chosen = live.curve, None
        else:
            net = app.networks[app.brain]
            box = self.card(s, x, y, w, h, "Practice", "untrained" if net.steps == 0 else f"{short(net.steps)} decisions")
            points, chosen = app.curve, app.brain
        marks = app.baselines
        plot = pygame.Rect(box.x + 26, box.y + 2, box.w - 26, box.h - 48)
        high = max([p[1] for p in points] + list(marks.values()) + [400]) * 1.10
        def at(k, v):
            n = max(1, len(points) - 1)
            return plot.x + 8 + (plot.w - 24) * k / n, plot.bottom - plot.h * v / high
        grid = 200 if high < 900 else 400
        for v in range(0, int(high), grid):
            yy = at(0, v)[1]
            pygame.draw.line(s, LINE, (plot.x, yy), (plot.right, yy))
            text(s, str(v), (plot.x - 5, yy - 8), 11, FAINT, align="right")
        taken = []
        for kind, value in sorted(marks.items(), key=lambda m: -m[1]):
            yy = at(0, value)[1]
            for d in range(int(plot.x), int(plot.right), 7):
                pygame.draw.line(s, TEAMS[kind], (d, yy), (min(d + 3, plot.right), yy))
            ty = yy - 15
            while any(abs(ty - o) < 13 for o in taken):
                ty += 13
            taken.append(ty)
            text(s, heuristics.NAMES[kind], (plot.x + 3, ty), 11, TEAMS[kind])
        if len(points) > 1:
            pts = [at(k, p[1]) for k, p in enumerate(points)]
            pygame.draw.lines(s, TEAMS[0], False, pts, 3)
        if live:
            if points:
                pygame.draw.circle(s, (255, 255, 255), at(len(points) - 1, points[-1][1]), 5)
            text(s, "average life, in ticks, on islands it never trains on", (box.x, box.bottom - 40), 11, FAINT)
            self.button(s, pygame.Rect(box.x, box.bottom - 22, box.w, 24), "Stop and go back to the finished brain", "train")
            return y + h
        for k, p in enumerate(points):
            c = at(k, p[1])
            on = k == chosen
            pygame.draw.circle(s, (255, 255, 255) if on else TEAMS[0], c, 6 if on else 4)
            if on:
                pygame.draw.circle(s, TEAMS[0], c, 3)
            slot = pygame.Rect(0, plot.y, plot.w / len(points), plot.h + 18)
            slot.centerx = int(c[0])
            self.hot.append((slot, "brain", k))
            if k % 2 == 0 or len(points) < 8:
                text(s, short(p[0]), (c[0], plot.bottom + 3), 11, TEXT if on else FAINT, align="center")
        half = (box.w - 8) // 2
        text(s, "Pick a point to give them that brain", (box.x, box.bottom - 16), 11, FAINT)
        if app.can_train:
            self.button(s, pygame.Rect(box.right - half + 26, box.bottom - 20, half - 26, 24), "Train live", "train", accent=True)
        return y + h

    def button(self, s, rect, label, action, arg=None, accent=False):
        over = rect.collidepoint(self.mouse)
        fill = mix(ACCENT, (0, 0, 0), 0.0 if over else 0.12) if accent else (CARD_HI if not over else LINE)
        pygame.draw.rect(s, fill, rect, border_radius=7)
        text(s, label, (rect.centerx, rect.centery - 8), 12, INK if accent else TEXT, True, "center")
        self.hot.append((rect, action, arg))

    # --- who is winning ----------------------------------------------------------
    def score(self, s, app, x, y, w):
        teams = app.match.teams
        h = 62 + 27 * len(teams)
        box = self.card(s, x, y, w, h, "On this island")
        text(s, "avg life", (box.right - 96, box.y - 24), 11, FAINT, align="right")
        text(s, "eaten / 100", (box.right, box.y - 24), 11, FAINT, align="right")
        top = max([app.match.tally[t].lifespan or 0 for t in teams] + [300])
        for k, kind in enumerate(teams):
            yy = box.y + k * 27
            tally = app.match.tally[kind]
            text(s, heuristics.NAMES[kind], (box.x, yy), 13, TEAMS[kind], True)
            bar = pygame.Rect(box.x + 66, yy + 5, 116, 8)
            pygame.draw.rect(s, INK, bar, border_radius=4)
            if tally.lifespan:
                fill = bar.copy()
                fill.w = max(4, int(bar.w * tally.lifespan / top))
                pygame.draw.rect(s, TEAMS[kind], fill, border_radius=4)
            text(s, f"{tally.lifespan:.0f}" if tally.lifespan else "...", (box.right - 96, yy), 13, TEXT, True, "right")
            text(s, f"{tally.intake:.0f}", (box.right, yy), 13, TEXT, align="right")
        done = sum(len(app.match.tally[t].lives) for t in teams)
        note = f"from the last {done} finished lives" if done else "waiting for the first lives to end"
        text(s, note, (box.x, box.y + 27 * len(teams) - 1), 11, FAINT)
        return y + h

    # --- one mind ------------------------------------------------------------------
    def mind(self, s, app, x, y, w, h):
        i, m = app.scene.selected, app.match
        if i is None:
            box = self.card(s, x, y, w, 74, "Look inside a mind")
            text(s, "Click a forager to see what it sees,", (box.x, box.y - 2), 12, MUTED)
            text(s, "what it is about to do, and how it is ageing.", (box.x, box.y + 14), 12, MUTED)
            return
        kind, world = m.minds[i], m.world
        t = int(world.py[i]) * world.w + int(world.px[i])
        box = self.card(s, x, y, w, h, f"Forager {i + 1}", None)
        text(s, heuristics.NAMES[kind], (box.right, box.y - 24), 13, TEAMS[kind], True, "right")

        # Body: the energy it has against the energy its age allows.
        spare = h - 36 - PAD - 24 - 172
        if spare < 50:
            return
        room = min(110, spare)
        self.life(s, pygame.Rect(box.x, box.y, box.w, room), m, i)
        yy = box.y + room + 28
        text(s, "Sees", (box.x, yy), 12, MUTED, True)
        text(s, "Decides", (box.x + 186, yy), 12, MUTED, True)
        self.eye(s, box.x, yy + 38, m.obs[i])
        self.compass(s, pygame.Rect(box.x + 186, yy + 34, 142, 84), m.probs[i], TEAMS[kind])
        yy += 142
        here = TERRAIN_NAMES[int(world.ttype[t])]
        words = "swimming" if world.ttype[t] == WATER and m.actions[i] else f"resting on {here.lower()}" if m.actions[i] == 0 else f"walking on {here.lower()}"
        text(s, words, (box.x, yy), 12, TEXT)
        best = max(range(9), key=lambda a: m.probs[i][a])
        text(s, f"{100 * m.probs[i][best]:.0f}% sure", (box.right, yy), 12, TEXT, align="right")
        yy += 26
        if kind == heuristics.LEARNED and box.bottom - yy > 58:
            self.outlook(s, pygame.Rect(box.x, yy + 20, box.w, min(76, box.bottom - yy - 20)), m, i)

    def outlook(self, s, r, m, i):
        """The value the critic puts on the present moment, over the last thirty seconds."""
        text(s, "Expects", (r.x, r.y - 20), 12, MUTED, True)
        text(s, f"{m.values[i]:+.2f} reward to come", (r.right, r.y - 20), 12, TEXT, align="right")
        pygame.draw.rect(s, INK, r, border_radius=6)
        log = list(m.value_log[i])
        low, high = min(log + [-1.0]), max(log + [3.0])
        def at(k, v):
            return r.x + 4 + (r.w - 8) * k / 299, r.bottom - 4 - (r.h - 8) * (v - low) / (high - low)
        zero = at(0, 0.0)[1]
        pygame.draw.line(s, LINE, (r.x + 4, zero), (r.right - 4, zero))
        if len(log) > 1:
            pygame.draw.lines(s, TEAMS[0], False, [at(300 - len(log) + k, v) for k, v in enumerate(log)], 2)

    def life(self, s, r, m, i):
        """Energy over one life. The curve is the most this body can hold at each age."""
        pygame.draw.rect(s, INK, r, border_radius=6)
        def at(age, e):
            return r.x + 4 + (r.w - 8) * age / MAX_AGE, r.bottom - 3 - (r.h - 8) * e / 105.0
        cap = [at(a, capacity(a)) for a in range(0, MAX_AGE + 1, 50)]
        pygame.draw.polygon(s, (22, 34, 56), [(cap[0][0], r.bottom - 3), *cap, (cap[-1][0], r.bottom - 3)])
        pygame.draw.aalines(s, FAINT, False, cap)
        world, log = m.world, m.energy_log[i]
        age, energy = int(world.age[i]), float(world.energy[i])
        first = age - len(log) + 1
        step = max(1, len(log) // 160)
        pts = [at(first + k, log[k]) for k in range(0, len(log), step)] + [at(age, energy)]
        if len(pts) > 1:
            pygame.draw.aalines(s, TEAMS[m.minds[i]], False, pts)
            pygame.draw.lines(s, TEAMS[m.minds[i]], False, pts, 2)
        pygame.draw.circle(s, (255, 255, 255), at(age, energy), 4)
        text(s, "energy", (r.x + 7, r.y + 4), 11, FAINT)
        text(s, f"energy {energy:.0f} of {capacity(age):.0f}", (r.x, r.bottom + 4), 12, TEXT if energy > 20 else BAD)
        text(s, f"age {age} of {MAX_AGE}", (r.right, r.bottom + 4), 12, TEXT, align="right")

    def eye(self, s, x, y, obs):
        """The 9x9 close-up exactly as the network receives it, laid out like the map."""
        half, quarter, rise = 9.0, 4.5, 4.0
        up, slow = obs[SEEN_HEIGHT:SEEN_HEIGHT + CELLS], obs[SEEN_SLOW:SEEN_SLOW + CELLS]
        food, other = obs[SEEN_FOOD:SEEN_FOOD + CELLS], obs[SEEN_AGENTS:SEEN_AGENTS + CELLS]
        ox, oy = x + SIDE * half, y
        for d in range(2 * SIDE - 1):
            for cx in range(max(0, d - SIDE + 1), min(SIDE, d + 1)):
                cy = d - cx
                c = cy * SIDE + cx
                v = float(up[c])
                sx, sy = ox + (cx - cy) * half, oy + (cx + cy) * quarter - v * 4 * rise
                colour = mix((92, 108, 140), (238, 242, 248), v) if v > 0 else mix((92, 108, 140), (40, 52, 84), -v)
                if slow[c] > 0.6 and v < 1.0:                       # water
                    colour = mix(colour, (52, 160, 206), 0.75)
                if cx == cy == SIDE // 2:
                    colour = ACCENT
                foot = oy + (cx + cy) * quarter + 4 * rise + 2 * quarter
                pygame.draw.polygon(s, mix(colour, INK, 0.45), [(sx - half, sy + quarter), (sx, sy + 2 * quarter), (sx, foot), (sx - half, foot - quarter)])
                pygame.draw.polygon(s, mix(colour, INK, 0.62), [(sx + half, sy + quarter), (sx, sy + 2 * quarter), (sx, foot), (sx + half, foot - quarter)])
                pygame.draw.polygon(s, colour, [(sx, sy), (sx + half, sy + quarter), (sx, sy + 2 * quarter), (sx - half, sy + quarter)])
                pygame.draw.polygon(s, mix(colour, INK, 0.25), [(sx, sy), (sx + half, sy + quarter), (sx, sy + 2 * quarter), (sx - half, sy + quarter)], 1)
                if food[c]:
                    pygame.draw.circle(s, FOOD, (sx, sy + quarter - 2), 4.5)
                if other[c]:
                    pygame.draw.circle(s, INK, (sx, sy + quarter - 2), 4.5)
                    pygame.draw.circle(s, TEXT, (sx, sy + quarter - 2), 3)

    def compass(self, s, r, probs, colour):
        """The nine action probabilities, pointing the way they would go on the map."""
        c = r.center
        rx, ry = r.w / 2, r.h / 2
        def to(ang, k):
            u, v = math.cos(ang), math.sin(ang)
            return c[0] + (u - v) * 0.7071 * rx * k, c[1] + (u + v) * 0.7071 * ry * k
        pygame.draw.ellipse(s, INK, r)
        for a in range(1, 9):
            p, ang = float(probs[a]), (a - 1) * math.pi / 4
            pygame.draw.line(s, LINE, to(ang, 0.28), to(ang, 0.94))
            if p > 0.01:
                n = 0.30 + 0.62 * p
                wide = 0.27
                pygame.draw.polygon(s, colour, [to(ang - wide, 0.26), to(ang - wide, n), to(ang, n + 0.05), to(ang + wide, n), to(ang + wide, 0.26)])
        core = pygame.Rect(0, 0, r.w * 0.27, r.h * 0.27)
        core.center = c
        pygame.draw.ellipse(s, mix(CARD_HI, colour, float(probs[0])), core)
        text(s, "rest", (c[0], c[1] - 7), 11, TEXT, align="center")

    mouse = (-1, -1)
