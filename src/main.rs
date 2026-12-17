mod lex_spec_parser;
mod lex_io;
mod lex_semantic_analyser;

use std::env;
use std::process;
use std::io;
use lex_io::{read_file, read_stdin, parse_stdin, parse_file};
use lex_spec_parser::LexSpecParser;
use lex_semantic_analyser::LexSemanticAnalyser;

struct Args {
    verbose: bool,
    no_statistics: bool,
    stdout: bool,
    parse_tree: bool,
    files: Vec<String>,
}

impl Args {
    fn from(args: Vec<String>) -> Self {
        let mut verbose = false;
        let mut no_statistics = false;
        let mut stdout = false;
        let mut parse_tree = false;
        let mut files = vec!();
        
        for arg in args {
            match arg.as_str() {
                "-v" | "--verbose" if files.is_empty()          => verbose = true, 
                "-n" | "--no-statistics" if files.is_empty()    => no_statistics = true, 
                "-t" | "--stdout" if files.is_empty()           => stdout = true, 
                "-p" | "--parse-tree" if files.is_empty()       => parse_tree = true,
                "-h" | "--help" if files.is_empty()             => help(),
                _                                               => files.push(arg),
            }
        }
        Self {
            verbose: verbose,
            no_statistics: no_statistics,
            stdout: stdout,
            parse_tree: parse_tree,
            files: files,
        }
    }
}

fn help() -> ! {
    let message = r#"Usage: ft_lex [OPTIONS] [FILE]...
Generates programs that perform pattern-matching on text.

Options:
    -v, --verbose           Write summary of scanner statistics to stdout
    -n, --no-statistics     Suppress the summary of statistics
    -t, --stdout            Write scanner on stdout instead of lex.yy.c
    -p, --parse-tree        Display lex file represented as a tree on stdout
    -h, --help              Produce this help message
"#;
    print!("{}", message);
    process::exit(0);
}

fn main() {
    let args: Args = Args::from(env::args().skip(1).collect());
    if args.files.is_empty(){
        let mut parser = parse_stdin();
        match parser{
            Ok(ref p) => LexSpecParser::print_tree(&p),
            Err(e) => {if e.kind() != io::ErrorKind::Other {eprintln!("ft_lex: {}", e)}; process::exit(1)}
        }
        let mut lex_semantic_analyser = LexSemanticAnalyser::new(parser.as_mut().unwrap());
        lex_semantic_analyser.analyse();
    }
    else{
        let mut appendice = String::new();
        let mut parser = None;
        for (index, file_name) in args.files.into_iter().enumerate(){
            let mut buffer = None;
            match file_name.as_str(){
                "-" => if index == 0{parser = Some(parse_stdin())} else{buffer = Some(read_stdin())},
                _ => if index == 0{parser = Some(parse_file(file_name))} else{buffer = Some(read_file(&file_name))},
            }
            if buffer.is_none(){
                continue ;
            }
            match buffer.unwrap(){
                Ok(v) => appendice.push_str(&v),
                Err(e) => {eprintln!("ft_lex: {}", e); process::exit(1)}
            }
        }
        match parser.unwrap() {
            Ok(p) if appendice.is_empty() => LexSpecParser::print_tree(&p),
            Ok(mut p) => {for line in appendice.lines() {p.read(&line);} LexSpecParser::print_tree(&p)},
            Err(e) => {if e.kind() != io::ErrorKind::Other {eprintln!("ft_lex: {}", e)}; process::exit(1)}
        }
    }
}
