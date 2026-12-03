// v = d/t
// a = v/t = d/t * 1/t
// d = distance
// t = temps en seconde 
// v = vitesse instantanée à un moment donnée 
// a = accélération instantanée à un moment donnée
// Components in x to base of the physic formula.
// xf =xi + vxi*t + ax*t^2
// vxf = vxi + ax*t
// ax = (vxf - vxi)/t
// So, to do the first Newton law, we need to know the mass of the object and the force applied on it.
// F= ma where the a have 3 components : x, y ,z

use crate::math::vector3d::Ve3;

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
}

pub struct Force{
    force : Ve3
}

impl Force{
    pub fn new(force : Ve3) -> Self{
        Self{
            force
        }
    }
    pub fn get_force(&self) -> &Ve3{
        &self.force
    }
    pub fn set_force(&mut self, force : Ve3){
        self.force = force;
    }

    pub fn sum_forces(&mut self, forces: &[Ve3],mass: Option<f64>, acceleration: Option<Ve3>) {
        if let (Some(mass), Some(mut acceleration)) = (mass, acceleration) {
            acceleration.scale_p(mass);
            self.force = acceleration;
        } else {
            self.force = Ve3::zero();
            for force in forces {
                self.force.add_p(force);
            }
        }
    }
}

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

impl Newton{
    pub fn to_string(&self) -> String{
        format!("Particle position : {}, velocity : {}, acceleration : {}, mass : {} and Force : {}", self.particle.position.to_string(), self.particle.velocity.to_string(), self.particle.acceleration.to_string(), self.particle.mass, self.force.force.to_string())
    }
}