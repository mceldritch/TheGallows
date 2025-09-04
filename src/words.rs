/// ============================================================================
/// File: show.rs
/// Author: mceldritch@gmail.com
/// Date: 2024-01-01
/// Purpose: complete program for a terminal based game of Hangman.
/// ============================================================================
use std::fs::read_to_string;
use rand::Rng;

const WORDLIST_PATH : &str = "dictionary.txt";

// =============================================================================

pub struct Words {
    path  : String,
    words : Vec<String>
}

impl Words {

    pub fn new() -> Self {
        Self {
            path: (String::from(WORDLIST_PATH)),
            words: (read_to_string(WORDLIST_PATH)
                    .unwrap()
                    .lines()
                    .map(String::from)
                    .collect())
        }
    }

    pub fn reload(& mut self) {
        self.path = String::from(WORDLIST_PATH);
        self.words.clear();
        self.words = read_to_string(WORDLIST_PATH)
            .unwrap()
            .lines()
            .map(String::from)
            .collect();  
    }

    pub fn random(& self) -> String {
        let count = self.words.len();
        let index = rand::rng().random_range(0..count);
        self.words[index].to_string();
        String::from("test")
    }
}

// =============================================================================