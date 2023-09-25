// #![warn(clippy::pedantic)]

use crate::moves::Moves;
use crate::moves::Set;
use crate::Game;
use crate::Place;
use crate::Position;

use rand::prelude::*;

#[derive(Clone, Copy)]
pub struct Square {
    pos: Position,
    place: Place,
    #[allow(unused)]
    set: (Set, Set),
    mov: Moves,
}

impl Square {
    pub fn default() -> Square {
        Square {
            pos: Position::MiddleMiddle,
            place: Place::Center,
            set: (Set::Middle, Set::Center),
            mov: Moves::None,
        }
    }

    pub fn new(pos: Position, mov: Moves) -> Square {
        Square {
            pos,
            place: pos.to_place(),
            set: pos.to_set(),
            mov,
        }
    }

    pub fn get_pos(self) -> Position {
        self.pos
    }

    pub fn get_mov(self) -> Moves {
        self.mov
    }

    pub fn get_place(self) -> Place {
        self.place
    }

    pub fn is_empty(self) -> bool {
        self.mov == Moves::None
    }

    // AI Logic
    // #[allow(unused)]
    // pub fn in_row(sq1: Square, sq2: Square, sq3: Square) -> bool {
    //     Position::in_row(sq1.get_pos(), sq2.get_pos(), sq3.get_pos())
    // }

    #[allow(unused)]
    fn blocks(&self, sq1: Square, sq2: Square, sq3: Square) -> bool {
        // Implementation 3: Success
        // ---------------------------------------------------------------------
        if self.get_pos() == sq1.get_pos() {
            return (sq2.get_mov() == Moves::X && sq3.get_mov() == Moves::X);
        } else if self.get_pos() == sq2.get_pos() {
            return (sq1.get_mov() == Moves::X && sq3.get_mov() == Moves::X);
        } else if self.get_pos() == sq3.get_pos() {
            return (sq1.get_mov() == Moves::X && sq2.get_mov() == Moves::X);
        }
        false
    }

    fn in_row(&self, sq1: Square, sq2: Square, sq3: Square) -> bool {
        if self.get_pos() == sq1.get_pos() {
            return sq2.get_mov() == Moves::O && sq3.get_mov() == Moves::O;
        } else if self.get_pos() == sq2.get_pos() {
            return sq1.get_mov() == Moves::O && sq3.get_mov() == Moves::O;
        } else if self.get_pos() == sq3.get_pos() {
            return sq1.get_mov() == Moves::O && sq2.get_mov() == Moves::O;
        }
        false
    }
}

impl std::cmp::PartialEq for Square {
    fn eq(&self, other: &Square) -> bool {
        if self.get_pos() == other.get_pos() && self.get_mov() == other.get_mov() {
            return true;
        }
        false
    }
}

impl std::fmt::Display for Square {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}, {}, {}", self.pos, self.place, self.mov)
    }
}

pub struct HardAI {
    pub game: Game,
    board: [[Square; 3]; 3],
    moves: Vec<Square>,
}

impl HardAI {
    pub fn construct(game: Game) -> HardAI {
        HardAI {
            game,
            board: game.to_ai_board(),
            moves: Vec::new(),
        }
    }

    pub fn print_board(&self) -> String {
        let mut str = String::from("{\n");
        for row in &self.board {
            str += "[";
            for sq in row.iter() {
                str += "(";
                str += &sq.to_string();
                str += "), ";
            }
            str += "],\n";
        }
        str += "}";
        str
    }

    pub fn update(&mut self) {
        self.board = self.game.to_ai_board();
        self.moves = self.available_moves();
    }

    // AI logic
    pub fn available_moves(&self) -> Vec<Square> {
        let mut available = Vec::new();
        self.board.iter().for_each(|x| {
            x.iter().for_each(|x| {
                if x.is_empty() {
                    available.push(x.clone());
                }
            })
        });
        available
    }

    pub fn taken_moves(&self) -> Vec<Square> {
        let mut taken = Vec::new();
        self.board.iter().for_each(|x| {
            x.iter().for_each(|x| {
                if !x.is_empty() {
                    taken.push(x.clone());
                }
            })
        });
        taken
    }

    pub fn ai_move(&mut self) {
        let sq = match self.best_move() {
            Some(x) => x,
            None => self.rand_square(),
        };
        // println!("{sq}");
        // let mut buffer = String::new();
        // std::io::stdin().read_line(&mut buffer).unwrap();
        self.game.change_pos(sq.get_pos(), Moves::O);
        // println!("Ai Moved");
    }

    pub fn best_move(&mut self) -> Option<Square> {
        // Implementation #2
        // ----------------------------------------------

        let mut temp_board = self.board.clone();
        if self.board.num_moves() == 1 {
            return Some(temp_board.first_mov(self.taken_moves()[0].get_pos()));
        }

        for mov in self.moves.iter() {
            temp_board.add(*mov);
            if temp_board.in_row(&mov) {
                return Some(*mov);
            }
        }

        for mov in self.moves.iter() {
            temp_board.add(*mov);
            if temp_board.blocked(&mov) {
                return Some(*mov);
            }
        }

        for mov in self.moves.iter() {
            temp_board.add(*mov);
            if temp_board.split_diag(&mov) {
                return Some(*mov);
            }
        }

        if temp_board.is_knight() {
            // if the middle square isn't filled:
            return Some(Square::new(Position::MiddleMiddle, Moves::O));
            // if the  middle square is filled
        }

        if temp_board.has_diag() {
            for mov in self.moves.iter() {
                temp_board.add(*mov);
                return temp_board.diag_mov(mov.get_pos());
            }
        }

        for mov in self.moves.iter() {
            temp_board.add(*mov);
            if temp_board.has_double(mov.get_pos()) {
                return Some(*mov);
            }
        }
        None
    }

    #[allow(unused)]
    pub fn rand_move(&mut self) {
        loop {
            let num = rand::thread_rng().gen_range(1..=9);
            let pos = Position::from_usize(num);
            if self.game.first_move(pos.unwrap()) {
                self.game.change_pos(Position::from_usize(num).unwrap(), Moves::O);
                break;
            }
        }
    }

    pub fn rand_square(&self) -> Square {
        loop {
            let num = rand::thread_rng().gen_range(1..=9);
            let pos = Position::from_usize(num);
            if self.game.first_move(pos.unwrap()) {
                let pos = Position::from_usize(num).unwrap();
                return Square::new(pos, Moves::O);
            }
        }
    }
}

trait TicTac {
    fn add(&mut self, sq: Square);
    fn pos(&self, pos: usize) -> Square;
    fn in_row(&self, sq: &Square) -> bool;
    fn blocked(&self, sq: &Square) -> bool;
    fn split_diag(&self, sq: &Square) -> bool;
    fn num_moves(&mut self) -> usize;
    fn has_double(&self, pos: Position) -> bool;
    fn is_knight(&self) -> bool; 
    fn has_diag(&self) -> bool;
    fn diag_mov(&self, pos: Position) -> Option<Square>;
    fn first_mov(&self, pos: Position) -> Square;
}

impl TicTac for [[Square; 3]; 3] {
    fn add(&mut self, sq: Square) {
        let i = sq.get_pos().to_board_square();
        self[i.0][i.1] = sq;
    }

    fn pos(&self, pos: usize) -> Square {
        match pos {
            1 => self[0][0],
            2 => self[0][1],
            3 => self[0][2],
            4 => self[1][0],
            6 => self[1][2],
            7 => self[2][0],
            8 => self[2][1],
            9 => self[2][2],
            // _ => panic!("Number out of range 1..=9"),
            _ => self[1][1],
        }
    }

    fn in_row(&self, sq: &Square) -> bool {
        return sq.in_row(self.pos(1), self.pos(2), self.pos(3))
            || sq.in_row(self.pos(4), self.pos(5), self.pos(6))
            || sq.in_row(self.pos(7), self.pos(8), self.pos(9))
            || sq.in_row(self.pos(1), self.pos(4), self.pos(7))
            || sq.in_row(self.pos(2), self.pos(5), self.pos(8))
            || sq.in_row(self.pos(3), self.pos(6), self.pos(9))
            || sq.in_row(self.pos(1), self.pos(5), self.pos(9))
            || sq.in_row(self.pos(3), self.pos(5), self.pos(7));
    }

    fn blocked(&self, sq: &Square) -> bool {
        /*
           if the row and col can't create a row then true
           if the row and col create a row then
           -----
           if the other two parts of the col are x's and it the O was the current square then true
           */

        return sq.blocks(self.pos(1), self.pos(2), self.pos(3))
            || sq.blocks(self.pos(4), self.pos(5), self.pos(6))
            || sq.blocks(self.pos(7), self.pos(8), self.pos(9))
            || sq.blocks(self.pos(1), self.pos(4), self.pos(7))
            || sq.blocks(self.pos(2), self.pos(5), self.pos(8))
            || sq.blocks(self.pos(3), self.pos(6), self.pos(9))
            || sq.blocks(self.pos(1), self.pos(5), self.pos(9))
            || sq.blocks(self.pos(3), self.pos(5), self.pos(7));
    }

    fn split_diag(&self, sq: &Square) -> bool {
        if (self.pos(1).get_mov() == Moves::X && self.pos(9).get_mov() == Moves::X) || 
           (self.pos(3).get_mov() == Moves::X && self.pos(7).get_mov() == Moves::X) {
            return sq.get_place() == Place::Edge;
        }
        false
    }

    fn num_moves(&mut self) -> usize {
        let mut count: usize = 0;
        for element in self.iter_mut().flat_map(|r| r.iter_mut()) {
            if element.get_mov() != Moves::None {
                count += 1;
            }
        }
        count
    }

    fn has_double(&self, pos: Position) -> bool {
        return self.pos(1).get_pos().is_adjacent(pos) ||
            self.pos(2).get_pos().is_adjacent(pos) ||
            self.pos(3).get_pos().is_adjacent(pos) ||
            self.pos(4).get_pos().is_adjacent(pos) ||
            self.pos(5).get_pos().is_adjacent(pos) ||
            self.pos(6).get_pos().is_adjacent(pos) ||
            self.pos(7).get_pos().is_adjacent(pos) ||
            self.pos(8).get_pos().is_adjacent(pos) ||
            self.pos(9).get_pos().is_adjacent(pos); 
    }

    fn is_knight(&self) -> bool {
        let mov = Moves::X;
        if self.pos(5).get_mov() != Moves::O {
            return (self.pos(1).get_mov() == mov && self.pos(6).get_mov() == mov) ||
                   (self.pos(1).get_mov() == mov && self.pos(8).get_mov() == mov) ||
                   (self.pos(2).get_mov() == mov && self.pos(7).get_mov() == mov) ||
                   (self.pos(2).get_mov() == mov && self.pos(9).get_mov() == mov) ||
                   (self.pos(3).get_mov() == mov && self.pos(4).get_mov() == mov) ||
                   (self.pos(3).get_mov() == mov && self.pos(8).get_mov() == mov) ||
                   (self.pos(4).get_mov() == mov && self.pos(9).get_mov() == mov) ||
                   (self.pos(6).get_mov() == mov && self.pos(7).get_mov() == mov) ||
                   (self.pos(4).get_mov() == mov && self.pos(9).get_mov() == mov);
        }
        false
    }

    fn has_diag(&self) -> bool {
        return (self.pos(2).get_pos().is_diag(self.pos(4).get_pos())) ||
               (self.pos(2).get_pos().is_diag(self.pos(6).get_pos())) ||
               (self.pos(4).get_pos().is_diag(self.pos(8).get_pos())) ||
               (self.pos(6).get_pos().is_diag(self.pos(8).get_pos()));
    }

    fn diag_mov(&self, _pos: Position) -> Option<Square> {
        let pos: Position;

        if self.pos(2).get_pos().is_diag(self.pos(4).get_pos()) {
            pos = Position::TopRight;
        } else if self.pos(2).get_pos().is_diag(self.pos(6).get_pos()) {
            pos = Position::TopLeft;
        } else if self.pos(4).get_pos().is_diag(self.pos(8).get_pos()) {
            pos = Position::BottomRight;
        } else if self.pos(6).get_pos().is_diag(self.pos(8).get_pos()) {
            pos = Position::BottomLeft;
        } else {
            pos = Position::MiddleMiddle;
        }
        return Some(Square::new(pos, Moves::O));
    }


    fn first_mov(&self, pos: Position) -> Square {
        use Position as P;
        let new_pos = match pos {
            P::TopRight | P::TopLeft | P::BottomLeft | P::BottomRight => P::MiddleMiddle,
            P::TopMiddle | P::MiddleRight |
            P::MiddleLeft | P::BottomMiddle => P::MiddleMiddle,
            P::MiddleMiddle => P::TopRight,
        };
        Square::new(new_pos, Moves::O)
    }
}

impl std::fmt::Display for HardAI {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "Game:\n{}\nAI Board: {}", self.game, self.print_board())
    }
}

