use std::io::{self, Read};
use std::fs::File;
use lex_spec_parser::LexSpecParser;

pub fn read_stdin() -> io::Result<String>{
    let mut buffer = String::new();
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
    LexSpecParser::print_tree(&parser);
    Ok(buffer)
}

pub fn read_file(target: &String) -> io::Result<String> {
    let mut f = File::open(target)?;
    let mut data = String::new();
    f.read_to_string(&mut data)?;
    Ok(data)
}