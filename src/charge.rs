use graphics::{types::Color, color::{RED, GREEN, BLUE}};
use rand::{Rng, prelude::Distribution, distributions::Standard};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Charge {
    Positive,
    Negative,
    #[default]
    Neutral,
}

impl Charge {
    pub fn get_color(&self) -> Color {
        match self {
            Charge::Positive => RED,
            Charge::Negative => BLUE,
            Charge::Neutral => GREEN,
        }
    }

    pub fn get_radius(&self) -> f64 {
        match self {
            Charge::Positive => 10.,
            Charge::Negative => 10.,
            Charge::Neutral => 10.,
        }
    }
}

impl Distribution<Charge> for Standard {
    fn sample<R: Rng + ?Sized>(&self, rng: &mut R) -> Charge {
        match rng.gen::<u128>() % 3 {
            0 => Charge::Positive,
            1 => Charge::Negative,
            2 => Charge::Neutral,
            _ => unreachable!()
        }
    }
}

impl From<Charge> for f64 {
    fn from(charge: Charge) -> Self {
        match charge {
            Charge::Positive => 1.,
            Charge::Negative => -1.,
            Charge::Neutral => 0.,
        }
    }
}