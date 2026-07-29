use crate::sudoku::{self, Sudoku};

use iced::{Element, Task, widget::button};

#[derive(Debug, Clone)]
pub enum Message {
    Sudoku(sudoku::Message),
    Menu,
    Select,
}

enum Screen {
    Menu,
    Sudoku(Sudoku),
}

struct State {
    screen: Screen,
}

pub struct App {
    state: State,
}

impl App {
    pub fn new() -> App {
        App {
            state: State {
                screen: Screen::Menu,
            },
        }
    }
    pub fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::Menu => {
                if let Screen::Menu = &mut self.state.screen {
                    println!("Teste gamer");
                    Task::none()
                } else {
                    self.state.screen = Screen::Menu;
                    Task::none()
                }
            }
            Message::Sudoku(message) => {
                if let Screen::Sudoku(sudoku) = &mut self.state.screen {
                    if let sudoku::Message::Menu = message {
                        self.state.screen = Screen::Menu;
                    } else {
                        sudoku.update(message);
                    }
                }
                Task::none()
            }
            Message::Select => {
                self.state.screen = Screen::Sudoku(Sudoku::default());
                Task::none()
            }
        }
    }
    pub fn view(&self) -> Element<'_, Message> {
        match &self.state.screen {
            Screen::Sudoku(sudoku) => sudoku.view().map(Message::Sudoku),
            Screen::Menu => button("Sudoku").on_press(Message::Select).into(),
        }
    }
}
