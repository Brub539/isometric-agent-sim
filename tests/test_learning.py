"""Is the learning what it claims to be?"""
import numpy as np
import pytest

from isosim import engine, evaluate, heuristics, policy, train
from isosim.rules import N_ACTIONS, OBS_SIZE

rust = engine.rust
needs_rust = pytest.mark.skipif(rust is None, reason="Rust engine not installed")
SMALL = dict(worlds=8, agents=6, horizon=16, minibatch=256, epochs=2, hidden=16)


def ppo_loss(params, obs, act, old, adv, ret, clip, vc, ec):
    """The PPO objective written out again in double precision, straight from the paper."""
    p = np.asarray(params, np.float64)
    h = 8
    parts, at = [], 0
    for shape in [(OBS_SIZE, h), (h,), (h, h), (h,), (h, N_ACTIONS), (N_ACTIONS,), (h, 1), (1,)]:
        n = int(np.prod(shape))
        parts.append(p[at:at + n].reshape(shape))
        at += n
    w1, b1, w2, b2, wp, bp, wv, bv = parts
    x = np.maximum(obs @ w1 + b1, 0)
    x = np.maximum(x @ w2 + b2, 0)
    z = x @ wp + bp
    logp = z - np.log(np.exp(z).sum(1, keepdims=True))
    value = (x @ wv + bv)[:, 0]
    ratio = np.exp(logp[np.arange(len(act)), act] - old)
    gain = np.minimum(ratio * adv, np.clip(ratio, 1 - clip, 1 + clip) * adv)
    entropy = -(np.exp(logp) * logp).sum(1)
    return (-gain + vc * 0.5 * (value - ret) ** 2 - ec * entropy).mean()


@needs_rust
def test_hand_written_gradient_matches_finite_differences():
    rng = np.random.default_rng(3)
    n, h = 40, 8
    size = (OBS_SIZE + 1) * h + (h + 1) * h + (h + 1) * (N_ACTIONS + 1)
    params = rng.normal(0, 0.12, size).astype(np.float32)
    obs = rng.normal(0, 0.6, (n, OBS_SIZE)).astype(np.float32)
    obs[:, 197:] = rng.random((n, OBS_SIZE - 197)) < 0.05
    act = rng.integers(0, N_ACTIONS, n).astype(np.uint8)
    old = np.log(rng.uniform(0.05, 0.3, n)).astype(np.float32)       # far from 1/9, so clipping happens
    adv, ret = rng.normal(0, 1, n).astype(np.float32), rng.normal(0, 1, n).astype(np.float32)
    sums, grad = rust.loss_and_grad(params, obs, act, old, adv, ret, 0.2, 0.5, 0.01)
    assert 0 < sums[4] < n, "the test must exercise both the clipped and the plain branch"
    args = (obs.astype(float), act, old.astype(float), adv.astype(float), ret.astype(float), 0.2, 0.5, 0.01)
    assert (sums[0] + 0.5 * sums[1] - 0.01 * sums[2]) / n == pytest.approx(ppo_loss(params, *args), rel=1e-5)
    base, eps = params.astype(float), 1e-6
    # Every kind of parameter: all of the last layers, a sample of the large first one.
    tail = np.arange(OBS_SIZE * h, size)
    for k in np.concatenate([tail, rng.choice(OBS_SIZE * h, 300, replace=False)]):
        up, down = base.copy(), base.copy()
        up[k] += eps
        down[k] -= eps
        slope = (ppo_loss(up, *args) - ppo_loss(down, *args)) / (2 * eps)
        assert grad[k] == pytest.approx(slope, abs=2e-5), f"parameter {k}"


@needs_rust
def test_training_does_not_depend_on_the_number_of_threads():
    results = []
    for threads in (1, 3):
        t = rust.Trainer(5, threads=threads, **SMALL)
        for _ in range(6):
            t.iterate()
        results.append(t.params())
    assert np.array_equal(*results)
    other = rust.Trainer(6, threads=1, **SMALL)
    for _ in range(6):
        other.iterate()
    assert not np.array_equal(results[0], other.params())


@needs_rust
def test_training_islands_never_overlap_with_the_exam():
    assert rust.TRAIN_SEEDS == engine.TRAIN_END <= engine.VALIDATION < engine.TEST


@needs_rust
def test_evaluation_is_repeatable_and_counts_first_lives_only():
    seeds = np.arange(6, dtype=np.uint64) + engine.VALIDATION
    minds = np.full(12, heuristics.WANDER, np.uint8)
    a, b = (rust.evaluate(minds, seeds) for _ in range(2))
    assert np.array_equal(a, b) and a.shape == (6, 12, 5)
    assert (a[..., 0] > 0).all() and (a[..., 0] <= 1500).all() and np.isin(a[..., 1], (1, 2)).all()
    # Replay one island on the plain Python engine and count by hand.
    w = engine.PythonWorld(seed=int(seeds[0]), agents=12)
    first = np.zeros(12)
    for t in range(1500):
        w.step([w.heuristic(i, heuristics.WANDER) for i in range(12)])
        first = np.where((first == 0) & (w.died > 0), t + 1, first)
        if first.all():
            break
    assert np.array_equal(first, a[0, :, 0])


@needs_rust
def test_numpy_and_rust_networks_agree():
    net = policy.load()[0][-1]
    w = engine.World(seed=11)
    obs = w.observe()
    logp, value = net.forward(obs)
    # The loss sums reveal the engine's own numbers: with these inputs the value loss is v^2 / 2.
    for i in range(12):
        act = np.array([i % 9], np.uint8)
        zero, old = np.zeros(1, np.float32), logp[i, i % 9:i % 9 + 1].astype(np.float32)
        sums, _ = rust.loss_and_grad(net.params, obs[i:i + 1], act, old, np.ones(1, np.float32), zero, 0.2, 0.5, 0.0)
        assert sums[0] == pytest.approx(-1.0, abs=1e-4)
        assert sums[1] == pytest.approx(0.5 * value[i] ** 2, rel=1e-3, abs=1e-5)


def test_shipped_network_beats_the_original_rule_where_they_meet():
    """Small enough to run without Rust: two unseen islands, shared by both."""
    net = policy.load()[0][-1]
    lives = {heuristics.LEARNED: [], heuristics.GREEDY: []}
    for seed in range(4):
        w = engine.World(seed=engine.TEST + 10_000 + seed, agents=12)
        minds, dice, open_ = [0, 1] * 6, np.random.default_rng(seed), set(range(12))
        for t in range(1500):
            acts = net.act(w.observe(), dice)[0].astype(np.uint8)
            for i in range(1, 12, 2):
                acts[i] = w.heuristic(i, heuristics.GREEDY)
            w.step(acts)
            for i in np.flatnonzero(w.died):
                if i in open_:
                    open_.discard(int(i))
                    lives[minds[i]].append(t + 1)
            if not open_:
                break
    assert np.mean(lives[0]) > 1.3 * np.mean(lives[1])


@needs_rust
def test_a_short_training_run_already_beats_chance(tmp_path):
    curve = train.train(tmp_path / "x.npz", 1_200_000, seed=1, quiet=True)
    assert curve[-1][1] > 1.4 * curve[0][1]
    nets, info = policy.load(tmp_path / "x.npz")
    assert nets[0].steps == 0 and nets[-1].steps >= 1_200_000 and len(info["curve"]) == len(nets)


def test_old_weights_are_refused(tmp_path):
    p = tmp_path / "old.npz"
    np.savez(p, layout="something else", steps=[0], params=np.zeros((1, 10)), info="{}")
    with pytest.raises(ValueError, match="train it again"):
        policy.load(p)
    with pytest.raises(ValueError, match="fit no network"):
        policy.Network(np.zeros(1234))


def test_interval_covers_the_mean():
    mean, low, high = evaluate.interval(np.random.default_rng(0).normal(100, 20, 400))
    assert low < mean < high and high - low < 6
