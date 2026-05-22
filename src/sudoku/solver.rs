use rand::{self, RngExt, seq::SliceRandom};

use super::field::Field;

pub fn populate_field(field: &mut Field) -> Result<(), String> {
    let mut rng = rand::rng();

    // Coloca um valor aleatório em uma posição aleatória
    let row = rng.random_range(0..9);
    let col = rng.random_range(0..9);
    let value = rng.random_range(1..=9);
    field.insert_value(value, row, col);

    let affected_cells = field.get_affected_cells(row, col);

    if let Some(value) = fun_name(field, affected_cells) {
        return value;
    }
    Ok(())
}

fn fun_name(
    field: &mut Field,
    affected_cells: std::collections::HashSet<(usize, usize)>,
) -> Option<Result<(), String>> {
    let mut rng = rand::rng();
    let mut fewest_possib_cells: Vec<(usize, usize)> = vec![];
    let mut some_fewest_possib: Option<usize> = None;
    for (row, col) in affected_cells {
        let cell_possib = field.get_cell(row, col).get_possibilities_amount();

        if cell_possib == 0 {
            return Some(Err(format!(
                "Falha ao popular campo. Célula ({},{}) não tem nenhum valor possível.",
                { row },
                { col }
            )));
        }

        // O None e o true do Some fazem a mesma coisa
        // dá pra fazer melhor?
        match some_fewest_possib {
            None => {
                some_fewest_possib = Some(cell_possib);
                fewest_possib_cells.push((row, col));
            }
            Some(val) => {
                if val == cell_possib {
                    fewest_possib_cells.push((row, col));
                } else if val > cell_possib {
                    some_fewest_possib = Some(cell_possib);
                    fewest_possib_cells = vec![(row, col)]
                }
            }
        }
    }
    fewest_possib_cells.shuffle(&mut rng);
    let (row, col) = fewest_possib_cells[0];
    let mut smallest_possible_value: usize = 0;
    for (idx, bool_val) in field
        .get_cell(row, col)
        .get_possibilities()
        .iter()
        .enumerate()
    {
        // Devolve o index do primeiro true que encontra.
        if *bool_val {
            smallest_possible_value = idx + 1;
            break;
        }
    }
    field.insert_value(smallest_possible_value, row, col);
    // Usar uma tupla de 3 valores é uma boa ideia?

    // Transformar em uma função?

    // Achoq que isso devia ser uma função também...

    None
}
