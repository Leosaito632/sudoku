mod app;
mod menu;
mod sudoku;

use app::App;
use iced::Theme;

fn main() -> iced::Result {
    iced::application(App::new, App::update, App::view)
        .theme(Theme::Ferra)
        .title("Sudoku")
        .run()
}
