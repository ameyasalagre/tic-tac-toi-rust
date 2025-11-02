mod board;
mod game;
mod player;
mod ui;

use game::Game;

fn main() {
    println!("Welcome to Tic Tac Toe!");
    println!("======================\n");
    
    let mut game = Game::new();
    game.play();
}
