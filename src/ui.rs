use crate::board::{Board, Cell};
use std::io::{self, Write};

pub struct UI;

impl UI {
    pub fn new() -> Self {
        UI
    }

    pub fn display_board(&self, board: &Board) {
        println!("\n");
        for row in 0..3 {
            print!(" ");
            for col in 0..3 {
                let index = row * 3 + col;
                let symbol = match board.get_cell(index) {
                    Cell::Empty => (index + 1).to_string(),
                    Cell::X => "X".to_string(),
                    Cell::O => "O".to_string(),
                };
                print!(" {} ", symbol);
                if col < 2 {
                    print!("|");
                }
            }
            println!();
            if row < 2 {
                println!(" -----------");
            }
        }
        println!();
    }

    pub fn get_move(&self) -> usize {
        print!("Enter position (1-9): ");
        io::stdout().flush().unwrap();
        
        let input = self.get_input();
        input.trim().parse().unwrap_or(0)
    }

    pub fn get_input(&self) -> String {
        let mut input = String::new();
        io::stdin().read_line(&mut input).unwrap();
        input
    }

    pub fn show_error(&self, message: &str) {
        println!("\n❌ {}", message);
        println!("Press Enter to continue...");
        let mut input = String::new();
        io::stdin().read_line(&mut input).unwrap();
    }

    pub fn clear_screen(&self) {
        print!("\x1B[2J\x1B[1;1H");
    }
}
