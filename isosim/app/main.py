"""The window: input, timing and layout."""
import os
import time

import pygame

from .. import engine, heuristics, policy
from . import sprites, theme
from .live import LiveTrainer
from .match import MATCHUPS, Match
from .panel import WIDTH, Panel
from .scene import Scene
from .theme import ACCENT, CARD_HI, INK, LINE, MUTED, PANEL, TEXT, mix, text

SPEEDS = (1, 2, 4, 8, 16, 32)
TICKS_PER_SECOND = 10
SMALLEST = (900, 640)

HELP = (
    ("Click a forager", "look inside its mind"),
    ("Drag, arrows", "move the camera"),
    ("Wheel, + and -", "zoom"),
    ("Space", "pause"),
    (".", "one tick, while paused"),
    ("[ and ]", "slower, faster"),
    ("N", "new island"),
    ("R", "same island again"),
    ("M", "next match-up"),
    ("Left, right on the curve: B, Shift+B", "more practice, less practice"),
    ("T", "train live, needs the Rust engine"),
    ("V", "show or hide what it sees"),
    ("F", "follow, C to centre the island"),
    ("Tab", "next forager"),
    ("H", "close this"),
)


class App:
    def __init__(self, size=None, seed=1, matchup=0, model=None):
        pygame.display.init()
        pygame.font.init()             # no pygame.init(): it would open an audio device we never use
        pygame.display.set_caption("Isosim: learned foragers")
        if size is None:
            desk = pygame.display.get_desktop_sizes()[0]
            size = (min(1440, desk[0] - 40), min(900, desk[1] - 90))
        size = (max(SMALLEST[0], size[0]), max(SMALLEST[1], size[1]))
        self.window = pygame.display.set_mode(size, pygame.RESIZABLE)
        self.networks, self.info = policy.load(model)
        self.curve = [tuple(p) for p in self.info["curve"]]
        self.baselines = {heuristics.NAMES.index(k): v for k, v in self.info["baselines"].items()}
        self.can_train = engine.rust is not None
        self.trainer = None
        self.brain = len(self.networks) - 1
        self.matchup, self.seed = matchup, seed
        self.paused, self.speed, self.help = False, 0, False
        self.blend, self.owed, self.fps = 0.0, 0.0, 0.0
        self.toast, self.toast_until = None, 0.0
        self.scene, self.panel = Scene((0, 0, 100, 100)), Panel()
        self.pressed = self.dragged = None
        self.running = True
        self.layout()
        self.start()

    # --- state ---------------------------------------------------------------------
    @property
    def network(self):
        live = self.trainer.network if self.trainer else None
        return live or self.networks[0 if self.trainer else self.brain]

    def start(self, fresh=True):
        self.match = Match(engine.TEST + (1 << 40) + self.seed, MATCHUPS[self.matchup][1], self.network)
        self.match.seed_name = str(self.seed)
        self.blend = self.owed = 0.0
        self.scene.show(self.match)
        self.panel_due = 0.0

    def say(self, words):
        self.toast, self.toast_until = words, time.monotonic() + 2.6

    def do(self, action, arg=None):
        """Everything a key or a button can ask for."""
        if action == "pause":
            self.paused = not self.paused
        elif action == "speed":
            self.speed = max(0, min(len(SPEEDS) - 1, arg))
        elif action == "tick":
            self.paused = True
            self.match.tick()
            self.blend = 1.0
        elif action == "new":
            self.seed += 1
            self.start()
        elif action == "again":
            self.start()
        elif action == "match":
            self.matchup = (self.matchup + (1 if arg is None else arg)) % len(MATCHUPS)
            self.start()
            self.say(MATCHUPS[self.matchup][0])
        elif action == "brain" and not self.trainer:
            self.brain = max(0, min(len(self.networks) - 1, arg))
            self.match.use(self.network)
        elif action == "train":
            self.toggle_training()
        elif action == "senses":
            self.scene.show_senses = not self.scene.show_senses
            if self.scene.selected is None:
                self.scene.selected = 0
        elif action == "follow":
            self.scene.selected = 0 if self.scene.selected is None else self.scene.selected
            self.scene.follow = not self.scene.follow
        elif action == "fit":
            self.scene.follow = False
            self.scene.fit()
        elif action == "zoom":
            self.scene.zoom_by(*arg)
        elif action == "select":
            self.scene.selected = arg
        elif action == "help":
            self.help = not self.help
        self.panel_due = 0.0

    def toggle_training(self):
        if self.trainer:
            self.trainer.stop()
            self.trainer = None
            self.match.use(self.network)
        elif self.can_train:
            self.trainer = LiveTrainer(self.info["training"])
            self.match.use(self.network)
            if heuristics.LEARNED in self.match.minds:
                self.say("The learned team starts over, knowing nothing")
        else:
            self.say("Live training needs the Rust engine: pip install ./engine")

    # --- input -----------------------------------------------------------------------
    def layout(self):
        w, h = self.window.get_size()
        self.scene.resize((0, 0, max(200, w - WIDTH), h))
        self.side = pygame.Rect(self.scene.rect.right, 0, w - self.scene.rect.w, h)
        self.panel_image = pygame.Surface(self.side.size).convert()
        self.panel_due = 0.0

    def handle(self, event):
        if event.type == pygame.QUIT:
            self.running = False
        elif event.type == pygame.VIDEORESIZE:
            self.window = pygame.display.get_surface()
            keep = self.scene.zoom
            self.layout()
            self.scene.fit()
            self.scene.zoom = min(keep, self.scene.zoom) if keep < self.scene.zoom else self.scene.zoom
        elif event.type == pygame.KEYDOWN:
            self.key(event)
        elif event.type == pygame.MOUSEWHEEL:
            pos = pygame.mouse.get_pos()
            if self.scene.rect.collidepoint(pos) and event.y:
                self.scene.zoom_by(1 if event.y > 0 else -1, pos)
        elif event.type == pygame.MOUSEBUTTONDOWN and event.button == 1:
            self.pressed, self.dragged = event.pos, False
        elif event.type == pygame.MOUSEMOTION and self.pressed and event.buttons[0]:
            if self.scene.rect.collidepoint(self.pressed) and not self.over_button(self.pressed):
                if self.dragged or abs(event.pos[0] - self.pressed[0]) + abs(event.pos[1] - self.pressed[1]) > 5:
                    if not self.dragged:
                        self.scene.pan(event.pos[0] - self.pressed[0], event.pos[1] - self.pressed[1])
                    else:
                        self.scene.pan(*event.rel)
                    self.dragged = True
        elif event.type == pygame.MOUSEBUTTONUP and event.button == 1:
            if self.pressed and not self.dragged:
                self.click(event.pos)
            self.pressed = self.dragged = None

    def over_button(self, pos):
        return any(r.collidepoint(pos) for r, _, _ in self.buttons) if hasattr(self, "buttons") else False

    def click(self, pos):
        if self.help:
            self.help = False
            return
        for rect, action, arg in self.buttons:
            if rect.collidepoint(pos):
                return self.do(action, arg)
        if self.side.collidepoint(pos):
            local = (pos[0] - self.side.x, pos[1] - self.side.y)
            for rect, action, arg in reversed(self.panel.hot):
                if rect.collidepoint(local):
                    return self.do(action, arg)
            return
        self.do("select", self.scene.agent_at(pos, self.blend))

    def key(self, e):
        k, shift = e.key, e.mod & pygame.KMOD_SHIFT
        plain = {pygame.K_SPACE: ("pause",), pygame.K_n: ("new",), pygame.K_r: ("again",), pygame.K_m: ("match",),
                 pygame.K_t: ("train",), pygame.K_v: ("senses",), pygame.K_f: ("follow",), pygame.K_c: ("fit",),
                 pygame.K_h: ("help",), pygame.K_F1: ("help",), pygame.K_PERIOD: ("tick",)}
        if k in plain:
            self.do(*plain[k])
        elif k == pygame.K_ESCAPE:
            if self.help:
                self.help = False
            else:
                self.do("select", None)
        elif k == pygame.K_b:
            self.do("brain", self.brain + (-1 if shift else 1))
        elif k == pygame.K_TAB:
            n, i = self.match.world.agents, self.scene.selected
            self.do("select", 0 if i is None else (i + (-1 if shift else 1)) % n)
        # Symbols go by the character typed, so they work on every keyboard layout.
        elif e.unicode in ("+", "=") and e.unicode:
            self.do("zoom", (1,))
        elif e.unicode in ("-", "_") and e.unicode:
            self.do("zoom", (-1,))
        elif e.unicode == "]" or k == pygame.K_PAGEUP:
            self.do("speed", self.speed + 1)
        elif e.unicode == "[" or k == pygame.K_PAGEDOWN:
            self.do("speed", self.speed - 1)
        elif e.unicode and e.unicode in "123456":
            self.do("speed", int(e.unicode) - 1)

    # --- one frame ---------------------------------------------------------------------
    def update(self, dt):
        keys = pygame.key.get_pressed()
        push = 620 * dt
        dx = (keys[pygame.K_LEFT] - keys[pygame.K_RIGHT]) * push
        dy = (keys[pygame.K_UP] - keys[pygame.K_DOWN]) * push
        if dx or dy:
            self.scene.pan(dx, dy)
        if self.trainer:
            if self.trainer.error:
                self.say(self.trainer.error)
                self.trainer = None
            elif self.trainer.network is not None and self.match.network is not self.trainer.network:
                self.match.network = self.trainer.network
        if self.paused:
            return
        self.owed += min(dt, 0.1) * TICKS_PER_SECOND * SPEEDS[self.speed]
        start = time.perf_counter()
        while self.owed >= 1.0:
            self.match.tick()
            self.owed -= 1.0
            if time.perf_counter() - start > 0.025:       # too fast for this machine: slow the
                self.owed = min(self.owed, 0.999)         # clock instead of the picture
                break
        self.blend = self.owed

    def draw(self, dt):
        self.scene.draw(self.window, self.blend, dt)
        now = time.monotonic()
        if now >= self.panel_due:
            mouse = pygame.mouse.get_pos()
            self.panel.mouse = (mouse[0] - self.side.x, mouse[1] - self.side.y)
            self.panel.paint(self.panel_image, self)
            self.panel_due = now + 0.066
        self.window.blit(self.panel_image, self.side)
        self.toolbar()
        if self.toast and now < self.toast_until:
            self.banner(self.toast)
        if self.help:
            self.helpsheet()

    def toolbar(self):
        area, mouse = self.scene.rect, pygame.mouse.get_pos()
        items = [("Play" if self.paused else "Pause", "pause", None, 62)]
        items += [(f"{s}x", "speed", k, 38) for k, s in enumerate(SPEEDS)]
        items += [(MATCHUPS[self.matchup][0], "match", None, 148), ("New island", "new", None, 92), ("Help", "help", None, 52)]
        gap, h = 5, 32
        total = sum(i[3] for i in items) + gap * (len(items) - 1)
        if total + 24 > area.w:                       # narrow window: keep the essentials
            items = [i for i in items if i[1] != "speed" or i[2] in (0, 2, 4)]
            total = sum(i[3] for i in items) + gap * (len(items) - 1)
        x, y = area.centerx - total // 2, area.bottom - h - 16
        back = pygame.Rect(x - 8, y - 8, total + 16, h + 16)
        pygame.draw.rect(self.window, PANEL, back, border_radius=14)
        pygame.draw.rect(self.window, LINE, back, 1, border_radius=14)
        self.buttons = []
        for label, action, arg, w in items:
            r = pygame.Rect(x, y, w, h)
            on = action == "speed" and arg == self.speed
            over = r.collidepoint(mouse)
            pygame.draw.rect(self.window, ACCENT if on else LINE if over else CARD_HI, r, border_radius=8)
            text(self.window, label, (r.centerx, r.centery - 8), 13, INK if on else TEXT, True, "center")
            self.buttons.append((r, action, arg))
            x += w + gap
        text(self.window, f"{self.fps:.0f} fps", (area.x + 14, area.y + 12), 12, MUTED)

    def banner(self, words):
        w = theme.font(14, True).size(words)[0] + 36
        r = pygame.Rect(0, 0, w, 36)
        r.midtop = (self.scene.rect.centerx, 18)
        pygame.draw.rect(self.window, PANEL, r, border_radius=18)
        pygame.draw.rect(self.window, ACCENT, r, 1, border_radius=18)
        text(self.window, words, (r.centerx, r.y + 9), 14, TEXT, True, "center")

    def helpsheet(self):
        r = pygame.Rect(0, 0, 520, 64 + 27 * len(HELP))
        r.center = self.scene.rect.center
        pygame.draw.rect(self.window, PANEL, r, border_radius=14)
        pygame.draw.rect(self.window, LINE, r, 1, border_radius=14)
        text(self.window, "Controls", (r.x + 24, r.y + 18), 17, TEXT, True)
        for k, (a, b) in enumerate(HELP):
            y = r.y + 54 + 27 * k
            text(self.window, a, (r.x + 24, y), 13, TEXT, True)
            text(self.window, b, (r.right - 24, y), 13, MUTED, align="right")

    def run(self):
        clock = pygame.time.Clock()
        try:
            while self.running:
                dt = clock.tick(60) / 1000.0
                self.fps = clock.get_fps()
                for event in pygame.event.get():
                    self.handle(event)
                self.update(dt)
                self.draw(dt)
                pygame.display.flip()
        finally:
            self.close()

    def close(self):
        if self.trainer:
            self.trainer.stop()
            self.trainer = None
        theme.forget_fonts()
        theme._text.clear()
        sprites.forget()
        pygame.quit()


def main(**options):
    os.environ.setdefault("PYGAME_HIDE_SUPPORT_PROMPT", "1")
    App(**options).run()
