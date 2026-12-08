#[derive(PartialEq)]
enum State {
    Normal,
    SingleQuoted,
    DoubleQuoted,
}

#[derive(Debug, PartialEq)]
pub enum Token {
    Word(String),
    Pipe,
    And,
    Or,
    Background,
   InputRedirect,
   OutputRedirect,
    AppendRedirect,
    Semicolon,
}

pub fn tokenize(clean_input: &str) -> Result<Vec<Token>, String> {
    let mut state = State::Normal;
    let mut current_token = String::new();
    let mut token_started = false;
    let mut tokens: Vec<Token> = Vec::new();

    let mut position = 0;
    let mut chars = clean_input.chars().peekable();

    while let Some(ch) = chars.next() {
        position += 1;

        match state {
            State::Normal => {
                if ch == '"' {
                    state = State::DoubleQuoted;
                    token_started = true;
                } else if ch == '\'' {
                    state = State::SingleQuoted;
                    token_started = true;
                } else if ch.is_whitespace() {
                    if token_started {
                        tokens.push(Token::Word(std::mem::take(&mut current_token)));
                        token_started = false;
                    }
                } else if ch == '>' {
                    if token_started {
                        tokens.push(Token::Word(std::mem::take(&mut current_token)));
                        token_started = false;
                    }
                    if chars.peek() == Some(&'>') {
                        chars.next();
                        position += 1;
                        tokens.push(Token::AppendRedirect);
                    } else {
                        tokens.push(Token::OutputRedirect);
                    }
                } else if ch == '<' {
                    if token_started {
                        tokens.push(Token::Word(std::mem::take(&mut current_token)));
                        token_started = false;
                    }
                    tokens.push(Token::InputRedirect);
                } else if ch == ';' {
                    if token_started {
                        tokens.push(Token::Word(std::mem::take(&mut current_token)));
                        token_started = false;
                    }
                    tokens.push(Token::Semicolon);
                } else if ch == '&' {
                    if token_started {
                        tokens.push(Token::Word(std::mem::take(&mut current_token)));
                        token_started = false;
                    }
                    if chars.peek() == Some(&'&') {
                        chars.next();
                        position += 1;
                        tokens.push(Token::And);
                    } else {
                        tokens.push(Token::Background);
                    }
                } else if ch == '|' {
                    if token_started {
                        tokens.push(Token::Word(std::mem::take(&mut current_token)));
                        token_started = false;
                    }
                    if chars.peek() == Some(&'|') {
                        chars.next();
                        position += 1;
                        tokens.push(Token::Or);
                    } else {
                        tokens.push(Token::Pipe);
                    }
                } else if ch == '\\' {
                    match chars.next() {
                        Some(c) => {
                            position += 1;
                            current_token.push(c);
                            token_started = true;
                        }
                        None => {
                            return Err(format!(
                                "Lexer error at position {position}:\nTrailing backslash"
                            ));
                        }
                    }
                } else {
                    current_token.push(ch);
                    token_started = true;
                }
            }

            State::DoubleQuoted => {
                if ch == '"' {
                    state = State::Normal;
                } else if ch == '\\' {
                    let next_ch = chars.peek();
                    if next_ch == Some(&'$') {
                        current_token.push('$');
                        chars.next();
                        position += 1;
                    } else if next_ch == Some(&'"') {
                        current_token.push('"');
                        chars.next();
                        position += 1;
                    } else if next_ch == Some(&'\\') {
                        current_token.push('\\');
                        chars.next();
                        position += 1;
                    } else {
                        current_token.push('\\');
                    }
                } else {
                    current_token.push(ch);
                }
            }

            State::SingleQuoted => {
                if ch == '\'' {
                    state = State::Normal;
                } else {
                    current_token.push(ch);
                }
            }
        }
    }

    if state != State::Normal {
        return Err(format!(
            "Lexer error at position {position}:\nUnclosed quote error"
        ));
    }

    if token_started {
        tokens.push(Token::Word(std::mem::take(&mut current_token)));
    }

    Ok(tokens)
}