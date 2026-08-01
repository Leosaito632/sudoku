use rand::{self, seq::SliceRandom};

use super::field::Field;
pub struct Solver<'a> {
    field: &'a mut Field,
}

impl Solver<'_> {
    pub fn new(field: &mut Field) -> Solver<'_> {
        Solver { field }
    }

    // Retorna true se conseguiu resolver, false se precisa voltar
    pub fn populate_field(&mut self) -> bool {
        // Célula vazia que tem menos possibilidades
        let empty_cell = self.get_cell_with_fewest_possibilities();

        let (row, col) = match empty_cell {
            Some(coords) => coords,
            None => return true, // Se não tem célula vazia o Sudoku está resolvido
        };

        // Pega as possibilidades para esta célula
        let possibilities = self.field.get_cell(&row, &col).get_possibilities().clone();

        for (idx, is_possible) in possibilities.iter().enumerate() {
            if *is_possible == 0 {
                let value = idx + 1;

                // Tenta inserir o valor
                self.field.insert_value(value, row, col);

                if self.populate_field() {
                    return true;
                }

                // Backtracking
                let _ = self.field.remove_value(row, col);
            }
        }

        false
    }

    fn get_cell_with_fewest_possibilities(&mut self) -> Option<(usize, usize)> {
        let mut rng = rand::rng();
        let mut fewest_possib_cells: Vec<(usize, usize)> = vec![];
        let mut some_fewest_possib: Option<usize> = None;

        for (row, col) in &self.field.get_empty_cells() {
            let cell_possib = self.field.get_cell(row, col).get_possibilities_amount();

            // dá pra fazer melhor?
            match some_fewest_possib {
                None => {
                    some_fewest_possib = Some(cell_possib);
                    fewest_possib_cells.push((*row, *col));
                }
                Some(val) => {
                    if val == cell_possib {
                        fewest_possib_cells.push((*row, *col));
                    } else if val > cell_possib {
                        some_fewest_possib = Some(cell_possib);
                        fewest_possib_cells = vec![(*row, *col)]
                    }
                }
            }
        }

        if fewest_possib_cells.len() > 0 {
            fewest_possib_cells.shuffle(&mut rng);
            Some(fewest_possib_cells[0])
        } else {
            None
        }
    }
}
