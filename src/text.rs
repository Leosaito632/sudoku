use std::ops::Index;

use iced::Element;
use iced::widget::{Column, column, row, text_input};

pub struct State {
    content: String,
}

#[derive(Debug, Clone)]
pub enum Message {
    ContentChanged(String),
}

impl State {
    pub fn view(state: &State) -> Element<'_, Message> {
        let mut rows = row![];
        for i in 0..9 {
            let mut cols: Column<'_, Message> = column![];
            for i in 0..9 {
                cols = cols.push(
                    text_input(&format!("{}", i)[..], &state.content)
                        .on_input(Message::ContentChanged),
                );
            }
            rows = rows.push(cols)
        }
        rows.into()
    }

    pub fn update(state: &mut State, message: Message) {
        match message {
            Message::ContentChanged(content) => {
                let last_char = content.chars().last().unwrap();
                state.content = last_char.to_string();
            }
        }
    }
}

impl Default for State {
    fn default() -> Self {
        State {
            content: format!(""),
        }
    }
}
