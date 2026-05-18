mod cell;

use std::array::from_fn;

use iced::widget::{Column, button, column, row, text};

use crate::sudoku::Message;
use cell::Cell;

pub struct Field {
    pub cells: [[Cell; 9]; 9],
}

impl Field {
    pub fn insert_value(&mut self, value: usize, line: usize, col: usize) -> bool {
        if self.is_line_free(line, value)
            && self.is_column_free(col, value)
            && self.is_section_free(line, col, value)
        {
            self.cells[line][col].value = Some(value);
            return true;
        }
        false
    }

    fn is_line_free(&self, line: usize, value: usize) -> bool {
        let line = &self.cells[line];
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
    fn is_section_free(&self, line: usize, col: usize, value: usize) -> bool {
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
        if ((line + 1) % 3) == 1 {
            lines_to_check = [line + 1, line + 2];
        }
        // Segunda linha da seção
        else if ((line + 1) % 3) == 2 {
            lines_to_check = [line + 1, line - 1];
        }
        // Terceira linha da seção
        else {
            lines_to_check = [line - 1, line - 2];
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

        // Quebrar essa parte em funções menores
        for i in 0..9 {
            let mut row = row![].spacing(15);
            for j in 0..3 {
                let val1 = match self.cells[i][3 * j].value {
                    None => " ".to_string(),
                    Some(val) => format!("{}", val),
                };
                let val2 = match self.cells[i][3 * j + 1].value {
                    None => " ".to_string(),
                    Some(val) => format!("{}", val),
                };
                let val3 = match self.cells[i][3 * j + 2].value {
                    None => " ".to_string(),
                    Some(val) => format!("{}", val),
                };
                // Eu devia ter feito isso do jeito normal...
                row =
                    // Cria um sub-row com 3 células (ex: (0,0) (0,1) (0,2))
                    // e coloca na row com espaçamento maior para dividir visualmente as células
                    // | | |   | | |   | | |   <--- Tipo isso
                    row.push(
                        row![
                            button(text(val1)).on_press(Message::ValueInserted(
                                i,
                                3 * j,
                            )).width(30),
                            button(text(val2)).on_press(
                                Message::ValueInserted(i, 3 * j + 1)
                            ).width(30),
                            button(text(val3)).on_press(
                                Message::ValueInserted(i, 3 * j + 2)
                            ).width(30)
                        ]
                        .spacing(5),
                    )
            }
            // A criação das colunas é mais normal
            // Adiciona a row criada em uma sub-coluna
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
