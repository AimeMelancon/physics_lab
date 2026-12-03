mod recursive;
mod math;
mod physics;
use crate::recursive::fibo;
use crate::math::vector3d::{Ve3};
use crate::physics::forces::Force;
use crate::physics::mechanics::{Particle, newton_law};

fn main() {
    println!("Hello, world!");

    for i in (0..=5).rev(){
        println!("{} est le nombre de Fibonacci de {}",fibo(i),i);
    }

    // Caisse de 10 kg glissant à droite, poussée sur un sol horizontal rugueux.
    let mass = 10.0;
    let gravity = 9.81;
    let kinetic_friction_coefficient = 0.2;
    let push_magnitude = 30.0;

    let mut weight = Force::new(Ve3::zero());
    weight.add_gravitational_force(mass, Ve3::new(0.0, -gravity, 0.0));

    let normal_force = Force::new(Ve3::new(0.0, mass * gravity, 0.0));
    let friction_force = Force::new(Ve3::new(
        -kinetic_friction_coefficient * mass * gravity,
        0.0,
        0.0,
    ));
    let push_force = Force::new(Ve3::new(push_magnitude, 0.0, 0.0));

    let forces = [push_force, friction_force, normal_force, weight];
    let mut net_force = Force::new(Ve3::zero());
    net_force.sum_forces(&forces);
    let acceleration = net_force
        .calculate_acceleration(mass)
        .expect("La masse doit être positive et finie");

    println!("Force résultante : {:.2} N", net_force.get_force());
    println!("Accélération de la caisse : {:.2} m/s²", acceleration);

    let mut particle = Particle::new(
        Ve3::zero(),
        Ve3::new(2.0, 0.0, 0.0),
        acceleration,
        mass,
    );
    let duration = 3.0;
    let displacement = particle
        .step(duration, &forces)
        .expect("La durée doit être valide");
    println!(
        "Après {:.1} s, déplacement : {:.2} m",
        duration,
        displacement,
    );

    let newton = newton_law(particle, net_force);
    println!("État final de la particule : {}", newton);

}
