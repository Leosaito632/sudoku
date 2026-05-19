#[derive(Hash, Eq, PartialEq, Debug)]
pub struct Cell {
    pub value: Option<usize>,
    pub possible_numbers: [bool; 9],
}
impl Cell {
    pub fn new() -> Cell {
        Cell {
            value: None,
            possible_numbers: [true; 9],
        }
    }

    pub fn remove_possibility(&mut self, value: usize) {
        self.possible_numbers[value - 1] = false;
    }
}

impl PartialEq<usize> for Cell {
    fn eq(&self, other: &usize) -> bool {
        match self.value {
            None => false,
            Some(val) => val == *other,
        }
    }
}

impl ToString for Cell {
    fn to_string(&self) -> String {
        match self.value {
            None => "".to_string(),
            Some(num) => format!("{}", num),
        }
    }
}
