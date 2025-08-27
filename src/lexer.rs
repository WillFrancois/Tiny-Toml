#[derive(PartialEq, Copy, Clone, Debug)]
pub enum TOMLTOKENTYPE {
    SLITERAL,
    SBOOL,
    CDOT,
    CCOMMENT,
    CEQUALS,
    CWHITESPACE,
    CNEWLINE,
    CSINGLEQUOTE,
    CDOUBLEQUOTE,
    CDOUBLESTARTBRACKET,
    CDOUBLEENDBRACKET,
    NOVALUE,
}

#[derive(Clone, Debug)]
pub struct Token {
    tag: TOMLTOKENTYPE,
    location: usize,
    content: String,
}

impl Token {
    fn new(tag: TOMLTOKENTYPE, location: usize, content: String) -> Self {
        return Token {
            tag: tag,
            location: location,
            content: content,
        };
    }

    pub fn token_as_string(&self) -> String {
        match self.tag {
            TOMLTOKENTYPE::SLITERAL => "TOMLTOKENTYPE::SLITERAL".to_string(),
            TOMLTOKENTYPE::SBOOL => "TOMLTOKENTYPE::SBOOL".to_string(),
            TOMLTOKENTYPE::CCOMMENT => "TOMLTOKENTYPE::CCOMMENT ".to_string(),
            TOMLTOKENTYPE::CEQUALS => "TOMLTOKENTYPE::CEQUALS".to_string(),
            TOMLTOKENTYPE::CWHITESPACE => "TOMLTOKENTYPE::CWHITESPACE".to_string(),
            TOMLTOKENTYPE::CNEWLINE => "TOMLTOKENTYPE::CNEWLINE".to_string(),
            TOMLTOKENTYPE::CSINGLEQUOTE => "TOMLTOKENTYPE::CSINGLEQUOTE".to_string(),
            TOMLTOKENTYPE::CDOUBLEQUOTE => "TOMLTOKENTYPE::CDOUBLEQUOTE".to_string(),
            TOMLTOKENTYPE::CDOT => "TOMLTOKENTYPE::CDOT".to_string(),
            TOMLTOKENTYPE::CDOUBLESTARTBRACKET => "TOMLTOKENTYPE::CDOUBLESTARTBRACKET".to_string(),
            TOMLTOKENTYPE::CDOUBLEENDBRACKET => "TOMLTOKENTYPE::CDOUBLEENDBRACKET".to_string(),
            _ => "Unknown Token".to_string(),
        }
    }

    pub fn get_token_type(&self) -> TOMLTOKENTYPE {
        return self.tag;
    }

    pub fn get_location(&self) -> usize {
        return self.location;
    }

    pub fn get_content(&self) -> &String {
        return &self.content;
    }
}

fn clean_whitespace_tokens(tokens: &mut Vec<Token>) -> () {
    let mut last_token_type: TOMLTOKENTYPE = TOMLTOKENTYPE::NOVALUE;

    for i in 0..tokens.len() {
        if tokens[i].get_token_type() == last_token_type
            && last_token_type == TOMLTOKENTYPE::CWHITESPACE
        {
            tokens[i].tag = TOMLTOKENTYPE::NOVALUE;
            continue;
        } else {
            last_token_type = tokens[i].get_token_type();
        }
    }

    tokens.retain_mut(|x| x.get_token_type() != TOMLTOKENTYPE::NOVALUE);
}

pub fn tokenize(file_contents: &mut String) -> Vec<Token> {
    let mut ret: Vec<Token> = vec![];
    let mut char_vec = file_contents.clone().chars().collect::<Vec<char>>();
    let mut buffer: String = "".to_string();

    let original_len = char_vec.len();

    while char_vec.len() > 0 {
        let mut check_buffer: usize = 0;

        if *char_vec.get(0).unwrap_or(&(0x00 as char)) == '#' {
            ret.push(Token::new(
                TOMLTOKENTYPE::CCOMMENT,
                original_len - char_vec.len(),
                "#".to_string(),
            ));

            char_vec.remove(0);
            check_buffer = 1;
        } else if *char_vec.get(0).unwrap_or(&(0x00 as char)) == '=' {
            ret.push(Token::new(
                TOMLTOKENTYPE::CEQUALS,
                original_len - char_vec.len(),
                "=".to_string(),
            ));

            char_vec.remove(0);
            check_buffer = 1;
        } else if *char_vec.get(0).unwrap_or(&(0x00 as char)) == 0x09 as char
            || *char_vec.get(0).unwrap_or(&(0x00 as char)) == 0x20 as char
        {
            ret.push(Token::new(
                TOMLTOKENTYPE::CWHITESPACE,
                original_len - char_vec.len(),
                char_vec.get(0).unwrap_or(&(0x00 as char)).to_string(),
            ));

            char_vec.remove(0);
            check_buffer = 1;
        } else if *char_vec.get(0).unwrap_or(&(0x00 as char)) == 0x0a as char
            || *char_vec.get(0).unwrap_or(&(0x00 as char)) == 0x0d as char
        {
            ret.push(Token::new(
                TOMLTOKENTYPE::CNEWLINE,
                original_len - char_vec.len(),
                char_vec.get(0).unwrap_or(&(0x00 as char)).to_string(),
            ));

            char_vec.remove(0);
            check_buffer = 1;
        } else if *char_vec.get(0).unwrap_or(&(0x00 as char)) == '"' {
            ret.push(Token::new(
                TOMLTOKENTYPE::CDOUBLEQUOTE,
                original_len - char_vec.len(),
                '"'.to_string(),
            ));

            char_vec.remove(0);
            check_buffer = 1;
        } else if *char_vec.get(0).unwrap_or(&(0x00 as char)) == '\'' {
            ret.push(Token::new(
                TOMLTOKENTYPE::CSINGLEQUOTE,
                original_len - char_vec.len(),
                '\''.to_string(),
            ));

            char_vec.remove(0);
            check_buffer = 1;
        } else if *char_vec.get(0).unwrap_or(&(0x00 as char)) == '.' {
            ret.push(Token::new(
                TOMLTOKENTYPE::CDOT,
                original_len - char_vec.len(),
                '.'.to_string(),
            ));

            char_vec.remove(0);
            check_buffer = 1;
        } else if *char_vec.get(0).unwrap_or(&(0x00 as char)) == '['
            && *char_vec.get(1).unwrap_or(&(0x00 as char)) == '['
        {
            ret.push(Token::new(
                TOMLTOKENTYPE::CDOUBLESTARTBRACKET,
                original_len - char_vec.len(),
                char_vec.get(0).unwrap_or(&(0x00 as char)).to_string()
                    + &char_vec.get(1).unwrap_or(&(0x00 as char)).to_string(),
            ));

            char_vec.remove(1);
            char_vec.remove(0);
            check_buffer = 2;
        } else if *char_vec.get(0).unwrap_or(&(0x00 as char)) == ']'
            && *char_vec.get(1).unwrap_or(&(0x00 as char)) == ']'
        {
            ret.push(Token::new(
                TOMLTOKENTYPE::CDOUBLEENDBRACKET,
                original_len - char_vec.len(),
                char_vec.get(0).unwrap_or(&(0x00 as char)).to_string()
                    + &char_vec.get(1).unwrap_or(&(0x00 as char)).to_string(),
            ));

            char_vec.remove(1);
            char_vec.remove(0);
            check_buffer = 2;
        } else if char_vec.iter().take(4).collect::<String>() == "true" {
            ret.push(Token::new(
                TOMLTOKENTYPE::SBOOL,
                original_len - char_vec.len(),
                "true".to_string(),
            ));

            char_vec.remove(3);
            char_vec.remove(2);
            char_vec.remove(1);
            char_vec.remove(0);
            check_buffer = 4;
        } else if char_vec.iter().take(5).collect::<String>() == "false" {
            ret.push(Token::new(
                TOMLTOKENTYPE::SBOOL,
                original_len - char_vec.len(),
                "false".to_string(),
            ));

            char_vec.remove(4);
            char_vec.remove(3);
            char_vec.remove(2);
            char_vec.remove(1);
            char_vec.remove(0);
            check_buffer = 5;
        } else if *char_vec.get(0).unwrap_or(&(0x00 as char)) == '\\' {
            let next_char = *char_vec.get(1).unwrap_or(&(0x00 as char));
            if next_char != 0x00 as char {
                buffer.push(next_char);
            }
            char_vec.remove(1);
            char_vec.remove(0);
        } else {
            buffer.push(char_vec[0]);
            char_vec.remove(0);
        }

        if check_buffer > 0 && buffer.len() > 0 {
            ret.insert(
                ret.len() - 1,
                Token::new(
                    TOMLTOKENTYPE::SLITERAL,
                    original_len - char_vec.len() - check_buffer - buffer.len(),
                    buffer.clone(),
                ),
            );

            check_buffer = 0;
            buffer.clear();
        }
    }

    clean_whitespace_tokens(&mut ret);
    return ret;
    // let mut last_pos: usize = 0;
    // let mut cur_pos: usize = 0;
    //
    // let mut ret: Vec<Token> = vec![];
    // let mut buffer: String = "".to_string();
    //
    // while cur_pos < file_contents.chars().count() {
    //     let cur_char = file_contents.chars().nth(cur_pos).unwrap();
    //     match cur_char {
    //         '#' => {
    //             if buffer.chars().count() > 0 {
    //                 let t = Token::new(check_buffer_token(&buffer), last_pos + 1);
    //                 ret.push(t);
    //                 last_pos = cur_pos;
    //                 buffer.clear();
    //             }
    //             last_pos = cur_pos;
    //             let t = Token::new(TOMLTOKENTYPE::CCOMMENT, cur_pos);
    //             ret.push(t);
    //         }
    //         '=' => {
    //             if buffer.chars().count() > 0 {
    //                 let t = Token::new(check_buffer_token(&buffer), last_pos + 1);
    //                 ret.push(t);
    //                 last_pos = cur_pos;
    //                 buffer.clear();
    //             }
    //             last_pos = cur_pos;
    //             let t = Token::new(TOMLTOKENTYPE::CEQUALS, cur_pos);
    //             ret.push(t);
    //         }
    //         x if x == 0x09 as char || x == 0x20 as char => {
    //             if buffer.chars().count() > 0 {
    //                 let t = Token::new(check_buffer_token(&buffer), last_pos + 1);
    //                 ret.push(t);
    //                 last_pos = cur_pos;
    //                 buffer.clear();
    //             }
    //             last_pos = cur_pos;
    //             let t = Token::new(TOMLTOKENTYPE::CWHITESPACE, cur_pos);
    //             ret.push(t);
    //         }
    //         x if x == 0x0a as char || x == 0x0d as char => {
    //             if buffer.chars().count() > 0 {
    //                 let t = Token::new(check_buffer_token(&buffer), last_pos + 1);
    //                 ret.push(t);
    //                 last_pos = cur_pos;
    //                 buffer.clear();
    //             }
    //             last_pos = cur_pos;
    //             let t = Token::new(TOMLTOKENTYPE::CNEWLINE, cur_pos);
    //             ret.push(t);
    //         }
    //         '"' => {
    //             if buffer.chars().count() > 0 {
    //                 let t = Token::new(check_buffer_token(&buffer), last_pos + 1);
    //                 ret.push(t);
    //                 last_pos = cur_pos;
    //                 buffer.clear();
    //             }
    //             last_pos = cur_pos;
    //             let t = Token::new(TOMLTOKENTYPE::CDOUBLEQUOTE, cur_pos);
    //             ret.push(t);
    //         }
    //         '\'' => {
    //             if buffer.chars().count() > 0 {
    //                 let t = Token::new(check_buffer_token(&buffer), last_pos + 1);
    //                 ret.push(t);
    //                 last_pos = cur_pos;
    //                 buffer.clear();
    //             }
    //             last_pos = cur_pos;
    //             let t = Token::new(TOMLTOKENTYPE::CSINGLEQUOTE, cur_pos);
    //             ret.push(t);
    //         }
    //         '.' => {
    //             if buffer.chars().count() > 0 {
    //                 let t = Token::new(check_buffer_token(&buffer), last_pos + 1);
    //                 ret.push(t);
    //                 last_pos = cur_pos;
    //                 buffer.clear();
    //             }
    //             last_pos = cur_pos;
    //             let t = Token::new(TOMLTOKENTYPE::CDOT, cur_pos);
    //             ret.push(t);
    //         }
    //
    //         _ => buffer.push(cur_char),
    //     };
    //     cur_pos += 1;
    // }
    //
    // // Token cleanup and compression
    // clean_tokens(&mut ret);
    // return ret;
}
