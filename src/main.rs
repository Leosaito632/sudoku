mod sudoku;

use sudoku::Sudoku;

fn main() -> iced::Result {
    iced::run(Sudoku::update, Sudoku::view)
}
