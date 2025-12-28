# 🦀 Rust Text Adventure Engine

A logic-driven text adventure game implemented in Rust. The project focuses on structured data management using `HashMap` and safe state transitions within a game `loop`.

This engine demonstrates the practical application of **Chapter 8** concepts from "The Rust Programming Language" book.

![App Screenshot](20251228132233.png)

## 🎮 How to Play

Explore the map, collect items, and navigate between rooms.

### Commands:
- **go** — Enter movement mode (then type `north`, `south`, `west`, or `east`).
- **take** — Pick up an item located in the current room.
- **cancel** — Return to the main action menu from the movement menu.
- **quit** — Exit the game (use `Ctrl+C`).

## 🗺 Game Logic & State Management

The game is built on a robust architectural foundation:
- **World Map**: A `HashMap<u32, Room>` where each ID maps to a unique location.
- **Navigation**: Each room contains its own `HashMap<Direction, u32>`, defining paths to adjacent rooms.
- **Safety**: Uses `Option<String>` for items and `Option<u32>` for exits to prevent null-pointer errors.
- **Ownership**: Implements `.take()` to transfer item ownership from the world to the player's inventory without cloning data unnecessarily.

## 🚀 How to Run

You need [Rust](https://www.rust-lang.org/) installed.

1. Clone the repository:
   ```bash
   git clone [https://github.com/TemirlanVinci/rust-adventure-8.git](https://github.com/TemirlanVinci/rust-adventure-8.git)

2. Navigate to the project folder.
3. Run the game. (cargo run)