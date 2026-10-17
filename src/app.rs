use crate::{
    menu::{self, Menu},
    sudoku::{self, Sudoku},
};

use iced::{Color, Element, Task, Theme, advanced::overlay, color, exit, theme::Palette};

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
    palette: Option<Palette>,
}

impl App {
    pub const SABRINA_CARPENTER: Palette = Palette {
        text: Color::BLACK,

        //#f46d72
        danger: color!(0xf46d72),

        // #eee2ae
        primary: color!(0xeee2ae),

        // #199d73
        success: color!(0x199d73),

        // #e68b8f
        warning: color!(0xe68b8f),

        // #b3cee1
        background: color!(0xb1cbdc),
    };

    pub fn new() -> App {
        App {
            state: State {
                screen: Screen::Menu(Menu::new()),
            },
            palette: Some(Self::SABRINA_CARPENTER),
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
    pub fn theme(&self) -> Option<Theme> {
        Some(Theme::custom("Sabrina Carpenter", self.palette.expect("")))
    }
}
