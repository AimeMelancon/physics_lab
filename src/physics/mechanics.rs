// v = d/t
// a = v/t = d/t * 1/t
// d = distance
// t = temps en seconde 
// v = vitesse instantanée à un moment donnée 
// a = accélération instantanée à un moment donnée
// Components in x to base of the physic formula.
// xf = xi + vxi*t + 0.5*ax*t^2
// vxf = vxi + ax*t
// ax = (vxf - vxi)/t
// So, to do the first Newton law, we need to know the mass of the object and the force applied on it.
// F= ma where the a have 3 components : x, y ,z

use crate::math::vector3d::Ve3;
use crate::physics::forces::Force;

#[derive(Clone, Copy)]
pub struct Particle{
    position : Ve3,
    velocity : Ve3,
    acceleration : Ve3,
    mass : f64
}


impl Particle{
    pub fn new(position : Ve3, velocity : Ve3, acceleration : Ve3, mass : f64) -> Self{
        Self{
            position,
            velocity,
            acceleration,
            mass
        }
    }

    pub fn update_constant_acceleration(&mut self, dt: f64) -> Result<Ve3, &'static str> {
        if !dt.is_finite() || dt < 0.0 {
            return Err("La durée doit être positive ou nulle et finie");
        }

        let mut displacement = self.velocity;
        displacement.scale_p(dt);

        let mut acceleration_displacement = self.acceleration;
        acceleration_displacement.scale_p(0.5 * dt * dt);
        displacement.add_p(&acceleration_displacement);
        self.position.add_p(&displacement);

        let mut velocity_change = self.acceleration;
        velocity_change.scale_p(dt);
        self.velocity.add_p(&velocity_change);

        Ok(displacement)
    }

    pub fn step(&mut self, dt: f64, forces: &[Force]) -> Result<Ve3, &'static str> {
        if !dt.is_finite() || dt < 0.0 {
            return Err("La durée doit être positive ou nulle et finie");
        }

        let mut net_force = Force::new(Ve3::zero());
        net_force.sum_forces(forces);

        self.acceleration = net_force.calculate_acceleration(self.mass)?;
        self.update_constant_acceleration(dt)
    }
}

#[derive(Clone, Copy)]
pub struct Newton{
    particle : Particle,
    force : Force
}

pub fn newton_law(particle : Particle, force : Force) -> Newton{
    Newton{
        particle,
        force
    }
}

impl std::fmt::Display for Newton{
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "Position : {:.2} m, vitesse : {:.2} m/s, accélération : {:.2} m/s², masse : {:.2} kg, force : {:.2} N",
            self.particle.position,
            self.particle.velocity,
            self.particle.acceleration,
            self.particle.mass,
            self.force.get_force(),
        )
    }
}