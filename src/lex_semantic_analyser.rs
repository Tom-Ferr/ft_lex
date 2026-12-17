use lex_spec_parser::LexSpecParser;
use std::collections::HashMap;

pub struct LexSemanticAnalyser {
    definitions: HashMap<String, String>,
    rules: Vec<(String,String)>,
    auxiliary_definitions: String,
    yy_lex_variable_declarations: String,
    subroutines: String,
    start_conditions: Vec<String>,
    exclusive_start_conditions: Vec<String>,
}

// static_functions
impl LexSemanticAnalyser {
    pub fn new(src: &mut LexSpecParser) -> Self {
        Self {
            definitions: src.take_definitions(),
            rules: src.take_rules(),
            auxiliary_definitions: src.take_aux_def(),
            yy_lex_variable_declarations: src.take_yy_lex_variables(),
            subroutines: src.take_subroutines(),
            start_conditions: src.take_start_conditions(),
            exclusive_start_conditions: src.take_exclusive_start_conditions(),
        }
    }
}

//Public Methods
impl LexSemanticAnalyser {
    pub fn analyse(&mut self) {
        for (rule, _action) in &self.rules {
            for c in rule.chars() {
                match c {
                    _ => {},
                }
            }
        }
    }
}