use rand::seq::SliceRandom;

use iced::{
    Element,
    Length::Fill,
    widget::{button, column, grid, row, text},
};

#[derive(Debug, Clone)]
pub enum Message {
    NumberChanged(usize),
    ValueInserted(usize, usize, usize),
}

pub struct Field {
    pub cells: [[usize; 9]; 9],
    pub selected_number: usize,
}

impl Field {
    pub fn insert_value(&mut self, value: usize, line: usize, col: usize) -> bool {
        if self.check_line(line, value)
            && self.check_column(col, value)
            && self.check_section(line, col, value)
        {
            self.cells[line][col] = value;
            return true;
        }
        false
    }

    fn check_line(&self, line: usize, value: usize) -> bool {
        let line = self.cells[line];
        if line.contains(&value) {
            return false;
        }
        true
    }
    fn check_column(&self, col: usize, value: usize) -> bool {
        for linha in self.cells {
            if linha[col] == value {
                return false;
            }
        }
        true
    }
    fn check_section(&self, line: usize, col: usize, value: usize) -> bool {
        let lines_to_check: [usize; 2];
        let cols_to_check: [usize; 2];
        if ((line + 1) % 3) == 1 {
            lines_to_check = [line + 1, line + 2];
        } else if ((line + 1) % 3) == 2 {
            lines_to_check = [line + 1, line - 1];
        } else {
            lines_to_check = [line - 1, line - 2];
        }
        if ((col + 1) % 3) == 1 {
            cols_to_check = [col + 1, col + 2];
        } else if ((col + 1) % 3) == 2 {
            cols_to_check = [col + 1, col - 1];
        } else {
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

    pub fn view(&self) -> Element<'_, Message> {
        let mut col = column![].spacing(15);
        let mut subcol = column![].spacing(5);
        let mut number_selector = grid![].spacing(10).columns(3).width(200);

        // Quebrar essa parte em funções menores
        for i in 0..9 {
            let mut row = row![].spacing(15);
            for j in 0..3 {
                // Eu devia ter feito isso do jeito normal...
                row =
                    // Cria um sub-row com 3 células (ex: (0,0) (0,1) (0,2))
                    // e coloca na row com espaçamento maior para dividir visualmente as células
                    // | | |   | | |   | | |   <--- Tipo isso
                    row.push(
                        row![
                            button(text(self.cells[i][3 * j])).on_press(Message::ValueInserted(
                                self.selected_number,
                                i,
                                3 * j,
                            )),
                            button(text(self.cells[i][3 * j + 1])).on_press(
                                Message::ValueInserted(self.selected_number, i, 3 * j + 1)
                            ),
                            button(text(self.cells[i][3 * j + 2])).on_press(
                                Message::ValueInserted(self.selected_number, i, 3 * j + 2)
                            )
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

        for i in 1..10 {
            number_selector = number_selector.push(
                button(text(i).center())
                    .width(Fill)
                    .on_press(Message::NumberChanged(i)),
            );
        }
        column![col, number_selector].spacing(50).into()
    }

    pub fn update(&mut self, message: Message) {
        match message {
            Message::NumberChanged(number) => {
                self.selected_number = number;
            }

            Message::ValueInserted(value, line, col) => {
                self.insert_value(value, line, col);
            }
        }
    }
}

impl Default for Field {
    fn default() -> Self {
        let mut field = Field {
            cells: [[0; 9]; 9],
            selected_number: 1,
        };
        let mut numbers: Vec<i32> = (1..=10).collect();
        let mut rng = rand::rng();
        numbers.shuffle(&mut rng);

        field
    }
}
