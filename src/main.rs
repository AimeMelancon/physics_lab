mod recursive;
mod math;
mod physics;
use crate::recursive::fibo;
use crate::math::vector3d::{Ve3};
use crate::physics::classical_mechanics::forces::Force;
use crate::physics::classical_mechanics::mechanics::{Particle, newton_law};
use crate::physics::optics::snell_descartes::{critical_angle, transmitted_angle};
use crate::physics::optics::RefractiveIndex;

fn main() {
    println!("Hello, world!");

    for i in (0..=5).rev(){
        println!("{} est le nombre de Fibonacci de {}",fibo(i),i);
    }

    let glass_index = RefractiveIndex::new(1.5).expect("Indice de verre valide");
    let air_index = RefractiveIndex::new(1.0).expect("Indice d'air valide");
    let incident_angle_degrees = 30.0;
    let transmitted = transmitted_angle(glass_index, air_index, incident_angle_degrees)
        .expect("L'angle ne doit pas produire de réflexion totale");
    let critical = critical_angle(glass_index, air_index)
        .expect("Un angle critique existe pour le passage du verre à l'air");

    println!(
        "Snell-Descartes : {incident_angle_degrees:.2}° dans le verre donne {transmitted:.2}° dans l'air"
    );
    println!("Angle critique verre-air : {critical:.2}°");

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
