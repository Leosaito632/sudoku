use iced::{
    Element,
    widget::{button, grid, text},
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
        let mut number_selector = grid![].spacing(10).columns(3).width(200);

        for i in 1..10 {
            let mut button = button(text(i).center());

            match self.selection {
                Some(x) => {
                    // Botão do número selecionado fica sem on_press para ficar desativado
                    if x == i {
                        number_selector = number_selector.push(button);
                        continue;
                    }
                }
                _ => (),
            }

            button = button.on_press(Message::NumberPressed(i));

            number_selector = number_selector.push(button);
        }

        number_selector.into()
    }

    pub fn update(&mut self, message: Message) {
        match message {
            Message::NumberPressed(c) => self.selection = Some(c),
        }
    }
}
