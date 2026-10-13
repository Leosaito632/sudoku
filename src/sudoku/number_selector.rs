use iced::{
    Element,
    widget::{grid, radio},
};

pub struct NumberSelector {
    pub selection: Option<usize>,
}

#[derive(Debug, Clone, Copy)]
pub enum Message {
    NumberPressed(usize),
}

impl NumberSelector {
    pub fn new() -> Self {
        Self { selection: None }
    }

    pub fn view(&self) -> Element<'_, Message> {
        //let ii = radio("2", Choice::II, self.selection, Message::NumberPressed);
        //let iii = radio("3", Choice::III, self.selection, Message::NumberPressed);
        //let iv = radio("4", Choice::IV, self.selection, Message::NumberPressed);
        //let v = radio("5", Choice::V, self.selection, Message::NumberPressed);
        //let vi = radio("6", Choice::VI, self.selection, Message::NumberPressed);
        //let vii = radio("7", Choice::VII, self.selection, Message::NumberPressed);
        //let viii = radio("8", Choice::VIII, self.selection, Message::NumberPressed);
        //let ix = radio("9", Choice::IX, self.selection, Message::NumberPressed);
        //let x = radio("10", Choice::X, self.selection, Message::NumberPressed);

        let mut number_selector = grid![].spacing(10).columns(3).width(200);

        for i in 1..10 {
            let radio = radio(i.to_string(), i, self.selection, Message::NumberPressed);
            number_selector = number_selector.push(radio);
        }

        number_selector.into()
    }

    pub fn update(&mut self, message: Message) {
        match message {
            Message::NumberPressed(c) => self.selection = Some(c),
        }
    }
}
