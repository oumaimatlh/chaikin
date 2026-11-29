# Chaikin

An interactive Rust application that draws a smooth curve from points placed on a window. It uses the **Chaikin corner-cutting algorithm** and animates the curve through seven refinements.

## Features

- Add control points with the mouse.
- Press Enter to start the Chaikin animation.
- Automatically restarts the animation after all iterations complete.
- Quit at any time with Escape.

## Requirements

- Rust and Cargo

## Run

```bash
cargo run
```

The application opens a 900 x 900 pixel window.

## Usage

1. Click inside the window to add at least three control points.
2. Press Enter to begin the animation.
3. The curve is refined every 0.8 seconds.
4. Press Escape to close the application.

While the animation is running, mouse input is disabled until the animation cycle finishes and returns to the original points.

## How It Works

For each pair of adjacent points `p1` and `p2`, one Chaikin iteration creates two new points:

```text
q = 0.75 * p1 + 0.25 * p2
r = 0.25 * p1 + 0.75 * p2
```

The first and last points are preserved as endpoints. Repeating the operation smooths the control polygon and progressively approaches a curve.

The core algorithm is implemented in [src/chaikin.rs](/home/mbarrah/Documents/chaikin/src/chaikin.rs).

## Test

Run the unit tests with:

```bash
cargo test
```

## Project Structure

- `src/main.rs` - Application loop and keyboard/mouse controls
- `src/chaikin.rs` - Chaikin curve iteration and tests
- `src/drawing.rs` - Point storage and rendering helpers
