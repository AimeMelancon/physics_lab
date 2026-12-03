mod recursive;
mod math;
mod physics;
use crate::recursive::fibo;
use crate::math::vector3d::{Ve3};
use crate::physics::mechanics::{Particle, Force, newton_law};

fn main() {
    println!("Hello, world!");

    for i in (0..=5).rev(){
        println!("{} est le nombre de Fibonacci de {}",fibo(i),i);
    }

    let  ve1 = Ve3::new(10.0,10.0,10.0);
    let  ve2 = Ve3::new(-5.0,0.0,-5.0);

    let  ve3 = ve1.cross_p(&ve2);

    println!("{}",ve3.to_string());

    let mut ve4 = ve3.cross_p(&ve1);

    ve4.set_x(ve4.get_x()+1.0);
    ve4.set_y(ve4.get_y()+1.0);
    ve4.set_z(ve4.get_z()+1.0);
    let mut ve5 = ve4.normalize().unwrap_or(Ve3::new(0.0, 0.0, 0.0));
    
    println!("{} is vector 5 and the norm of the vector is {}",ve5.to_string(), ve5.norm());

    ve5.sub_p(&ve3);
    ve5.add_p(&ve1);
    println!("{} is vector 5 after substracting ve3 and adding ve1",ve5.to_string());
    ve5.scale_p(2.0);
    println!("{} is vector 5 after scaling by 2",ve5.to_string());
    println!("{} is vector 4",ve4.to_string());

    let particle = Particle::new(Ve3::new(0.0,0.0,0.0), Ve3::new(1.0,1.0,1.0), Ve3::new(0.0,0.0,0.0), 1.0);
    let mut force = Force::new(Ve3::zero());
    force.sum_forces(&[], Some(1.0), Some(Ve3::new(1.0,1.0,1.0)));
    println!("Force calculée avec F=ma : {}", force.get_force().to_string());

    let mut newton = newton_law(particle, force);

    println!("{} is the result of the newton law", newton.to_string());

}
