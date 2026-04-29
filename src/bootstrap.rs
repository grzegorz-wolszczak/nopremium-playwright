use std::env;
use std::process;

pub struct Link{
    name: String,
    url: String,
    size: String // e.g.. 512MB
}

pub struct Config{

}

pub fn get_config() -> Config{

let args: Vec<String> = env::args().collect();

        // args[0] to nazwa programu
    if args.len() < 2 {
        println!("ERROR: Podaj ścieżkę do pliku jako argument!");
        process::exit(1);
    }

    for (i, arg) in args.iter().enumerate() {
        println!("Argument {}: {}", i, arg);
    }

    Config{}
}

