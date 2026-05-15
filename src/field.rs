use iced::{
    Element,
    widget::{Column, Row, button, column, grid, row, text, text_input},
};

#[derive(Debug, Clone)]
pub enum Message {
    Increment,
    NumberChanged(usize),
    ValueInserted(usize, usize, usize),
}

pub struct Field {
    pub cells: [[usize; 9]; 9],
    pub selected_number: usize,
}

impl Field {
    pub fn insert_value(&mut self, value: usize, line: usize, col: usize) -> bool {
        if self.check_line(line, value) && self.check_column(col, value) {
            self.cells[line][col] = value;
            println!("Inseri {} em [{},{}]", value, line, col);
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
    pub fn view(&self) -> Element<'_, Message> {
        let mut grid = grid![];
        let mut rows: Row<'_, Message> = row![];
        let mut line: Column<'_, Message> = column![];

        for i in 0..9 {
            for j in 0..9 {
                grid = grid.push(
                    button(text(self.cells[i][j])).on_press(Message::ValueInserted(
                        self.selected_number,
                        i,
                        j,
                    )),
                );
            }
            rows = rows.push(button(text(i)).on_press(Message::NumberChanged(i)));
        }

        grid = grid.columns(9).spacing(10);

        line.push(grid).push(rows).into()
    }

    pub fn update(&mut self, message: Message) {
        match message {
            Message::NumberChanged(content) => {
                //let last_char = content.chars().last().unwrap();
                //self.cells[0][0] = last_char.to_digit(10).unwrap() as u8;
            }
            Message::Increment => {
                self.cells[0][0] += 1;
            }
            Message::ValueInserted(value, line, col) => {
                self.insert_value(value, line, col);
            }
        }
    }
}

impl Default for Field {
    fn default() -> Self {
        Field {
            cells: [[0; 9]; 9],
            selected_number: 1,
        }
    }
}
