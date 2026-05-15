mod counter;
mod field;
mod text;

use counter::Counter;
use field::Field;
use text::State;

fn main() -> iced::Result {
    iced::run(Field::update, Field::view)
}

//fn main() -> iced::Result {
//    iced::run(Counter::update, Counter::view)
//}
//fn main() {
//    let mut field = Field {
//        squares: [[0; 9]; 9],
//    };
//    for line in field.squares {
//        println!("{:?}", line)
//    }
//    println!("------------");
//    let success = field.insert_value(1, 0, 0);
//    println!("{}", success);
//    for line in field.squares {
//        println!("{:?}", line)
//    }
//    println!("------------");
//    let success = field.insert_value(1, 1, 0);
//    println!("{}", success);
//    for line in field.squares {
//        println!("{:?}", line)
//    }
//}

#[test]
fn it_counts_properly() {
    use counter::Message;
    let mut counter = Counter { value: 0 };

    counter.update(Message::Increment);
    counter.update(Message::Increment);
    counter.update(Message::Decrement);

    assert_eq!(counter.value, 1);
}
