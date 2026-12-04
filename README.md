# Physics Lab

A small Rust project for experimenting with physics and mathematics concepts.

## Features

### 3D vectors

- Create and manipulate 3D vectors.
- Calculate vector addition, subtraction, dot products, cross products, norms,
  and normalized vectors.

### Classical mechanics

- Represent particles with position, velocity, acceleration, and mass.
- Sum applied forces and calculate acceleration using Newton's second law.
- Update particle motion under constant acceleration.

### Optics

- Calculate transmitted angles using Snell's law.
- Calculate the critical angle for total internal reflection.
- Validate refractive indices with the `RefractiveIndex` type.

## Run

Install Rust and Cargo, then run the program from the project directory:

```sh
cargo run
```

Check that the project compiles with:

```sh
cargo check
```

## Notes

This project is an early work in progress (`0.1.0`). The current examples are
simple demonstrations; forces are treated as constant during each simulation
step. Optical angle functions use degrees.
