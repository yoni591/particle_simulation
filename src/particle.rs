use graphics::{Context, Graphics, Ellipse, DrawState, Transformed, draw_state::Blend};
use opengl_graphics::GlGraphics;
use piston::{UpdateArgs, RenderArgs};
use rand::{prelude::Distribution, distributions::Standard};

use crate::{charge::Charge::{self, *}, vector::Vector, constants::{K, SCREEN_SIZE, S, F}};

#[derive(Debug, Clone, Copy, Default)]
pub struct Particle {
    pos: Vector,
    vel: Vector,
    mass: f64,
    charge: Charge
}

impl Particle {
    pub fn new(vel: Vector, pos: Vector, mass: f64, charge: Charge) -> Self {
        Particle {vel, pos, mass, charge }
    }

    pub fn new_electron(vel: Vector, pos: Vector) -> Self {
        Particle::new(vel, pos, 1.0, Negative)
    }

    pub fn new_proton(vel: Vector, pos: Vector) -> Self {
        Particle::new(vel, pos, 1.0, Positive)
    }

    pub fn new_neutron(vel: Vector, pos: Vector) -> Self {
        Particle::new(vel, pos, 1.0, Neutral)
    }

    fn calculate_electromagnetic_repulsion(&self, other: &Particle) -> f64 {
        K * f64::from(self.charge) * f64::from(other.charge) / self.pos.distance(&other.pos).powi(2)
    }

    fn calculate_subatomic_repulsion(&self, other: &Particle) -> f64 {
        S * self.pos.distance(&other.pos).powi(-3)
    }

    pub fn apply_force(&mut self, force: &Vector, dt: f64) -> &mut Self {
        self.vel +=  dt * force.clone()/self.mass;
        self.vel *= F;

        self
    }

    pub fn apply_velocity(&mut self, dt: f64) -> &mut Self {
        self.pos += dt * self.vel;
        self.pos.x = (self.pos.x + SCREEN_SIZE[0]/2.) % SCREEN_SIZE[0] - SCREEN_SIZE[0]/2.;
        self.pos.y = (self.pos.y + SCREEN_SIZE[1]/2.) % SCREEN_SIZE[1] - SCREEN_SIZE[1]/2.;

        self
    }

    pub fn apply_attraction_force(&mut self, other: &Self, dt: f64) -> &mut Self {
        self.apply_force(&(self.calculate_electromagnetic_repulsion(other) * (self.pos-other.pos).normalized()), dt);
        self.apply_force(&(self.calculate_subatomic_repulsion(other) * (self.pos-other.pos).normalized()), dt)
    }

    pub fn update(&mut self, others: &Vec<Particle>, args: &UpdateArgs) -> &mut Self {
        for other in others {
            if self != other {
                self
                .apply_attraction_force(other, args.dt);
            }
        }

        self.apply_velocity(args.dt)
    }

    pub fn render(&self, gl: &mut GlGraphics, c: &Context, _args: &RenderArgs) -> &Self {
        let e: Ellipse = Ellipse::new(self.charge.get_color());
        let rectangle = [-self.charge.get_radius(), -self.charge.get_radius(), 2.*self.charge.get_radius(), 2.*self.charge.get_radius()];
        const DRAW_STATE: DrawState = DrawState { blend: Some(Blend::Alpha), stencil: None, scissor: None };
        let transform = c.transform
        .trans(SCREEN_SIZE[0]/2., SCREEN_SIZE[1]/2.)
        .trans(self.pos.x, self.pos.y);

        gl.ellipse(&e, rectangle, &DRAW_STATE, transform);

        self
    }
}

impl Distribution<Particle> for Standard {
    fn sample<R: rand::Rng + ?Sized>(&self, rng: &mut R) -> Particle {
        Particle::new(
            [rng.gen_range(-10.0..10.0), rng.gen_range(-100.0..100.0)].into(),
            [rng.gen_range(-100.0..100.0), rng.gen_range(-500.0..500.0)].into(),
            1.,
            rng.gen()
        )
    }
}

impl PartialEq for Particle {
    fn eq(&self, other: &Self) -> bool {
        self.pos == other.pos && self.mass.eq(&other.mass) && self.charge == other.charge 
    }
}
impl Eq for Particle {}
