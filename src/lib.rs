use std::fs::File;
use std::io::{BufRead, BufReader};

pub struct Config {
    pub file: String,
}

impl Config {
    pub fn build(mut args: impl Iterator<Item = String>) -> Result<Config, &'static str> {
        args.next();

        let file = match args.next() {
            Some(arg) => arg,
            None => return Err("Didn't get a file"),
        };
        Ok(Config { file })
    }
}

struct Player {
    x: usize,
    y: usize,
    direction: i16,
}

impl Player {
    fn new(x: usize, y: usize) -> Self {
        Self { x, y, direction: 1 }
    }
}

pub struct Code {
    source: Vec<String>,
    players: Vec<Player>,
}

impl Code {
    pub fn build(config: Config) -> Self {
        let file = File::open(config.file).expect("Should have been able to read the file");
        let reader = BufReader::new(file);

        let mut source = Vec::new();
        for line in reader.lines() {
            let row: String = line
                .expect("Should have been able to read the line")
                .chars()
                .collect();

            source.push(row);
        }

        let mut players = Vec::new();
        for (y, line) in source.iter().enumerate() {
            for (x, operator) in line.chars().enumerate() {
                if operator == '!' {
                    players.push(Player::new(x, y));
                }
            }
        }

        if players.len() == 0 {
            panic!("No starting point (!) in code");
        }

        Self { source, players }
    }

    pub fn is_running(&self) -> bool {
        self.players.len() > 0
    }
}

pub fn run(code: Code) {
    while code.is_running() {
        println!("Run code!");
    }
}
