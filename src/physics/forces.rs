use crate::math::vector3d::Ve3;

#[derive(Clone, Copy)]
pub struct Force {
    force: Ve3,
}

impl Force {
    pub fn new(force: Ve3) -> Self {
        Self { force }
    }

    pub fn get_force(&self) -> &Ve3 {
        &self.force
    }

    pub fn set_force(&mut self, force: Ve3) {
        self.force = force;
    }

    pub fn sum_forces(&mut self, forces: &[Force]) {
        self.force = Ve3::zero();
        for force in forces {
            self.force.add_p(force.get_force());
        }
    }

    pub fn calculate_acceleration(&self, mass: f64) -> Result<Ve3, &'static str> {
        if !mass.is_finite() || mass <= 0.0 {
            return Err("La masse doit être positive et finie");
        }

        let mut acceleration = self.force;
        acceleration.div_p(mass);
        Ok(acceleration)
    }

    pub fn add_gravitational_force(&mut self, mass: f64, gravitational_acceleration: Ve3) {
        let mut gravitational_force = gravitational_acceleration;
        gravitational_force.scale_p(mass);
        self.force.add_p(&gravitational_force);
    }
}
