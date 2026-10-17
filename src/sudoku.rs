mod field;
mod number_selector;
mod solver;

use iced::{
    Alignment::Center,
    Element,
    Length::Fill,
    advanced::image::Image,
    widget::{Stack, button, column, container, image, pick_list, row, toggler},
};

use field::Field;
use number_selector::NumberSelector;
use solver::Solver;

#[derive(Debug, Clone)]
pub enum Message {
    ValueInserted(usize, usize),
    Back,
    ShowMistakesToggle(bool),
    DifficultySelected(Difficulty),
    NumberSelector(number_selector::Message),
}

pub struct Sudoku {
    field: Field,
    number_selector: NumberSelector,
    show_mistakes: bool,
    difficulty: Option<Difficulty>,
    bg_image: Image,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Difficulty {
    Easy = 20,
    Normal = 30,
    Hard = 40,
    Expert = 50,
}

impl Sudoku {
    pub fn new(difficulty: Difficulty) -> Self {
        let mut field = Field::default();
        let mut solver = Solver::new(&mut field);
        solver.populate_field();
        field.remove_random_values(difficulty as usize);

        let mut img_path = std::env::var("CARGO_MANIFEST_DIR").unwrap();
        img_path.push_str("/assets/Espresso.png");

        let handle = image::Handle::from_path(img_path);

        Sudoku {
            field: field,
            number_selector: NumberSelector::new(),
            show_mistakes: false,
            difficulty: Some(difficulty),
            bg_image: Image {
                handle: handle,
                border_radius: 0.into(),
                filter_method: image::FilterMethod::Linear,
                rotation: 90.into(),
                opacity: 1.0,
                snap: false,
            },
        }
    }
    pub fn view(&self) -> Element<'_, Message> {
        let difficulties = [
            Difficulty::Easy,
            Difficulty::Normal,
            Difficulty::Hard,
            Difficulty::Expert,
        ];

        let main_column = column![
            container(
                toggler(self.show_mistakes)
                    .label("Show Mistakes")
                    .on_toggle(Message::ShowMistakesToggle)
            )
            .width(Fill)
            .align_right(Fill),
            container(
                pick_list(difficulties, self.difficulty, Message::DifficultySelected)
                    .placeholder("Difficulty")
            )
            .width(Fill)
            .center_x(Fill),
            container(
                column![
                    self.field.view(),
                    self.number_selector.view().map(Message::NumberSelector),
                    button("Back").on_press(Message::Back)
                ]
                .align_x(Center)
                .spacing(20),
            )
            .center(Fill)
        ];

        let mut stack = Stack::new();

        let img = image(self.bg_image.handle.clone());
        stack = stack.push(
            img.width(Fill)
                .height(Fill)
                .content_fit(iced::ContentFit::Contain)
                .opacity(0.5),
        );
        stack = stack.push(main_column);
        stack.width(Fill).into()
    }
    pub fn update(&mut self, message: Message) {
        match message {
            Message::NumberSelector(message) => {
                let number_selector::Message::NumberPressed(_) = message;
                self.number_selector.update(message);
            }

            Message::ValueInserted(row, col) => {
                if let Some(val) = self.number_selector.selection {
                    self.field.insert_value(val, row, col);
                }

                if self.field.is_full() {
                    // Trocar de tela para vitória?
                    // Alguma animação épica?
                    // Mostrar algum componente novo? Não sei fazer isso :)
                    // Agora acho que sei!
                    // Aqui é só emitir uma mensagem ou alterar estado local
                    // Daí pego a mensagem aqui e mudo algo no state pra exibir a o componente!
                    // Acho que é só um if (self.field.is_full) {COMPONENTE_AQUI} else
                    // {APLICAÇÃO_NORMAL}
                    // Na dúvida ver o number selector!
                }
            }

            Message::Back => (),

            Message::ShowMistakesToggle(is_checked) => self.show_mistakes = is_checked,

            Message::DifficultySelected(diff) => {
                self.difficulty = Some(diff);
                self.field.clear();
                let mut solver = Solver::new(&mut self.field);
                solver.populate_field();
                self.field.remove_random_values(diff as usize);
            }
        }
    }
}

impl Default for Sudoku {
    fn default() -> Self {
        Sudoku::new(Difficulty::Normal)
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
