# Tetris in Rust + macroquad: Feature Plan

Each feature is a separate branch, merged into `main` through a pull request.

## Requirements (from the assignment)

- [ ] Keyboard navigation for piece rotation and movement
- [ ] Score multipliers for clearing multiple lines simultaneously
- [ ] Game loop with pause/resume functionality
- [ ] Side panels displaying the next upcoming piece and current score

## Workflow per branch

1. `git checkout main && git pull`
2. `git checkout -b feature/<name>`
3. Small commits, each one a single logical step
4. Before pushing: `cargo fmt`, `cargo clippy`, `cargo test`
5. Push, then open a PR describing **what** changed and **why**
6. Self-review the diff on GitHub
7. Merge into `main` and delete the branch

**Rules of thumb**

- Every branch leaves the game **compiling and runnable**.
- If you can't describe a branch in one sentence, it's too big: split it.

---

## Phase 0: Foundation

### 0. `chore/project-setup`
- [x] `cargo new`, add the `macroquad` dependency, `.gitignore`
- [x] A window that clears to a background color every frame
- **Done when:** `cargo run` opens a window
- **Learn:** Cargo, `Cargo.toml`, `async fn main`, the `#[macroquad::main]` attribute, the frame loop

### 1. `chore/ci` *(optional)*
- [x] GitHub Actions workflow running `cargo fmt --check`, `cargo clippy`, `cargo test` on every PR
- **Learn:** CI, and why checks are automated

## Phase 1: Playfield and pieces (nothing moves yet)

### 2. `feature/board-grid`
- [x] `Board` struct with a 10×20 grid of cells (`Option<Color>` or a `Cell` enum)
- [x] Constants for board and cell sizes
- [x] Draw the empty grid
- **Learn:** structs, arrays / `Vec`, `const`, `impl` blocks

### 3. `feature/tetromino-shapes`
- [x] `enum TetrominoKind { I, O, T, S, Z, J, L }`
- [x] Cell layout and color for each kind
- [x] Unit tests
- **Learn:** enums, `match`, `#[cfg(test)]`, `#[test]`

### 4. `feature/spawn-and-draw-piece`
- [ ] Active `Piece` struct (kind, position, rotation)
- [ ] Spawns at the top center, drawn on the board
- **Learn:** composing structs, borrowing (`&self` vs `&mut self`)

### 5. `refactor/split-into-modules`
- [ ] Move the code into `board.rs`, `piece.rs`, `main.rs`, with no behavior change
- **Learn:** `mod`, `pub`, visibility; refactoring once the shape of the code is clear

## Phase 2: Core mechanics

### 6. `feature/gravity`
- [ ] The piece falls one row every N seconds (a timer that accumulates `get_frame_time()`)
- **Learn:** frame-independent timing, `f32`

### 7. `feature/collision-detection`
- [ ] `board.is_valid_position(&piece) -> bool`: walls, floor, occupied cells
- [ ] Thorough unit tests
- **Learn:** `Option` and `.get()` for safe indexing, `i32` vs `usize` and casting

### 8. `feature/lock-piece`
- [ ] When the piece can't fall any further, write it into the board and spawn a new piece
- **Learn:** mutating shared state, ownership of the active piece

### 9. `feature/keyboard-movement` ✅ *requirement*
- [ ] ← / → move, ↓ soft drop
- [ ] Every move is checked against collisions
- **Learn:** `is_key_pressed` vs `is_key_down`, the "try the move, then validate it" pattern

### 10. `feature/rotation` ✅ *requirement*
- [ ] ↑ (or X) rotates clockwise
- [ ] The rotation is rejected if it collides
- **Learn:** coordinate transforms, wrap-around with `%`

### 11. `feature/line-clear`
- [ ] Detect full rows, remove them, shift the rows above down
- [ ] Return the number of lines cleared
- [ ] Unit tests
- **Learn:** iterators (`iter().all()`, `retain`), test-driven thinking

## Phase 3: Scoring and side panels

### 12. `feature/scoring-multipliers` ✅ *requirement*
- [ ] 1 line = 100, 2 = 300, 3 = 500, 4 = 800
- [ ] Unit tests
- **Learn:** `match` on integers, keeping game rules separate from rendering

### 13. `feature/random-next-piece`
- [ ] 7-bag randomizer
- [ ] "Next piece" slot
- **Learn:** `macroquad::rand`, shuffling, `VecDeque`

### 14. `feature/side-panel-next` ✅ *requirement*
- [ ] Draw the upcoming piece in a panel to the right of the board
- **Learn:** reusing drawing code, layout math

### 15. `feature/side-panel-score` ✅ *requirement*
- [ ] Show the score (and lines cleared) under the next-piece panel
- **Learn:** `draw_text`, `format!`

## Phase 4: Game loop states

### 16. `feature/game-state-machine`
- [ ] `enum GameState { Playing, Paused, GameOver }`
- [ ] Update and draw code `match` on the state
- **Learn:** state machines with enums

### 17. `feature/pause-resume` ✅ *requirement*
- [ ] `P` toggles pause
- [ ] Gravity stops, a "PAUSED" overlay is drawn
- **Learn:** stopping updates while drawing still runs

### 18. `feature/game-over-restart`
- [ ] Game over when a new piece can't spawn
- [ ] `R` starts a new game
- **Learn:** resetting state cleanly (`Game::new()`)

## Phase 5: Polish (optional, after all requirements are done)

- [ ] `feature/hard-drop`: Space drops the piece straight down
- [ ] `feature/levels-speed`: the game speeds up every 10 lines
- [ ] `feature/ghost-piece`: a preview of where the piece will land
- [ ] `feature/wall-kicks`: rotation works next to walls
- [ ] `docs/readme`: controls, screenshots, build instructions

---

## How we work on each branch

1. Claude explains the goal and proposes the code in chat.
2. I review it and ask "why?" about anything unclear.
3. I write the code (or explicitly ask Claude to write it to the file).
4. I run it, test it, commit, open the PR and merge.
5. Before merging, a few review-style questions to check that I understand it.
