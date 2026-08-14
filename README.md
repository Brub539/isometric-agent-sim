# Isometric Agent Simulation

A procedurally generated isometric world where terrain, water flow, and foraging agents are all simulated from scratch in **pure Python + pygame** — no game engine, no image assets, no ML libraries.

![Python](https://img.shields.io/badge/Python-3.10+-3776AB?logo=python&logoColor=white)
![pygame](https://img.shields.io/badge/pygame-2.6-000000)
![NumPy](https://img.shields.io/badge/NumPy-013243?logo=numpy&logoColor=white)
![SciPy](https://img.shields.io/badge/SciPy-8CAA25?logo=scipy&logoColor=white)
![Tests](https://img.shields.io/badge/tests-14%20passing-brightgreen)
![License](https://img.shields.io/badge/license-MIT-green)

![Three agents foraging across procedurally generated isometric terrain, with a live stats sidebar](docs/demo.gif)

*Unedited capture of consecutive frames, played back faster than the simulation actually runs (see [Limitations](#limitations)). Elevation bands run water → sand → grass → stone → snow; the brown poles are food; the sidebar plots each agent's energy against its age-derived ceiling.*

---

## Highlights

- **Every sprite is drawn from polygon math at runtime.** The renderer loads no image assets whatsoever — the isometric cubes, their variable-height side faces, and the resource poles are all generated procedurally and cached. The only image file in this repository is the demo above.
- **Water actually flows.** Steepest-descent flow vectors, neighbour diffusion, temporal momentum, a dryness timer that reclaims isolated cells to grass, and a slow erosion term — agents standing on water are advected by the flow.
- **Terrain is built, not noised.** Stacked cones → gaussian smoothing → iterative relaxation → **smoothstep terracing**, which produces stepped plateaus without hard banding.
- **Agents age on a Beta curve.** Maximum energy follows a Beta(2,5) distribution over normalised lifespan, drawn live per agent as an embedded matplotlib plot in the sidebar.
- **Vision is elevation-gated** — an agent can only see resources at or below its own height, a cheap line-of-sight proxy that makes hills genuinely obstruct.

> [!IMPORTANT]
> **There is no machine learning here.** This repository was previously named "AISim", which was misleading: there is no model, no training loop, and no gradient anywhere in it. Agent behaviour is a greedy nearest-visible-resource heuristic. The name was corrected rather than the claim defended.

---

## Table of Contents

- [What it does](#what-it-does)
- [Quickstart](#quickstart)
- [How it works](#how-it-works)
- [Controls](#controls)
- [Repository structure](#repository-structure)
- [Limitations](#limitations)
- [Tech stack](#tech-stack)
- [License](#license)

---

## What it does

Generates a heightmap, classifies it into water / sand / grass / stone / snow, scatters food, and drops agents into it. Each frame the agents look for the nearest visible resource, walk toward it across terrain that costs energy proportional to slope, eat, age, and eventually die. A sidebar tracks each agent's energy against its age-derived maximum.

It is a sandbox, not a game — there is no win condition and nothing to score.

---

## Quickstart

```bash
# 1. Clone
git clone https://github.com/Brub539/isometric-agent-sim.git
cd isometric-agent-sim

# 2. Environment
python -m venv .venv
source .venv/bin/activate          # Windows: .venv\Scripts\activate
pip install -r requirements.txt

# 3. Run
python src/main.py

# 4. Tests
python -m pytest tests
```

> [!TIP]
> Run it as `python src/main.py`, **not** `python -m src.main`. The entry point relies on `src/` being on `sys.path`, which only happens when the file is invoked directly.

> [!WARNING]
> Expect roughly **3 FPS**, not 60. `clock.tick(60)` is only an upper bound. The cost is the sidebar: it rebuilds a matplotlib figure per agent every frame. This is a known design flaw, not a hardware issue — see [Limitations](#limitations).

---

## How it works

```mermaid
flowchart LR
    A["Stacked cones<br/>(random peaks)"] --> B["Gaussian smoothing"]
    B --> C["Relaxation<br/>(5 iterations)"]
    C --> D["Smoothstep<br/>terracing"]
    D --> E["Threshold into<br/>water/sand/grass/stone/snow"]
    E --> F["Scatter resources<br/>on walkable tiles"]
    F --> G["Agent loop"]
    G --> H["Vision:<br/>nearest visible resource"]
    H --> I["Move: slope-weighted<br/>energy cost"]
    I --> J["Eat / age / die"]
    J --> G
    E --> K["Water simulation"]
    K --> L["Flow → diffusion →<br/>momentum → erosion"]
    L --> K
```

### Terrain generation

`src/environment/terrain.py` builds the heightmap by summing randomly placed cones, blurring with `scipy.ndimage.gaussian_filter`, then running five relaxation passes that cap the maximum height difference between neighbours. The result is normalised and pushed through `smooth_terrace()` — a smoothstep-blended quantiser that creates plateaus with soft edges rather than the hard steps a naive `round()` would give.

### Water

`src/environment/river_generation.py` computes a steepest-descent flow vector per water cell, diffuses it against its neighbours, then blends with the previous frame's vector for momentum. Cells that stay dry long enough revert to grass, and flow slowly erodes the heightmap beneath it.

### Agents

`src/agent/` splits into `vision.py` (what an agent can see), `movement.py` (slope-weighted movement and its energy cost), and `agent.py` (state, ageing, the Beta-curve energy ceiling).

---

## Controls

| Input | Action |
| :--- | :--- |
| Arrow keys | Pan the camera |
| Mouse wheel | Zoom |
| `+` / `-` | Food respawn interval |
| `<` / `>` | Ageing interval |
| `1` / `2` | Simulation speed |

---

## Repository structure

```
.
├── src/
│   ├── main.py                      # entry point — run this file directly
│   ├── agent/
│   │   ├── agent.py                 # state, ageing, Beta-curve energy ceiling
│   │   ├── movement.py              # slope-weighted movement + energy cost
│   │   └── vision.py                # elevation-gated resource detection
│   ├── environment/
│   │   ├── terrain.py               # heightmap, smoothstep terracing, walkability
│   │   ├── river_generation.py      # flow, diffusion, momentum, erosion
│   │   └── resource.py              # resource placement and regrowth
│   └── visualization/
│       ├── primer_vis.py            # render loop, the single event pump
│       ├── event_bus.py             # one source of frame events (see Limitations)
│       └── vis_components/          # procedural sprites, sidebar, scrollbar, zoom
└── tests/                           # 14 tests
```

---

## Limitations

Stated plainly — this is a sandbox experiment, not a finished product.

- **~3 FPS.** The sidebar regenerates a matplotlib figure per agent every frame. Caching the plot, or redrawing it every N frames, would likely recover most of the loss. Nothing else is close to being the bottleneck.
- **No genetic algorithm and no reinforcement learning.** Directory stubs for both once existed and were empty; they have been removed rather than left as promises.
- **`carve_river()` is dead code.** The river-carving routine exists and is never called — `add_rivers()` returns empty arrays.
- **Rendering is single-threaded and unoptimised**, blitting the full terrain each frame with no dirty-rect tracking.
- **Only three agents by default**, hard-coded in `main.py` alongside the map size.

### Bugs fixed while rehabilitating this repository

| Bug | Effect |
| :--- | :--- |
| Two competing `pygame.event.get()` pumps | `event.get()` is destructive, so the sidebar's pump randomly swallowed `QUIT` — **the window's close button worked only intermittently.** Now a single pump publishes to `event_bus`. |
| `energy_loss = time_since_last_update * 0` | Metabolism multiplied by zero; agents never lost energy to time, which removed the entire survival pressure. |
| Bounds check used `int()` | `int(-0.4) == 0`, so a step off the left/top edge passed the check and placed the agent at a negative coordinate. Now checks the float position. |
| `distribute_resources` allowed duplicate placements | Two resources could land on the same tile, so asking for N sometimes produced N-1. |
| Sidebar blitted the wrong surface | The "Ageing Interval" row rendered the food-respawn text twice. |

---

## Tech stack

`pygame` · `numpy` · `scipy` · `matplotlib` · `pytest`

---

## License

Released under the [MIT License](LICENSE).
