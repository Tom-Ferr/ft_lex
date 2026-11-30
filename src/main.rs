mod lex_spec_parser;
mod lex_io;

use std::env;
use std::process;
use std::io;
use lex_io::{read_file, read_stdin};

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.is_empty(){
        let buffer = read_stdin();
        match buffer{
            Ok(v) => println!("<stdin>:\n{}", v),
            Err(e) => {if e.kind() != io::ErrorKind::Other {eprintln!("ft_lex: {}", e)}; process::exit(1)}
        }
    }
    else{
        let mut result = String::new();
        for file_name in args{
            let buffer;
            match file_name.as_str(){
                "-" => buffer = read_stdin(),
                _ => buffer = read_file(&file_name)
            }
            match buffer{
                Ok(v) => result.push_str(&v),
                Err(e) => {eprintln!("ft_lex: {}", e); process::exit(1)}
            }
        }
        println!("{}", result);
    }
}
