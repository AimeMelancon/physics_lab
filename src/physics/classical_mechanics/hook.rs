use crate::math::vector3d::Ve3;
use crate::physics::classical_mechanics::forces::Force;

/// A linear spring that follows Hooke's law.
///
/// The force on the movable end is `F = -k * (L - L0) * r_hat`, where `L` is
/// the current spring length, `L0` is its rest length, and `r_hat` is the unit
/// vector pointing from the fixed anchor to the movable end. The negative sign
/// makes the force oppose stretching and compression.
#[derive(Clone, Copy, Debug)]
pub struct Hooke {
    /// Spring stiffness, in newtons per metre (N/m).
    stiffness: f64,
    /// Spring length at rest, in metres (m).
    rest_length: f64,
}

impl Hooke {
    /// Creates a new spring with the given stiffness and rest length.
    ///
    /// # Arguments
    ///
    /// * `stiffness` - The spring stiffness in newtons per metre (N/m).
    /// * `rest_length` - The spring length at rest in metres (m).
    ///
    /// # Returns
    ///
    /// A new `Hooke` instance.
    pub fn new(stiffness: f64, rest_length: f64) -> Self {
        Self {
            stiffness,
            rest_length,
        }
    }

    /// Calculates the force exerted by the spring on the movable end.
    ///
    /// # Arguments
    ///
    /// * `anchor` - The position of the fixed anchor point of the spring.
    /// * `end` - The position of the movable end of the spring.
    ///
    /// # Returns
    ///
    /// A `Force` representing the force exerted by the spring on the movable end.
    pub fn force(&self, anchor: Ve3, end: Ve3) -> Result<Force, &'static str> {
        let mut displacement = end;
        displacement.sub_p(&anchor);

        let length = displacement.norm();
        let extension = length - self.rest_length;

        if extension == 0.0 {
            return Ok(Force::new(Ve3::zero()));
        }

        let Some(mut direction) = displacement.normalize() else {
            return Err("La direction du ressort est indéfinie");
        };

        direction.scale_p(-self.stiffness * extension);
        Ok(Force::new(direction))
    }
}