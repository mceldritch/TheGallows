/// ============================================================================
/// File: show.rs
/// Author: mceldritch@gmail.com
/// Date: 2024-01-01
/// Purpose: complete program for a terminal based game of Hangman.
/// ============================================================================
use std::io::{self, Write};

use crate::game;
use game::GameState;

pub const ANSICODE_WHITE: &str = "\x1b[37m";
pub const ANSICODE_RED:   &str = "\x1b[31m";
pub const ANSICODE_FLUSH: &str = "\x1b[2J\x1b[1:1H";

const IMG_LOST:&str = "-------\n\
                    |   |   \n\
                    |   X   \n\
                    |  /|\\ \n\
                    |  / \\ \n\
                    |       \n\
                    | YOU   \n\
                    | LOST  \n\
                    |______";
const IMG_WON:&str = "-------\n\
                    |       \n\
                    | YOU   \n\
                    | WON   \n\
                    |       \n\
                    |  \\O/ \n\
                    |   |   \n\
                    |  / \\ \n\
                    |______"; 
const IMG_QUIT:&str = "-------\n\
                    |      	\n\
                    |  ??  	\n\
                    |  ??  	\n\
                    |      	\n\
                    |      	\n\
                    | YOU  	\n\
                    | QUIT 	\n\
                    |______";
const IMG_MISS_7:&str = "-------\n\
                        |   |   \n\
                        |   X   \n\
                        |  /|\\ \n\
                        |  / \\ \n\
                        |       \n\
                        |       \n\
                        |       \n\
                        |______";
const IMG_MISS_6:&str = "-------\n\
                        |   |   \n\
                        |   O   \n\
                        |  /|\\ \n\
                        |  /    \n\
                        |       \n\
                        |       \n\
                        |       \n\
                        |______";
const IMG_MISS_5:&str = "-------\n\
                        |   |   \n\
                        |   O   \n\
                        |  /|\\ \n\
                        |       \n\
                        |       \n\
                        |       \n\
                        |       \n\
                        |______";
const IMG_MISS_4:&str = "-------\n\
                        |   |   \n\
                        |   O   \n\
                        |  /|   \n\
                        |       \n\
                        |       \n\
                        |       \n\
                        |       \n\
                        |______";	
const IMG_MISS_3:&str = "-------\n\
                        |   |   \n\
                        |   O   \n\
                        |   |   \n\
                        |       \n\
                        |       \n\
                        |       \n\
                        |       \n\
                        |______";
const IMG_MISS_2:&str = "-------\n\
                        |   |   \n\
                        |   O   \n\
                        |       \n\
                        |       \n\
                        |       \n\
                        |       \n\
                        |       \n\
                        |______";
const IMG_MISS_1:&str = "-------\n\
                        |   |   \n\
                        |       \n\
                        |       \n\
                        |       \n\
                        |       \n\
                        |       \n\
                        |       \n\
                        |______";
const IMG_MISS_0:&str = "-------\n\
                        |       \n\
                        |       \n\
                        |       \n\
                        |       \n\
                        |       \n\
                        |       \n\
                        |       \n\
                        |______";

// =============================================================================

pub fn clear() {
    print!("{}", ANSICODE_FLUSH);
}

// =============================================================================

pub fn color(code: &str) {
    print!("{}", code);
    io::stdout().flush().unwrap();
}

// =============================================================================

pub fn header() {
	println!("The Gallows");
	println!("By MC Eldritch (2024)\n");
}

// =============================================================================

pub fn instructions() {
	let instructions:String = String::from("\
	How to play:\n\
	- Enter a single letter to make a guess\n\
	- Enter 'quit' to exit\n\
	- Enter 'risk' to risk it all to guess the word in a single turn.\n\
	- Enter 'reset' to reset the game and get a new word");
	println!("{}", instructions);
}

// =============================================================================

pub fn history(guessed:&str, correct:&str) {
    let mut guessed_chars:Vec<char> = guessed.chars().collect();
    let mut correct_chars:Vec<char> = correct.chars().collect();
    guessed_chars.sort();
    correct_chars.sort();
    let sorted_guesses: String = guessed_chars.into_iter().collect();
    let sorted_correct: String = correct_chars.into_iter().collect();
	println!("Guesses: {}", sorted_guesses);
	println!("Correct: {}", sorted_correct);
}

// =============================================================================

pub fn blanks(target:&str, correct:&str) {
	print!("Word: [{} letters] ", target.len());
	for letter in target.chars() {
		if correct.find(letter).is_none() {
			print!("_");
		}
		else {
			print!("{}", letter);
		}
        print!(" ");
	}
	println!();
}

// =============================================================================

pub fn outro() {
	println!("Thank you for playing.");
}

// =============================================================================

pub fn correct_guess() {
	println!("You've found a letter!");
}

// =============================================================================

pub fn incorrect_guess() {
	println!("The word does NOT contain this letter!");
}

// =============================================================================

pub fn already_guessed() {
	println!("You've already guess that letter. You lose a turn.");
}

// =============================================================================

pub fn prompt(remaining: usize) {
	print!("Guesses remaining: {}\n> ", remaining);
    io::stdout().flush().unwrap();
}

// =============================================================================

pub fn risk() {
    print!("You are risking it all!\n> ");
    io::stdout().flush().unwrap();
}

// =============================================================================

pub fn invalid_input(guess: &String) {
	println!("Word [{}] entered but not recognized as a valid command.", guess);
}

// =============================================================================

pub fn gallows(state: GameState, misses: usize) {
	match state {
		GameState::Won => println!("{}", IMG_WON),
		GameState::Quit => println!("{}", IMG_QUIT),
		GameState::Lost => println!("{}", IMG_LOST),
		_ => 
			match misses {
				0 => println!("{}", IMG_MISS_0),
				1 => println!("{}", IMG_MISS_1),
				2 => println!("{}", IMG_MISS_2),
				3 => println!("{}", IMG_MISS_3),
				4 => println!("{}", IMG_MISS_4),
				5 => println!("{}", IMG_MISS_5),
				6 => println!("{}", IMG_MISS_6),
				7 => println!("{}", IMG_MISS_7),
				_ => println!("ERROR : INVALID MISSES"),
		},
	}
}

// =============================================================================

pub fn results(state: GameState, target:&String) {
    match state {
		GameState::Running => println!("The game is still running."),
		GameState::Quit => println!("You've decided to quit."),
		GameState::Lost => println!("You didn't find the correct word. You have met with the fate of the gallows."),
		GameState::Won => println!("Congratulations! You found the correct word and escaped the fate of the gallows"),
        _ => println!("results inhandled"),
	};
	println!("The correct word is: {}", target);
    println!("Would you like to play again? (y/n)");
}

// =============================================================================