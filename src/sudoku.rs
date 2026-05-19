mod field;
mod number_selector;
mod solver;

use iced::{
    Alignment::Center,
    Element,
    Length::Fill,
    widget::{column, container},
};

use field::Field;
use number_selector::NumberSelector;

#[derive(Debug, Clone)]
pub enum Message {
    NumberChanged(usize),
    ValueInserted(usize, usize),
}

pub struct Sudoku {
    pub selected_number: usize,
    field: Field,
    number_selector: NumberSelector,
}

impl Sudoku {
    pub fn view(&self) -> Element<'_, Message> {
        container(
            column![self.field.view(), self.number_selector.view()]
                .align_x(Center)
                .spacing(50),
        )
        .center(Fill)
        .into()
    }
    pub fn update(&mut self, message: Message) {
        match message {
            Message::NumberChanged(number) => {
                self.selected_number = number;
            }

            Message::ValueInserted(line, col) => {
                self.field.insert_value(self.selected_number, line, col);
            }
        }
    }
}

impl Default for Sudoku {
    fn default() -> Self {
        Sudoku {
            selected_number: 1,
            field: Field::default(),
            number_selector: NumberSelector {},
        }
    }
}
