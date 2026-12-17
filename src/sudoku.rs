mod field;
mod number_selector;
mod solver;

use std::fs;

use iced::{
    Alignment::Center,
    Element, Event,
    Length::Fill,
    Radians, Subscription,
    advanced::{
        Widget,
        graphics::{core::event, text::cosmic_text::Action::Escape},
        image::Handle,
    },
    alignment::Vertical::Bottom,
    keyboard::{
        self, Key,
        key::{self, Named},
    },
    widget::{Space, Stack, button, column, container, image, pick_list, row, text, toggler},
};

use field::Field;
use number_selector::NumberSelector;
use solver::Solver;

#[derive(Debug, Clone)]
pub enum Message {
    ValueInserted(usize, usize),
    ValueRemoved(usize, usize),
    Undo,
    Back,
    ShowMistakesToggle(bool),
    DifficultySelected(Difficulty),
    NumberSelector(number_selector::Message),
    ClearSelection,
    CheckField,
}

pub struct Sudoku {
    field: Field,
    number_selector: NumberSelector,
    show_mistakes: bool,
    difficulty: Option<Difficulty>, // Tem que ser um Option pro pick_list funcionar
    mistakes_counter: usize,
    bg_image_handles: Option<Vec<Handle>>,
    history: Vec<Action>,
    lifes: isize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Difficulty {
    Easy = 20,
    Normal = 30,
    Hard = 40,
    Expert = 50,
}

enum Action {
    Insert(usize, usize),
    Remove(usize, usize, usize),
}

impl Sudoku {
    pub fn new() -> Self {
        //let field = Solver::generate_single_solution_field(difficulty as usize);
        Sudoku {
            field: Field::new(true),
            number_selector: NumberSelector::new(),
            show_mistakes: true,
            difficulty: None,
            mistakes_counter: 0,
            bg_image_handles: Self::load_images(),
            history: vec![],
            lifes: 3,
        }
    }

    fn initialize_field(&mut self) -> Field {
        Solver::generate_single_solution_field(
            self.difficulty
                .expect("Difficulty sempre deve ter um valor") as usize,
            self.show_mistakes,
        )
    }

    fn reset(&mut self) {
        self.field = self.initialize_field();
        self.mistakes_counter = 0;
        self.history.clear();
        self.lifes = 3;
    }

    pub fn view(&self) -> Element<'_, Message> {
        if self.difficulty == None {
            let difficulties = [
                Difficulty::Easy,
                Difficulty::Normal,
                Difficulty::Hard,
                Difficulty::Expert,
            ];
            return container(
                column![
                    pick_list(difficulties, self.difficulty, Message::DifficultySelected)
                        .placeholder("Difficulty"),
                    toggler(self.show_mistakes)
                        .label("Show Mistakes")
                        .on_toggle(Message::ShowMistakesToggle)
                ]
                .width(Fill)
                .align_x(Center)
                .spacing(20),
            )
            .center(Fill)
            .into();
        }
        if self.show_mistakes && self.lifes == 0 {
            return container(text("VOCÊ PERDEU!!!").size(70).center())
                .width(Fill)
                .height(Fill)
                .into();
        }
        if self.field.is_full() && self.field.is_correct() {
            return container(text("VOSSE GANHUUU!!!").size(70).center())
                .width(Fill)
                .height(Fill)
                .into();
        } else {
            let mut mistakes_area = row![].spacing(10);
            if self.show_mistakes {
                mistakes_area = mistakes_area.push(text(format!("Lifes: {}", self.lifes)));
            }

            let main_column = column![
                container(mistakes_area).width(Fill).align_left(Fill),
                container(
                    column![
                        self.field.view(),
                        self.number_selector.view().map(Message::NumberSelector),
                        row![
                            if self.history.len() > 0 {
                                button("Undo").on_press(Message::Undo)
                            } else {
                                button("Undo")
                            },
                            
                            if self.number_selector.selection.is_some() {
                                button("❌").on_press(Message::ClearSelection)
                            } else {
                                button("❌")
                            },
                            if !self.show_mistakes {
                                button("✅").on_press(Message::CheckField)
                            } else {
                                button("✅")
                            }
                        ]
                        .spacing(30),
                        button("Back").on_press(Message::Back),
                    ]
                    .align_x(Center)
                    .spacing(20),
                )
                .center(Fill)
            ];

            let mut images_row = row!().spacing(20);
            for (_, handle) in self.bg_image_handles.clone().unwrap().iter().enumerate() {
                let img = image(handle);
                images_row = images_row.push(
                    img.content_fit(iced::ContentFit::Contain)
                        // .height(Fill)
                        // .width(Fill)
                        .rotation(Radians { 0: -0.3 }),
                );
            }

            let mut stack = Stack::new();

            stack = stack.push(images_row);
            stack = stack.push(main_column);
            stack.width(Fill).height(Fill).into()
        }
    }

    pub fn update(&mut self, message: Message) {
        match message {
            Message::NumberSelector(message) => {
                let number_selector::Message::NumberPressed(_) = message;
                self.number_selector.update(message);
            }

            Message::ValueInserted(row, col) => {
                if let Some(val) = self.number_selector.selection {
                    if val == 0 {
                        if let Ok(value) = self.field.remove_value(row, col) {
                            self.history.push(Action::Remove(row, col, value));
                        }
                        return;
                    }

                    if let Some(sol) = self.field.get_solution() {
                        if sol[row][col].get_value() != Some(val) {
                            self.lifes -= 1;
                        }
                    }
                    if self.field.insert_value(val, row, col) {
                        self.history.push(Action::Insert(row, col));
                    }
                }
            }
            Message::Undo => match self.history.pop() {
                None => (),
                Some(action) => match action {
                    Action::Insert(row, col) => {
                        self.field.remove_value(row, col);
                    }
                    Action::Remove(row, col, value) => {
                        self.field.insert_value(value, row, col);
                    }
                },
            },
            Message::ClearSelection => self.number_selector.selection = None,

            Message::Back => (),

            Message::ShowMistakesToggle(is_checked) => self.show_mistakes = is_checked,

            Message::DifficultySelected(diff) => {
                self.difficulty = Some(diff);
                self.reset();
            }

            Message::ValueRemoved(row, col) => {
                if let Ok(val) = self.field.remove_value(row, col) {
                    self.history.push(Action::Remove(row, col, val));
                }
            }
            Message::CheckField => self.field.set_single_check(true),
        }
    }
    fn load_images() -> Option<Vec<Handle>> {
        let mut images: Vec<Handle> = Vec::new();

        let mut imgs_path = std::env::var("CARGO_MANIFEST_DIR").unwrap();
        imgs_path.push_str("/assets/");
        let paths = fs::read_dir(imgs_path).unwrap();

        for path in paths {
            //println!("Name: {}", path.unwrap().path().display());
            images.push(Handle::from_path(path.unwrap().path().to_str().unwrap()));
        }
        Some(images)
    }
}

impl Default for Sudoku {
    fn default() -> Self {
        Sudoku::new()
    }
}

impl std::fmt::Display for Difficulty {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::Easy => "Easy",
            Self::Normal => "Normal",
            Self::Hard => "Hard",
            Self::Expert => "Expert",
        })
    }
}

#[cfg(test)]
mod tests {

    use crate::sudoku::{field::Field, solver::Solver};

    #[test]
    fn test_empty_cells_after_generation() {
        let field = Solver::generate_single_solution_field(20, true);
        assert_eq!(field.get_empty_cells().len(), 20)
    }

    #[test]
    fn test_field_validity() {
        let field = Solver::generate_single_solution_field(0, true);

        let mut col_check = [false; 9];
        for col in 0..9 as usize {
            let mut row_check = [false; 9];
            for row in 0..9 as usize {
                let val = field
                    .get_cell(row, col)
                    .get_value()
                    .expect("Campo deve estar completo");
                row_check[val - 1] = !row_check[val - 1]
            }
            assert_eq!(row_check, [true; 9]);

            let val = field
                .get_cell(0, col)
                .get_value()
                .expect("Campo deve estar completo");
            col_check[val - 1] = !col_check[val - 1]
        }

        assert_eq!(col_check, [true; 9]);
    }
}
