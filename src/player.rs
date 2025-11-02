use crate::board::Cell;

#[derive(Clone, Copy)]
pub enum Player {
    X,
    O,
}

impl Player {
    pub fn to_cell(&self) -> Cell {
        match self {
            Player::X => Cell::X,
            Player::O => Cell::O,
        }
    }

    pub fn toggle(&self) -> Player {
        match self {
            Player::X => Player::O,
            Player::O => Player::X,
        }
    }

    pub fn symbol(&self) -> &str {
        match self {
            Player::X => "X",
            Player::O => "O",
        }
    }
}
