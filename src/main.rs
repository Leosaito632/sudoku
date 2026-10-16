mod app;
mod menu;
mod sudoku;

use app::App;

fn main() -> iced::Result {
    iced::application(App::new, App::update, App::view)
        .theme(App::theme)
        .title("Sudoku")
        .run()
}
