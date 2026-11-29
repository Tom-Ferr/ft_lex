use std::collections::HashMap;

#[derive(Debug, Copy, Clone, PartialEq, PartialOrd)]
pub enum Section {
    Definitions, 
    Rules, 
    Subroutines,
}

impl Section {
    fn next(&mut self) {
        match self {
            Section::Definitions => *self = Section::Rules,
            Section::Rules => *self = Section::Subroutines,
            _ => *self = Section::Subroutines,
        }
    }
}

#[derive(PartialEq)]
pub enum Delimiters {
    SectionDelimiter, 
    CodeBlockDelimiter, 
    CodeBlockClosingDelimiter,
    WordDelimiter,
    WhiteSpace,
    LineBreak
}

impl Delimiters {
    fn from(c: char) -> Self {
        match c {
            '%' => Delimiters::SectionDelimiter,
            '{' => Delimiters::CodeBlockDelimiter,
            '}' => Delimiters::CodeBlockClosingDelimiter,
            ' ' | '\t' => Delimiters::WhiteSpace,
            '\n'  => Delimiters::LineBreak,
            _ => Delimiters::WordDelimiter
        }
    }
}

#[derive(PartialEq)]
pub enum Modes {
    CopyMode,
    DefineMode,
}

pub struct LexSpecParser{
    source: String,
    section: Section,
    lines: u64,
    percent: bool,
    code_block: bool,
    word: String,
    definitions: [String; 2],
    name_dict: HashMap<String, String>,
    rules: Vec<(String,String)>,
    auxiliary_definitions: String,
    mode: Modes,
    bad_charater: bool,
}

//static Functions
impl LexSpecParser{
    pub fn new(src: String) -> Self {
        LexSpecParser{
            source: src,
            section: Section::Definitions,
            lines: 1,
            percent: false,
            code_block: false,
            word: String::new(),
            definitions: [String::new(),String::new()],
            name_dict: HashMap::new(),
            rules: vec!(),
            auxiliary_definitions: String::new(),
            mode: Modes::DefineMode,
            bad_charater: false,
        }
    }
}

//Public Methods
impl LexSpecParser{
    pub fn get_section(&self) -> Section{
        self.section
    }

    pub fn get_aux_def(&self) -> String{
        self.auxiliary_definitions.clone()
    }

    pub fn read(&mut self, target: &str) {
        for (index, char) in target.chars().enumerate() {
            match Delimiters::from(char) {
                Delimiters::SectionDelimiter => {self.percent_handler(index)},
                Delimiters::CodeBlockDelimiter => {if self.code_block_handler(index) == None{break ;}},
                Delimiters::CodeBlockClosingDelimiter => {if self.close_code_block_handler(index) == None{break ;}},
                Delimiters::WordDelimiter => {self.word_handler(index, char)},
                Delimiters::WhiteSpace => self.white_space_handler(index),
                Delimiters::LineBreak => {},
            }
        }
        self.end_line_handler();
        self.increment_line();
    }

    pub fn print_error(&self, message: &str) {
        eprintln!("{}:{}: {}", self.source, self.lines, message);
    }
}

//Private Methods
impl LexSpecParser {
    fn next_section(&mut self){
        self.section.next();
    }

    fn set_percent(&mut self){
        self.percent = true;
    }

    fn set_bad_charater(&mut self){
        self.bad_charater = true;
    }

    fn unset_bad_charater(&mut self){
        self.bad_charater = false;
    }

    fn set_copy_mode(&mut self){
        self.mode = Modes::CopyMode;
    }

    fn set_define_mode(&mut self){
        self.mode = Modes::DefineMode;
    }

    fn unset_percent(&mut self){
        self.percent = false;
    }

    fn set_code_block(&mut self){
        self.code_block = true;
        self.unset_percent();
        self.set_copy_mode();
    }

    fn unset_code_block(&mut self){
        self.code_block = false;
        self.unset_percent();
        self.set_define_mode();
    }

    fn increment_line(&mut self){
        self.lines += 1;
    }

    fn percent_handler(&mut self, index: usize) {
        if self.section == Section::Definitions
        {
            if index == 0 {
                self.set_percent();
                return ;
            }
            match self.mode{
                Modes::DefineMode => {if self.percent {self.next_section(); self.unset_percent(); return ;}},
                Modes::CopyMode => {}
            }
            self.word_handler(index,'%');
            self.unset_percent();
        }
    }

    fn code_block_handler(&mut self, index: usize) -> Option<()> {
        if self.section == Section::Definitions
        {
            match self.mode{
                Modes::DefineMode => {if self.percent {self.set_code_block(); return None;}}
                Modes::CopyMode => {}
            }
            self.word_handler(index,'{');
        }
        Some(())
    }

    fn close_code_block_handler(&mut self, index: usize) -> Option<()> {
        if self.section == Section::Definitions
        {
            match self.mode{
                Modes::DefineMode => {},
                Modes::CopyMode => {if self.percent {self.unset_code_block(); return None;}}
            }
            self.word_handler(index,'}');
        }
        Some(())
    }

    fn is_defining_word(&self) -> bool{
        !self.word.is_empty()
    }

    fn is_copy_mode(&self) -> bool{
        self.mode == Modes::CopyMode
    }

    fn word_handler(&mut self, index:usize, c: char) {
        if self.is_copy_mode() {
            if self.percent {
                self.auxiliary_definitions.push('%');
            }
            self.auxiliary_definitions.push(c);
            return;
        }
        if self.definitions[0].is_empty() {

            if index == 0 && (c.is_ascii_alphabetic() == false && c != '_') {
                eprintln!("{}:{}: bad character: {}", self.source, self.lines, c);
                self.set_bad_charater();
                return ;
            }
            else if c.is_ascii_alphanumeric() == false && c != '_' {
                eprintln!("{}:{}: bad character: {}", self.source, self.lines, c);
                self.set_bad_charater();
                return ;
            }
        }
        for entry in &self.definitions {
            if entry.is_empty() {
                self.word.push(c);
                break;
            }
        }
    }

    fn white_space_handler(&mut self, index: usize){
        if index == 0{
            self.set_copy_mode();
            self.auxiliary_definitions.push(' ');
            return;
        }
        if self.is_copy_mode() {
            self.auxiliary_definitions.push(' ');
            return;
        }
        if self.definitions[0].is_empty() && self.is_defining_word(){
            self.definitions[0] = std::mem::take(&mut self.word);
        }
    }

    fn end_line_handler(&mut self){
        if self.is_copy_mode() {
            self.auxiliary_definitions.push('\n');
            if self.code_block == false{
                self.set_define_mode();
            }
            return ;
        }
        
        let [key, mut value] = std::mem::take(&mut self.definitions);

        if self.bad_charater {
            self.unset_bad_charater();
            self.word.clear();
            return ;
        }

        if key.is_empty(){
            if self.word.is_empty(){
                return ;
            }
            else {
                self.word.clear();
                self.print_error("incomplete name definition");
                return ;
            }
        }
        if value.is_empty(){
            if self.word.is_empty(){
                self.print_error("incomplete name definition");
                return ;
            }
            else {
                value = std::mem::take(&mut self.word);
            }
        }
        if self.name_dict.contains_key(&key) {
            self.print_error("name defined twice");
        } 
        else {
            self.name_dict.insert(key, value);
        }
    }

}