use clap::Parser;
use std::env;
use std::fs;
use std::io::{BufRead, BufReader, Read};
use std::str::FromStr;

enum Command {
    ECHO,
    CAT,
    GREP,
    LS,
}

impl FromStr for Command {
    type Err = ();
    fn from_str(command: &str) -> Result<Command, Self::Err> {
        match command {
            "echo" => Ok(Command::ECHO),
            "ls" => Ok(Command::LS),
            "cat" => Ok(Command::CAT),
            "grep" => Ok(Command::GREP),
            _ => Err(()),
        }
    }
}

#[derive(Parser)]
#[command(version, about, long_about=None)]
struct Input {
    #[arg(short, long, help = "Available commands - echo, ls, cat, grep")]
    command: String,

    #[arg(short, long, num_args = 1.., help="Input to process")]
    input: Option<Vec<String>>,

    #[arg(short = 'f', long = "find", help = "Pattern to find in the file")]
    pattern: Option<String>,

    #[arg(short, long, help = "path to get the file")]
    path: Option<std::path::PathBuf>,
}

fn main() {
    let args = Input::parse();
    let command = match Command::from_str(&args.command) {
        Ok(cmd) => cmd,
        Err(_) => {
            panic!("Unknown command found : {}", args.command)
        }
    };

    match command {
        Command::ECHO => command_echo(&args),
        Command::LS => command_ls(),
        Command::CAT => command_cat(&args),
        Command::GREP => command_grep(&args),
    };
}

fn command_echo(args: &Input) {
    let input = &args.input;
    match input {
        Some(words) => {
            let combined_word = words.join(" ");
            println!("{combined_word}");
        }
        None => println!("None"),
    }
}

fn command_ls() {
    let dir_path = match env::current_dir() {
        Ok(path) => path,
        Err(e) => {
            panic!("Curr Dir : {e}");
        }
    };

    match fs::read_dir(dir_path) {
        Ok(entries) => {
            for entry in entries.flatten() {
                println!("{}", entry.file_name().to_string_lossy());
            }
        }
        Err(e) => {
            println!("{e}");
        }
    }
}

fn command_cat(args: &Input) {
    let file_names = &args.input;

    match file_names {
        Some(files) => {
            files.iter().for_each(|file| {
                let file_content = read_file(&std::path::PathBuf::from(file));
                println!("{file_content}")
            });
        }
        None => println!("Empty files name, can't proceed further!"),
    }
}

fn command_grep(args: &Input) {
    let path = match &args.path {
        Some(path) => path,
        None => panic!("Can't proceed further without file path"),
    };
    let pattern = match &args.pattern {
        Some(pattern) => pattern,
        None => panic!("Can't proceed further without pattern to search"),
    };

    search_pattern(std::path::PathBuf::from(path), String::from(pattern));
}

fn read_file(path: &std::path::PathBuf) -> String {
    let content = fs::read_to_string(path);
    match content {
        Ok(content) => content,
        Err(e) => {
            panic!("Error : {}", e);
        }
    }
}

fn read_file_as_buffer(path: &std::path::PathBuf) -> String {
    let file = match fs::File::open(path) {
        Ok(content) => content,
        Err(e) => {
            panic!("Error: {}", e);
        }
    };
    let mut reader = BufReader::new(file);
    let mut content = String::new();
    match reader.read_to_string(&mut content) {
        Ok(_) => content,
        Err(e) => {
            panic!("Error : {}", e);
        }
    }
}

fn search_pattern(path: std::path::PathBuf, pattern: String) {
    let file = match fs::File::open(path) {
        Ok(file) => file,
        Err(e) => panic!("Error : {}", e),
    };

    let mut reader = BufReader::new(file);
    let mut content = String::new();

    while reader
        .read_line(&mut content)
        .expect("Error on reading file")
        > 0
    {
        if content.contains(&pattern) {
            break;
        }
        content.clear();
    }

    if !content.to_string().is_empty() {
        println!("{}", content);
    } else {
        println!("No match found for this pattern - {}", pattern);
    }
}
