"""Training in the background while the app keeps drawing."""
import os
import threading
import time

import numpy as np

from .. import engine
from ..policy import Network


class LiveTrainer:
    def __init__(self, settings, agents=12, seed=None):
        self.steps, self.curve, self.network, self.error = 0, [], None, None
        self._stop = threading.Event()
        seed = int(time.time()) if seed is None else seed
        self._thread = threading.Thread(target=self._run, args=(settings, agents, seed), daemon=True)
        self._thread.start()

    def _run(self, settings, agents, seed):
        try:
            # One core stays free for the window.
            threads = max(1, (os.cpu_count() or 2) - 1)
            trainer = engine.rust.Trainer(seed, threads=threads, agents=agents, **settings)
            minds = np.zeros(agents, np.uint8)
            exam = np.arange(16, dtype=np.uint64) + engine.VALIDATION
            due = 0.0
            while not self._stop.is_set():
                if time.monotonic() >= due:
                    params = trainer.params()
                    life = engine.rust.evaluate(minds, exam, params, regrow=engine.REGROW)[..., 0].mean()
                    self.network = Network(params, self.steps)
                    self.curve = self.curve + [(self.steps, float(life))]
                    if len(self.curve) > 400:
                        self.curve = self.curve[::2]
                    due = time.monotonic() + 1.5
                self.steps = trainer.iterate()["steps"]
        except Exception as e:      # shown in the window; a silent dead thread helps nobody
            self.error = f"{type(e).__name__}: {e}"

    def stop(self):
        self._stop.set()
        self._thread.join(timeout=5)
