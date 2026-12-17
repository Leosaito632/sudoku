#[derive(Hash, Eq, Debug, Clone, Copy)]
pub struct Cell {
    value: Option<usize>,
    possible_numbers: [usize; 9],
    is_modifiable: bool,
}
impl Cell {
    pub fn new() -> Cell {
        Cell {
            value: None,
            possible_numbers: [0; 9],
            is_modifiable: true,
        }
    }

    pub fn remove_possibility(&mut self, value: usize) {
        self.possible_numbers[value - 1] += 1;
    }

    pub fn add_possibility(&mut self, value: usize) {
        self.possible_numbers[value - 1] -= 1;
    }

    pub fn get_possibilities(&self) -> [usize; 9] {
        self.possible_numbers
    }

    pub fn get_possibilities_amount(&self) -> usize {
        let mut total: usize = 0;
        let _ = self.possible_numbers.map(|f| {
            if f == 0 {
                total += 1;
            }
        });
        total
    }

    pub fn is_value_possible(&self, value: usize) -> bool {
        self.possible_numbers[value - 1] == 0 && self.value == None
    }

    pub fn get_value(&self) -> Option<usize> {
        self.value
    }

    pub fn put_value(&mut self, value: usize) -> Result<(), String> {
        if self.is_modifiable {
            if value < 1 || value > 9 {
                Err(format!(
                    "{} é um valor inválido. Insira um número entre 1 e 9.",
                    value
                ))
            } else {
                self.value = Some(value);
                Ok(())
            }
        } else {
            Err("Não é possível modificar essa célula".to_string())
        }
    }

    pub fn remove_value(&mut self) -> Result<Option<usize>, String> {
        if self.is_modifiable {
            let old_val = self.value;
            self.value = None;
            Ok(old_val)
        } else {
            Err("Não é possível modificar essa célula".to_string())
        }
    }

    pub fn set_modifiable(&mut self, modif: bool) {
        self.is_modifiable = modif;
    }

    pub fn is_modifiable(&self) -> bool {
        self.is_modifiable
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

impl PartialEq for Cell {
    fn eq(&self, other: &Self) -> bool {
        self.value == other.value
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
