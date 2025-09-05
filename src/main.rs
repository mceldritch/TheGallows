/// ============================================================================
/// File: main.rs
/// Author: mceldritch@gmail.com
/// Date: 2024-01-01
/// Purpose: control flow for a game of Hangman.
/// ============================================================================
use std::io;

mod show;
mod game;
mod words;

use words::Words;
use game::Game;
use game::GameState;
use game::GuessState;

// =============================================================================

pub fn read_input() -> String {
    let mut result:String = String::from("");
    let _ = io::stdin().read_line(& mut result);
    // ensure only alphabetic characters.r.chars().
    if !result.chars().all(char::is_alphabetic) {
        // TODO:
    }
    result = result.to_lowercase();
    // the newline.
    result.pop();
    result
}

// =============================================================================

fn main() {

    let mut words = Words::new();
    let mut game = Game::new(&words.random());

	loop {

        show::clear();
	    show::header();
	    show::instructions();
		show::gallows(game.state, game.misses);

        match game.state {
            GameState::Running => {
                show::blanks(&game.target, &game.correct);
                show::history(&game.guessed, &game.correct);
                show::prompt(game.remaining());
            },
            GameState::Command => {
                match game.input.as_str() {
                    game::CMD_QUIT => { 
                        game.set_state(GameState::Quit);
                        continue;
                    },
                    game::CMD_RELOAD => { 
                        words.reload();
                        game.set_state(GameState::Reload);
                        continue;
                    },
                    game::CMD_RESET => {
                        game.set_state(GameState::Reset);
                        continue;
                    },
                    game::CMD_RISK => {
                        game.set_state(GameState::Risk);
                        continue;
                    },
                    game::CMD_YES_LONG | game::CMD_YES_SHORT => {

                    },
                    game::CMD_NO_LONG | game::CMD_NO_SHORT  => {

                    },
                    _ => { 
                        game.set_state(GameState::Invalid);
                        continue;
                    }
                }
            },
            GameState::Invalid => {
                show::color(show::ANSICODE_RED);
                show::invalid_input(&game.input);
                show::color(show::ANSICODE_WHITE);                
                show::blanks(&game.target, &game.correct);
                show::history(&game.guessed, &game.correct);
                show::prompt(game.remaining());
                // NOTE: let this fall through to the next input.
            },
            GameState::Reload => {
                words.reload();
                game.reset(&words.random());
                continue;
            },
            GameState::Reset => {
                 game.reset(&words.random());
                 continue;
            },
            GameState::Post => {
                match game.input.as_str() {
                    game::CMD_YES_LONG | game::CMD_YES_SHORT => {
                        game.set_state(GameState::Reset);
                        continue;
                    },
                    game::CMD_NO_LONG | game::CMD_NO_SHORT  => {
                        break;
                    },
                    _ => {
                        game.set_state(GameState::Invalid);
                        continue;
                    }
                }
            },
            GameState::Quit => {
                show::outro();
                // we're finally exiting the game.
                break;
            },
            GameState::Risk => {
                show::risk();
                game.set_input(&read_input());
                game.handle_word();
                continue;
            },
            GameState::Lost => {
                show::results(game.state, &game.target);
                game.set_state(GameState::Post);
                game.set_input(&read_input());
                continue;
            },
            GameState::Won => {
                show::results(game.state, &game.target);
                game.set_state(GameState::Post);
                game.set_input(&read_input());
                continue;
            },
        }

		game.set_input(&read_input());

        // more than a single letter entered?
		if game.input_is_command() {
            game.set_state(GameState::Command);
            continue;
		}

        // single letter is the case that remains.
        let guess_state = game.handle_guess();
        match guess_state {
            GuessState::InvalidInput =>   { 
                game.set_state(GameState::Invalid);
                continue;    
            },
            GuessState::AlreadyGuessed => { show::already_guessed(); },
            GuessState::Incorrect =>      { show::incorrect_guess(); },
            GuessState::Correct =>        { show::correct_guess();   },
        }

        // process game state.
        game.determine_state();
    }
}

// =============================================================================