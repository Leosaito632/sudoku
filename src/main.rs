mod field;

use field::Field;

fn main() -> iced::Result {
    iced::run(Field::update, Field::view)
}
