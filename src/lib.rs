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

struct Position {
    x: usize,
    y: usize,
}

impl Position {
    fn new(x: usize, y: usize) -> Self {
        Self { x, y }
    }
}

pub struct Code {
    source: Vec<String>,
    pos: Vec<Position>,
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

        let mut pos = Vec::new();
        for (y, line) in source.iter().enumerate() {
            for (x, operator) in line.chars().enumerate() {
                if operator == '!' {
                    pos.push(Position::new(x, y));
                }
            }
        }

        if pos.len() == 0 {
            panic!("No starting point (!) in code");
        }

        Self { source, pos }
    }

    pub fn is_running(&self) -> bool {
        self.pos.len() > 0
    }
}

pub fn run(code: Code) {
    while code.is_running() {
        println!("Run code!");
    }
}
