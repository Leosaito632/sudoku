mod field;
mod number_selector;
mod solver;

use iced::{
    Alignment::Center,
    Element,
    Length::Fill,
    widget::{button, column, container},
};

use field::Field;
use number_selector::NumberSelector;
use solver::Solver;

#[derive(Debug, Clone)]
pub enum Message {
    NumberChanged(usize),
    ValueInserted(usize, usize),
    Menu,
}
pub struct Sudoku {
    pub selected_number: usize,
    field: Field,
    number_selector: NumberSelector,
}

impl Sudoku {
    pub fn view(&self) -> Element<'_, Message> {
        container(
            column![
                self.field.view(),
                self.number_selector.view(),
                button("Back").on_press(Message::Menu)
            ]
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

            Message::Menu => {
                print!("Voltar legal!")
            }
        }
    }
}

impl Default for Sudoku {
    fn default() -> Self {
        let mut field = Field::default();
        let mut solver = Solver::new(&mut field);
        if !solver.populate_field() {
            println!("Falha ao popular campo! Isso não devia acontecer...");
        }
        Sudoku {
            selected_number: 1,
            field: field,
            number_selector: NumberSelector {},
        }
    }
}
