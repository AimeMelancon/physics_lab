/*
physics/
├── classical_mechanics/
│   ├── mod.rs
│   ├── mechanics.rs
│   └── forces.rs
├── electromagnetism/
│   ├── mod.rs
│   ├── electricity.rs
│   ├── magnetism.rs
│   └── electromagnetic_wave.rs
└── optics/
    ├── mod.rs
    ├── snell_descartes.rs
    ├── lenses.rs
    └── mirrors.rs
*/
/// Constant on physics
pub mod constants;
/// Classical mechanics: particles, forces, and motion.
pub mod classical_mechanics;
/// Optics calculations, including refraction and critical angles.
pub mod optics;