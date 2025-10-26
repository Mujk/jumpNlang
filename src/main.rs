use std::{env, process};

use jump_n_lang::{Code, Config, run};

#[tokio::main]
async fn main() {
    sr
    let config = Config::build(env::args()).unwrap_or_else(|err| {
        eprintln!("Problem parsing arguments: {err}");
        process::exit(1);
    });

    let (code, players) = Code::build(config).unwrap_or_else(|err| {
        eprintln!("Problem parsing code: {err}");
        process::exit(1);
    });

    run(code, players);
}
