use crate::grammar::{GrammarNode, verify_grammar};
use crate::lexer::{TOMLTOKENTYPE, Token};
use std::cell::RefCell;
use std::rc::Rc;

static mut STACK: Vec<TOMLTOKENTYPE> = Vec::new();

#[allow(irrefutable_let_patterns)]
pub fn test_kv_pairing(token_list: &mut Vec<Token>) -> bool {
    // This is easily the WORST RUST PATTERN
    // JUST LET ME MAKE AN ARBITRARY GRAPH AHHHHHHHH

    // TODO: Fix infinite loops in references

    let start = Rc::new(RefCell::new(GrammarNode::new()));

    let l1 = Rc::new(RefCell::new(GrammarNode::new()));
    let ws1 = Rc::new(RefCell::new(GrammarNode::new()));
    let q1 = Rc::new(RefCell::new(GrammarNode::new()));
    let d1 = Rc::new(RefCell::new(GrammarNode::new()));
    let l2 = Rc::new(RefCell::new(GrammarNode::new()));
    let a1 = Rc::new(RefCell::new(GrammarNode::new()));

    let ws2 = Rc::new(RefCell::new(GrammarNode::new()));
    let q2 = Rc::new(RefCell::new(GrammarNode::new()));

    let e1 = Rc::new(RefCell::new(GrammarNode::new()));

    let ws3 = Rc::new(RefCell::new(GrammarNode::new()));
    let q3 = Rc::new(RefCell::new(GrammarNode::new()));
    let a2 = Rc::new(RefCell::new(GrammarNode::new()));
    let q4 = Rc::new(RefCell::new(GrammarNode::new()));

    let nl = Rc::new(RefCell::new(GrammarNode::new()));

    // Define node behavior

    start.borrow_mut().neighbors.push(Rc::clone(&l1));
    start.borrow_mut().neighbors.push(Rc::clone(&ws1));
    start.borrow_mut().neighbors.push(Rc::clone(&q1));

    l1.borrow_mut().neighbors.push(Rc::clone(&ws2));
    l1.borrow_mut().neighbors.push(Rc::clone(&e1));
    l1.borrow_mut().neighbors.push(Rc::clone(&d1));
    l1.borrow_mut()
        .add_valid_token_types(vec![TOMLTOKENTYPE::SLITERAL]);

    ws1.borrow_mut().neighbors.push(Rc::clone(&l1));
    ws1.borrow_mut().neighbors.push(Rc::clone(&q1));
    ws1.borrow_mut()
        .add_valid_token_types(vec![TOMLTOKENTYPE::CWHITESPACE, TOMLTOKENTYPE::CNEWLINE]);

    q1.borrow_mut().neighbors.push(Rc::clone(&q2));
    q1.borrow_mut().neighbors.push(Rc::clone(&a1));
    q1.borrow_mut().add_valid_token_types(vec![
        TOMLTOKENTYPE::CSINGLEQUOTE,
        TOMLTOKENTYPE::CDOUBLEQUOTE,
    ]);

    d1.borrow_mut().neighbors.push(Rc::clone(&q1));
    d1.borrow_mut().neighbors.push(Rc::clone(&ws1));
    d1.borrow_mut().neighbors.push(Rc::clone(&l2));
    d1.borrow_mut()
        .add_valid_token_types(vec![TOMLTOKENTYPE::CDOT]);

    l2.borrow_mut().neighbors.push(Rc::clone(&q1));
    l2.borrow_mut().neighbors.push(Rc::clone(&d1));
    l2.borrow_mut().neighbors.push(Rc::clone(&ws2));
    l2.borrow_mut()
        .add_valid_token_types(vec![TOMLTOKENTYPE::SLITERAL]);

    a1.borrow_mut().neighbors.push(Rc::clone(&q2));
    a1.borrow_mut().neighbors.push(Rc::clone(&a1));
    a1.borrow_mut().add_valid_token_types(vec![
        TOMLTOKENTYPE::SLITERAL,
        TOMLTOKENTYPE::SBOOL,
        TOMLTOKENTYPE::CDOT,
        TOMLTOKENTYPE::CCOMMENT,
        TOMLTOKENTYPE::CEQUALS,
        TOMLTOKENTYPE::CWHITESPACE,
        TOMLTOKENTYPE::CNEWLINE,
        TOMLTOKENTYPE::CDOUBLESTARTBRACKET,
        TOMLTOKENTYPE::CDOUBLEENDBRACKET,
        TOMLTOKENTYPE::NOVALUE,
    ]);

    ws2.borrow_mut().neighbors.push(Rc::clone(&d1));
    ws2.borrow_mut().neighbors.push(Rc::clone(&e1));
    ws2.borrow_mut()
        .add_valid_token_types(vec![TOMLTOKENTYPE::CWHITESPACE]);

    q2.borrow_mut().neighbors.push(Rc::clone(&d1));
    q2.borrow_mut().neighbors.push(Rc::clone(&ws2));
    q2.borrow_mut().neighbors.push(Rc::clone(&e1));
    q2.borrow_mut().add_valid_token_types(vec![
        TOMLTOKENTYPE::CDOUBLEQUOTE,
        TOMLTOKENTYPE::CSINGLEQUOTE,
    ]);

    e1.borrow_mut()
        .add_valid_token_types(vec![TOMLTOKENTYPE::CEQUALS]);
    e1.borrow_mut().neighbors.push(Rc::clone(&ws3));
    e1.borrow_mut().neighbors.push(Rc::clone(&q3));

    // Begin testing types starting with STRINGS

    ws3.borrow_mut().neighbors.push(Rc::clone(&q3));
    ws3.borrow_mut()
        .add_valid_token_types(vec![TOMLTOKENTYPE::CWHITESPACE]);

    q3.borrow_mut().add_valid_token_types(vec![
        TOMLTOKENTYPE::CDOUBLEQUOTE,
        TOMLTOKENTYPE::CSINGLEQUOTE,
    ]);
    q3.borrow_mut().neighbors.push(Rc::clone(&a2));

    a2.borrow_mut().neighbors.push(Rc::clone(&q4));
    a2.borrow_mut().neighbors.push(Rc::clone(&a2));
    a2.borrow_mut().add_valid_token_types(vec![
        TOMLTOKENTYPE::SLITERAL,
        TOMLTOKENTYPE::SBOOL,
        TOMLTOKENTYPE::CDOT,
        TOMLTOKENTYPE::CCOMMENT,
        TOMLTOKENTYPE::CEQUALS,
        TOMLTOKENTYPE::CWHITESPACE,
        TOMLTOKENTYPE::CNEWLINE,
        TOMLTOKENTYPE::CDOUBLESTARTBRACKET,
        TOMLTOKENTYPE::CDOUBLEENDBRACKET,
        TOMLTOKENTYPE::NOVALUE,
    ]);

    q4.borrow_mut().add_valid_token_types(vec![
        TOMLTOKENTYPE::CDOUBLEQUOTE,
        TOMLTOKENTYPE::CSINGLEQUOTE,
    ]);
    q4.borrow_mut().neighbors.push(Rc::clone(&nl));

    nl.borrow_mut()
        .add_valid_token_types(vec![TOMLTOKENTYPE::CNEWLINE, TOMLTOKENTYPE::CWHITESPACE]);
    nl.borrow_mut().neighbors.push(Rc::clone(&nl));
    nl.borrow_mut().end_node = true;

    let position: Rc<RefCell<Rc<RefCell<GrammarNode>>>> = Rc::new(RefCell::new(start.clone()));
    let position_ref = Rc::clone(&position);
    let position_ref2 = Rc::clone(&position);

    q1.borrow_mut().side_effect = Box::new(|t: Token| {
        unsafe {
            if let ref mut s = STACK {
                s.push(t.get_token_type());
            }
        }
        true
    });

    q3.borrow_mut().side_effect = Box::new(|t: Token| {
        unsafe {
            if let ref mut s = STACK {
                s.push(t.get_token_type());
            }
        }
        true
    });

    q2.borrow_mut().side_effect = Box::new(move |t: Token| {
        unsafe {
            if let ref mut s = STACK {
                if s.last().unwrap_or(&TOMLTOKENTYPE::NOVALUE) == &t.get_token_type() {
                    s.pop();
                } else {
                    println!("looping to a1");
                    *position_ref.borrow_mut() = Rc::clone(&a1);
                }
            }
        }
        true
    });

    q4.borrow_mut().side_effect = Box::new(move |t: Token| {
        unsafe {
            if let ref mut s = STACK {
                if s.last().unwrap_or(&TOMLTOKENTYPE::NOVALUE) == &t.get_token_type() {
                    s.pop();
                } else {
                    println!("looping to a2");
                    *position_ref2.borrow_mut() = Rc::clone(&a2);
                }
            }
        }
        true
    });

    e1.borrow_mut().side_effect = Box::new(|_: Token| {
        unsafe {
            if let ref mut s = STACK {
                if s.len() > 0 {
                    return false;
                }
            }
        }
        true
    });

    nl.borrow_mut().side_effect = Box::new(|_: Token| {
        unsafe {
            if let ref mut s = STACK {
                if s.len() > 0 {
                    return false;
                }
            }
        }
        true
    });

    println!("Testing kv...");
    for i in 0..token_list.len() {
        let r = verify_grammar(
            Rc::clone(&position.borrow()),
            token_list[i].get_token_type(),
        );

        if r.1.is_some() {
            println!("Works!");
            println!("{:?}", token_list[i]);

            let current_node = Rc::clone(&position.borrow());

            let next_pos = current_node.borrow().neighbors[r.1.unwrap().0].clone();

            *position.borrow_mut() = next_pos;

            let node_for_side_effect = Rc::clone(&position.borrow());
            if !(node_for_side_effect.borrow_mut().side_effect)(token_list[i].clone()) {
                println!("Side effect returned false!!");
                println!("{:?}", token_list[i]);
                break;
            }
        } else {
            println!("Could not connect any more nodes!");
            break;
        }

        // Check for end of tree (should use flag for this instead)
        if position.borrow().borrow().end_node {
            println!("Sucessful parse!");
            println!("Draining pairing!");
            token_list.drain(0..i + 1);
            println!("{:?}", token_list);
            return true;
        }
    }

    println!("{:?}", position.borrow().borrow().get_valid_token_types());
    return false;
}
