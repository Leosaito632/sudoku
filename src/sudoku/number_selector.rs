use iced::{
    Element,
    Length::Fill,
    Theme,
    widget::{Grid, button, grid, text},
};

#[derive(Debug, Clone, Copy)]
pub enum Message {
    NumberPressed(usize),
}

pub struct NumberSelector {}
impl NumberSelector {
    pub fn view(&self) -> Element<'_, Message> {
        let mut number_selector = grid![].spacing(10).columns(3).width(200);
        for i in 1..10 {
            number_selector = number_selector.push(
                button(text(i).center())
                    .width(Fill)
                    .on_press(Message::NumberPressed(i))
                    .style(|theme: &Theme, status| {
                        let palette = theme.extended_palette();

                        match status {
                            button::Status::Disabled => button::Style::default()
                                .with_background(palette.success.strong.color),
                            _ => button::primary(theme, status),
                        }
                    }),
            );
        }
        number_selector.into()
    }
}
