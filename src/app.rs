use crate::{
    menu::{self, Menu},
    sudoku::{self, Sudoku},
};

use iced::{Element, Task, exit};

#[derive(Debug, Clone)]
pub enum Message {
    Sudoku(sudoku::Message),
    Menu(menu::Message),
}

enum Screen {
    Menu(Menu),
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
                screen: Screen::Menu(Menu::new()),
            },
        }
    }
    pub fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::Menu(message) => {
                if let Screen::Menu(menu) = &mut self.state.screen {
                    if let menu::Message::Sudoku = message {
                        self.state.screen = Screen::Sudoku(Sudoku::default());
                    } else if let menu::Message::Quit = message {
                        return exit();
                    } else {
                        menu.update(message);
                    }
                } else {
                    self.state.screen = Screen::Menu(Menu::new());
                }
                Task::none()
            }
            Message::Sudoku(message) => {
                if let Screen::Sudoku(sudoku) = &mut self.state.screen {
                    if let sudoku::Message::Back = message {
                        self.state.screen = Screen::Menu(Menu::new());
                    } else {
                        sudoku.update(message);
                    }
                }
                Task::none()
            }
        }
    }
    pub fn view(&self) -> Element<'_, Message> {
        match &self.state.screen {
            Screen::Sudoku(sudoku) => sudoku.view().map(Message::Sudoku),
            Screen::Menu(menu) => menu.view().map(Message::Menu),
        }
    }
}
