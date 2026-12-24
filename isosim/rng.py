"""Random numbers that come out the same in Python, Numba and Rust.

Each world owns two small integer states. Worlds therefore never influence one another and can be
stepped in any order, on any number of threads.
"""
import numpy as np

MASK64 = (1 << 64) - 1


def seed_rng(seed):
    """Two states from any 64-bit seed. SplitMix64 keeps neighbouring seeds unrelated."""
    out = []
    z = seed & MASK64
    for m in (2147483563, 2147483399):
        z = (z + 0x9E3779B97F4A7C15) & MASK64
        t = z
        t = ((t ^ (t >> 30)) * 0xBF58476D1CE4E5B9) & MASK64
        t = ((t ^ (t >> 27)) * 0x94D049BB133111EB) & MASK64
        t ^= t >> 31
        out.append(1 + t % (m - 1))
    return np.array(out, dtype=np.int64)


def rand01(rng):
    """L'Ecuyer's combined generator, uniform on (0, 1). Everything fits in 64-bit integers."""
    a = 40014 * int(rng[0]) % 2147483563
    b = 40692 * int(rng[1]) % 2147483399
    rng[0] = a
    rng[1] = b
    z = a - b
    if z < 1:
        z += 2147483562
    return z / 2147483563.0


def randint(rng, n):
    return int(rand01(rng) * n)


def randnormal(rng):
    """Close to a standard normal: twelve uniforms, using only exact arithmetic."""
    total = 0.0
    for _ in range(12):
        total += rand01(rng)
    return total - 6.0
