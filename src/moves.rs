// #[allow(unused_imports)]
// #![warn(clippy::pedantic)]

use crate::hard_ai::Square;
use crate::moves::Set::*;
use crate::{Place::*, Position::*};

#[derive(Clone, Copy, PartialEq)]
pub enum Moves {
    X,
    O,
    None,
}

impl Moves {
    pub fn compare(mov_1: Moves, mov_2: Moves, mov_3: Moves) -> bool {
        // println!("{}|{}|{}", mov_1, mov_2, mov_3);
        if mov_1 == mov_2 && mov_2 == mov_3 && mov_1 != Moves::None {
            return true;
        }
        false
    }

    pub fn to_square(self, pos: Position) -> Square {
        Square::new(pos, self)
    }
}

impl std::fmt::Display for Moves {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        let moves = match self {
            Moves::X => "X",
            Moves::O => "O",
            Moves::None => " ",
        };
        write!(f, "{moves}")
    }
}

#[allow(dead_code)]
#[derive(Clone, Copy, PartialEq)]
pub enum Place {
    Corner,
    Center,
    Edge,
}

impl Place {
    pub fn derive_with_pos(i: usize, j: usize) -> Option<(Position, Place)> {
        match (i, j) {
            (0, 0) => Some((TopLeft, Place::Corner)),
            (0, 1) => Some((TopMiddle, Place::Edge)),
            (0, 2) => Some((TopRight, Place::Corner)),
            (1, 0) => Some((MiddleLeft, Place::Edge)),
            (1, 1) => Some((MiddleMiddle, Place::Center)),
            (1, 2) => Some((MiddleRight, Place::Edge)),
            (2, 0) => Some((BottomLeft, Place::Corner)),
            (2, 1) => Some((BottomMiddle, Place::Edge)),
            (2, 2) => Some((BottomRight, Place::Corner)),
            (_, _) => None,
        }
    }
}

impl std::fmt::Display for Place {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        let str = match self {
            Place::Corner => String::from("Corner"),
            Place::Edge => String::from("Edge"),
            Place::Center => String::from("Center"),
        };
        write!(f, "{str}")
    }
}

#[derive(Clone, Copy, PartialEq)]
pub enum Set {
    Top,
    Middle,
    Bottom,
    Right,
    Center,
    Left,
}

trait Equals {
    fn eq(&self, set: (Set, Set)) -> bool;
}

impl Equals for (Set, Set) {
    fn eq(&self, set: (Set, Set)) -> bool {
        return self.0 == set.0 || self.1 == set.1 || self.0 == set.1 || self.1 == set.0;
    }
}

#[derive(Clone, Copy, PartialEq)]
pub enum Position {
    TopRight,
    TopMiddle,
    TopLeft,
    MiddleLeft,
    MiddleMiddle,
    MiddleRight,
    BottomLeft,
    BottomMiddle,
    BottomRight,
}

impl Position {
    pub fn from_str(str: &str) -> Option<Position> {
        match str {
            "1" => Some(TopLeft),
            "2" => Some(TopMiddle),
            "3" => Some(TopRight),
            "4" => Some(MiddleLeft),
            "5" => Some(MiddleMiddle),
            "6" => Some(MiddleRight),
            "7" => Some(BottomLeft),
            "8" => Some(BottomMiddle),
            "9" => Some(BottomRight),
            _ => None,
        }
    }

    pub fn from_usize(num: usize) -> Option<Position> {
        match num {
            1 => Some(TopLeft),
            2 => Some(TopMiddle),
            3 => Some(TopRight),
            4 => Some(MiddleLeft),
            5 => Some(MiddleMiddle),
            6 => Some(MiddleRight),
            7 => Some(BottomLeft),
            8 => Some(BottomMiddle),
            9 => Some(BottomRight),
            _ => panic!("num out of range"),
        }
    }

    pub fn to_board_square(self) -> (usize, usize) {
        match self {
            TopLeft => (0, 0),
            TopMiddle => (0, 1),
            TopRight => (0, 2),
            MiddleLeft => (1, 0),
            MiddleMiddle => (1, 1),
            MiddleRight => (1, 2),
            BottomLeft => (2, 0),
            BottomMiddle => (2, 1),
            BottomRight => (2, 2),
        }
    }

    pub fn to_place(&self) -> Place {
        match self {
            TopLeft | TopRight | BottomLeft | BottomRight => Corner,
            TopMiddle | MiddleRight | MiddleLeft | BottomMiddle => Edge,
            MiddleMiddle => Place::Center,
        }
    }

    #[allow(unused)]
    pub fn in_row(pos1: Position, pos2: Position, pos3: Position) -> bool {
        Equals::eq(&pos1.to_set(), pos2.to_set()) && Equals::eq(&pos1.to_set(), pos3.to_set())
    }

    pub fn to_set(&self) -> (Set, Set) {
        match self {
            TopRight => (Top, Right),
            TopMiddle => (Top, Set::Center),
            TopLeft => (Top, Left),
            MiddleRight => (Middle, Right),
            MiddleMiddle => (Middle, Set::Center),
            MiddleLeft => (Middle, Left),
            BottomLeft => (Bottom, Left),
            BottomMiddle => (Bottom, Set::Center),
            BottomRight => (Bottom, Right),
        }
    }

    #[allow(unused)]
    pub fn compare(pos1: Position, pos2: Position, pos3: Position) -> bool {
        if pos1 == pos2 && pos2 == pos3 {
            return true;
        }
        false
    }

    pub fn is_adjacent(&self, pos: Position) -> bool {
        match (self, pos) {
            (TopRight, MiddleRight) | (TopRight, TopMiddle) | (TopRight, MiddleMiddle) => true,
            (TopMiddle, TopRight) | (TopMiddle, TopLeft) | (TopMiddle, MiddleMiddle) => true,
            (TopLeft, TopMiddle) | (TopLeft, MiddleLeft) | (TopLeft, MiddleMiddle) => true,
            (MiddleRight, TopRight) | (MiddleRight, BottomRight) | (MiddleRight, MiddleMiddle) => {
                true
            }
            (MiddleLeft, TopLeft) | (MiddleLeft, BottomLeft) | (MiddleLeft, MiddleMiddle) => true,
            (BottomRight, BottomMiddle)
            | (BottomRight, MiddleRight)
            | (BottomRight, MiddleMiddle) => true,
            (BottomLeft, BottomMiddle) | (BottomLeft, MiddleLeft) | (BottomLeft, MiddleMiddle) => {
                true
            }
            (BottomMiddle, BottomLeft)
            | (BottomMiddle, BottomRight)
            | (BottomMiddle, MiddleMiddle) => true,
            (MiddleMiddle, _) => true,
            (_, _) => false,
        }
    }

    pub fn is_knight_case(&self, pos: Position) -> bool {
        match (self, pos) {
            (TopLeft, MiddleRight)
            | (TopLeft, BottomMiddle)
            | (TopMiddle, BottomLeft)
            | (TopMiddle, BottomRight)
            | (TopRight, MiddleLeft)
            | (TopRight, BottomMiddle) => true,
            (MiddleLeft, TopRight)
            | (MiddleLeft, BottomRight)
            | (MiddleRight, TopLeft)
            | (MiddleRight, BottomLeft) => true,
            (BottomLeft, TopMiddle)
            | (BottomLeft, MiddleRight)
            | (BottomMiddle, TopLeft)
            | (BottomMiddle, TopRight)
            | (BottomRight, TopMiddle)
            | (BottomRight, MiddleLeft) => true,
            (_, _) => false,
        }
    }

    pub fn is_diag(&self, pos: Position) -> bool {
        match (self, pos) {
            (TopMiddle, MiddleRight) | (TopMiddle, MiddleLeft) => true,
            (MiddleRight, TopMiddle) | (MiddleRight, BottomMiddle) => true,
            (MiddleLeft, TopMiddle) | (MiddleLeft, BottomRight) => true,
            (BottomMiddle, MiddleRight) | (BottomMiddle, MiddleLeft) => true,
            (_, _) => false,
        }
    }

    pub fn is_edge(&self) -> bool {
        use Position as Pos;
        match self {
            Pos::TopMiddle | Pos::MiddleLeft | Pos::MiddleRight | Pos::BottomMiddle => true,
            _ => false,
        }
    }
}

impl std::fmt::Display for Position {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        let str = match self {
            TopLeft => "TopLeft",
            TopMiddle => "TopMiddle",
            TopRight => "TopRight",
            MiddleLeft => "MiddleLeft",
            MiddleMiddle => "MiddleMiddle",
            MiddleRight => "MiddleRight",
            BottomLeft => "BottomLeft",
            BottomMiddle => "BottomMiddle",
            BottomRight => "BottomRight",
        };
        write!(f, "{str}")
    }
}
