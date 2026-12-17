use std::vec;

use rand::{self, seq::SliceRandom};

use super::field::Field;
pub struct Solver;

impl Solver {
    pub fn generate_single_solution_field(qnt_remov: usize, show_mistakes: bool) -> Field {
        loop {
            let mut field = Field::new(show_mistakes);
            Self::populate(&mut field);
            let solution = field.clone();
            field.remove_random_values(qnt_remov);
            if Self::has_unique_solution(&mut field) {
                field.set_solution(solution.get_cells());
                field.lock_filled_cells();
                return field;
            }
        }
    }

    fn populate(field: &mut Field) -> bool {
        let Some((row, col)) = Solver::get_cell_with_fewest_possibilities(field) else {
            return true;
        };

        let possibilities = field.get_cell(row, col).get_possibilities();
        for (idx, is_possible) in possibilities.iter().enumerate() {
            if *is_possible == 0 {
                // Tenta inserir o valor
                field.insert_value(idx + 1, row, col);

                if Solver::populate(field) {
                    return true;
                }
                // Backtracking
                let _ = field.remove_value(row, col);
            }
        }
        false
    }

    fn has_unique_solution(field: &mut Field) -> bool {
        let mut solutions_found: usize = 0;
        Self::count_solutions(field, &mut solutions_found);
        solutions_found == 1
    }
    fn count_solutions(field: &mut Field, solutions_found: &mut usize) {
        if *solutions_found > 1 {
            return;
        }
        let Some((row, col)) = Self::get_cell_with_fewest_possibilities(field) else {
            *solutions_found += 1;
            return;
        };

        let possibilities = field.get_cell(row, col).get_possibilities();
        for (idx, is_possible) in possibilities.iter().enumerate() {
            if *is_possible == 0 {
                // Tenta inserir o valor
                field.insert_value(idx + 1, row, col);

                Self::count_solutions(field, solutions_found);

                // Backtracking
                let _ = field.remove_value(row, col);

                if *solutions_found > 1 {
                    return;
                }
            }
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
    use crate::sudoku::{field::Field, solver::Solver};

    #[test]
    fn test_solution_check_backtracking() {
        // O campo deve ser o mesmo antes e depois de checar solução única
        let mut field = Field::new(true);
        Solver::populate(&mut field);
        field.remove_random_values(20);
        let field_before = field.clone();
        let mut solutions_found = 0;
        Solver::count_solutions(&mut field, &mut solutions_found);

        assert_eq!(field_before, field)
    }
}
