
# 🧪 phys-sim

![Static Badge](https://img.shields.io/badge/rust-grey?logo=rust)  ![Static Badge](https://img.shields.io/badge/raylib-grey?logo=raylib)

> A 2D particle and soft-body physics sandbox built from scratch in Rust using Raylib.



## ✨ Features

* **5 Distinct Element Types:** Paint and mix **Static Solids**, **Dynamic Solids** (spring-bonded soft bodies), **Powders**, **Liquids**, and **Gases**.
* **Custom Verlet & Spring Physics Engine:** Built with sub-stepped Verlet integration, iterative constraint solving, and inverse-mass collision resolution.
* **Spatial Hash Grid:** Uses a cell-based spatial hash map for fast neighbor lookups, collision detection, and dynamic bond generation.
* **Real-Time Bond Visualization:** Toggle debug lines to inspect the underlying spring-mass network holding dynamic solids together.

## 🕹️ Controls

### Brush & Simulation

| Action | Input |
| :--- | :--- |
| **Spawn Elements** | `Left Click` (Hold & Drag) |
| **Erase Elements** | `Right Click` (Hold & Drag) |
| **Resize Brush** | `Mouse Scroll Wheel` |
| **Pause / Resume Simulation** | `Space` |
| **Toggle Bond Overlay** | `B` |

### Element Selection

| Key | Element | Behavior |
| :---: | :--- | :--- |
| **`A`** | **Static Solid** (Gray) | Immovable terrain and walls |
| **`S`** | **Dynamic Solid** (White) | Automatically bonds with nearby solid particles to form rigid/soft bodies |
| **`D`** | **Powder** (Yellow) | Granular particles affected by gravity and collisions |
| **`F`** | **Liquid** (Blue) | Flows and disperses horizontally |
| **`G`** | **Gas** (Light Gray) | Rises and diffuses upward randomly |

## 🚀 Getting Started

### Prerequisites
* **Rust Toolchain:** Install via [rustup.rs](https://rustup.rs).
* **Raylib Build Dependencies:** Because this project uses `raylib-rs`, ensure you have CMake and standard C/C++ build tools installed:
  * **Windows:** Visual Studio Build Tools (C++ desktop development) & CMake.
  * **macOS:** Xcode Command Line Tools (`xcode-select --install`) & CMake (`brew install cmake`).
  * **Linux (Ubuntu/Debian):**
    ```bash
    sudo apt install build-essential cmake libasound2-dev libx11-dev libxrandr-dev libxi-dev libgl1-mesa-dev libglu1-mesa-dev libxcursor-dev libxinerama-dev
    ```

### Installation & Running
1. Clone the repository:
   ```bash
   git clone https://github.com/bikchale/phys-sim.git
   cd phys-sim
   ```
2. Run in release mode (recommended for high particle counts and smooth 60 FPS sub-stepping):
   ```bash
   cargo run --release
   ```

## 🛠️ Built With
* **[raylib](https://crates.io)** – 2D rendering & window management
* **[slotmap](https://crates.io)** – Because `Vec	`s  aren't good for deleting stuff
* **[rand](https://crates.io)** – Randomized movement for liquid and gas particles

## 🗺️ Roadmap
- [x] Verlet integration & spatial hash collision grid
- [x] Dynamic spring-bond creation and visualization
- [x] Five core states of matter (Static, Dynamic, Powder, Liquid, Gas)
- [ ] Thermal conductivity and state changes (using existing `temperature` fields)
- [ ] Bond breaking under high stress / tension
- [ ] Screen boundary constraints
- [ ] Zoom in/out

## 🤓 Stats for Nerds

### Time & Space Complexity
Where $N$ = number of particles and $B$ = number of spring bonds:

| System | Average Complexity | Worst-Case | Notes |
| :--- | :---: | :---: | :--- |
| **Collision Detection** | $O(N)$ | $O(N^2)$ | Spatial hash grid ($8\text{ px}$ cells) with $3\times3$ neighborhood lookups |
| **Spatial Grid Rebuild** | $O(N)$ | $O(N)$ | Re-hashed every substep via `HashMap<(i32, i32), Vec<dot_key>>` |
| **Spring Constraint Solver** | $O(B)$ | $O(B)$ | Iterative relaxation across parallel bond arrays |
| **Spawn / Erase** | $O(1)$ | $O(N)$ | Generational `SlotMap` + `swap_remove` bond cleanup |
| **Memory Footprint** | $O(N + B)$ | $O(N + B)$ | Structure-of-Arrays (SoA) layout for cache locality |

### Engine Architecture & Constants
* **Integration Method:** Position-based Verlet integration with velocity damping (`0.99`)
* **Tick Rate & Sub-stepping:** `60 FPS` target with `8` physics substeps per frame (`480 Hz` physics tick)
* **Constraint Relaxation:** `128` bond-solver iterations per substep (**`1,024` passes per frame**) for high soft-body stiffness
* **Auto-Bonding Radius:** Dynamic solids automatically link with neighboring solids
* **Data Layout:** Data-oriented **Structure of Arrays (SoA)**
