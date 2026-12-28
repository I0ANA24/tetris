# Tetris

[![CI](https://github.com/I0ANA24/tetris/actions/workflows/ci.yml/badge.svg)](https://github.com/I0ANA24/tetris/actions/workflows/ci.yml)

A Tetris game written in Rust with [macroquad](https://github.com/not-fl3/macroquad).

![Gameplay](docs/gameplay.png)

## Features

- All seven pieces, with movement, clockwise rotation and soft drop
- 7-bag randomizer: every group of seven pieces contains each kind once
- More points for clearing several lines at once
- Side panels with the next piece, the score and the cleared lines
- Pause, game over and restart

## Controls

| Key | Action |
|---|---|
| `←` / `A` | Move left |
| `→` / `D` | Move right |
| `↑` / `W` | Rotate clockwise |
| `↓` / `S` (hold) | Soft drop |
| `P` | Pause / resume |
| `R` | Restart after game over |

## Scoring

| Lines cleared at once | Points |
|---|---|
| 1 | 100 |
| 2 | 300 |
| 3 | 500 |
| 4 | 800 |

## Getting started

You need [Rust](https://www.rust-lang.org/tools/install) 1.85 or newer.

On Debian or Ubuntu, install the system libraries first:

```bash
sudo apt-get install pkg-config libx11-dev libxi-dev libgl1-mesa-dev libasound2-dev
```

Then run the game:

```bash
git clone https://github.com/I0ANA24/tetris.git
cd tetris
cargo run --release
```

## Project structure

| File | Responsibility |
|---|---|
| `main.rs` | Window setup and the frame loop |
| `game.rs` | Game state, keyboard input and rules |
| `board.rs` | The grid, collisions and line clearing |
| `piece.rs` | The active piece: position, movement and rotation |
| `tetromino.rs` | Shape and color of each kind of piece |
| `bag.rs` | 7-bag randomizer |
| `gravity.rs` | Timer that makes the piece fall |
| `score.rs` | Points and cleared lines |
| `panel.rs` | Side panels |
| `overlay.rs` | "PAUSED" and "GAME OVER" messages |

## Development

```bash
cargo fmt
cargo clippy --all-targets -- -D warnings
cargo test
```

The same checks run on GitHub Actions for every pull request.
