"""The trained network, run with nothing but NumPy. Same layout as engine/src/net.rs."""
import json
from pathlib import Path

import numpy as np

from .rules import N_ACTIONS, OBS_SIZE

MODELS = Path(__file__).resolve().parent / "models"

# Changes whenever the meaning of an observation or the shape of the network does, so that weights
# from an older layout are refused instead of quietly producing nonsense.
LAYOUT = "obs359-dense197-relu2-v1"


class Network:
    def __init__(self, params, steps=0):
        self.params = np.ascontiguousarray(params, np.float32)
        self.steps = int(steps)
        n = len(self.params)
        hidden = next((h for h in range(1, 1025)
                       if (OBS_SIZE + 1) * h + (h + 1) * h + (h + 1) * (N_ACTIONS + 1) == n), None)
        if hidden is None:
            raise ValueError(f"{n} parameters fit no network of this shape")
        self.hidden = h = hidden
        shapes = [(OBS_SIZE, h), (h,), (h, h), (h,), (h, N_ACTIONS), (N_ACTIONS,), (h, 1), (1,)]
        parts, at = [], 0
        for shape in shapes:
            size = int(np.prod(shape))
            parts.append(self.params[at:at + size].reshape(shape))
            at += size
        self.w1, self.b1, self.w2, self.b2, self.wp, self.bp, self.wv, self.bv = parts

    def forward(self, obs):
        """Log-probabilities of the nine actions and the expected return, per row of ``obs``."""
        h = np.maximum(obs @ self.w1 + self.b1, 0)
        h = np.maximum(h @ self.w2 + self.b2, 0)
        z = h @ self.wp + self.bp
        z = z - z.max(axis=1, keepdims=True)
        return z - np.log(np.exp(z).sum(axis=1, keepdims=True)), (h @ self.wv + self.bv)[:, 0]

    def act(self, obs, rng):
        """Sample actions. Returns (actions, probabilities, values)."""
        logp, value = self.forward(obs)
        p = np.exp(logp)
        u = rng.random((len(p), 1))
        return np.minimum((p.cumsum(axis=1) < u).sum(axis=1), N_ACTIONS - 1), p, value


def save(path, snapshots, **info):
    """``snapshots`` maps training steps to parameter vectors."""
    steps = sorted(snapshots)
    np.savez_compressed(path, layout=LAYOUT, steps=np.array(steps, np.int64),
                        params=np.stack([snapshots[s] for s in steps]).astype(np.float32),
                        info=json.dumps(info))


def load(path=None):
    """All snapshots of a training run, from untrained to finished, and its notes."""
    path = Path(path) if path else MODELS / "forager.npz"
    with np.load(path, allow_pickle=False) as f:
        if "layout" not in f or str(f["layout"]) != LAYOUT:
            raise ValueError(f"{path.name} was made for another version of the world; train it again")
        return [Network(p, s) for p, s in zip(f["params"], f["steps"])], json.loads(str(f["info"]))
