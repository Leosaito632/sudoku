use rand::{self, RngExt};

use super::field::Field;

pub fn populate_field(field: &mut Field) -> Result<(), String> {
    let mut rng = rand::rng();

    // Coloca um valor aleatório em uma posição aleatória
    let row = rng.random_range(0..9);
    let col = rng.random_range(0..9);
    let value = rng.random_range(1..=9);
    field.insert_value(value, row, col);

    let affected_cells = field.get_affected_cells(row, col);

    // Usar uma tupla de 3 valores é uma boa ideia?
    let mut some_smallest: Option<(usize, usize, usize)> = None;

    // Transformar em uma função?
    for (row, col) in affected_cells {
        //          Devia ter um get pra isso |
        //                                    V
        let cell_possibilities = field.cells[row][col].get_possibilities_amount();

        if cell_possibilities == 0 {
            return Err(format!(
                "Falha ao popular campo. Célula ({},{}) não tem nenhum valor possível.",
                { row },
                { col }
            ));
        }

        // O None e o true do Some fazem a mesma coisa
        // dá pra fazer melhor?
        match some_smallest {
            None => some_smallest = Some((row, col, cell_possibilities)),
            Some((row, col, val)) => {
                if val > cell_possibilities {
                    some_smallest = Some((row, col, cell_possibilities));
                }
            }
        }
    }

    let (row, col, _) = some_smallest
        .expect("Erro inesperado. A variável 'smallest' devia ter um valor nesse ponto");

    // Achoq que isso devia ser uma função também...
    let mut smallest_possible_value: usize = 0;
    for (idx, bool_val) in field.cells[row][col].get_possibilities().iter().enumerate() {
        // Devolve o index do primeiro true que encontra.
        if *bool_val {
            smallest_possible_value = idx + 1;
            break;
        }
    }

    field.insert_value(smallest_possible_value, row, col);

    Ok(())
}
