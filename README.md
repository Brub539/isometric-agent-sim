# Isosim

An island where nobody is told how to live. Small recurrent networks learn to find water and safe plants, keep fires, make tools, farm, build homes and raise children, by gradient or by breeding. The world, the learning and the gradients are written from scratch in Rust, with one dependency.

**[docs/index.html](docs/index.html)** is the whole page in one file: download it and open it. Tap someone to watch their brain at work, tap a home to look inside, or press **Train** to train a brain right there.

## Train on your computer

You need [Rust](https://rustup.rs). Then:

```sh
git clone -b learned-foragers https://github.com/Brub539/isometric-agent-sim
cd isometric-agent-sim
cargo run --release train
```

It uses all cores and shows how long a life lasts as the brains learn. Stop it with Ctrl+C whenever you like; the same command goes on where it stopped. At the end it opens the page with your brains in it. `cargo run --release` alone lists everything else it can do.
