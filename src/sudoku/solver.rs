use std::vec;

use rand::{self, seq::SliceRandom};

use super::field::Field;
pub struct Solver {}

enum SolveMode {
    Populate,
    CheckSingleSolution,
}

impl Solver {
    pub fn generate_single_solution_field(field: &mut Field, qnt_remov: usize) -> Option<Field> {
        let mut ok: bool = false;
        let mut solution: Option<Field> = None;
        let mut solutions_counter: usize = 0;
        while !ok {
            // Reinicia variáveis
            field.clear();
            solutions_counter = 0;

            Solver::solve_field(&mut solutions_counter, field, &SolveMode::Populate);
            solution = Some(field.clone());
            field.remove_random_values(qnt_remov);
            ok = Solver::solve_field(
                &mut solutions_counter,
                field,
                &SolveMode::CheckSingleSolution,
            );
        }
        solution
    }

    // Retorna true se conseguiu resolver, false se precisa voltar
    fn solve_field(solutions_counter: &mut usize, field: &mut Field, mode: &SolveMode) -> bool {
        // Célula vazia que tem menos possibilidades
        let empty_cell = Solver::get_cell_with_fewest_possibilities(&field);

        let (row, col) = match empty_cell {
            Some(coords) => coords,
            None => {
                match mode {
                    SolveMode::CheckSingleSolution => *solutions_counter += 1, // Só conta soluções ao checar para solução única

                    SolveMode::Populate => (),
                }
                return true; // Se não tem célula vazia o Sudoku está resolvido
            }
        };

        // Pega as possibilidades para esta célula
        let possibilities = field.get_cell(row, col).get_possibilities().clone();

        for (idx, is_possible) in possibilities.iter().enumerate() {
            if *is_possible == 0 {
                let value = idx + 1;

                // Tenta inserir o valor
                field.insert_value(value, row, col);

                if Solver::solve_field(solutions_counter, field, mode) {
                    // Só retorna se não estiver checando para solução única
                    if let SolveMode::Populate = mode {
                        return true;
                    }
                }
                // Backtracking
                let _ = field.remove_value(row, col);

                // Se tiver mais de uma solução encontrada já deu errado
                if *solutions_counter >= 2 {
                    return false;
                }
            }
        }
        match mode {
            SolveMode::CheckSingleSolution => *solutions_counter == 1,
            SolveMode::Populate => false,
        }
    }

    fn get_cell_with_fewest_possibilities(field: &Field) -> Option<(usize, usize)> {
        let mut rng = rand::rng();
        let mut fewest_possib_cells: Vec<(usize, usize)> = vec![];
        let mut some_fewest_possib: Option<usize> = None;

        for (row, col) in field.get_empty_cells() {
            let cell_possib = field.get_cell(row, col).get_possibilities_amount();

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

        if fewest_possib_cells.len() > 0 {
            fewest_possib_cells.shuffle(&mut rng);
            Some(fewest_possib_cells[0])
        } else {
            None
        }
    }
}

mod tests {
    use crate::sudoku::{
        field::Field,
        solver::{SolveMode, Solver},
    };

    #[test]
    fn test_solution_check_backtracking() {
        // O campo deve ser o mesmo antes e depois de checar solução única
        let mut field = Field::default();
        let mut solutions_counter = 0;
        Solver::solve_field(&mut solutions_counter, &mut field, &SolveMode::Populate);
        field.remove_random_values(20);
        let field_before = field.clone();
        Solver::solve_field(
            &mut solutions_counter,
            &mut field,
            &SolveMode::CheckSingleSolution,
        );

        assert_eq!(field_before, field)
    }
}
