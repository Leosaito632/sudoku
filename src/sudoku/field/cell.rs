#[derive(PartialEq)]
pub struct Cell {
    pub value: Option<usize>,
    pub possible_numbers: Vec<usize>,
}
impl Cell {
    pub fn new() -> Cell {
        Cell {
            value: None,
            possible_numbers: (1..=9).collect::<Vec<usize>>(),
        }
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
