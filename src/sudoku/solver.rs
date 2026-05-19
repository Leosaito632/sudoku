use rand::{self, RngExt};

use super::field::Field;

pub fn populate_field(field: &mut Field) {
    let mut rng = rand::rng();

    // Coloca um valor aleatório em uma posição aleatória
    let line = rng.random_range(0..9);
    let col = rng.random_range(0..9);
    let value = rng.random_range(0..9);
    field.insert_value(value, line, col);
}
