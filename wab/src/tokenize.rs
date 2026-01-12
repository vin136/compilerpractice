// tokenize.rs
//
// Tokenize Wab code

#[derive(Debug, PartialEq)]
pub struct Token {
    pub toktype : TokType,
    pub tokvalue : String
}

impl Token {
    pub fn new(toktype : TokType, tokvalue : impl Into<String>) -> Token {
	Token { toktype, tokvalue : tokvalue.into() }
    }
}

#[derive(Debug, PartialEq)]
pub enum TokType {
    TInteger,
    TName,
    // Keywords
    TPrint, TVar, TIf, TElse, TWhile, TFunc, TReturn,

    // Symbols and operators
    TPlus, TTimes, TLt, TEq, TAssign, TSemi, TComma,
    TLParen, TRParen, TLBrace, TRBrace,
}

pub fn tokenize(text : &str) -> Vec<Token> {
    let mut tokens = Vec::new();
    let tokenizer = Tokenizer { text,
				chars : text.char_indices().peekable(),
				start : 0 };
    for tok in tokenizer {
	tokens.push(tok);
    }
    tokens
}

/* Discussion:  A tokenizer needs to perform a left->right scan of
the input text and chop it up into words.  This involves taking a
lot of string slices and turning those into Token objects.  To manage
this in some kind of reasonable way, it will be probably be easier if
you define a struct that manages progress.   Sadly, Rust makes it
a bit painful on us due to UTF-8 string encoding (iterating through
characters is a bit trickier than it seems).
 */

use std::iter::Peekable;
use std::str::CharIndices;

struct Tokenizer<'a> {
    text : &'a str,                      // The full source text being tokenized
    chars : Peekable<CharIndices<'a>>,   // Iterator producing characters
    start : usize,                       // Start of the current token being matched
}

impl<'a> Tokenizer<'a> {
    // Reset the starting position for the next token
    fn reset_start(&mut self) {
	if let Some(&(current, _)) = self.chars.peek() {
	    self.start = current;
	} else {
	    self.start = self.text.len();
	}
    }
    // This constructs a new token from the start to the next character on
    // the input.  Afterwards, the start position for the next token is reset.
    pub fn make_token(&mut self, toktype : TokType) -> Token {
	let mut end = self.text.len();
	if let Some(&(current, _)) = self.chars.peek() {
	    end = current;
	};
	let t = Token::new(toktype, &self.text[self.start .. end]);
	self.start = end;
	t
    }

    // Look ahead at the next character *without* consuming it
    pub fn peek(&mut self) -> char {
	if let Some(&(n, ch)) = self.chars.peek() {
	    ch
	} else {
	    // Edge case when we fall off the end.  Could return an
	    // Option<> or something, but the ergonomics is bad. I'll
	    // just return a null byte.
	    '\x00'
	}
    }
    // Advance by one character
    pub fn advance(&mut self) {
	let _ = self.chars.next();
    }
}

impl<'a> Iterator for Tokenizer<'a> {
    type Item = Token;
    // Return the next token (if any)
    fn next(&mut self) -> Option<Token> {
	// Look for whitespace, other ignored text
	loop {
	    let c = self.peek();
	    if c == '\x00' {
		return None;
	    }
	    if c == '/' {
		// Might be a comment.
		self.advance();
		if self.peek() == '/' {
		    while self.peek() != '\n' {
			self.advance();
		    }
		    continue;
		} else {
		    // Is the '/' operator
		    todo!();
		}
	    }
	    if !c.is_whitespace() {
		break;
	    }
	    self.advance();
	}

	self.reset_start();
	Some(match self.peek() {
	    '+' => { self.advance(); self.make_token(TokType::TPlus) }
	    '*' => { self.advance(); self.make_token(TokType::TTimes) }
	    '<' => { self.advance(); self.make_token(TokType::TLt) }
	    '=' => {
		// Could be a '=' or '=='
		self.advance();
		if self.peek() == '=' {
			self.advance();
		    self.make_token(TokType::TEq)
		} else {
		    self.make_token(TokType::TAssign)
		}
	    }
	    '(' => { self.advance(); self.make_token(TokType::TLParen) }
	    ')' => { self.advance(); self.make_token(TokType::TRParen) }
	    '{' => { self.advance(); self.make_token(TokType::TLBrace) }
	    '}' => { self.advance(); self.make_token(TokType::TRBrace) }
	    ';' => { self.advance(); self.make_token(TokType::TSemi) }
	    ',' => { self.advance(); self.make_token(TokType::TComma) }
	    
	    // Numbers
	    c if c.is_digit(10) => {
		// Consume characters until we run out of digits
		while self.peek().is_digit(10) {
		    self.advance();
		}
		self.make_token(TokType::TInteger)
	    }
	    // Names
	    c if c.is_alphabetic() || c == '_' => {
		// Consume characters as long as alphanumeric or _
		while self.peek().is_alphanumeric() || self.peek() == '_' {
			self.advance();
		}
		let t = self.make_token(TokType::TName);
		Token::new(
		    match t.tokvalue.as_str() {
			"print" => TokType::TPrint,
			"if" => TokType::TIf,
			"else" => TokType::TElse,
			"var" => TokType::TVar,
			"while" => TokType::TWhile,
			"func" => TokType::TFunc,
			"return" => TokType::TReturn,			
			_ => TokType::TName
		    },
		    t.tokvalue)
	    }
	    _ => panic!("Bad character {:?} on input", self.peek())
	})
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn test_example() {
	assert_eq!(tokenize("print 23 + abc;"),
		   vec![
		       Token::new(TokType::TPrint, "print"),
		       Token::new(TokType::TInteger, "23"),
		       Token::new(TokType::TPlus, "+"),
		       Token::new(TokType::TName, "abc"),
		       Token::new(TokType::TSemi, ";")
		   ]);
    }
    #[test]
    fn test_symbols() {
	assert_eq!(tokenize("+*<=(){},;=="),
		   vec![
		       Token::new(TokType::TPlus, "+"),
		       Token::new(TokType::TTimes, "*"),
		       Token::new(TokType::TLt, "<"),
		       Token::new(TokType::TAssign, "="),
		       Token::new(TokType::TLParen, "("),
		       Token::new(TokType::TRParen, ")"),
		       Token::new(TokType::TLBrace, "{"),
		       Token::new(TokType::TRBrace, "}"),
		       Token::new(TokType::TComma, ","),
		       Token::new(TokType::TSemi, ";"),
		       Token::new(TokType::TEq, "=="),
		   ]);
    }
    #[test]
    fn test_keywords() {
	assert_eq!(tokenize("print if else var while func return"),
		   vec![
		       Token::new(TokType::TPrint, "print"),
		       Token::new(TokType::TIf, "if"),
		       Token::new(TokType::TElse, "else"),
		       Token::new(TokType::TVar, "var"),
		       Token::new(TokType::TWhile, "while"),
		       Token::new(TokType::TFunc, "func"),
		       Token::new(TokType::TReturn, "return")]);
    }
    #[test]
    fn test_comment() {
	assert_eq!(tokenize("abc\n// this is a comment\n123\n"),
		   vec![
		       Token::new(TokType::TName, "abc"),
		       Token::new(TokType::TInteger, "123")]);
    }
}
