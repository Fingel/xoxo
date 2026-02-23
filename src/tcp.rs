use std::io::Read;
use std::net::TcpListener;

use crate::{Game, GameResult, Move};

pub enum Command {
    Start,
    Play(Move),
}

pub fn start_server() {
    let mut game = Game::new();
    let listener = TcpListener::bind("127.0.0.1:4206").unwrap();
    loop {
        let (mut stream, _) = listener.accept().expect("Failed to accept connection");
        let mut buffer = [0; 1];
        stream
            .read_exact(&mut buffer)
            .expect("Failed to read from stream");
        if buffer.starts_with(&[0xFF]) {
            println!("Received start command");
            game = Game::new();
            // New game
        } else {
            println!("Received move");
            match game.play(buffer[0]) {
                Ok(GameResult::Win(p)) => {
                    game.board.display();
                    println!("\n{:?} wins!", p);
                }
                Ok(GameResult::Draw) => println!("Draw!"),
                Ok(GameResult::InProgress) => {
                    game.board.display();
                    println!();
                }
                Err(e) => println!("Error: {}", e),
            }
        }
    }
}
