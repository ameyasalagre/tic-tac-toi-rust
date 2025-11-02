#[derive(Clone, Copy, PartialEq)]
pub enum Cell {
    Empty,
    X,
    O,
}

pub struct Board {
    cells: [Cell; 9],
}

impl Board {
    pub fn new() -> Self {
        Board {
            cells: [Cell::Empty; 9],
        }
    }

    pub fn get_cell(&self, index: usize) -> Cell {
        self.cells[index]
    }

    pub fn set_cell(&mut self, index: usize, cell: Cell) -> bool {
        if self.cells[index] == Cell::Empty {
            self.cells[index] = cell;
            true
        } else {
            false
        }
    }

    pub fn is_full(&self) -> bool {
        self.cells.iter().all(|&cell| cell != Cell::Empty)
    }

    pub fn check_winner(&self) -> Option<Cell> {
        let wins = [
            [0, 1, 2], [3, 4, 5], [6, 7, 8], // Rows
            [0, 3, 6], [1, 4, 7], [2, 5, 8], // Columns
            [0, 4, 8], [2, 4, 6],             // Diagonals
        ];

        for win in &wins {
            let [a, b, c] = *win;
            if self.cells[a] != Cell::Empty
                && self.cells[a] == self.cells[b]
                && self.cells[b] == self.cells[c]
            {
                return Some(self.cells[a]);
            }
        }
        None
    }

    pub fn reset(&mut self) {
        self.cells = [Cell::Empty; 9];
    }
}
