use iced::{
    Alignment::Center,
    Element,
    widget::{button, column, grid, text},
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
        let mut col = column![].spacing(10).align_x(Center);
        let mut number_selector = grid![].spacing(10).columns(3).width(200);

        for i in 1..10 {
            let mut button = button(text(i).center().size(25));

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
        col = col.push(number_selector);

        let mut eraser = button("⌫").on_press(Message::NumberPressed(0));

        if let Some(0) = self.selection {
            eraser = button("⌫");
        }

        col = col.push(eraser);

        col.into()
    }

    pub fn update(&mut self, message: Message) {
        match message {
            Message::NumberPressed(c) => self.selection = Some(c),
        }
    }
}
