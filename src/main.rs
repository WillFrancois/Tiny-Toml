mod grammar;
mod grammars;
mod lexer;

use crate::grammars::comment::test_comment;
use crate::grammars::kv_pairing::test_kv_pairing;
use crate::lexer::{Token, tokenize};
use std::{fs::File, io::Read};

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.get(1).is_none() {
        panic!("No file name found!");
    }
    let filename: String = args[1].clone();
    let mut buffer: String = "".to_string();

    let _ = File::open(filename).unwrap().read_to_string(&mut buffer);

    let mut tokens: Vec<Token> = tokenize(&mut buffer);

    for token in &tokens {
        println!(
            "Token type: {}; Location: {}; Content: {}",
            token.token_as_string(),
            token.get_location(),
            token.get_content().escape_default()
        )
    }

    loop {
        if test_kv_pairing(&mut tokens) || test_comment(&mut tokens) {
            continue;
        } else {
            break;
        }
    }

    if tokens.len() > 0 {
        println!(
            "Invalid character at character number {}.",
            tokens[0].get_location()
        );
    }
}
