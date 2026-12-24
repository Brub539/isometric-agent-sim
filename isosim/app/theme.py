"""Colours and type, in one place."""
from pathlib import Path

import pygame

INK = (11, 18, 32)
PANEL = (17, 26, 43)
CARD = (25, 37, 58)
CARD_HI = (36, 51, 77)
LINE = (47, 64, 92)
TEXT = (232, 238, 247)
MUTED = (150, 166, 191)
FAINT = (98, 115, 143)
ACCENT = (94, 214, 196)
GOOD = (109, 211, 126)
BAD = (240, 98, 98)
FOOD = (255, 92, 92)

SKY_TOP, SKY_LOW = (18, 30, 52), (44, 84, 108)

# Learned, Greedy, Planner, Random. Told apart by lightness as well as hue.
TEAMS = ((139, 108, 255), (255, 146, 60), (70, 208, 214), (188, 196, 208))

ASSETS = Path(__file__).resolve().parent.parent / "assets"
_fonts = {}


def font(size, bold=False):
    key = (int(size), bold)
    if key not in _fonts:
        name = "Inter-SemiBold.ttf" if bold else "Inter-Regular.ttf"
        _fonts[key] = pygame.font.Font(str(ASSETS / name), int(size))
    return _fonts[key]


def forget_fonts():
    """Fonts die with pygame.quit(); a second app in the same process needs fresh ones."""
    _fonts.clear()


def mix(a, b, t):
    t = 0.0 if t < 0 else 1.0 if t > 1 else t
    return tuple(int(a[i] + (b[i] - a[i]) * t) for i in range(3))


_text = {}


def text(surface, words, pos, size=14, color=TEXT, bold=False, align="left"):
    """Draw a line of text; returns its rectangle. Rendered lines are kept for reuse."""
    key = (words, size, color, bold)
    image = _text.get(key)
    if image is None:
        if len(_text) > 1500:
            _text.clear()
        image = _text[key] = font(size, bold).render(words, True, color)
    rect = image.get_rect(topleft=pos)
    if align == "center":
        rect.midtop = pos
    elif align == "right":
        rect.topright = pos
    surface.blit(image, rect)
    return rect
