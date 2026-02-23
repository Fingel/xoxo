use deku::{DekuRead, DekuWrite};

use crate::tcp::start_server;

pub mod tcp;

// Board layout in 9 bits
//
//   0 | 1 | 2
//   ---------
//   3 | 4 | 5
//   ---------
//   6 | 7 | 8
//
const WIN_PATTERNS: [u16; 8] = [
    0b000_000_111, // row 0
    0b000_111_000, // row 1
    0b111_000_000, // row 2
    0b001_001_001, // col 0
    0b010_010_010, // col 1
    0b100_100_100, // col 2
    0b001_010_100, // diagonal \
    0b100_010_001, // diagonal /
];

/// A single move encoded in 4 bits (positions 0–8).
#[derive(Debug, Clone, Copy, PartialEq, DekuRead, DekuWrite)]
pub struct Move {
    #[deku(bits = 4)]
    pub position: u8,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Player {
    X,
    O,
}

impl Player {
    fn other(self) -> Self {
        match self {
            Player::X => Player::O,
            Player::O => Player::X,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum GameResult {
    InProgress,
    Win(Player),
    Draw,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Cell {
    Empty,
    X,
    O,
}

#[derive(Debug, Clone, Copy, PartialEq, DekuRead, DekuWrite)]
#[deku(endian = "big")]
pub struct Board {
    #[deku(bits = 9)]
    x: u16,
    #[deku(bits = 9)]
    o: u16,
}

impl Board {
    pub fn new() -> Self {
        Board { x: 0, o: 0 }
    }

    /// Bitmask of all played positions.
    pub fn played(self) -> u16 {
        self.x | self.o
    }

    /// Returns true if pos (0–8) is legal.
    pub fn is_valid_move(&self, pos: u8) -> bool {
        let bit = 1u16 << pos;
        pos < 9 && (self.played() & bit) == 0
    }

    /// Returns false if a move is illegal.
    pub fn apply_move(&mut self, pos: u8, player: Player) -> bool {
        if !self.is_valid_move(pos) {
            return false;
        }
        let bit = 1u16 << pos;
        match player {
            Player::X => self.x |= bit,
            Player::O => self.o |= bit,
        }
        true
    }

    pub fn cell(&self, pos: u8) -> Cell {
        let bit = 1u16 << pos;
        if self.x & bit != 0 {
            Cell::X
        } else if self.o & bit != 0 {
            Cell::O
        } else {
            Cell::Empty
        }
    }

    // OR-ing the pattern into the mask doesn't change the mask
    fn has_won(mask: u16) -> bool {
        WIN_PATTERNS.iter().any(|&p| mask | p == mask)
    }

    pub fn result(&self) -> GameResult {
        if Self::has_won(self.x) {
            GameResult::Win(Player::X)
        } else if Self::has_won(self.o) {
            GameResult::Win(Player::O)
        } else if self.played().count_ones() == 9 {
            GameResult::Draw
        } else {
            GameResult::InProgress
        }
    }

    pub fn display(&self) {
        for row in 0u8..3 {
            for col in 0u8..3 {
                let pos = row * 3 + col;
                let ch = match self.cell(pos) {
                    Cell::X => 'X',
                    Cell::O => 'O',
                    Cell::Empty => '.',
                };
                if col < 2 {
                    print!("{}|", ch);
                } else {
                    println!("{}", ch);
                }
            }
            if row < 2 {
                println!("-+-+-");
            }
        }
    }
}

impl Default for Board {
    fn default() -> Self {
        Self::new()
    }
}

pub struct Game {
    pub board: Board,
    pub turn: Player,
}

impl Game {
    pub fn new() -> Self {
        Self {
            board: Board::new(),
            turn: Player::X,
        }
    }

    pub fn play(&mut self, pos: u8) -> Result<GameResult, &'static str> {
        if !self.board.apply_move(pos, self.turn) {
            return Err("Invalid move: position already occupied or out of range");
        }
        let result = self.board.result();
        if result == GameResult::InProgress {
            self.turn = self.turn.other();
        }
        Ok(result)
    }
}

impl Default for Game {
    fn default() -> Self {
        Self::new()
    }
}

fn main() {
    start_server();
}

fn test_game() {
    let mut game = Game::new();

    let moves = [
        (0, Player::X),
        (6, Player::O),
        (1, Player::X),
        (8, Player::O),
        (2, Player::X),
    ];

    for (pos, _) in &moves {
        match game.play(*pos) {
            Ok(GameResult::Win(p)) => {
                game.board.display();
                println!("\n{:?} wins!", p);
            }
            Ok(GameResult::Draw) => println!("Draw!"),
            Ok(GameResult::InProgress) => {
                println!("Turn: {:?}, move: {}", game.turn.other(), pos);
                game.board.display();
                println!();
            }
            Err(e) => println!("Error: {}", e),
        }
    }
}
