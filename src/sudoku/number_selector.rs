use iced::{
    Length::Fill,
    widget::{Grid, button, grid, text},
};

use crate::sudoku::Message;

pub struct NumberSelector {}
impl NumberSelector {
    pub fn view(&self) -> Grid<'_, Message> {
        let mut number_selector = grid![].spacing(10).columns(3).width(200);
        for i in 1..10 {
            number_selector = number_selector.push(
                button(text(i).center())
                    .width(Fill)
                    .on_press(Message::NumberChanged(i)),
            );
        }
        number_selector
    }
}
