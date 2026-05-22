use rand::{self, RngExt, seq::SliceRandom};
use std::collections::HashSet;

use super::field::Field;

pub fn populate_field(field: &mut Field) -> Result<(), String> {
    let mut affected_cells = random_insert(field);

    for _ in 0..80 {
        match insert_in_affected_cell(field, affected_cells) {
            // Tratamento de erro temporário
            Err(e) => {
                println!("{}", e);
                break;
            }
            Ok(aff_cells) => affected_cells = aff_cells,
        };
    }

    Ok(())
}

fn random_insert(field: &mut Field) -> HashSet<(usize, usize)> {
    let mut rng = rand::rng();

    // Coloca um valor aleatório em uma posição aleatória
    let row = rng.random_range(0..9);
    let col = rng.random_range(0..9);
    let value = rng.random_range(1..=9);
    field.insert_value(value, row, col);
    field.get_affected_cells(row, col)
}

fn insert_in_affected_cell(
    field: &mut Field,
    affected_cells: HashSet<(usize, usize)>,
) -> Result<HashSet<(usize, usize)>, String> {
    //                                                       Propaga o erro   |
    //                                                                        V
    let (row, col) = get_cell_with_fewest_possibilities(field, affected_cells)?;

    let mut smallest_possible_value: usize = 0;

    // Itera pelas possibilidades da célula aleatória escolhida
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

    // Insere o menor valor possível na célula aleatória escolhida
    field.insert_value(smallest_possible_value, row, col);
    // Retorna células afetadas por esse insert
    Ok(field.get_affected_cells(row, col))
}

fn get_cell_with_fewest_possibilities(
    field: &mut Field,
    cells: HashSet<(usize, usize)>,
) -> Result<(usize, usize), String> {
    let mut rng = rand::rng();
    let mut fewest_possib_cells: Vec<(usize, usize)> = vec![];
    let mut some_fewest_possib: Option<usize> = None;

    for (row, col) in cells {
        let cell_possib = field.get_cell(row, col).get_possibilities_amount();
        let cell_value = field.get_cell(row, col).get_value();

        if cell_possib == 0 {
            if cell_value == None {
                return Err(format!(
                    "Falha ao popular campo. Célula ({},{}) não tem nenhum valor possível.",
                    { row },
                    { col }
                ));
            } else {
                continue;
            }
        }

        // O None e o true do Some fazem a mesma coisa
        // dá pra fazer melhor?
        match some_fewest_possib {
            None => {
                some_fewest_possib = Some(cell_possib);
                fewest_possib_cells.push((row, col));
            }
            Some(val) => {
                //if val == cell_possib {
                fewest_possib_cells.push((row, col));
                //} else if val > cell_possib {
                //    some_fewest_possib = Some(cell_possib);
                //    fewest_possib_cells = vec![(row, col)]
                //}
            }
        }
    }

    fewest_possib_cells.shuffle(&mut rng);

    Ok(fewest_possib_cells[0])
}
