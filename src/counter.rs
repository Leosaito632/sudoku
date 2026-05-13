use iced::widget::{button, column, text};

pub struct Counter {
    pub value: i64,
}

#[derive(Debug, Clone, Copy)]
pub enum Message {
    Increment,
    Decrement,
}

impl Counter {
    pub fn update(&mut self, message: Message) {
        match message {
            Message::Increment => {
                self.value += 1;
            }
            Message::Decrement => self.value -= 1,
        }
    }
    pub fn view(&self) {
        let increment = button("+").on_press(Message::Increment);
        let decrement = button("-").on_press(Message::Decrement);

        let counter = text(self.value);

        let interface = column![increment, counter, decrement];
    }
}
