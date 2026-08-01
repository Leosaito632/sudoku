use iced::{
    Alignment::Center,
    Element,
    Length::Fill,
    Task, exit, system,
    widget::{button, column, container},
};

#[derive(Debug, Clone)]
pub enum Message {
    Sudoku,
    Settings,
    Quit,
}

pub struct Menu {}
impl Menu {
    pub fn new() -> Self {
        Menu {}
    }

    pub fn view(&self) -> Element<'_, Message> {
        container(
            column![
                button("Sudoku").on_press(Message::Sudoku),
                button("Settings").on_press(Message::Settings),
                button("Quit").on_press(Message::Quit)
            ]
            .align_x(Center)
            .spacing(50),
        )
        .center(Fill)
        .into()
    }

    pub fn update(&mut self, message: Message) {
        match message {
            Message::Sudoku => (),
            Message::Settings => (),
            Message::Quit => (),
        }
    }
}
