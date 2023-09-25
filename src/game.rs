#![allow(unused)]
// #![warn(clippy::pedantic)]

use crate::hard_ai::Square;
use crate::moves::{Moves, Place, Position};

use rand::prelude::*;

#[derive(Copy, Clone)]
pub struct Game {
  board: [[Moves; 3]; 3],
  pub current_player: Player,
}

impl Game {
  pub fn construct() -> Game {
    Game {
      board: [[Moves::None; 3]; 3],
      current_player: Player::Player1,
    }
  }

  pub fn get_pos(&self, pos: Position) -> Moves {
    match pos {
      Position::TopLeft => self.board[0][0],
      Position::TopMiddle => self.board[0][1],
      Position::TopRight => self.board[0][2],
      Position::MiddleLeft => self.board[1][0],
      Position::MiddleMiddle => self.board[1][1],
      Position::MiddleRight => self.board[1][2],
      Position::BottomLeft => self.board[2][0],
      Position::BottomMiddle => self.board[2][1],
      Position::BottomRight => self.board[2][2],
    }
  }

  pub fn pos(&self, pos: usize) -> &Moves {
    match pos {
      1 => &self.board[0][0],
      2 => &self.board[0][1],
      3 => &self.board[0][2],
      4 => &self.board[1][0],
      6 => &self.board[1][2],
      7 => &self.board[2][0],
      8 => &self.board[2][1],
      9 => &self.board[2][2],
      _ => &self.board[1][1],
    }
  }

  pub fn first_move(&self, pos: Position) -> bool {
    self.get_pos(pos) == Moves::None
  }

  pub fn player_move(&mut self) {
    let i: (usize, usize) = loop {
      let pos = Self::player_choice();
      // let pos = Self::rand_choice();
      if self.first_move(pos) {
        break pos.to_board_square();
      }
      println!("Please select an empty square.");
    };
    self.board[i.0][i.1] = self.current_player.to_move();
    self.current_player = self.current_player.swap();
  }

  pub fn in_row(&self) -> bool {
    return Moves::compare(*self.pos(1), *self.pos(2), *self.pos(3))
        || Moves::compare(*self.pos(4), *self.pos(5), *self.pos(6))
        || Moves::compare(*self.pos(7), *self.pos(8), *self.pos(9))
        || Moves::compare(*self.pos(1), *self.pos(4), *self.pos(7))
        || Moves::compare(*self.pos(2), *self.pos(5), *self.pos(8))
        || Moves::compare(*self.pos(3), *self.pos(6), *self.pos(9))
        || Moves::compare(*self.pos(1), *self.pos(5), *self.pos(9))
        || Moves::compare(*self.pos(3), *self.pos(5), *self.pos(7));
  }

  pub fn board_filled(&self) -> bool {
    for i in self.board {
      for j in i {
        if j == Moves::None {
          return false;
        }
      }
    }
    true
  }

  pub fn last_move(&mut self) -> Moves {
    self.current_player.swap().to_move()
  }

  pub fn finished(&mut self) -> (bool, Winner) {
    if self.in_row() {
      print!("\x1B[2J\x1B[1;1H");
      println!("{self}");
      println!("\n{}'s Win!", self.last_move());
      let win = match self.last_move() {
          Moves::X => Winner::Player,
          Moves::O => Winner::Bot,
          Moves::None => Winner::Tie,
      };
      return (true, win);
    } else if self.board_filled() {
      print!("\x1B[2J\x1B[1;1H");
      println!("{self}");
      println!("Tie Game!");
      return (true, Winner::Tie);
    }
    (false, Winner::Tie)
  }

  pub fn to_ai_board(self) -> [[Square; 3]; 3] {
    let mut ai_board = [[Square::default(); 3]; 3];
    for (i, r) in self.board.into_iter().enumerate() {
      for (j, sq) in r.into_iter().enumerate() {
        let x = Place::derive_with_pos(i, j).unwrap();
        ai_board[i][j] = sq.to_square(x.0);
      }
    }
    ai_board
  }

  pub fn change_pos(&mut self, pos: Position, mov: Moves) {
    let tup = pos.to_board_square();
    self.board[tup.0][tup.1] = mov;
  }

  pub fn player_choice() -> Position {
    loop {
      println!("Where would you like to go?");
      let mut line = String::new();
      let _ = std::io::stdin().read_line(&mut line);
      match Position::from_str(line.trim()) {
        Some(x) => break x,
        None => println!("Enter your input again: Line = {line}"),
      };
    }
  }

  pub fn rand_choice() -> Position {
      let num = rand::thread_rng().gen_range(1..=9);
      Position::from_usize(num).unwrap()
  }
}

impl std::fmt::Display for Game {
  fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
    let board_str = std::format!(
      "{0}|{1}|{2}\n-+-+-\n{3}|{4}|{5}\n-+-+-\n{6}|{7}|{8}",
      self.board[0][0],
      self.board[0][1],
      self.board[0][2],
      self.board[1][0],
      self.board[1][1],
      self.board[1][2],
      self.board[2][0],
      self.board[2][1],
      self.board[2][2]
    );
    write!(f, "{board_str}")
  }
}

#[derive(Copy, Clone, PartialEq)]
pub enum Player {
  Player1,
  Player2,
}

impl Player {
  pub fn to_move(self) -> Moves {
    match self {
      Player::Player1 => Moves::X,
      Player::Player2 => Moves::O,
    }
  }

  pub fn swap(&mut self) -> Player {
    match self {
      Player::Player1 => Player::Player2,
      Player::Player2 => Player::Player1,
    }
  }
}

impl std::fmt::Display for Player {
  fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
    let player = match self {
      Player::Player1 => "Player1",
      Player::Player2 => "Player2",
    };
    write!(f, "{player}")
  }
}

pub enum Winner {
    Bot,
    Player,
    Tie
}
