mod counter;

use counter::Counter;

fn main() -> iced::Result {
    iced::run(Counter::update, Counter::view)
}

#[test]
fn it_counts_properly() {
    use counter::Message;
    let mut counter = Counter { value: 0 };

    counter.update(Message::Increment);
    counter.update(Message::Increment);
    counter.update(Message::Decrement);

    assert_eq!(counter.value, 1);
}
