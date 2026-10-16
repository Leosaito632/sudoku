mod app;
mod menu;
mod sudoku;
mod themes;

use app::App;
use iced::Theme;

use crate::themes::sabrina_carpenter;

fn main() -> iced::Result {
    iced::application(App::new, App::update, App::view)
        .theme(App::theme)
        .title("Sudoku")
        .run()
}
