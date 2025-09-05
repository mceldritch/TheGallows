/// ============================================================================
/// File: show.rs
/// Author: mceldritch@gmail.com
/// Date: 2024-01-01
/// Purpose: Game state for hangman logic.
/// ===========================================================================

pub enum GuessState {
    Correct,
    Incorrect,
    AlreadyGuessed,
    InvalidInput,
}

// =============================================================================

#[derive(Copy, Clone)]
pub enum GameState {
    Running,
    Command,
    Invalid,
    Reload,
    Reset,
    Quit,
    Risk,
    Post,
    Lost,
    Won
}

// =============================================================================

const MAX_TURNS : usize = 7;

pub const CMD_QUIT       : &str = "quit";
pub const CMD_RISK       : &str = "risk";
pub const CMD_RESET      : &str = "reset";
pub const CMD_RELOAD     : &str = "reload";
pub const CMD_YES_LONG   : &str = "yes";
pub const CMD_YES_SHORT  : &str = "y";
pub const CMD_NO_LONG    : &str = "no";
pub const CMD_NO_SHORT   : &str = "n";  

// =============================================================================

pub struct Game {
	pub target  : String,
	pub input   : String,
	pub guessed : String,
	pub correct : String,
	pub misses  : usize,
	pub limit   : usize,
    pub state   : GameState,
}

impl Game {
    pub fn new(word: &String ) -> Self {
        Self {
            target  : word.to_string(),
            input   : String::from(""),
            guessed : String::from(""),
            correct : String::from(""),
            limit   : MAX_TURNS,
            misses  : 0,
            state   : GameState::Running
        }
    }

    pub fn reset(& mut self, word: &String) {
        self.target  = word.to_string();
        self.input   = String::from("");
        self.guessed = String::from("");
        self.correct = String::from("");
        self.limit   = MAX_TURNS;
        self.misses  = 0;
        self.state   = GameState::Running;
    }

    pub fn set_state(& mut self, state:GameState) {
        self.state = state;
    }

    pub fn miss(& mut self) {
        self.misses += 1;
    }

    pub fn add_guess(& mut self, letter: char) {
        self.guessed.push(letter);
    }

    pub fn add_correct(& mut self, letter: char) {
        self.correct.push( letter);
    }

    pub fn validate(& self, letter: char) -> bool {
        !self.target.find(letter).is_none()
    }

    pub fn already_guessed(& self, letter: char) -> bool {
        !self.guessed.find(letter).is_none()
    }

    pub fn input_is_command(& self) -> bool {
        self.input.chars().count() > 1
    }

    pub fn is_correct(& self) -> bool {
        self.input == self.target
    }

    pub fn is_lost(& self) -> bool {
        self.misses == self.limit
    }

    pub fn is_won(& self) -> bool {
        let mut unfound:u32 = 0;
        for letter in self.target.chars() {
            if self.guessed.find(letter).is_none() {
                unfound += 1;
            }
        }
        unfound == 0
    }

    pub fn remaining(& self) -> usize {
        self.limit - self.misses
    }

    pub fn set_input(& mut self, input:&String) {
        self.input = input.to_string()
    }

    pub fn determine_state(& mut self) {
        if self.is_lost() {
            self.set_state(GameState::Lost);
        }
        else if self.is_won() {
            self.set_state(GameState::Won);
        }
    }

    pub fn handle_word(& mut self) {
        if self.is_correct() {
            self.set_state(GameState::Won);
        }
        else {
            self.set_state(GameState::Lost)
        }
    }

    pub fn handle_guess(& mut self) -> GuessState {
        if !self.input.chars().all(char::is_alphabetic) {
            return GuessState::InvalidInput;
        }

        let letter:char = self.input.chars().next().unwrap();

        let result;
        if self.already_guessed(letter) {
            result = GuessState::AlreadyGuessed;
        }
        else if self.validate(letter) {
            self.add_guess(letter);
            self.add_correct(letter);
            result = GuessState::Correct;
        }
        else {
            self.add_guess(letter);
            self.miss();
            result = GuessState::Incorrect;
        }
        result
    }

}

// =============================================================================