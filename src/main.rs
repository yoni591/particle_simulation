mod constants;
mod charge;
mod vector;
mod particle;

use constants::{PARTICLE_COUNT, SCREEN_SIZE};
use particle::Particle;

use glutin_window::GlutinWindow as Window;
use graphics::color::BLACK;
use graphics::types::Color;
use opengl_graphics::{GlGraphics, OpenGL};
use piston::event_loop::{EventSettings, Events};
use piston::input::{RenderArgs, RenderEvent, UpdateArgs, UpdateEvent};
use piston::window::WindowSettings;

use rand::{self, Rng};

pub struct App {
    gl: GlGraphics, // OpenGL drawing backend.
    
    particles: Vec<Particle>  // Rotation for the square.
}

impl App {
    fn render(&mut self, args: &RenderArgs) {
        use graphics::*;

        const BACKGROUND_COLOR: Color = BLACK;

        self.gl.draw(args.viewport(), |c, gl| {
            // Clear the screen.
            clear(BACKGROUND_COLOR, gl);

            for particle in &self.particles {
                particle.render(gl, &c, args);
            }
        });
    }

    fn update(&mut self, args: &UpdateArgs) {
        let clone = self.particles.clone();

        for particle in &mut self.particles {
            particle.update(&clone, args);
        }
    }
}

fn main() {
    // Change this to OpenGL::V2_1 if not working.
    let opengl = OpenGL::V3_2;

    // Create a Glutin window.
    let mut window: Window = WindowSettings::new("Particle Simulation", SCREEN_SIZE)
        .graphics_api(opengl)
        .exit_on_esc(true)
        .build()
        .unwrap();

    // Create a new game and run it.
    let mut app = App {
        gl: GlGraphics::new(opengl),
        
        particles: {
            let mut particles = Vec::with_capacity(PARTICLE_COUNT);
            let mut rng = rand::thread_rng();
            
            for _ in 0..PARTICLE_COUNT {
                particles.push(rng.gen());
            }

            particles
        }
    };

    let mut events = Events::new(EventSettings::new());
    while let Some(e) = events.next(&mut window) {
        if let Some(args) = e.render_args() {
            app.render(&args);
        }

        if let Some(args) = e.update_args() {
            app.update(&args);
        }
    }
}