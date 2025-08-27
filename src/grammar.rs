use crate::lexer::{TOMLTOKENTYPE, Token};
use std::cell::{RefCell, RefMut};
use std::rc::Rc;

pub struct GrammarNode {
    pub valid_token_types: Vec<TOMLTOKENTYPE>,
    pub neighbors: Vec<Rc<RefCell<GrammarNode>>>,
    pub side_effect: Box<dyn FnMut(Token) -> bool>,
    pub end_node: bool,
}

impl GrammarNode {
    pub fn new() -> GrammarNode {
        return GrammarNode {
            valid_token_types: vec![],
            neighbors: vec![],
            side_effect: Box::new(|_| return true),
            end_node: false,
        };
    }

    pub fn add_valid_token_types(&mut self, token_types: Vec<TOMLTOKENTYPE>) -> () {
        self.valid_token_types = token_types;
    }

    pub fn get_valid_token_types(&self) -> Vec<TOMLTOKENTYPE> {
        return self.valid_token_types.clone();
    }
}

pub fn verify_grammar(
    node: Rc<RefCell<GrammarNode>>,
    token: TOMLTOKENTYPE,
) -> (bool, Option<(usize, usize)>) {
    let mut loc = None;

    for i in 0..node.borrow().neighbors.len() {
        for j in 0..node.borrow().neighbors[i].borrow().valid_token_types.len() {
            if token == node.borrow().neighbors[i].borrow().valid_token_types[j] {
                loc = Some((i, j));
            }
        }
    }
    if loc.is_some() {
        return (true, loc);
    }

    (false, None)
}
