use std::fmt::Display;
use std::fs::File;
use std::io::{BufRead, BufReader};

type Players = Vec<Option<Player>>;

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

pub struct Player {
    x: usize,
    y: usize,
    is_jumping: bool,
    direction: i32,
    hand: Hand,
    backpack: Backpack,
}

impl Player {
    fn new(x: usize, y: usize) -> Self {
        Self {
            x,
            y,
            direction: 1,
            is_jumping: false,
            hand: Hand(None),
            backpack: Backpack::new(),
        }
    }

    fn update_position(&mut self) {
        if self.is_jumping {
            self.y += 1;
        } else {
            let new_position = self.x as i32 + self.direction;
            self.x = new_position as usize;
        }
    }

    fn put_away(&mut self) {
        if let Some(item) = self.hand.0.take() {
            self.backpack.set_item(item);
        }
    }

    fn print(&self) {
        println!("{}", self.hand);
    }

    fn print_char(&self) {
        if let Some(ref item) = self.hand.0 {
            println!("{}", item.0 as char);
        }
        println!("");
    }

    fn drop_item(&mut self) {
        self.hand.0.take();
    }

    fn backpack_next(&mut self) {
        self.backpack.next();
    }

    fn backpack_last(&mut self) {
        self.backpack.last();
    }

    fn add(&mut self) {
        if let Some(item) = self.hand.0.take() {
            self.backpack.add(item);
        }
    }

    fn sub(&mut self) {
        if let Some(item) = self.hand.0.take() {
            self.backpack.sub(item);
        }
    }

    fn mul(&mut self) {
        if let Some(item) = self.hand.0.take() {
            self.backpack.mul(item);
        }
    }

    fn div(&mut self) {
        if let Some(item) = self.hand.0.take() {
            self.backpack.div(item);
        }
    }

    fn modulo(&mut self) {
        if let Some(item) = self.hand.0.take() {
            self.backpack.modulo(item);
        }
    }

    fn go_left(&mut self) {
        self.direction -= 1;
    }

    fn go_right(&mut self) {
        self.direction += 1;
    }

    fn hold(&mut self) {
        self.direction = 0;
    }
}

pub struct Code(Vec<Vec<Operator>>);

impl Code {
    pub fn build(config: Config) -> Result<(Self, Players), &'static str> {
        let file = File::open(config.file).expect("Should have been able to read the file");
        let reader = BufReader::new(file);

        let mut source = Vec::new();
        let mut players = Vec::new();
        for (y, line) in reader.lines().enumerate() {
            source.push(Vec::new());
            let mut is_itembox = false;
            let mut itembox_value = String::new();
            for (x, operator) in line.unwrap().chars().enumerate() {
                if is_itembox && operator.is_numeric() || is_itembox && operator == '~' {
                    itembox_value.push(operator);
                    continue;
                }
                match operator {
                    '!' => {
                        source[y].push(Operator::Player);
                        players.push(Some(Player::new(x, y)));
                    }
                    '=' => source[y].push(Operator::Ground),
                    '>' => source[y].push(Operator::GoRight),
                    '<' => source[y].push(Operator::GoLeft),
                    ')' => source[y].push(Operator::NextItem),
                    '(' => source[y].push(Operator::LastItem),
                    '~' => source[y].push(Operator::Drop),
                    '|' => source[y].push(Operator::End),
                    '^' => source[y].push(Operator::Jump),
                    '.' => source[y].push(Operator::Print),
                    ':' => source[y].push(Operator::PrintChar),
                    ',' => source[y].push(Operator::Input),
                    '$' => source[y].push(Operator::PutAway),
                    '+' => source[y].push(Operator::Add),
                    '-' => source[y].push(Operator::Sub),
                    '*' => source[y].push(Operator::Mul),
                    '/' => source[y].push(Operator::Div),
                    '%' => source[y].push(Operator::Mod),
                    '#' => source[y].push(Operator::Process),
                    '@' => source[y].push(Operator::ProcessWait),
                    ' ' => source[y].push(Operator::Nothing),
                    '[' => is_itembox = true,
                    ']' => {
                        if itembox_value == "~" {
                            source[y].push(Operator::Itembox(None));
                        } else {
                            source[y].push(Operator::Itembox(Some(Item(
                                itembox_value.trim().parse().unwrap(),
                            ))));
                        }
                        itembox_value.clear();
                        is_itembox = false
                    }
                    _ => return Err("Illegal operator"),
                }
            }
        }

        Ok((Self(source), players))
    }

    pub fn get_operator(&mut self, player: &Player) -> &mut Operator {
        &mut self.0[player.y][player.x]
    }
}

pub struct Item(u8);

impl Clone for Item {
    fn clone(&self) -> Self {
        Self(self.0.clone())
    }
}

struct Hand(Option<Item>);

impl Display for Hand {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if let Some(item) = &self.0 {
            write!(f, "{}", item.0)
        } else {
            write!(f, "")
        }
    }
}

struct Backpack {
    pointer: Option<usize>,
    items: Vec<Item>,
}

impl Backpack {
    fn new() -> Self {
        Backpack {
            pointer: None,
            items: Vec::new(),
        }
    }

    fn len(&self) -> usize {
        self.items.len()
    }

    fn set_item(&mut self, item: Item) {
        if let Some(pointer) = self.pointer {
            self.items[pointer] = item;
        } else {
            self.items.push(item);
        }
    }

    fn next(&mut self) {
        if let Some(pointer) = self.pointer {
            if self.len() <= pointer + 1 {
                self.pointer = Some(pointer + 1);
            } else {
                self.pointer = Some(0);
            }
        }
    }

    fn last(&mut self) {
        if let Some(pointer) = self.pointer {
            if pointer as i16 - 1 < 0 {
                self.pointer = Some(pointer - 1);
            } else {
                self.pointer = Some(self.len() - 1);
            }
        }
    }

    fn add(&mut self, item: Item) {
        if let Some(pointer) = self.pointer {
            self.items[pointer].0 += item.0;
        } else {
            self.items.push(item);
        }
    }

    fn sub(&mut self, item: Item) {
        if let Some(pointer) = self.pointer {
            self.items[pointer].0 -= item.0;
        }
    }

    fn mul(&mut self, item: Item) {
        if let Some(pointer) = self.pointer {
            self.items[pointer].0 *= item.0;
        }
    }

    fn div(&mut self, item: Item) {
        if let Some(pointer) = self.pointer {
            self.items[pointer].0 /= item.0;
        }
    }

    fn modulo(&mut self, item: Item) {
        if let Some(pointer) = self.pointer {
            self.items[pointer].0 %= item.0;
        }
    }
}

pub enum Operator {
    Player,
    GoLeft,
    GoRight,
    Jump,
    Ground,
    End,
    PutAway,
    NextItem,
    LastItem,
    Drop,
    Print,
    PrintChar,
    Input,
    Add,
    Sub,
    Mul,
    Div,
    Mod,
    Process,
    ProcessWait,
    Itembox(Option<Item>),
    Nothing,
}

fn operation(player: &mut Option<Player>, operator: &mut Operator) {
    let mut end_player = false;
    if let Some(player) = player {
        match operator {
            Operator::GoLeft => player.go_left(),
            Operator::GoRight => player.go_right(),
            Operator::Jump => todo!(),
            Operator::Ground => player.hold(),
            Operator::End => end_player = true,
            Operator::PutAway => player.put_away(),
            Operator::NextItem => player.backpack_next(),
            Operator::LastItem => player.backpack_last(),
            Operator::Drop => player.drop_item(),
            Operator::Print => player.print(),
            Operator::PrintChar => player.print_char(),
            Operator::Input => todo!(),
            Operator::Add => player.add(),
            Operator::Sub => player.sub(),
            Operator::Mul => player.mul(),
            Operator::Div => player.div(),
            Operator::Mod => player.modulo(),
            Operator::Process => todo!(),
            Operator::ProcessWait => todo!(),
            Operator::Itembox(None) => *operator = Operator::Itembox(player.hand.0.take()),
            Operator::Itembox(Some(item)) => {
                player.hand.0 = Some(item.clone());
                *operator = Operator::Itembox(None);
            }

            _ => return,
        }
    }
    if end_player {
        player.take();
    }
}

pub fn has_players_left(players: &Players) -> bool {
    players.iter().filter(|e| e.is_some()).count() > 0
}

pub fn update_positions(players: &mut Players) {
    for player in players {
        if let Some(player) = player {
            player.update_position();
        }
    }
}

pub fn run(mut code: Code, mut players: Players) {
    while has_players_left(&players) {
        update_positions(&mut players);

        for player in &mut players {
            let mut operator = None;
            if let Some(player) = player {
                operator = Some(code.get_operator(player));
            }
            if let Some(operator) = operator {
                operation(player, operator);
            }
        }
    }
}
