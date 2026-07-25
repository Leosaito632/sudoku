#[derive(Hash, Eq, PartialEq, Debug)]
pub struct Cell {
    value: Option<usize>,
    possible_numbers: [bool; 9],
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

    pub fn add_possiblility(&mut self, value: usize) {
        self.possible_numbers[value - 1] = true;
    }

    pub fn get_possibilities(&self) -> [bool; 9] {
        self.possible_numbers
    }

    pub fn get_possibilities_amount(&self) -> usize {
        let mut total: usize = 0;
        let _ = self.possible_numbers.map(|f| {
            if f {
                total += 1;
            }
        });
        total
    }

    pub fn is_value_possible(&self, value: usize) -> bool {
        self.possible_numbers[value - 1]
    }

    pub fn get_value(&self) -> Option<usize> {
        self.value
    }

    pub fn put_value(&mut self, value: usize) -> Result<(), String> {
        if value < 1 || value > 9 {
            Err(format!(
                "{} é um valor inválido. Insira um número entre 1 e 9.",
                value
            ))
        } else {
            self.value = Some(value);
            Ok(())
        }
    }

    pub fn remove_value(&mut self) -> Option<usize> {
        let old_val = self.value;
        self.value = None;
        old_val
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
