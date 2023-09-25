//Tic-Tac-Toe AI written by Parker Bruhns
//
//IDE: Sublime, Nvim, and Pulsar
//
//
//Git Testing now Please work for my sake: Test #1

#![warn(clippy::pedantic)]
#![allow(clippy::enum_glob_use)]

mod game;
mod hard_ai;
mod moves;

use game::{Game, Player::*, Winner};
use hard_ai::HardAI;
use moves::{Place, Position};

fn main() {
    let mut bot_w = 0;
    let mut hum_w = 0;
    let mut tie = 0;

    // for _ in 0..1000 {
    loop {
        let win = ai_loop();
        match win {
            Winner::Bot => { bot_w += 1 },
            Winner::Player => { hum_w += 1}, 
            Winner::Tie => { tie += 1},
        };
        println!("Would you like to play again?");
        let mut line = String::new();
        let _ = std::io::stdin().read_line(&mut line);

        let truth_val: bool = match &line.trim().to_lowercase()[..] {
            "true" | "t" | "y" | "yes" => true,
            "false" | "f" => false,
            _ => false,
        };
        if !truth_val {
            break;
        }
    }
    println!("Human: {} -- Bot: {} -- Tie: {}", hum_w, bot_w, tie);
    // player_loop();
    // ai_game();
}

// fn ai_game() {
//    let game_1 = Game::construct();
//    let game_2 = Game::construct();
//    let mut ai_1 = HardAI::construct(game_1);
//    let mut ai_2 = HardAI::construct(game_1);
//
//    loop {
//        print!("\x1B[2J\x1B[1;1H");
//        println!("{}\n", number_board());
//        println!("{}", ai_1.game);
//        println!("Current_player = {}", ai_1.game.current_player);
//        if ai_1.game.current_player == Player1 {
//            ai_2.update();
//            ai_2.ai_move();
//        } else {
//            // ai.game.player_move();
//            // ai.rand_move();
//            ai_1.update();
//            ai_1.ai_move();
//            ai_1.game.current_player = Player1;
//        }
//        if ai_1.game.finished() {
//            // let ai = HardAI::construct(game);
//            println!("{ai_1}");
//            break;
//        }
//    }
//
// }

#[allow(unused)]
fn player_loop() {
    let mut game = Game::construct();
    loop {
        // print!("\x1B[2J\x1B[1;1H");
        println!("{}\n", number_board());
        println!("{game}");
        game.player_move();
        let finished = game.finished();
        if finished.0 {
            let ai = HardAI::construct(game);
            println!("{ai}");
            break;
        }
    }
}

fn ai_loop() -> Winner {
    let game = Game::construct();
    let mut ai = HardAI::construct(game);

    loop {
        print!("\x1B[2J\x1B[1;1H");
        println!("{}\n", number_board());
        println!("{}", ai.game);
        println!("Current_player = {}", ai.game.current_player);
        if ai.game.current_player == Player1 {
            ai.game.player_move();
        } else {
            // ai.game.player_move();
            // ai.rand_move();
            ai.update();
            ai.ai_move();
            ai.game.current_player = Player1;
        }
        let finished: (bool, Winner) = ai.game.finished();
        if finished.0 {
            // let ai = HardAI::construct(game);
            // println!("{ai}");
            return finished.1;
            // break;
        }
    }
}

#[allow(unused)]
fn blank_board() -> String {
    String::from(" | | \n-+-+-\n | | \n-+-+-\n | | ")
}

fn number_board() -> String {
    String::from("1|2|3\n-+-+-\n4|5|6\n-+-+-\n7|8|9")
}
