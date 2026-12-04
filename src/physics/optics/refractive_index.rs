use crate::physics::constants::SPEED_OF_LIGHT_IN_VACUUM;

/// A finite, strictly positive refractive index for an ordinary optical medium.
#[derive(Clone, Copy, Debug, PartialEq, PartialOrd)]
pub struct RefractiveIndex(f64);

impl RefractiveIndex {
    /// Creates a refractive index, rejecting non-positive or non-finite values.
    pub fn new(value: f64) -> Result<Self, &'static str> {
        if !value.is_finite() || value <= 0.0 {
            return Err("L'indice de réfraction doit être positif et fini");
        }

        Ok(Self(value))
    }

    /// Calculates the index from the medium's phase velocity in metres per second.
    pub fn from_phase_velocity(phase_velocity: f64) -> Result<Self, &'static str> {
        if !phase_velocity.is_finite() || phase_velocity <= 0.0 {
            return Err("La vitesse de phase doit être positive et finie");
        }

        Self::new(SPEED_OF_LIGHT_IN_VACUUM / phase_velocity)
    }

    pub fn value(self) -> f64 {
        self.0
    }
}
