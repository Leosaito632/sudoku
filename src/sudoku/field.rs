mod cell;

use std::{array::from_fn, collections::HashSet};

use iced::{
    wgpu::util::new_instance_with_webgpu_detection,
    widget::{Column, button, column, row, text},
};

use crate::sudoku::Message;
use cell::Cell;

pub struct Field {
    pub cells: [[Cell; 9]; 9],
}

impl Field {
    pub fn insert_value(&mut self, value: usize, row: usize, col: usize) -> bool {
        //if self.get_affected_cells(row, col).contains(Some(value)) {
        //    self.cells[row][col].value = Some(value);
        //    return true;
        //}
        false
    }

    fn get_cells_idx_in_row(&self, row: usize) -> Vec<(usize, usize)> {
        let mut cells = Vec::new();
        let cells_row = &self.cells[row];
        for (col, _) in cells_row.iter().enumerate() {
            cells.push((row, col));
        }
        cells
    }
    fn get_cells_idx_in_column(&self, col: usize) -> Vec<(usize, usize)> {
        let mut cells = Vec::new();
        //for (row, _) in self.cells.iter().enumerate() {
        //    cells.push((row, col));
        //}
        cells
    }
    fn get_cells_idx_in_section(&self, row: usize, col: usize) -> Vec<&Cell> {
        let mut cells = Vec::new();

        let lines_to_check: [usize; 2];
        let cols_to_check: [usize; 2];

        // Primeira linha da seção
        if ((row + 1) % 3) == 1 {
            lines_to_check = [row + 1, row + 2];
        }
        // Segunda linha da seção
        else if ((row + 1) % 3) == 2 {
            lines_to_check = [row + 1, row - 1];
        }
        // Terceira linha da seção
        else {
            lines_to_check = [row - 1, row - 2];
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
        for i in lines_to_check {
            for j in cols_to_check {
                cells.push(&self.cells[i][j]);
            }
        }
        cells
    }

    pub fn get_affected_cells(&self, row: usize, col: usize) -> HashSet<&Cell> {
        let mut affected_cells: HashSet<&Cell> = HashSet::new();

        let cells_in_col = self.get_cells_idx_in_column(col);
        let cells_in_row = self.get_cells_idx_in_row(row);
        let cells_in_section = self.get_cells_idx_in_section(row, col);

        affected_cells.extend(cells_in_col);
        affected_cells.extend(cells_in_row);
        affected_cells.extend(cells_in_section);
        affected_cells
    }

    fn is_line_free(&self, row: usize, value: usize) -> bool {
        let line = &self.cells[row];
        for cell in line {
            if *cell == value {
                return false;
            }
        }
        true
    }
    fn is_column_free(&self, col: usize, value: usize) -> bool {
        for linha in &self.cells {
            if linha[col] == value {
                return false;
            }
        }
        true
    }
    fn is_section_free(&self, row: usize, col: usize, value: usize) -> bool {
        /*
         * Para descobrir a posição da célula dentro de uma seção
         * podemos fazer (linha+1)%3 e (coluna+1)%3
         *
         * (0 + 1) % 3 = (3 + 1) % 3 = 1
         * (1 + 1) % 3 = (4 + 1) % 3 = 2
         * (2 + 1) % 3 = (5 + 1) % 3 = 0
         */

        let lines_to_check: [usize; 2];
        let cols_to_check: [usize; 2];

        // Primeira linha da seção
        if ((row + 1) % 3) == 1 {
            lines_to_check = [row + 1, row + 2];
        }
        // Segunda linha da seção
        else if ((row + 1) % 3) == 2 {
            lines_to_check = [row + 1, row - 1];
        }
        // Terceira linha da seção
        else {
            lines_to_check = [row - 1, row - 2];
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

        for i in lines_to_check {
            for j in cols_to_check {
                if self.cells[i][j] == value {
                    return false;
                }
            }
        }
        true
    }

    pub fn view(&self) -> Column<'_, Message> {
        let mut col = column![].spacing(15);
        let mut subcol = column![].spacing(5);
        let mut subrow = row![].spacing(5);

        for i in 0..9 {
            let mut row = row![].spacing(15);
            for j in 0..9 {
                let cell_button = button(text(self.cells[i][j].to_string()))
                    .on_press(Message::ValueInserted(i, j))
                    .width(30);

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
}

impl Default for Field {
    fn default() -> Self {
        let cell_matrix: [[Cell; 9]; 9] = from_fn(|_| from_fn(|_| Cell::new()));

        Field { cells: cell_matrix }
    }
}
