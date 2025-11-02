use crate::board::{Board, Cell};
use crate::player::Player;
use crate::ui::UI;

pub struct Game {
    board: Board,
    current_player: Player,
    ui: UI,
}

impl Game {
    pub fn new() -> Self {
        Game {
            board: Board::new(),
            current_player: Player::X,
            ui: UI::new(),
        }
    }

    pub fn play(&mut self) {
        loop {
            self.ui.clear_screen();
            self.ui.display_board(&self.board);
            
            println!("\nPlayer {}'s turn", self.current_player.symbol());
            
            let position = self.ui.get_move();
            
            if position < 1 || position > 9 {
                self.ui.show_error("Invalid position! Choose 1-9.");
                continue;
            }

            let index = position - 1;
            
            if !self.board.set_cell(index, self.current_player.to_cell()) {
                self.ui.show_error("Cell already taken! Choose another.");
                continue;
            }

            if let Some(winner) = self.board.check_winner() {
                self.ui.clear_screen();
                self.ui.display_board(&self.board);
                let winner_player = match winner {
                    Cell::X => Player::X,
                    Cell::O => Player::O,
                    Cell::Empty => unreachable!(),
                };
                println!("\n🎉 Player {} wins! 🎉", winner_player.symbol());
                
                if !self.ask_play_again() {
                    break;
                }
                self.reset_game();
                continue;
            }

            if self.board.is_full() {
                self.ui.clear_screen();
                self.ui.display_board(&self.board);
                println!("\n🤝 It's a draw! 🤝");
                
                if !self.ask_play_again() {
                    break;
                }
                self.reset_game();
                continue;
            }

            self.current_player = self.current_player.toggle();
        }

        println!("\nThanks for playing!");
    }

    fn reset_game(&mut self) {
        self.board.reset();
        self.current_player = Player::X;
    }

    fn ask_play_again(&self) -> bool {
        println!("\nPlay again? (y/n): ");
        let input = self.ui.get_input();
        input.trim().to_lowercase().starts_with('y')
    }
}
