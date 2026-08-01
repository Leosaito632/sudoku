mod field;
mod number_selector;
mod solver;

use iced::{
    Alignment::Center,
    Element,
    Length::Fill,
    widget::{button, column, container, toggler},
};

use field::Field;
use number_selector::NumberSelector;
use solver::Solver;

#[derive(Debug, Clone)]
pub enum Message {
    NumberChanged(usize),
    ValueInserted(usize, usize),
    Back,
    ShowMistakesToggle(bool),
}

pub struct Sudoku {
    pub selected_number: usize,
    field: Field,
    number_selector: NumberSelector,
    show_mistakes: bool,
}

impl Sudoku {
    pub fn view(&self) -> Element<'_, Message> {
        column![
            container(
                toggler(self.show_mistakes)
                    .label("Show Mistakes")
                    .on_toggle(Message::ShowMistakesToggle)
            )
            .width(Fill)
            .height(100)
            .padding(10)
            .align_right(Fill),
            container(
                column![
                    self.field.view(),
                    self.number_selector.view(),
                    button("Back").on_press(Message::Back)
                ]
                .align_x(Center)
                .spacing(50),
            )
            .center(Fill)
        ]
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

            Message::Back => (),

            Message::ShowMistakesToggle(is_checked) => self.show_mistakes = is_checked,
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
        field.remove_random_values(20);
        Sudoku {
            selected_number: 1,
            field: field,
            number_selector: NumberSelector {},
            show_mistakes: false,
        }
    }
}
