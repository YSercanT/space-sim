# space-sim

[![CI](https://github.com/YSercanT/space-sim/actions/workflows/ci.yml/badge.svg)](https://github.com/YSercanT/space-sim/actions/workflows/ci.yml)

**Live demo: [ysercant.github.io/space-sim](https://ysercant.github.io/space-sim/)** (runs in the browser via WebAssembly)

[Türkçe](README.tr.md)

A real-time N-body simulation of the solar system written in Rust with [macroquad](https://github.com/not-fl3/macroquad). The Sun and eight planets interact through Newtonian gravity, integrated with Velocity Verlet in double precision, and are rendered in 3D with textured spheres, a custom GLSL shader and orbit trails.

![demo](docs/demo.gif)

## Features

- Full pairwise gravity between all bodies (no fixed orbits or Kepler shortcuts)
- Velocity Verlet integrator, decoupled from the frame rate through sub-stepping
- Live readout of the relative energy error, so the integrator's accuracy is visible while it runs
- Adjustable time speed: presets from 1 hour to 1 year per real second, or type any value (e.g. `12 hours`, `45 days`, `1.5 years`)
- Free-fly camera with full 360° rotation (quaternion orientation, no gimbal lock), orbit trails, Saturn's ring, custom shader for planet rotation
- Native and WebAssembly builds from the same code

## Physics

### Gravity

Each pair of bodies attracts according to Newton's law of universal gravitation:

$$\mathbf{F}_{ij} = G\,\frac{m_i m_j}{\left(|\mathbf{r}_{ij}|^2 + \varepsilon^2\right)^{3/2}}\,\mathbf{r}_{ij}$$

The force is computed once per pair and applied with opposite signs to both bodies (Newton's third law), with a single square root per pair.

**Softening.** The ε² term (ε = 10⁶ m) keeps the force finite if two bodies get very close. It is far smaller than any planetary radius, so it does not change the orbits; it only removes the singularity at r → 0. The total energy used for diagnostics includes the same softening, so it stays consistent with the forces.

**Momentum.** The planets' initial velocities are given relative to a Sun at rest, which would make the whole system drift. At start-up the Sun's velocity is set to −Σ mᵢvᵢ / m☉, so the total momentum is zero and the centre of mass stays put.

### Integration: why Velocity Verlet

The original version used semi-implicit Euler (update velocity, then position). It is cheap but only first-order accurate. Velocity Verlet is second-order, time-reversible and symplectic, which means the energy error stays bounded and oscillates instead of growing over long runs:

```
v += ½ a(t) dt
x += v dt
a(t+dt) = forces(x) / m
v += ½ a(t+dt) dt
```

The accelerations from the end of one step are reused at the start of the next, so each step costs a single force evaluation, the same as Euler.

The physics time step is at most 600 s. At slow playback speeds it gets smaller (`min(600 s, speed / 120)`) so the motion stays smooth on screen. At very high speeds (above roughly 4 years per second) the step grows instead, so that no more than ~200,000 steps are taken per real second; at 150 years/s the step is about 6.6 hours, which still leaves Mercury hundreds of steps per orbit (relative energy error ~10⁻⁸ over 10 years, also covered by a test). The current step size is shown on screen.

### Energy error: Euler vs Verlet

Relative total energy error over one simulated year, same time step (dt = 600 s) for both methods:

![energy error](docs/enerji.png)

| Method | max \|ΔE/E₀\| over 1 year |
|---|---|
| Semi-implicit Euler | ~5 × 10⁻⁸ |
| Velocity Verlet | ~1 × 10⁻¹¹ |

Both methods are symplectic, so neither drifts without bound here, but Verlet's error is about three orders of magnitude smaller at no extra cost per step. These numbers come from the test suite (`cargo test`), which also checks that total momentum is conserved. To regenerate the chart:

```bash
cargo test --release -- --ignored enerji_csv   # writes target/enerji.csv
pip install matplotlib
python docs/enerji_grafik.py                    # writes docs/enerji.png
```

### Complexity

Direct summation over all pairs costs O(n²) per step (n(n−1)/2 pair interactions). With 9 bodies that is 36 interactions, which is negligible. For thousands of bodies, a Barnes–Hut tree, which groups distant bodies into a single mass, would bring this down to O(n log n).

## Controls

| Input | Action |
|---|---|
| Left mouse drag | Look around |
| W / S | Forward / back |
| A / D | Left / right |
| Q / E | Down / up |
| Scroll | Zoom toward / away (10% of the distance to the Sun per notch) |
| Shift | Move faster |
| Bottom panel | Click a speed preset, pause, or "elle gir..." to type a speed |
| 1–9 | Time speed: 1 hour, 6 hours, 1 day, 3 days, 1 week, 1 month, 3 months, 6 months, 1 year per second |
| + / − | Next / previous speed |
| Enter | Type a speed, then Enter to apply (Esc cancels). English or Turkish units: `12 hours`, `45 days`, `2 weeks`, `3 months`, `1.5 years`, `30 min` (or `12 saat`, `45 gun`, `3 ay`, `1.5 yil`). Without a unit, days are assumed. Range: 1 minute to 1000 years per second. |
| Space | Pause / resume |

In the browser, click the canvas first so it receives keyboard input.

## Running locally

### Native

```bash
cargo run --release
```

On Linux, macroquad needs a few system libraries:

```bash
sudo apt-get install libx11-dev libxi-dev libgl1-mesa-dev libasound2-dev
```

### Web

```bash
rustup target add wasm32-unknown-unknown
cargo build --release --target wasm32-unknown-unknown

mkdir -p dist
cp web/index.html web/mq_js_bundle.js dist/
cp target/wasm32-unknown-unknown/release/space_sim.wasm dist/
cp -r assets dist/
python3 -m http.server -d dist
```

Then open http://localhost:8000 in your browser.

## Deployment

You don't need to run the web build by hand for the live demo. On every push to `master`, GitHub Actions ([`.github/workflows/pages.yml`](.github/workflows/pages.yml)) builds the WebAssembly version, assembles `dist/` and publishes it to [ysercant.github.io/space-sim](https://ysercant.github.io/space-sim/). A separate workflow ([`ci.yml`](.github/workflows/ci.yml)) runs `cargo fmt`, `clippy` and the tests on every push and pull request.

## Project layout

| File | Contents |
|---|---|
| `src/fizik.rs` | Accelerations, Verlet step, energy and momentum, tests |
| `src/gezegen.rs` | Body type, pairwise force, sphere and ring rendering |
| `src/veri.rs` | Initial data for the Sun and planets |
| `src/kamera.rs` | Free-fly camera (quaternion orientation) |
| `src/shader.rs` | GLSL shader for planet rotation |
| `src/zaman.rs` | Parsing and formatting of the time speed |
| `src/hiz_paneli.rs` | On-screen time speed panel and its keyboard shortcuts |
| `src/main.rs` | Main loop: input, sub-stepping, drawing |

## Tech

Rust 2024 · macroquad 0.4 (OpenGL / WebGL) · GLSL ES 1.00 · WebAssembly · GitHub Actions + Pages

Planet textures: [Solar System Scope](https://www.solarsystemscope.com/textures/), licensed under [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/); resized from 2K to 1K for this project.
