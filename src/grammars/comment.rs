use crate::grammar::{GrammarNode, verify_grammar};
use crate::lexer::{TOMLTOKENTYPE, Token};
use std::cell::RefCell;
use std::rc::Rc;

#[allow(irrefutable_let_patterns)]
pub fn test_comment(token_list: &mut Vec<Token>) -> bool {
    let start = Rc::new(RefCell::new(GrammarNode::new()));

    let c1 = Rc::new(RefCell::new(GrammarNode::new()));
    let a1 = Rc::new(RefCell::new(GrammarNode::new()));
    let nl1 = Rc::new(RefCell::new(GrammarNode::new()));

    // Define node behavior

    start.borrow_mut().neighbors.push(Rc::clone(&c1));

    c1.borrow_mut().neighbors.push(Rc::clone(&a1));
    c1.borrow_mut()
        .add_valid_token_types(vec![TOMLTOKENTYPE::CCOMMENT]);

    a1.borrow_mut().neighbors.push(Rc::clone(&a1));
    a1.borrow_mut().neighbors.push(Rc::clone(&nl1));
    a1.borrow_mut().add_valid_token_types(vec![
        TOMLTOKENTYPE::SLITERAL,
        TOMLTOKENTYPE::SBOOL,
        TOMLTOKENTYPE::CDOT,
        TOMLTOKENTYPE::CCOMMENT,
        TOMLTOKENTYPE::CEQUALS,
        TOMLTOKENTYPE::CWHITESPACE,
        TOMLTOKENTYPE::CSINGLEQUOTE,
        TOMLTOKENTYPE::CDOUBLEQUOTE,
        TOMLTOKENTYPE::CDOUBLESTARTBRACKET,
        TOMLTOKENTYPE::CDOUBLEENDBRACKET,
        TOMLTOKENTYPE::NOVALUE,
    ]);

    nl1.borrow_mut()
        .add_valid_token_types(vec![TOMLTOKENTYPE::CNEWLINE]);
    nl1.borrow_mut().end_node = true;

    let mut position: Rc<RefCell<GrammarNode>> = start;

    println!("Testing comment...");
    for i in 0..token_list.len() {
        if let r = verify_grammar(position.clone(), token_list[i].get_token_type()).1
            && !r.is_none()
        {
            println!("Works!");
            println!("{:?}", token_list[i]);
            position = position.clone().borrow().neighbors[r.unwrap().0].clone();

            // Test side effect condition
            if !(position.borrow_mut().side_effect)(token_list[i].clone()) {
                println!("Side effect returned false!!");
                break;
            }
        } else {
            println!("Could not connect any more nodes!");
            break;
        }

        // Test for end of tree
        if position.borrow().end_node {
            println!("Sucessful parse!");
            println!("Draining comment!");
            token_list.drain(0..i + 1);
            println!("{:?}", token_list);
            return true;
        }
    }

    println!("{:?}", position.borrow().get_valid_token_types());
    return false;
}
