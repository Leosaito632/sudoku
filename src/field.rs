pub struct Field {
    pub squares: [[u8; 9]; 9],
}

impl Field {
    pub fn insert_value(&mut self, value: u8, line: usize, col: usize) -> bool {
        if self.check_line(line, value) && self.check_column(col, value) {
            self.squares[line][col] = value;
            return true;
        }
        false
    }

    fn check_line(&self, line: usize, value: u8) -> bool {
        let line = self.squares[line];
        if line.contains(&value) {
            return false;
        }
        true
    }
    fn check_column(&self, col: usize, value: u8) -> bool {
        for linha in self.squares {
            if linha[col] == value {
                return false;
            }
        }
        true
    }
}
