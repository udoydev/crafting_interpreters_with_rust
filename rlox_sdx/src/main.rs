use std::io::Write;

use std::{
    env::{self},
    fs::File,
    io::{self, BufRead, Read},
    path::Path,
    process::{self},
};

pub fn main() {
    let mut args = env::args();
    match args.len() {
        3.. => {
            println!("invalid! usage: rlox_sdx [script]");
            process::exit(64);
        }
        2 => run_file(&args.next().unwrap()),
        _ => repl(), // READ-EVAL-PRINT-LOOP,
    }
}

fn run_file(file_path: &str) {
    execute(&read_file_source(Path::new(file_path)));
}

fn repl() {
    let mut reader = io::BufReader::new(io::stdin().lock());
    let mut writer = io::BufWriter::new(io::stdout());
    let mut buf = String::new();

    loop {
        writer.write(b"> ").unwrap();
        writer.flush().unwrap();
        // same as:
        // print!("> ");
        // io::stdout().flush().unwrap();

        buf.clear();
        if reader.read_line(&mut buf).unwrap() == 0 {
            break;
        }
        execute(&buf);
    }
}

fn read_file_source(path: &Path) -> String {
    let mut file = File::open(path).unwrap();
    let mut buffer = String::new();

    file.read_to_string(&mut buffer).unwrap();
    buffer
}

fn execute(source: &str) {
    println!("{}", source);
    todo!()
}
