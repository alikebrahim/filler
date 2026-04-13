# Filler AI 🤖

Welcome to my implementation of the **Filler** algorithmic game! In this game, two bots compete to occupy the largest territory on a shared grid (the "Anfield") by placing randomly shaped pieces without overlapping the opponent or going out of bounds.

This repository is structured to make peer evaluation as smooth as possible. It includes the provided Docker testing environment, the game engines (for Linux and Apple M1), the competitor bots, and my Rust-based AI.

---

## 🚀 Quick Start (For Auditors)

To run the game, we will use the provided Docker environment. You do not need Rust installed on your host machine to grade this project.

### 1. Build the Docker Image

From the root of this repository, build the testing environment:

```bash
docker build -t filler .
```

### 2. Enter the Container

Start the container and mount the `solution` folder inside it:

```bash
docker run -v "$(pwd)/solution":/filler/solution -it filler
```

_(You should now be inside a terminal running in the Docker container!)_

### 3. Compile the AI

Navigate to the `solution` directory and build the Rust bot in release mode for maximum performance:

```bash
cd solution
cargo build --release
cd ..
```

---

## ⚔️ Running Matches

Now you can use the game engine to pit my AI (`Player 1`) against the provided robots (`Player 2`). Run the following commands from the root `/filler` directory inside the container.

**For Linux Users / Default Evaluators:**

```bash
./linux_game_engine -f maps/map01 -p1 solution/target/release/filler -p2 linux_robots/bender
```

**For M1 Mac Users:**

```bash
./m1_game_engine -f maps/map01 -p1 solution/target/release/filler -p2 m1_robots/bender
```

### The Gauntlet

Test my bot against increasingly harder opponents by changing the `-p2` argument:

1. `linux_robots/bender` (Easy)
2. `linux_robots/wall_e` (Medium)
3. `linux_robots/h2_d2` (Hard)
4. `linux_robots/terminator` (The Ultimate Test)

---

## 🧠 AI Strategy & Heuristics

My bot is written in **Rust** for safety and performance. To beat the `terminator`, a simple greedy algorithm isn't enough. My AI uses a **Heatmap (Distance Field) Strategy** powered by Breadth-First Search (BFS).

1. **The Heatmap:** At the start of every turn, the AI scans the board to find all opponent cells. It then uses BFS to radiate outward from the opponent, assigning a score to every empty cell on the grid. Cells closer to the opponent receive significantly higher scores.
2. **Evaluation:** For every valid placement (a placement that overlaps exactly one of my own cells and zero of the opponent's), the AI sums the heatmap scores of the cells the piece will cover.
3. **Execution:** It picks the placement with the highest score.

**Why this works:** By constantly seeking the highest score, the AI aggressively marches toward the opponent, cutting off their territory, restricting their movement, and boxing them into a corner where they can no longer place pieces!

---

## 🛠️ Project Structure

- `solution/` - Contains the entire Rust project (my code).
  - `src/parser.rs` - Resiliently parses the complex standard input from the game engine.
  - `src/engine.rs` - Strictly enforces placement rules and boundaries.
  - `src/strategy.rs` - Houses the Heatmap BFS algorithm and decision logic.
  - `src/main.rs` - The game loop.
- `Dockerfile` - The school-provided Docker configuration.
- `linux_game_engine` / `m1_game_engine` - The provided arena engines.
- `linux_robots/` / `m1_robots/` - The provided opponent bots.
- `maps/` - The grid layouts.

Thank you for your time, and enjoy the matches! 🎉

