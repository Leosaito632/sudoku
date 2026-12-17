mod cell;

use std::{array::from_fn, collections::HashSet, iter::zip};

use iced::{
    Theme,
    widget::{Column, button, column, row, text},
};
use rand::RngExt;

use crate::sudoku::Message;
use cell::Cell;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Field {
    cells: [[Cell; 9]; 9],
    solution: Option<[[Cell; 9]; 9]>,
    show_mistakes: bool,
    single_check: bool,
}

impl Field {
    pub fn new(show_mistakes: bool) -> Self {
        let cell_matrix: [[Cell; 9]; 9] = from_fn(|_| from_fn(|_| Cell::new()));

        Field {
            cells: cell_matrix,
            solution: None,
            show_mistakes: show_mistakes,
            single_check: false,
        }
    }

    pub fn get_cell(&self, row: usize, col: usize) -> &Cell {
        &self.cells[row][col]
    }

    pub fn insert_value(&mut self, value: usize, row: usize, col: usize) -> bool {

        if self.single_check {
            self.single_check = false;
            self.show_mistakes = false;
        }

        // Verifica se esse valor é possível nessa célula
        //if self.cells[row][col].is_value_possible(value) {

        // Verifica se tem algo na célula
        if self.cells[row][col].get_value() == None {
            // Insere o valor
            self.cells[row][col]
                .put_value(value)
                .expect("Erro inesperado. Apenas valores válidos entre 1 e 9 deveriam ser possíveis de inserir.");
            // Remove o valor da possibilidade da célula
            self.cells[row][col].remove_possibility(value);
            // Pega todas as células afetadas por essa inserção
            let affected_cells_idx = self.get_affected_cells(row, col);
            for (r, c) in affected_cells_idx {
                // Remove o valor inserido da possibilidade das células
                self.cells[r][c].remove_possibility(value);
            }

            return true;
        }
        false
    }

    pub fn remove_value(&mut self, row: usize, col: usize) -> Result<usize, String> {
        // Pega o valor removido
        let value = self.cells[row][col].remove_value();

        match value {
            Ok(Some(val)) => {
                // Adiciona de volta o valor como possibilidade da célula
                self.cells[row][col].add_possibility(val);
                // Adiciona esse valor como possibilidade nas células afetadas
                let affected_cells = self.get_affected_cells(row, col);
                for (row, col) in affected_cells {
                    self.cells[row][col].add_possibility(val);
                }
                Ok(val)
            }
            Ok(None) => Err(String::from("Essa célula não possui um valor.")),
            Err(err) => Err(err),
        }
    }

    fn get_cells_idx_in_row(&self, row: usize) -> Vec<(usize, usize)> {
        let rows: [usize; 9] = [row; 9];
        let cols: [usize; 9] = from_fn(|i| i);

        zip(rows, cols).collect()
    }

    fn get_cells_idx_in_column(&self, col: usize) -> Vec<(usize, usize)> {
        let rows: [usize; 9] = from_fn(|i| i);
        let cols: [usize; 9] = [col; 9];

        zip(rows, cols).collect()
    }

    fn get_cells_idx_in_section(&self, row: usize, col: usize) -> Vec<(usize, usize)> {
        let mut cells = Vec::new();

        let rows_to_check: [usize; 2];
        let cols_to_check: [usize; 2];

        // Primeira linha da seção
        if ((row + 1) % 3) == 1 {
            rows_to_check = [row + 1, row + 2];
        }
        // Segunda linha da seção
        else if ((row + 1) % 3) == 2 {
            rows_to_check = [row + 1, row - 1];
        }
        // Terceira linha da seção
        else {
            rows_to_check = [row - 1, row - 2];
        }
        // Primeira coluna da seção
        if ((col + 1) % 3) == 1 {
            cols_to_check = [col + 1, col + 2];
        }
        // Segunda coluna da seção
        else if ((col + 1) % 3) == 2 {
            cols_to_check = [col + 1, col - 1];
        }
        // Terceira coluna da seção
        else {
            cols_to_check = [col - 1, col - 2];
        }
        for i in rows_to_check {
            for j in cols_to_check {
                cells.push((i, j));
            }
        }
        cells
    }

    pub fn get_affected_cells(&self, row: usize, col: usize) -> HashSet<(usize, usize)> {
        let mut affected_cells = HashSet::new();

        let cells_in_col = self.get_cells_idx_in_column(col);
        let cells_in_row = self.get_cells_idx_in_row(row);
        let cells_in_section = self.get_cells_idx_in_section(row, col);

        affected_cells.extend(cells_in_col);
        affected_cells.extend(cells_in_row);
        affected_cells.extend(cells_in_section);

        affected_cells.remove(&(row, col));

        affected_cells
    }

    pub fn view(&self) -> Column<'_, Message> {
        let mut col = column![].spacing(15);
        let mut subcol = column![].spacing(5);
        let mut subrow = row![].spacing(5);

        for i in 0..9 {
            let mut row = row![].spacing(15);
            for j in 0..9 {
                let mut cell_button = button(text(self.cells[i][j].to_string()).size(28).center())
                    .width(40)
                    .height(40)
                    .on_press(Message::ValueInserted(i, j))
                    .style(button_locked_style);
                if self.cells[i][j].is_modifiable() {
                    if self.show_mistakes
                        && self.cells[i][j].get_value() != None
                        && self.cells[i][j].get_value()
                            != self.solution.map(|sol| sol[i][j].get_value()).flatten()
                    {
                        cell_button = cell_button.style(wrong_value_style);
                    } else {
                        cell_button = cell_button.style(button_input_style);
                    }
                }
                // Adiciona um botão à uma sub-linha
                subrow = subrow.push(cell_button);
                // A cada 3 itens adicionados
                // coloca a sub-linha em uma linha com espaçamento maior
                if ((j + 1) % 3) == 0 {
                    row = row.push(subrow);
                    subrow = row![].spacing(5); // Limpa a sub-linha para os próximos 3 itens
                }
            }
            // Adiciona a linha criada em uma sub-coluna
            subcol = subcol.push(row);

            if ((i + 1) % 3) == 0 {
                // A cada 3 itens adicionados
                // coloca a sub-coluna em uma coluna com espaçamento maior
                col = col.push(subcol);
                subcol = column![].spacing(5); // Limpa a sub-coluna para os próximos 3 itens
            }
        }
        col
    }

    pub fn get_empty_cells(&self) -> Vec<(usize, usize)> {
        let mut empty_cells = vec![];
        // Itera pelo campo
        for row in 0..9 {
            for col in 0..9 {
                // Verifica se tem um valor na célula
                if self.cells[row][col].get_value() == None {
                    empty_cells.push((row, col));
                }
            }
        }
        empty_cells
    }
    pub fn remove_random_values(&mut self, amount: usize) {
        let mut rng = rand::rng();
        let mut i = 0;
        while i < amount {
            let row = rng.random_range(0..9);
            let col = rng.random_range(0..9);
            if let Ok(_) = self.remove_value(row, col) {
                i += 1;
            };
        }
    }

    //pub fn clear(&mut self) {
    //    self.cells = from_fn(|_| from_fn(|_| Cell::new()));
    //}

    pub fn is_full(&self) -> bool {
        self.get_empty_cells().is_empty()
    }

    pub fn get_cells(&self) -> [[Cell; 9]; 9] {
        self.cells
    }

    pub fn get_solution(&mut self) -> Option<[[Cell; 9]; 9]> {
        self.solution
    }
    pub fn set_solution(&mut self, solution: [[Cell; 9]; 9]) {
        self.solution = Some(solution);
    }

    pub fn is_correct(&self) -> bool {
        match self.solution {
            None => false,
            Some(solution) => self.cells == solution,
        }
    }

    pub fn lock_filled_cells(&mut self) {
        for i in 0..9 {
            for j in 0..9 {
                if let Some(_) = self.cells[i][j].get_value() {
                    self.cells[i][j].set_modifiable(false);
                }
            }
        }
    }
    pub fn set_single_check(&mut self, single_check: bool) {
        self.single_check = single_check;
        self.show_mistakes = single_check;
    }
}

impl Default for Field {
    fn default() -> Self {
        Self::new(true)
    }
}

impl ToString for Field {
    fn to_string(&self) -> String {
        let mut string_final = String::from("FIELD: \n");
        string_final.push_str(build_string_from_cells(&self.cells).as_str());
        if let Some(solution) = self.solution {
            string_final.push_str("\nSOLUTION:\n");
            string_final.push_str(build_string_from_cells(&solution).as_str());
        }
        string_final
    }
}

fn build_string_from_cells(cells: &[[Cell; 9]; 9]) -> String {
    let mut string = String::new();
    for i in 0..9 {
        string.push_str("\n");
        if i == 0 || i % 3 == 0 {
            string.push_str(" ---------------------- "); // 22
            string.push_str("\n");
        }
        for j in 0..9 {
            if j == 0 || j % 3 == 0 {
                string.push_str("| ");
            }
            let val = cells[i][j].get_value();
            match val {
                Some(x) => {
                    string.push_str(x.to_string().as_str());
                }
                None => {
                    string.push_str(" ");
                }
            }
            string.push_str(" ")
        }
    }
    string
}

fn button_input_style(theme: &Theme, status: button::Status) -> button::Style {
    let palette = theme.extended_palette();

    let base = button::Style {
        text_color: palette.secondary.base.color,
        background: Some(palette.primary.base.color.into()),
        ..button::Style::default()
    };

    match status {
        button::Status::Active | button::Status::Pressed => base,
        button::Status::Hovered => button::Style {
            background: Some(palette.primary.strong.color.into()),
            ..base
        },
        _ => base,
    }
}

fn button_locked_style(theme: &Theme, status: button::Status) -> button::Style {
    let palette = theme.extended_palette();

    let base = button::Style {
        text_color: palette.primary.base.text,
        background: Some(palette.primary.base.color.into()),
        ..button::Style::default()
    };

    match status {
        button::Status::Active | button::Status::Pressed => base,
        //button::Status::Hovered => button::Style {
        //    background: Some(palette.primary.weak.color.into()),
        //    ..base
        //},
        _ => base,
    }
}

fn wrong_value_style(theme: &Theme, status: button::Status) -> button::Style {
    let palette = theme.extended_palette();

    let base = button::Style {
        text_color: palette.danger.strong.color.into(),
        background: Some(palette.primary.base.color.into()),
        ..button::Style::default()
    };

    match status {
        button::Status::Active | button::Status::Pressed => base,
        //button::Status::Hovered => button::Style {
        //    background: Some(palette.primary.weak.color.into()),
        //    ..base
        //},
        _ => base,
    }
}
