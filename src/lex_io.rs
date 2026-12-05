use std::io::{self, Read, BufReader,BufRead};
use std::fs::File;
use lex_spec_parser::LexSpecParser;

pub fn parse_stdin() -> io::Result<LexSpecParser>{
    let mut line = String::new();
    let stdin = io::stdin();
    let mut parser: LexSpecParser = LexSpecParser::new("<stdin>".to_string());
    while stdin.read_line(&mut line)? > 0{
        parser.read(&line);
        if line.contains('\n') == false
            {break;}
        line.clear();
    }
    if parser.is_definitions_section() {
        return parser.throw_error("premature EOF");
    }
    if parser.is_unclosed() {
        return parser.throw_error("unrecognized rule");
    }
    Ok(parser)
}

pub fn parse_file(file_name: String) -> io::Result<LexSpecParser>{
    let f = File::open(&file_name)?;
    let buffer = BufReader::new(f);
    let mut parser = LexSpecParser::new(file_name);
    for line in buffer.lines() {
        match line {
            Ok(l) => parser.read(&l),
            Err(e) => return Err(e),
        }
    }
    if parser.is_definitions_section() {
        return parser.throw_error("premature EOF");
    }
    if parser.is_unclosed() {
        return parser.throw_error("unrecognized rule");
    }
    Ok(parser)
}

pub fn read_stdin() -> io::Result<String>{
    let mut buffer = String::new();
    let mut line = String::new();
    let stdin = io::stdin();
    while stdin.read_line(&mut line)? > 0{
        buffer.push_str(&line);
        if line.contains('\n') == false
            {break;}
        line.clear();
    }
    Ok(buffer)
}

pub fn read_file(file_name: &String) -> io::Result<String> {
    let mut f = File::open(file_name)?;
    let mut buffer = String::new();
    f.read_to_string(&mut buffer)?;
    Ok(buffer)
}