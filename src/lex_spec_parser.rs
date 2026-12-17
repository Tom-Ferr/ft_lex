use std::collections::HashMap;
use std::io;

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
            _ => {},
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
    LineBreak,
    TrigraphElement,
    StartConditions,
    ExclusiveStartConditions,
    Quote,
    Brackets,
}

impl Delimiters {
    fn from(c: char) -> Self {
        match c {
            '%' => Delimiters::SectionDelimiter,
            '{' => Delimiters::CodeBlockDelimiter,
            '}' => Delimiters::CodeBlockClosingDelimiter,
            '\n'=> Delimiters::LineBreak,
            '\"' => Delimiters::Quote,
            '[' | ']' => Delimiters::Brackets,
            ' ' | '\t' => Delimiters::WhiteSpace,
            's' | 'S' => Delimiters::StartConditions,
            'x' | 'X' => Delimiters::ExclusiveStartConditions,
            '?' | '=' | '/' | '\'' | '(' | ')' |'!' | '<' | '>' | '-' => Delimiters::TrigraphElement,
            _ => Delimiters::WordDelimiter,
        }
    }
}

#[derive(PartialEq)]
pub enum Modes {
    CopyMode,
    DefineMode,
}

#[derive(Debug, PartialEq)]
pub enum YytextTypes {
    Array,
    Pointer,
}

pub struct LexSpecParser{
    source: String,
    section: Section,
    lines: u64,
    percent: bool,
    code_block: bool,
    word: String,
    column1: String,
    name_dict: HashMap<String, String>,
    rules: Vec<(String,String)>,
    auxiliary_definitions: String,
    yy_lex_variable_declarations: String,
    subroutines: String,
    mode: Modes,
    bad_charater: bool,
    yytext_type: Option<YytextTypes>,
    quarantine: String,
    solo_token: Option<String>,
    parenthesis_counter: isize,
    sqr_brackets_counter: isize,
    crl_brackets_counter: isize,
    start_conditions: Vec<String>,
    exclusive_start_conditions: Vec<String>,
    start_conditions_name: Option<String>,
    selected_start_conditions: Option<*mut Vec<String>>,
    is_quoting: bool,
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
            column1: String::new(),
            name_dict: HashMap::new(),
            rules: vec!(),
            auxiliary_definitions: String::new(),
            yy_lex_variable_declarations: String::new(),
            subroutines: String::new(),
            mode: Modes::DefineMode,
            bad_charater: false,
            yytext_type: None,
            quarantine: String::new(),
            solo_token: None,
            parenthesis_counter: 0,
            sqr_brackets_counter: 0,
            crl_brackets_counter: 0,
            start_conditions: vec!(),
            exclusive_start_conditions: vec!(),
            start_conditions_name: None,
            selected_start_conditions: None,
            is_quoting: false,
        }
    }

    pub fn print_tree(parser: &Self) {
        println!("LEX SPECIFICATIONS");
        
        let definitions = parser.get_definitions().iter();
        let definitions_len = definitions.len();
        let rules = parser.get_rules().into_iter();
        let rules_len = rules.len();
        let auxiliary_definitions = parser.get_aux_def();
        let yy_lex_variable_declarations = parser.get_yy_lex_variables();
        let subroutines = parser.get_subroutines();
        let start_conditions = parser.get_start_conditions();
        let exclusive_start_conditions = parser.get_exclusive_start_conditions();

        if definitions.len() > 0 || auxiliary_definitions.is_empty() == false {

            println!("│");
            if rules_len > 0 || subroutines.is_empty() == false {
                println!("├── Definitions:");
            }
            else {
                println!("└── Definitions:");
            }
            
            if auxiliary_definitions.is_empty() == false && definitions.len() == 0 {
                if rules_len > 0 || yy_lex_variable_declarations.is_empty() == false || subroutines.is_empty() == false {
                    println!("│   │");
                    println!("│   └── %{{");
                    for line in auxiliary_definitions.lines() {
                        println!("│            {}",line);
                    }
                    println!("│       %}}");
                }
                else {
                    println!("    │");
                    println!("    └── %{{");
                    for line in auxiliary_definitions.lines() {
                        println!("             {}",line);
                    }
                    println!("        %}}");
                }
            }

            if definitions_len > 0 {
                let max_definitions = definitions_len - 1;
                for (index, (key, value)) in definitions.enumerate() {
                    if index < max_definitions || auxiliary_definitions.is_empty() == false{
                        if rules_len > 0 || subroutines.is_empty() == false {
                            println!("│   ├── {}: {}", key, value);
                        }
                        else {
                            println!("    ├── {}: {}", key, value);
                        }
                    }
                    else {
                        if rules_len > 0 {
                            println!("│   └── {}: {}", key, value);
                        }
                        else {
                            println!("    └── {}: {}", key, value);
                        }
                    }
                }
                
                if auxiliary_definitions.is_empty() == false && (rules_len > 0 || subroutines.is_empty() == false) {
                    println!("│   └── %{{");
                    for line in auxiliary_definitions.lines() {
                        println!("│            {}",line);
                    }
                    println!("│       %}}");
                }
                else if auxiliary_definitions.is_empty() == false {
                    println!("    └── %{{");
                    for line in auxiliary_definitions.lines() {
                        println!("             {}",line);
                    }
                    println!("        %}}");
                }
            }
        }
        if rules_len > 0 || yy_lex_variable_declarations.is_empty() == false {
            if subroutines.is_empty() {
                println!("│");
                println!("└── Rules:");
            }
            else {
                println!("│");
                println!("├── Rules:");
            }
            if yy_lex_variable_declarations.is_empty() == false {
                if subroutines.is_empty() {
                    println!("    │");
                    if rules_len == 0 {
                        println!("    └── %{{");
                    }
                    else {
                        println!("    ├── %{{");
                    }
                    
                    for line in yy_lex_variable_declarations.lines() {
                        if rules_len == 0{
                            println!("             {}",line);
                        }
                        else {
                            println!("    │        {}",line);
                        }
                    }
                    if rules_len == 0{
                        println!("        %}}");
                    }
                    else {
                        println!("    │   %}}");
                    }
                }
                else {
                    println!("│   │");
                    if rules_len == 0 {
                        println!("│   └── %{{");
                    }
                    else {
                        println!("│   ├── %{{");
                    }
                    
                    for line in yy_lex_variable_declarations.lines() {
                        if rules_len == 0{
                            println!("│            {}",line);
                        }
                        else {
                            println!("│   │        {}",line);
                        }
                    }
                    if rules_len == 0{
                        println!("│       %}}");
                    }
                    else {
                        println!("│   │   %}}");
                    }
                }
            }
            if rules_len > 0 {
                let rules_max = rules_len - 1;
                for (index,rule) in rules.enumerate() {
                    if index < rules_max{
                        if subroutines.is_empty() {
                            println!("    │");
                            println!("    ├── ERE: {}", rule.0);
                            println!("    │   │");
                            for (index, line) in rule.1.lines().enumerate(){
                                if index == 0 {
                                    println!("    │   └──> ACTION: {}", line);
                                }
                                else{
                                    println!("    │                {}", line);
                                }

                            }
                        }
                        else {
                            println!("│   │");
                            println!("│   ├── ERE: {}", rule.0);
                            println!("│   │   │");
                            for (index, line) in rule.1.lines().enumerate(){
                                if index == 0 {
                                    println!("│   │   └──> ACTION: {}", line);
                                }
                                else{
                                    println!("│   │                {}", line);
                                }

                            }
                        }
                    }
                    else {
                        if subroutines.is_empty() {
                            println!("    │   ");
                            println!("    └── ERE: {}", rule.0);
                            println!("        │");
                            for (index, line) in rule.1.lines().enumerate(){
                                if index == 0 {
                                    println!("        └──> ACTION: {}", line);
                                }
                                else{
                                    println!("                     {}", line);
                                }

                            }
                        }
                        else {
                            println!("│   │   ");
                            println!("│   └── ERE: {}", rule.0);
                            println!("│       │");
                            for (index, line) in rule.1.lines().enumerate(){
                                if index == 0 {
                                    println!("│       └──> ACTION: {}", line);
                                }
                                else{
                                    println!("│                    {}", line);
                                }

                            }
                        }
                    }
                }
            }
        }
        
        if subroutines.is_empty() == false {
            println!("│");
            println!("└── Subroutines:");
            println!("    │");
            println!("    └── %{{");
            for line in subroutines.lines() {
                println!("             {}",line);
            }
            println!("        %}}");
        }
    }
}

//Public Methods
impl LexSpecParser{

    pub fn take_aux_def(&mut self) -> String{
        std::mem::take(&mut self.auxiliary_definitions)
    }

    pub fn take_yy_lex_variables(&mut self) -> String{
        std::mem::take(&mut self.yy_lex_variable_declarations)
    }

    pub fn take_subroutines(&mut self) -> String{
        std::mem::take(&mut self.subroutines)
    }

    pub fn take_definitions(&mut self) -> HashMap<String,String>{
        std::mem::take(&mut self.name_dict)
    }

    pub fn take_rules(&mut self) -> Vec<(String,String)>{
        std::mem::take(&mut self.rules)
    }

    pub fn take_start_conditions(&mut self) -> Vec<String>{
        std::mem::take(&mut self.start_conditions)
    }

    pub fn take_exclusive_start_conditions(&mut self) -> Vec<String>{
        std::mem::take(&mut self.exclusive_start_conditions)
    }

    pub fn get_aux_def(&self) -> &String{
        &self.auxiliary_definitions
    }

    pub fn get_yy_lex_variables(&self) -> &String{
        &self.yy_lex_variable_declarations
    }

    pub fn get_subroutines(&self) -> &String{
        &self.subroutines
    }

    pub fn get_definitions(&self) -> &HashMap<String,String>{
        &self.name_dict
    }

    pub fn get_rules(&self) -> &Vec<(String,String)>{
        &self.rules
    }

    pub fn get_start_conditions(&self) -> &Vec<String>{
        &self.start_conditions
    }

    pub fn get_exclusive_start_conditions(&self) -> &Vec<String>{
        &self.exclusive_start_conditions
    }

    pub fn is_definitions_section(&self) -> bool{
        self.section == Section::Definitions
    }

    pub fn is_rules_section(&self) -> bool{
        self.section == Section::Rules
    }

    pub fn is_subroutines_section(&self) -> bool{
        self.section == Section::Subroutines
    }

    pub fn is_unclosed(&self) -> bool {
        return self.crl_brackets_counter != 0 || self.sqr_brackets_counter != 0 || self.parenthesis_counter !=0;
    }

    pub fn read(&mut self, target: &str) {
        if self.is_subroutines_section() {
            self.set_copy_mode();
        }
        if self.is_definitions_section() && target.get(..6) == Some("%array") {
            if self.yytext_type.is_none(){
                self.set_yytext_type(YytextTypes::Array);
            }
            else {
                self.print_error("conflict of definitions")
            }
        }
        else if self.is_definitions_section() && target.get(..8) == Some("%pointer") {
            if self.yytext_type.is_none(){
                self.set_yytext_type(YytextTypes::Pointer);
            }
            else {
                self.print_error("conflict of definitions")
            }
        }
        else{

            for (index, char) in target.chars().enumerate() {
                match Delimiters::from(char) {
                    Delimiters::LineBreak => {},
                    Delimiters::Quote => self.quotes_handler(),
                    Delimiters::Brackets => self.brackets_handler(char),
                    Delimiters::SectionDelimiter => self.percent_handler(index),
                    Delimiters::WhiteSpace => self.white_space_handler(index, char),
                    Delimiters::WordDelimiter => {if self.word_handler(char).is_none(){break ;}},
                    Delimiters::CodeBlockDelimiter => {if self.code_block_handler().is_none(){break ;}},
                    Delimiters::TrigraphElement => {if let Err(_) = self.trigraph_handler(char){break ;}},
                    Delimiters::CodeBlockClosingDelimiter => {if self.close_code_block_handler().is_none(){break ;}},
                    Delimiters::StartConditions | Delimiters::ExclusiveStartConditions => self.start_conditions_handler(char),
                }
            }
        }
        self.end_line_handler();
        self.increment_line();
    }

    pub fn throw_error(&self, message: &str) -> io::Result<Self>{
        self.print_error(message);
        Err(io::Error::new(io::ErrorKind::Other,message))
    }
}

//Private Methods
impl LexSpecParser {

    fn set_percent(&mut self){
        self.percent = true;
    }

    fn unset_percent(&mut self){
        self.percent = false;
    }

    fn set_bad_charater(&mut self){
        self.bad_charater = true;
    }

    fn unset_bad_charater(&mut self){
        self.bad_charater = false;
    }

    fn set_quotes(&mut self){
        self.is_quoting = true;
    }

    fn unset_quotes(&mut self){
        self.is_quoting = false;
    }

    fn set_copy_mode(&mut self){
        self.mode = Modes::CopyMode;
    }

    fn set_define_mode(&mut self){
        self.mode = Modes::DefineMode;
    }

    fn set_yytext_type(&mut self, value: YytextTypes){
        self.yytext_type = Some(value);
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

    fn is_defining_word(&self) -> bool{
        !self.word.is_empty()
    }

    fn is_copy_mode(&self) -> bool{
        self.mode == Modes::CopyMode
    }

    fn next_section(&mut self){
        self.section.next();
    }

    fn increment_line(&mut self){
        self.lines += 1;
    }

    fn print_error(&self, message: &str) {
        eprintln!("{}:{}: {}", self.source, self.lines, message);
    }

    /*---Handlers---*/

    fn percent_handler(&mut self, index: usize) {
        if self.is_subroutines_section() == false {
            if index == 0 {
                self.set_percent();
                return ;
            }
        }
        if self.rules.is_empty()
        {
            match self.mode{
                Modes::DefineMode => {if self.percent {self.next_section(); self.unset_percent(); return ;}},
                Modes::CopyMode => {}
            }
            self.word_handler('%');
            self.unset_percent();
            self.handle_solo_tokens("%%");
        }
        else {
            if self.percent {
                self.next_section();
                self.unset_percent();
                return ;
            }
            self.word_handler('%');
        }
    }

    fn code_block_handler(&mut self) -> Option<()> {
        if self.rules.is_empty() && self.column1.is_empty()
        {
            match self.mode{
                Modes::DefineMode => {if self.percent {self.set_code_block(); return None;}}
                Modes::CopyMode => {},
            }
            if self.is_rules_section() {
                self.crl_brackets_counter += 1;
            }
            self.word_handler('{');
        }
        else if self.column1.is_empty() {
            if self.is_copy_mode() == false{
                self.crl_brackets_counter += 1;
            }
            self.word_handler('{');
        }
        else {
            self.code_block = true;
            self.word_handler('{');
        }
        Some(())
    }

    fn close_code_block_handler(&mut self) -> Option<()> {
        if self.rules.is_empty() && self.column1.is_empty()
        {
            match self.mode{
                Modes::DefineMode => {},
                Modes::CopyMode => {if self.percent {self.unset_code_block(); return None;}}
            }
            if self.is_rules_section() {
                self.crl_brackets_counter -= 1;
                self.word_handler('}');
            }
            else{
                self.word_handler('}');
                self.handle_solo_tokens("%}");
            }
        }
        else if self.column1.is_empty() {
            if self.is_copy_mode() == false{
                self.crl_brackets_counter -= 1;
            }
            self.word_handler('}');
        }
        else{
            self.code_block = false;
            self.word_handler('}');
        }
        Some(())
    }

    fn check_name(&mut self, c: char) -> Result<(),()> {

        let name;
        if self.start_conditions_name.is_none() {
            name = &self.word;
        }
        else {
            name = self.start_conditions_name.as_ref().unwrap();
        }
        if name.is_empty() && (c.is_ascii_alphabetic() == false && c != '_') {
            self.print_error(format!("bad character: {}", c).as_str());
            self.set_bad_charater();
            return Err(());
        }
        else if c.is_ascii_alphanumeric() == false && c != '_' {
            self.print_error(format!("bad character: {}", c).as_str());
            self.set_bad_charater();
            return Err(());
        }
        Ok(())
    }

    fn word_handler(&mut self, c: char) -> Option<Result<(),()>> {
        if self.is_copy_mode() {
            if self.percent {
                self.word.push('%');
            }
            self.handle_quarantine();
            self.word.push(c);
            self.solo_token = None;
            return Some(Ok(()));
        }
        if self.percent {
                self.print_error("unrecognized '%' directive");
                self.unset_percent();
                return None;
            }
        if self.selected_start_conditions.is_none() == false {
            if self.start_conditions_name.is_none() == false {
                if let Err(..) = self.check_name(c) {
                    return Some(Err(()));
                }

                self.start_conditions_name.as_mut().unwrap().push(c);
            }
            return Some(Ok(()));
        }
        if self.is_definitions_section() && self.column1.is_empty() {
            if let Err(..) = self.check_name(c) {
                return Some(Err(()))
            }
        }
        self.word.push(c);
        Some(Ok(()))
    }

    fn white_space_handler(&mut self, index: usize, c: char){
        if index == 0 && self.rules.is_empty() && self.column1.is_empty(){
            self.set_copy_mode();
            self.word.push(c);
            return;
        }
        if self.is_copy_mode() {
            self.handle_quarantine();
            self.word.push(c);
            self.unset_percent();
            return;
        }
        if self.selected_start_conditions.is_none() == false {
            if self.start_conditions_name.is_none() {
                self.start_conditions_name = Some(String::new());
            }
            else if self.start_conditions.contains(self.start_conditions_name.as_ref().unwrap()) || self.exclusive_start_conditions.contains(self.start_conditions_name.as_ref().unwrap()) {
                self.print_error(format!("start condition {} declared twice", self.start_conditions_name.as_ref().unwrap()).as_str());
                self.start_conditions_name.as_mut().unwrap().clear();
            }
            else {
                unsafe {
                    (*self.selected_start_conditions.unwrap()).push(self.start_conditions_name.as_ref().unwrap().to_string());
                }
                self.start_conditions_name.as_mut().unwrap().clear();
            }
            return ;
        }
        if self.column1.is_empty() && self.is_defining_word() && self.is_quoting == false{
            self.column1 = std::mem::take(&mut self.word);
        }
        else if self.is_defining_word() {
            self.word.push(c);
        }
    }

    fn start_conditions_handler(&mut self, c: char) {
        if self.percent {
            match Delimiters::from(c) {
                Delimiters::StartConditions => self.selected_start_conditions = Some(&mut self.start_conditions), 
                Delimiters::ExclusiveStartConditions => self.selected_start_conditions = Some(&mut self.exclusive_start_conditions), 
                _ => {},
            }
            self.unset_percent();
            return ;
        }
        self.word_handler(c);

    }

    fn quotes_handler(&mut self) {
        if self.section == Section::Rules {
            if self.is_quoting {
                self.unset_quotes()
            }
            else {
                self.set_quotes()
            }
        }
        self.word_handler('\"');
    }

    fn handle_solo_tokens(&mut self, str: &str) {
        if self.code_block {
            if self.word.trim().len() == 2 {
                self.solo_token = Some(str.to_string());
            }
        }
    }

    fn handle_name_dict(&mut self) {
        let key = std::mem::take(&mut self.column1);
            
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
        if self.word.is_empty(){
            self.print_error("incomplete name definition");
            return ;
        }
        
        let value = std::mem::take(&mut self.word);
        if self.name_dict.contains_key(&key) {
            self.print_error("name defined twice");
        } 
        else {
            self.name_dict.insert(key, value);
        }
    }

    fn handle_rules_vector(&mut self) {

        let mut rule;
        if self.column1.is_empty() {
            rule = std::mem::take(&mut self.word);
        }
        else {
            rule = std::mem::take(&mut self.column1);
        }
        let action = std::mem::take(&mut self.word);


        if rule.is_empty() == false {
            if rule.chars().nth(0) == Some('{') && rule.chars().nth(rule.len()-1) == Some('}') {
                let slice = &rule[1..rule.len()-1];
                if let Some(value) = self.name_dict.get(slice) {
                    rule = value.to_string();
                }
                else {
                    self.print_error(format!("undefined definition {}", rule).as_str());
                    return ;
                }
            }
            self.rules.push((rule, action));
        }
    }

    fn end_line_handler(&mut self){
        if self.is_copy_mode() {
            self.handle_quarantine();
            if self.word.is_empty() == false {
                if let Some(ref token) = self.solo_token {
                    self.print_error(format!("line can't contain only: {}", token).as_str());
                    self.word.clear();
                    return ;
                }
                self.word.push('\n');
                match self.section {
                    Section::Definitions => self.auxiliary_definitions.push_str(&self.word),
                    Section::Rules => self.yy_lex_variable_declarations.push_str(&self.word),
                    Section::Subroutines => self.subroutines.push_str(&self.word),
                }
                self.word.clear();
                if self.code_block == false{
                    self.set_define_mode();
                }
            }
            return ;
        }
        if self.selected_start_conditions.is_none() == false {
            if self.start_conditions_name.is_none() == false {
                if self.bad_charater {
                    self.unset_bad_charater();
                }
                else if self.start_conditions.contains(self.start_conditions_name.as_ref().unwrap()) || self.exclusive_start_conditions.contains(self.start_conditions_name.as_ref().unwrap()) {
                    self.print_error(format!("start condition {} declared twice", self.start_conditions_name.as_ref().unwrap()).as_str());
                }
                else {
                    unsafe {
                        (*self.selected_start_conditions.unwrap()).push(self.start_conditions_name.as_ref().unwrap().to_string());
                    }
                }
                self.start_conditions_name = None;
            }
            self.selected_start_conditions = None;
            return ;
        }
        if self.column1.is_empty() == false && self.code_block {
            self.word.push('\n');
            return ;
        }

        match self.section {
            Section::Definitions => self.handle_name_dict(),
            Section::Rules => self.handle_rules_vector(),
            _ => {},
        }
    }

    fn handle_quarantine(&mut self) {
        if self.quarantine.is_empty() == false {
            self.word.push_str(&self.quarantine);
            self.quarantine.clear();
        }
    }

    fn trigraph_handler(&mut self, c: char) -> Result<(),()>{
        if self.is_copy_mode() {

            if self.quarantine.is_empty() && c == '?' {
                self.quarantine.push(c);
            }
            else if self.quarantine.len() == 1 && c == '?' {
                self.quarantine.push(c);
            }
            else if self.quarantine.len() == 2 && c != '?' {
                self.quarantine.push(c);
                self.print_error(format!("trigraphs are not allowed in C code: {}", self.quarantine).as_str());
                self.quarantine.clear();
                self.word.clear();
                return Err(())
            }
            else {
                self.quarantine.push(c);
                self.handle_quarantine();
            }
        }
        else {
            if c == '(' {
                self.parenthesis_counter += 1;
            }
            else if c == ')' {
                self.parenthesis_counter -= 1;
            }
            self.word_handler(c);
        }
        Ok(())
    }

    fn brackets_handler(&mut self, c: char) {
        if c == '[' {
            self.sqr_brackets_counter += 1;
        }
        else {
            self.sqr_brackets_counter -=1;
        }
        self.word_handler(c);
    }

}