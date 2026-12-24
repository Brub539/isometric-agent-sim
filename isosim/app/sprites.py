"""Foragers and food, drawn from shapes at four times their size and scaled down."""
import math

import pygame

from .theme import FOOD, mix

BIG = 4
FRAMES = 6
_cache = {}


def forget():
    _cache.clear()


def _shrink(big, size):
    return pygame.transform.smoothscale(big, size).convert_alpha()


def shadow(width):
    key = ("shadow", width)
    if key not in _cache:
        w, h = width * BIG, width * BIG // 2
        s = pygame.Surface((w, h), pygame.SRCALPHA)
        for k in range(6):
            r = pygame.Rect(0, 0, w * (1 - k * 0.1), h * (1 - k * 0.1))
            r.center = (w // 2, h // 2)
            pygame.draw.ellipse(s, (8, 16, 36, 24 + 16 * k), r)
        _cache[key] = _shrink(s, (width, width // 2))
    return _cache[key]


def forager(colour, tile, facing, frame, swimming=False):
    """``facing`` is an action number: 0 looks at the viewer, 1-8 along that compass step.

    Returns the picture; its feet are at the middle of the bottom edge.
    """
    key = (colour, tile, facing, frame, swimming)
    if key in _cache:
        return _cache[key]
    w, h = int(tile * 0.78), int(tile * 1.06)
    W, H = w * BIG, h * BIG
    s = pygame.Surface((W, H), pygame.SRCALPHA)
    phase = frame / FRAMES * math.tau
    walking = facing > 0
    bob = abs(math.sin(phase)) * H * 0.05 if walking else 0.0
    # On screen, +x runs right and down, +y left and down.
    angle = (facing - 1) * math.pi / 4 if walking else math.pi / 4
    look = (math.cos(angle) - math.sin(angle), (math.cos(angle) + math.sin(angle)) / 2)
    dark, light = mix(colour, (14, 16, 44), 0.42), mix(colour, (255, 255, 255), 0.34)

    foot = H * 0.94
    if not swimming:
        for side in (-1, 1):
            step = math.sin(phase + (0 if side > 0 else math.pi)) * W * 0.09 if walking else 0
            x = W / 2 + side * W * 0.15 + step * look[0]
            lift = max(0.0, math.cos(phase + (0 if side > 0 else math.pi))) * H * 0.04 if walking else 0
            pygame.draw.ellipse(s, dark, (x - W * 0.12, foot - H * 0.09 - lift, W * 0.24, H * 0.11))
    body = pygame.Rect(W * 0.13, H * 0.12 - bob, W * 0.74, H * 0.76)
    radius = int(W * 0.36)
    pygame.draw.rect(s, dark, body.inflate(W * 0.05, W * 0.05), border_radius=radius + 4)
    pygame.draw.rect(s, colour, body, border_radius=radius)
    # Belly shade and a highlight from the sun on the left.
    low = pygame.Surface((W, H), pygame.SRCALPHA)
    pygame.draw.rect(low, (*mix(colour, (14, 16, 44), 0.24), 255), body, border_radius=radius)
    pygame.draw.ellipse(low, (0, 0, 0, 0), (body.x - W * 0.16, body.y - H * 0.18, W * 0.86, H * 0.80))
    s.blit(low, (0, 0))
    pygame.draw.ellipse(s, light, (body.x + W * 0.11, body.y + H * 0.06, W * 0.20, H * 0.13))
    # An antenna tells front from back when the eyes are hidden.
    tip = (W / 2 + look[0] * W * 0.10, H * 0.045 - bob * 0.6 + H * 0.02)
    pygame.draw.line(s, dark, (W / 2, body.y + 4), tip, BIG)
    pygame.draw.circle(s, light, tip, W * 0.055)

    if look[1] > -0.4:                       # facing us, at least sideways
        ex, ey = W / 2 + look[0] * W * 0.17, body.y + H * 0.27 + look[1] * H * 0.05
        gap = W * 0.135 * (1 - 0.35 * abs(look[0]) / 1.42)
        for side in (-1, 1):
            c = (ex + side * gap, ey)
            pygame.draw.ellipse(s, (255, 255, 255), (c[0] - W * 0.095, c[1] - H * 0.085, W * 0.19, H * 0.17))
            pygame.draw.circle(s, (20, 22, 44), (c[0] + look[0] * W * 0.032, c[1] + look[1] * H * 0.03), W * 0.056)
            pygame.draw.circle(s, (255, 255, 255), (c[0] + look[0] * W * 0.032 - W * 0.018, c[1] - H * 0.018), W * 0.02)
    if swimming:                             # only the head shows
        s.fill((0, 0, 0, 0), (0, H * 0.56, W, H))
        pygame.draw.ellipse(s, (214, 244, 250, 210), (W * 0.06, H * 0.50, W * 0.88, H * 0.12), BIG)
        s.scroll(0, int(H * 0.36))
        s.fill((0, 0, 0, 0), (0, 0, W, H * 0.36))
    _cache[key] = _shrink(s, (w, h))
    return _cache[key]


def bush(tile, size=1.0):
    """A berry bush: one unit of food."""
    key = ("bush", tile, round(size * 10))
    if key not in _cache:
        w = max(4, int(tile * 0.62 * size))
        W = w * BIG
        s = pygame.Surface((W, W), pygame.SRCALPHA)
        leaf, leaf_dark, leaf_light = (38, 120, 78), (18, 74, 60), (92, 178, 104)
        blobs = ((0.30, 0.66, 0.24), (0.70, 0.66, 0.24), (0.50, 0.48, 0.29), (0.50, 0.74, 0.25))
        for x, y, r in blobs:
            pygame.draw.circle(s, leaf_dark, (W * x, W * y), W * (r + 0.025))
        for x, y, r in blobs:
            pygame.draw.circle(s, leaf, (W * x, W * y), W * r)
        for x, y, r in blobs[:3]:
            pygame.draw.circle(s, leaf_light, (W * (x - r * 0.35), W * (y - r * 0.40)), W * r * 0.42)
        for x, y in ((0.30, 0.62), (0.52, 0.42), (0.71, 0.60), (0.50, 0.72), (0.38, 0.80), (0.66, 0.80)):
            pygame.draw.circle(s, (120, 20, 44), (W * x, W * y), W * 0.088)
            pygame.draw.circle(s, FOOD, (W * x, W * y), W * 0.070)
            pygame.draw.circle(s, (255, 214, 204), (W * (x - 0.022), W * (y - 0.026)), W * 0.022)
        _cache[key] = _shrink(s, (w, w))
    return _cache[key]
