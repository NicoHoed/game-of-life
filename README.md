# Game of Life — Rust

Conway's Game of Life implementation in Rust with terminal rendering using `crossterm`.

## Features

- **Terminal UI:** Raw mode terminal rendering with optimized diff updates.
- **Simulation Engine:** Toroidal or fixed boundary simulation.
- **Interactive Mode:** Pause/Resume, Single-step, and real-time speed control.
- **Edit Mode:** Draw cells directly in the terminal using a cursor.
- **Patterns:** Load/Save JSON patterns and quick-load built-in patterns (Glider, Blinker, Gosper Glider Gun, etc.).
- **CLI:** Highly configurable grid size, speed, and density.

## Installation

Ensure you have Rust and Cargo installed.

```bash
cargo build --release
```

## Usage

```bash
./target/release/gol [OPTIONS]
```

### Options

| Option | Description | Default |
|--------|-------------|---------|
| `-W, --width <WIDTH>` | Grid width | 80 |
| `-H, --height <HEIGHT>`| Grid height | 40 |
| `-f, --fps <FPS>` | Generations per second | 10 |
| `-d, --density <DENSITY>`| Random density (0.0-1.0) | 0.3 |
| `-p, --pattern <FILE>` | Load JSON pattern | None |
| `--no-toroidal` | Disable wrapping edges | true |

## Controls

| Key | Action |
|-----|--------|
| `Space` | Pause / Resume |
| `Q` / `Esc` | Quit |
| `R` | Reset with random cells |
| `C` | Clear grid |
| `+` / `=` | Increase speed (FPS) |
| `-` | Decrease speed (FPS) |
| `S` | Save current state to `save.json` |
| `L` | Load state from `save.json` |
| `N` | Step one generation (when paused) |
| `E` | Toggle Edit Mode |
| `1`-`7` | Load built-in patterns |

### Edit Mode Controls

| Key | Action |
|-----|--------|
| `Arrows` | Move cursor |
| `Enter` | Toggle cell state |
| `Space` | Exit Edit Mode and Pause |

## Included Patterns

1. Glider
2. Blinker
3. Block
4. Toad
5. Beacon
6. Pulsar
7. Gosper Glider Gun
