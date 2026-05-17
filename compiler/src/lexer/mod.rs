pub mod token;

pub use token::{Token, TokenType};
use crate::common::{Position, Span};
use crate::diagnostics::DiagnosticsCollector;

/// The lexical analyzer state machine.
pub struct Lexer {
    source: Vec<char>,
    index: usize,
    line: usize,
    column: usize,
    file: String,
    indent_stack: Vec<usize>,
    pending_tokens: Vec<Token>,
    has_yielded_eof: bool,
}

impl Lexer {
    /// Creates a new Lexer instance for a given source string.
    pub fn new(source: &str, file: &str) -> Self {
        Self {
            source: source.chars().collect(),
            index: 0,
            line: 1,
            column: 1,
            file: file.to_string(),
            indent_stack: vec![0],
            pending_tokens: Vec::new(),
            has_yielded_eof: false,
        }
    }

    /// Scans the entire source code into a stream of tokens, capturing diagnostics.
    pub fn tokenize(&mut self, collector: &mut DiagnosticsCollector) -> Vec<Token> {
        let mut tokens = Vec::new();

        // 1. Process initial file indentation (typically 0, but handles leading comments)
        self.process_initial_indentation(collector);

        loop {
            let next_token = self.next_token(collector);
            let is_eof = next_token.token_type == TokenType::Eof;
            tokens.push(next_token);
            if is_eof {
                break;
            }
        }

        tokens
    }

    /// Handles leading whitespace/comments at the start of a file.
    fn process_initial_indentation(&mut self, collector: &mut DiagnosticsCollector) {
        self.skip_empty_lines_and_comments(collector);
        let start_pos = self.current_position();
        let leading_spaces = self.consume_leading_whitespace(collector);
        
        if leading_spaces > 0 {
            // A file cannot start with indented blocks
            self.emit_error(
                collector,
                "OPM1004",
                Span::new(start_pos, self.current_position()),
                "Source file cannot begin with an indented block.".to_string(),
                "Remove leading spaces from the first statement of the file.".to_string(),
            );
        }
    }

    /// Produces the next token in the lexical stream, buffering virtual layout markers.
    pub fn next_token(&mut self, collector: &mut DiagnosticsCollector) -> Token {
        // Return any buffered virtual INDENT / OUTDENT / NEWLINE tokens
        if !self.pending_tokens.is_empty() {
            return self.pending_tokens.remove(0);
        }

        self.skip_whitespace_non_newline();

        if self.is_eof() {
            if !self.has_yielded_eof {
                // Yield all remaining outdents before EOF
                let end_pos = self.current_position();
                let end_span = Span::new(end_pos, end_pos);
                
                while self.indent_stack.len() > 1 {
                    self.indent_stack.pop();
                    self.pending_tokens.push(Token::new(TokenType::Outdent, end_span));
                }
                self.has_yielded_eof = true;
                
                if !self.pending_tokens.is_empty() {
                    return self.pending_tokens.remove(0);
                }
            }
            return Token::new(TokenType::Eof, Span::new(self.current_position(), self.current_position()));
        }

        let start_pos = self.current_position();
        let ch = self.peek().unwrap();

        // 1. Newline processing and visual block indentation calculations
        if ch == '\n' || ch == '\r' {
            self.consume_newline_and_indentation(collector);
            if !self.pending_tokens.is_empty() {
                return self.pending_tokens.remove(0);
            }
            // Skip comments or whitespace after indentation processing
            return self.next_token(collector);
        }

        // 2. Comments starting with '#'
        if ch == '#' {
            self.skip_comment();
            return self.next_token(collector);
        }

        // 3. Alphabetical / Identifiers / Keywords
        if ch.is_alphabetic() || ch == '_' {
            return self.read_identifier_or_keyword();
        }

        // 4. Numeric Literals
        if ch.is_ascii_digit() {
            return self.read_number_literal();
        }

        // 5. String Literals
        if ch == '"' {
            return self.read_string_literal(collector);
        }

        // 6. Character Literals
        if ch == '\'' {
            return self.read_character_literal(collector);
        }

        // 7. Semicolon detection (Banned in CorePM)
        if ch == ';' {
            let span = Span::character(self.current_position());
            self.advance();
            self.emit_error(
                collector,
                "OPM1001",
                span,
                "Semicolons are strictly prohibited in OriginPM.".to_string(),
                "Remove the trailing semicolon. Statements are bound by newlines.".to_string(),
            );
            return self.next_token(collector);
        }

        // 8. Operators and Symbols
        self.advance(); // consume ch
        let next_ch = self.peek();

        let token_type = match ch {
            ':' => TokenType::Colon,
            ',' => TokenType::Comma,
            '.' => TokenType::Dot,
            '+' => TokenType::Plus,
            '*' => TokenType::Star,
            '/' => TokenType::Slash,
            '%' => TokenType::Percent,
            '(' => TokenType::LParen,
            ')' => TokenType::RParen,
            '[' => TokenType::LBracket,
            ']' => TokenType::RBracket,
            '-' => {
                if next_ch == Some('>') {
                    self.advance();
                    TokenType::Arrow
                } else {
                    TokenType::Minus
                }
            }
            '=' => {
                if next_ch == Some('=') {
                    self.advance();
                    TokenType::Equal
                } else {
                    TokenType::Assign
                }
            }
            '!' => {
                if next_ch == Some('=') {
                    self.advance();
                    TokenType::NotEqual
                } else {
                    let span = Span::new(start_pos, self.current_position());
                    self.emit_error(
                        collector,
                        "OPM1001",
                        span,
                        "Logical negation must use the lowercase 'not' keyword, not '!'.".to_string(),
                        "Replace '!' with the 'not' keyword.".to_string(),
                    );
                    return self.next_token(collector);
                }
            }
            '<' => {
                if next_ch == Some('=') {
                    self.advance();
                    TokenType::LessEqual
                } else {
                    TokenType::Less
                }
            }
            '>' => {
                if next_ch == Some('=') {
                    self.advance();
                    TokenType::GreaterEqual
                } else {
                    TokenType::Greater
                }
            }
            _ => {
                let span = Span::new(start_pos, self.current_position());
                self.emit_error(
                    collector,
                    "OPM1001",
                    span,
                    format!("Unrecognized symbol token character '{}' in source.", ch),
                    "Remove or replace the character with a valid operator.".to_string(),
                );
                return self.next_token(collector);
            }
        };

        Token::new(token_type, Span::new(start_pos, self.current_position()))
    }

    /// Reads an alphanumeric identifier and resolves reserved keywords.
    fn read_identifier_or_keyword(&mut self) -> Token {
        let start_pos = self.current_position();
        let mut name = String::new();

        while let Some(ch) = self.peek() {
            if ch.is_alphanumeric() || ch == '_' {
                name.push(ch);
                self.advance();
            } else {
                break;
            }
        }

        let token_type = match name.as_str() {
            "let" => TokenType::Let,
            "mut" => TokenType::Mut,
            "pub" => TokenType::Pub,
            "function" => TokenType::Function,
            "type" => TokenType::Type,
            "module" => TokenType::Module,
            "import" => TokenType::Import,
            "if" => TokenType::If,
            "else" => TokenType::Else,
            "while" => TokenType::While,
            "break" => TokenType::Break,
            "continue" => TokenType::Continue,
            "return" => TokenType::Return,
            "match" => TokenType::Match,
            "spawn" => TokenType::Spawn,
            "async" => TokenType::Async,
            "await" => TokenType::Await,
            "and" => TokenType::And,
            "or" => TokenType::Or,
            "not" => TokenType::Not,
            "True" => TokenType::True,
            "False" => TokenType::False,
            _ => TokenType::Identifier(name),
        };

        Token::new(token_type, Span::new(start_pos, self.current_position()))
    }

    /// Reads numeric literals, separating FloatLiteral and IntLiteral structures.
    fn read_number_literal(&mut self) -> Token {
        let start_pos = self.current_position();
        let mut literal = String::new();
        let mut is_float = false;

        while let Some(ch) = self.peek() {
            if ch.is_ascii_digit() {
                literal.push(ch);
                self.advance();
            } else if ch == '.' {
                // Peek ahead to ensure it's not a range or method dot
                if let Some(next_ch) = self.peek_next() {
                    if next_ch.is_ascii_digit() {
                        literal.push(ch);
                        is_float = true;
                        self.advance();
                    } else {
                        break;
                    }
                } else {
                    break;
                }
            } else {
                break;
            }
        }

        let token_type = if is_float {
            TokenType::FloatLiteral(literal)
        } else {
            let val = literal.parse::<i64>().unwrap_or(0);
            TokenType::IntLiteral(val)
        };

        Token::new(token_type, Span::new(start_pos, self.current_position()))
    }

    /// Reads double-quoted string literals.
    fn read_string_literal(&mut self, collector: &mut DiagnosticsCollector) -> Token {
        let start_pos = self.current_position();
        self.advance(); // consume opening quote
        let mut value = String::new();

        loop {
            if self.is_eof() {
                self.emit_error(
                    collector,
                    "OPM1001",
                    Span::new(start_pos, self.current_position()),
                    "Unterminated string literal. String must end with a double quote.".to_string(),
                    "Add a closing double quote to terminate the string.".to_string(),
                );
                break;
            }

            let ch = self.peek().unwrap();
            self.advance();

            if ch == '"' {
                break;
            } else if ch == '\\' {
                // Escape characters handling
                if let Some(esc) = self.peek() {
                    self.advance();
                    match esc {
                        'n' => value.push('\n'),
                        't' => value.push('\t'),
                        'r' => value.push('\r'),
                        '\\' => value.push('\\'),
                        '"' => value.push('"'),
                        _ => {
                            value.push('\\');
                            value.push(esc);
                        }
                    }
                } else {
                    value.push('\\');
                }
            } else {
                value.push(ch);
            }
        }

        Token::new(TokenType::StringLiteral(value), Span::new(start_pos, self.current_position()))
    }

    /// Reads single-quoted character literals.
    fn read_character_literal(&mut self, collector: &mut DiagnosticsCollector) -> Token {
        let start_pos = self.current_position();
        self.advance(); // consume opening quote

        if self.is_eof() {
            self.emit_error(
                collector,
                "OPM1001",
                Span::new(start_pos, self.current_position()),
                "Unterminated character literal.".to_string(),
                "Add a closing single quote to terminate the character.".to_string(),
            );
            return Token::new(TokenType::CharLiteral('\0'), Span::new(start_pos, self.current_position()));
        }

        let ch = self.peek().unwrap();
        self.advance();

        if self.peek() == Some('\'') {
            self.advance(); // consume closing quote
        } else {
            self.emit_error(
                collector,
                "OPM1001",
                Span::new(start_pos, self.current_position()),
                "Character literal must contain exactly one character.".to_string(),
                "Enclose only a single character inside single quotes or use double quotes for strings.".to_string(),
            );
            // Skip to close quote if present to recover
            while !self.is_eof() && self.peek() != Some('\'') {
                self.advance();
            }
            if !self.is_eof() {
                self.advance();
            }
        }

        Token::new(TokenType::CharLiteral(ch), Span::new(start_pos, self.current_position()))
    }

    /// Processes newline characters, skipping empty lines and parsing block indentation.
    fn consume_newline_and_indentation(&mut self, collector: &mut DiagnosticsCollector) {
        // Consume newline
        let nl_ch = self.peek().unwrap();
        self.advance();
        if nl_ch == '\r' && self.peek() == Some('\n') {
            self.advance();
        }

        self.line += 1;
        self.column = 1;

        // Skip subsequent empty lines, whitespace-only lines, and comments
        self.skip_empty_lines_and_comments(collector);

        if self.is_eof() {
            // Handled at main tokenizer EOF check
            return;
        }

        // Count leading spaces on the next statement line
        let start_pos = self.current_position();
        let leading_spaces = self.consume_leading_whitespace(collector);

        let last_indent = *self.indent_stack.last().unwrap();
        let span = Span::new(start_pos, self.current_position());

        if leading_spaces > last_indent {
            // Strict visual scoping increment rule: exactly 4 spaces increase
            let diff = leading_spaces - last_indent;
            if diff != 4 {
                self.emit_error(
                    collector,
                    "OPM1004",
                    span,
                    format!("Invalid indentation level. Expected exactly 4 spaces increase (found {} spaces).", diff),
                    "Ensure blocks are nested with exactly 4 additional spaces.".to_string(),
                );
            }
            self.indent_stack.push(leading_spaces);
            self.pending_tokens.push(Token::new(TokenType::Indent, span));
        } else if leading_spaces < last_indent {
            // Pop outdents until a match is found
            let mut matched = false;
            while let Some(&level) = self.indent_stack.last() {
                if level == leading_spaces {
                    matched = true;
                    break;
                } else if level > leading_spaces {
                    self.indent_stack.pop();
                    self.pending_tokens.push(Token::new(TokenType::Outdent, span));
                } else {
                    break;
                }
            }

            if !matched {
                self.emit_error(
                    collector,
                    "OPM1004",
                    span,
                    format!("Indentation mismatch. No previous visual nesting level matches {} spaces.", leading_spaces),
                    "Align this line with its corresponding parent block level.".to_string(),
                );
            }
        } else {
            // S == last_indent: Yield statement separator NEWLINE
            self.pending_tokens.push(Token::new(TokenType::Newline, span));
        }
    }

    /// Skips spaces and tabs that are not newlines.
    fn skip_whitespace_non_newline(&mut self) {
        while let Some(ch) = self.peek() {
            if ch == ' ' || ch == '\t' {
                self.advance();
            } else {
                break;
            }
        }
    }

    /// Skips comments until a newline or EOF is encountered.
    fn skip_comment(&mut self) {
        while let Some(ch) = self.peek() {
            if ch == '\n' || ch == '\r' {
                break;
            }
            self.advance();
        }
    }

    /// Skips whitespace-only lines and lines consisting entirely of comments.
    fn skip_empty_lines_and_comments(&mut self, collector: &mut DiagnosticsCollector) {
        loop {
            let mut i = self.index;
            let mut col = self.column;
            let mut is_comment = false;
            let mut is_empty = true;

            // Scan the current line ahead
            while i < self.source.len() {
                let ch = self.source[i];
                if ch == '\n' || ch == '\r' {
                    break;
                } else if ch == '#' {
                    is_comment = true;
                    break;
                } else if ch != ' ' && ch != '\t' {
                    is_empty = false;
                }
                col += 1;
                i += 1;
            }

            if is_empty || is_comment {
                // Consume the empty/comment line
                self.index = i;
                self.column = col;

                if self.is_eof() {
                    break;
                }

                // Consume newline
                let nl = self.source[self.index];
                self.index += 1;
                self.column = 1;
                if nl == '\r' && self.peek() == Some('\n') {
                    self.index += 1;
                }
                self.line += 1;
            } else {
                // Found a valid statement line
                break;
            }
        }
    }

    /// Consumes leading whitespace of a line and returns the count of leading spaces.
    fn consume_leading_whitespace(&mut self, collector: &mut DiagnosticsCollector) -> usize {
        let mut count = 0;
        let start_pos = self.current_position();

        while let Some(ch) = self.peek() {
            if ch == ' ' {
                count += 1;
                self.advance();
            } else if ch == '\t' {
                let tab_span = Span::new(start_pos, self.current_position());
                self.advance();
                self.emit_error(
                    collector,
                    "OPM1003",
                    tab_span,
                    "Tab characters are strictly prohibited in visual block layout.".to_string(),
                    "Replace the tab character with 4 spaces to satisfy block alignment.".to_string(),
                );
            } else {
                break;
            }
        }

        count
    }

    // Core character stream utility functions
    fn advance(&mut self) {
        if self.index < self.source.len() {
            self.index += 1;
            self.column += 1;
        }
    }

    fn peek(&self) -> Option<char> {
        if self.index < self.source.len() {
            Some(self.source[self.index])
        } else {
            None
        }
    }

    fn peek_next(&self) -> Option<char> {
        if self.index + 1 < self.source.len() {
            Some(self.source[self.index + 1])
        } else {
            None
        }
    }

    fn is_eof(&self) -> bool {
        self.index >= self.source.len()
    }

    fn current_position(&self) -> Position {
        Position::new(self.index, self.line, self.column)
    }

    fn emit_error(&self, collector: &mut DiagnosticsCollector, code: &str, span: Span, message: String, remediation: String) {
        let length = if span.end.offset > span.start.offset {
            span.end.offset - span.start.offset
        } else {
            1
        };

        collector.emit(crate::diagnostics::Diagnostic {
            code: code.to_string(),
            severity: crate::diagnostics::DiagnosticSeverity::Error,
            location: crate::diagnostics::DiagnosticLocation {
                file: self.file.clone(),
                line: span.start.line,
                column: span.start.column,
                span_length: length,
            },
            message,
            remediation,
        });
    }
}
