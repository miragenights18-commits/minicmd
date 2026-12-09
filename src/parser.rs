use crate::tokenizer::Token;



#[derive(Debug, PartialEq)]
pub struct SimpleCommand {
    pub assignment: Vec<Assignment>,
    pub program: Option<String>,
    pub args: Vec<String>,
    pub redirections: Vec<Redirection>,
}

#[derive(Debug, PartialEq)]
pub enum Redirection {
     Input { fd: Option<u32>, target: String },
 Output { fd: Option<u32>, target: String },
     Append { fd: Option<u32>, target: String },
     Duplicate { fd: Option<u32>, target: String },
}

#[derive(Debug, PartialEq)]
pub struct Assignment {
    pub name: String,
    pub value: String,
}

#[derive(Debug, PartialEq)]
pub struct Pipeline {
    pub commands: Vec<SimpleCommand>,
}

#[derive(Debug, PartialEq)]
pub enum LogicalOperator {
    And,
    Or,
}

#[derive(Debug, PartialEq)]
pub struct AndOr {
    pub first: Pipeline,
    pub rest: Vec<(LogicalOperator, Pipeline)>,
}

#[derive(Debug, PartialEq)]
pub enum ListSeparator {
    Semicolon,
    Background,
}

#[derive(Debug, PartialEq)]
pub struct ListItem {
    pub command: AndOr,
    pub separator: Option<ListSeparator>,
}

#[derive(Debug, PartialEq)]
pub struct CommandList {
    pub items: Vec<ListItem>,
}

pub struct Parser {
    pub tokens: Vec<Token>,
    pub position: usize,
}

impl Parser {
    pub fn new(tokens: Vec<Token>) -> Self {
        Self { tokens, position: 0 }
    }

    fn current(&self) -> Option<&Token> {
        self.tokens.get(self.position)
    }

    pub fn advance(&mut self) -> Option<&Token> {
        if self.position < self.tokens.len() {
            self.position += 1;
            return self.tokens.get(self.position - 1);
        }
        None
    }

    pub fn is_at_end(&self) -> bool {
        self.position >= self.tokens.len()
    }

    pub fn parse_simple_command(&mut self) -> Result<SimpleCommand, String> {
        let mut cmd = SimpleCommand {
            assignment: Vec::new(),
            program: None,
            args: Vec::new(),
            redirections: Vec::new(),
        };

        while let Some(token) = self.current() {
            match token {
                Token::Pipe
                | Token::Semicolon
                | Token::And
                | Token::Or
                | Token::Background => break,

                Token::InputRedirect
                | Token::OutputRedirect
                | Token::AppendRedirect => {
                    let redir = self.parse_redirection()?;
                    cmd.redirections.push(redir);
                }

                Token::Word(word) => {
                    let word = word.clone();
                    self.advance();

                    if cmd.program.is_none() {
                        if let Some((name, value)) = word.split_once('=') {
                            if Self::is_valid_nameidentifier(name) {
                                cmd.assignment.push(Assignment {
                                    name: name.to_string(),
                                    value: value.to_string(),
                                });
                                continue;
                            }
                        }
                    }

                    if cmd.program.is_none() {
                        cmd.program = Some(word);
                    } else {
                        cmd.args.push(word);
                    }
                }
            }
        }

        // Prevent empty commands caused by leading/repeated/trailing operators
        if cmd.program.is_none()
            && cmd.assignment.is_empty()
            && cmd.redirections.is_empty()
        {
            return match self.current() {
                Some(tok) => Err(format!("Syntax error: unexpected token {:?}", tok)),
                None => Err("Syntax error: unexpected end of input, expected a command".to_string()),
            };
        }

        Ok(cmd)
    }

    fn is_valid_nameidentifier(name: &str) -> bool {
        !name.is_empty()
            && !name.starts_with(|c: char| c.is_ascii_digit())
            && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
    }

    fn parse_redirection(&mut self) -> Result<Redirection, String> {
        let op = match self.advance() {
            Some(Token::InputRedirect) => "in",
            Some(Token::OutputRedirect) => "out",
            Some(Token::AppendRedirect) => "append",
            _ => return Err("Syntax error: expected redirection operator".to_string()),
        };

        let target = match self.advance() {
            Some(Token::Word(filename)) => filename.clone(),
            Some(tok) => {
                return Err(format!(
                    "Syntax error: expected filename after redirection, found {:?}",
                    tok
                ))
            }
            None => {
                return Err(
                    "Syntax error: expected filename after redirection, found end of input"
                        .to_string(),
                )
            }
        };

        match op {
            "in" => Ok(Redirection::Input { fd: None, target }),
            "out" => Ok(Redirection::Output { fd: None, target }),
            "append" => Ok(Redirection::Append { fd: None, target }),
            _ => unreachable!(),
        }
    }

    pub fn parse_pipeline(&mut self) -> Result<Pipeline, String> {
        let mut commands = Vec::new();
        commands.push(self.parse_simple_command()?);

        while let Some(Token::Pipe) = self.current() {
            self.advance();
            let next_command = self.parse_simple_command()?;
            commands.push(next_command);
        }

        Ok(Pipeline { commands })
    }

    pub fn parse_and_or(&mut self) -> Result<AndOr, String> {
        let first = self.parse_pipeline()?;
        let mut rest = Vec::new();

        while let Some(Token::And | Token::Or) = self.current() {
            let op = match self.current() {
                Some(Token::And) => LogicalOperator::And,
                Some(Token::Or) => LogicalOperator::Or,
                _ => unreachable!(),
            };
            self.advance();

            let pipeline = self.parse_pipeline()?;
            rest.push((op, pipeline));
        }

        Ok(AndOr { first, rest })
    }

    pub fn parse_command_list(&mut self) -> Result<CommandList, String> {
        let mut items = Vec::new();

        while !self.is_at_end() {
            let command = self.parse_and_or()?;

            let separator = match self.current() {
                Some(Token::Semicolon) => {
                    self.advance();
                    Some(ListSeparator::Semicolon)
                }
                Some(Token::Background) => {
                    self.advance();
                    Some(ListSeparator::Background)
                }
                None => None,
                Some(unexpected) => {
                    return Err(format!(
                        "Syntax error: expected ';' or '&', found {:?}",
                        unexpected
                    ))
                }
            };

            items.push(ListItem { command, separator });
        }

        Ok(CommandList { items })
    }
}






#[cfg(test)]
mod tests {
    use super::*;
    use crate::tokenizer::tokenize;

    // Helper: runs the full pipeline (raw string -> tokens -> AST)
    fn parse_input(input: &str) -> Result<CommandList, String> {
        let tokens = tokenize(input)?;
        let mut parser = Parser::new(tokens);
        parser.parse_command_list()
    }

    // Helper: builds a basic SimpleCommand with no assignments or redirections
    fn simple_cmd(program: &str, args: &[&str]) -> SimpleCommand {
        SimpleCommand {
            assignment: Vec::new(),
            program: Some(program.to_string()),
            args: args.iter().map(|s| s.to_string()).collect(),
            redirections: Vec::new(),
        }
    }

    #[test]
    fn test_simple_command() {
        let ast = parse_input("ls -la").unwrap();

        let expected = CommandList {
            items: vec![ListItem {
                command: AndOr {
                    first: Pipeline {
                        commands: vec![simple_cmd("ls", &["-la"])],
                    },
                    rest: Vec::new(),
                },
                separator: None,
            }],
        };

        assert_eq!(ast, expected);
    }

    #[test]
    fn test_pipeline() {
        let ast = parse_input("cat file.txt | grep hello").unwrap();

        let expected = CommandList {
            items: vec![ListItem {
                command: AndOr {
                    first: Pipeline {
                        commands: vec![
                            simple_cmd("cat", &["file.txt"]),
                            simple_cmd("grep", &["hello"]),
                        ],
                    },
                    rest: Vec::new(),
                },
                separator: None,
            }],
        };

        assert_eq!(ast, expected);
    }

    #[test]
    fn test_and_or() {
        // Test &&
        let ast_and = parse_input("A && B").unwrap();
        let expected_and = CommandList {
            items: vec![ListItem {
                command: AndOr {
                    first: Pipeline {
                        commands: vec![simple_cmd("A", &[])],
                    },
                    rest: vec![(
                        LogicalOperator::And,
                        Pipeline {
                            commands: vec![simple_cmd("B", &[])],
                        },
                    )],
                },
                separator: None,
            }],
        };
        assert_eq!(ast_and, expected_and);

        // Test ||
        let ast_or = parse_input("A || B").unwrap();
        let expected_or = CommandList {
            items: vec![ListItem {
                command: AndOr {
                    first: Pipeline {
                        commands: vec![simple_cmd("A", &[])],
                    },
                    rest: vec![(
                        LogicalOperator::Or,
                        Pipeline {
                            commands: vec![simple_cmd("B", &[])],
                        },
                    )],
                },
                separator: None,
            }],
        };
        assert_eq!(ast_or, expected_or);
    }

    #[test]
    fn test_command_list_separators() {
        // Test semicolon: A; B
        let ast_semi = parse_input("A; B").unwrap();
        let expected_semi = CommandList {
            items: vec![
                ListItem {
                    command: AndOr {
                        first: Pipeline {
                            commands: vec![simple_cmd("A", &[])],
                        },
                        rest: Vec::new(),
                    },
                    separator: Some(ListSeparator::Semicolon),
                },
                ListItem {
                    command: AndOr {
                        first: Pipeline {
                            commands: vec![simple_cmd("B", &[])],
                        },
                        rest: Vec::new(),
                    },
                    separator: None,
                },
            ],
        };
        assert_eq!(ast_semi, expected_semi);

        // Test background: A & B
        let ast_bg = parse_input("A & B").unwrap();
        let expected_bg = CommandList {
            items: vec![
                ListItem {
                    command: AndOr {
                        first: Pipeline {
                            commands: vec![simple_cmd("A", &[])],
                        },
                        rest: Vec::new(),
                    },
                    separator: Some(ListSeparator::Background),
                },
                ListItem {
                    command: AndOr {
                        first: Pipeline {
                            commands: vec![simple_cmd("B", &[])],
                        },
                        rest: Vec::new(),
                    },
                    separator: None,
                },
            ],
        };
        assert_eq!(ast_bg, expected_bg);
    }

    #[test]
    fn test_redirections() {
        // Input redirection: cat < in.txt
        let ast_in = parse_input("cat < in.txt").unwrap();
        let expected_in = CommandList {
            items: vec![ListItem {
                command: AndOr {
                    first: Pipeline {
                        commands: vec![SimpleCommand {
                            assignment: Vec::new(),
                            program: Some("cat".to_string()),
                            args: Vec::new(),
                            redirections: vec![Redirection::Input {
                                fd: None,
                                target: "in.txt".to_string(),
                            }],
                        }],
                    },
                    rest: Vec::new(),
                },
                separator: None,
            }],
        };
        assert_eq!(ast_in, expected_in);

        // Output redirection: echo hi > out.txt
        let ast_out = parse_input("echo hi > out.txt").unwrap();
        let expected_out = CommandList {
            items: vec![ListItem {
                command: AndOr {
                    first: Pipeline {
                        commands: vec![SimpleCommand {
                            assignment: Vec::new(),
                            program: Some("echo".to_string()),
                            args: vec!["hi".to_string()],
                            redirections: vec![Redirection::Output {
                                fd: None,
                                target: "out.txt".to_string(),
                            }],
                        }],
                    },
                    rest: Vec::new(),
                },
                separator: None,
            }],
        };
        assert_eq!(ast_out, expected_out);

        // Append redirection: echo hi >> out.txt
        let ast_append = parse_input("echo hi >> out.txt").unwrap();
        let expected_append = CommandList {
            items: vec![ListItem {
                command: AndOr {
                    first: Pipeline {
                        commands: vec![SimpleCommand {
                            assignment: Vec::new(),
                            program: Some("echo".to_string()),
                            args: vec!["hi".to_string()],
                            redirections: vec![Redirection::Append {
                                fd: None,
                                target: "out.txt".to_string(),
                            }],
                        }],
                    },
                    rest: Vec::new(),
                },
                separator: None,
            }],
        };
        assert_eq!(ast_append, expected_append);
    }

    #[test]
    fn test_combined_ast() {
        // A | B && C; D
        // Precedence check: (A | B) && C is item 1 (with ';'), D is item 2
        let ast = parse_input("A | B && C; D").unwrap();

        let expected = CommandList {
            items: vec![
                ListItem {
                    command: AndOr {
                        first: Pipeline {
                            commands: vec![simple_cmd("A", &[]), simple_cmd("B", &[])],
                        },
                        rest: vec![(
                            LogicalOperator::And,
                            Pipeline {
                                commands: vec![simple_cmd("C", &[])],
                            },
                        )],
                    },
                    separator: Some(ListSeparator::Semicolon),
                },
                ListItem {
                    command: AndOr {
                        first: Pipeline {
                            commands: vec![simple_cmd("D", &[])],
                        },
                        rest: Vec::new(),
                    },
                    separator: None,
                },
            ],
        };

        assert_eq!(ast, expected);
    }

    #[test]
    fn test_assignments_and_quotes() {
        let ast = parse_input(r#"FOO=bar echo "hello && world" BAZ=1"#).unwrap();

        let expected = CommandList {
            items: vec![ListItem {
                command: AndOr {
                    first: Pipeline {
                        commands: vec![SimpleCommand {
                            assignment: vec![Assignment {
                                name: "FOO".to_string(),
                                value: "bar".to_string(),
                            }],
                            program: Some("echo".to_string()),
                            args: vec![
                                "hello && world".to_string(),
                                "BAZ=1".to_string(),
                            ],
                            redirections: Vec::new(),
                        }],
                    },
                    rest: Vec::new(),
                },
                separator: None,
            }],
        };

        assert_eq!(ast, expected);
    }

    #[test]
    fn test_malformed_inputs() {
        let invalid_cases = [
            "ls |",       // Trailing pipe
            "ls &&",      // Trailing logical AND
            "&& pwd",     // Leading logical AND
            "echo >",     // Missing redirection filename
            "ls |||",     // Double/invalid pipe sequence
            "; ls",       // Leading semicolon
            "ls ;; pwd",  // Repeated semicolon
            "cat < | wc", // Operator where filename is expected
            "echo \"unclosed", // Lexer error: unclosed quote
        ];

        for input in invalid_cases {
            let result = parse_input(input);
            assert!(
                result.is_err(),
                "Expected input {:?} to fail parsing, but got: {:?}",
                input,
                result
            );
        }
    }
}