# Wab 6 - Tokenizing

This project starts the process of building a parser that can take
Wab source text and turn it into the data model you created in
Project 1.   

## Overview

When a program is presented to a compiler, it is usually given in the
form of a text file.  A text file consists of raw characters.  The
contents would be read into a text string:

```
source = "print 123 + xy;"
```

Text strings look like arrays or vectors of individual characters.
However, this representation is inconvenient--it would be much easier to work
with more complete words.  For example:

```
source = ["print", "123", "+", "xy", ";"]
```

An even better representation includes additional information to
indicate the type of text that got matched.  For example:

```
source = [(TPrint, "print"), (TInteger, "123"), (TPlus, "+"),
          (TName, "xy"), (TSemi, ";" ) ]
```

Recognizing patterns and breaking up the input text in this way is the
role of a tokenizer.  It is usually the first step of compilation.

## Your Task

Your task is to write the tokenizer for Wab.  Create a file `tokenizer.rs`
In this file, define a struct that represents a `Token`.
A token minimally has both a type and a value. It might look something
like this:

```rust
#[derive(Debug,PartialEq)]
pub enum TokType {
	TPlus,
	TMinus,
	...,
	TPrint,
}		

#[derive(Debug,PartialEq)]
pub struct Token {
    pub toktype : TokType
    pub tokvalue : String
}

impl Token {
   pub fn new(toktype: TokType, tokvalue: &str) -> Token {
       Token { toktype, tokvalue: tokvalue.into() }
   }
}
```

Next, you need to write a `tokenize()` function that turns text strings into a
sequence of tokens.

```
pub fn tokenize(text : &str) -> Vec<Token> {
    todo!()
}
```

Here is an example of a test that illustrates the intended behavior:

```
assert_eq!(tokenize("print 123 + xy;"),
	       vec![
			   Token::new(TokType::TPrint, "print"),
			   Token::new(TokType::TInteger, "123"),
			   Token::new(TokType::TPlus, "+"),
			   Token::new(TokType::TName, "xy"),
		       Token::new(TokType::TSemi, ";"),
				   ]);
```

## The Wab Specification

The following specification lists all of the token types that are used by
Wab:

```
Reserved Keywords:
    VAR     : 'var'  
    PRINT   : 'print'
    IF      : 'if'
    ELSE    : 'else'
    WHILE   : 'while'
    FUNC    : 'func'
    RETURN  : 'return'

Identifiers/Names:
    NAME    : Text starting with a letter followed by any number
              number of letters or digits.
              Examples:  'abc' 'ABC' 'abc123'

Literals:
    INTEGER :  123

Symbols and Operators:
    PLUS     : '+'
    TIMES    : '*'
    LT       : '<'
    EQ       : '=='
    ASSIGN   : '='
    SEMI     : ';'
    LPAREN   : '('
    RPAREN   : ')'
    LBRACE   : '{'
    RBRACE   : '}'
    COMMA    : ','

Comments:  To be ignored
    //             Skips the rest of the line
```

Note: It's not Rust style to name `enum` variants in ALL-CAPS.  So, we're going to
use a naming convention of `TPlus`, `TTimes`, and so forth.

## Implementation Approach

A tokenizer works by scanning the text left-to-right, matching textual
patterns as it goes.  

One technicality in Rust concerns the representation of strings.  Internally,
strings are stored as UTF-8 encoded Unicode.  UTF-8 characters have varying
sizes which makes character indexing somewhat messy.  To properly deal with
this, you will probably want to use the `char_indices()` method 
for low-level character iteration.  For example:

```
let s = "Hello World";
for (n, ch) in s.char_indices() {
    println!("{n} {ch}");
}
```

However, sometimes you may want to additionally peek ahead at the next
character in order to make a decision.  Using a peekable iterator can
help with this.  Here is some code that scans characters until
whitespace is encountered.

```
let s = "Hello World";
let mut chars = s.char_indices.peekable();
let start = 0;
let mut end = 0;
while let Some((n, ch)) = chars.peek() {
    end = *n;
	if ch.is_whitespace() {
		break;
    }			
	chars.next();
}
let word = &s[start..end];
println!("{word}");     // -> Hello
```

That's a bit messy to be sure.  I'm going to suggest that you try to
encapsulate this low-level text scanning into some kind of `Tokenizer`
structure that holds internal state, tracks progress, and makes it
easier to construct tokens.  Here is a rough sketch of one approach:

```
use std::str::CharIndices;
use std::iter::Peekable;

struct Tokenizer<'a> {
    text : &'a str,
	chars : Peekable<CharIndices<'a>>,
	start : usize,
	current : usize, 
}		

impl <'a> Tokenizer<'a> {
   pub fn make_token(&mut self, toktype: TokType) -> Token {
       let t = Token::new(toktype, &self.text[self.start..self.current]);
	   self.start = self.current;
	   t
   }
   // Look at the next character without consuming it
   pub fn peek(&mut self) -> char {
	   if let Some((n, ch)) = self.chars.peek() {
	       self.current = *n;
	       *ch
	   } else {
	       '\x00'
       }		   
   }
   // Advance by one character
   pub fn advance(&mut self) {
	   if let Some((n,_)) = self.chars.next() {
	      self.current = n;
	   }
   }
}   
```

Aside: You might be intimidated by the use of lifetimes (e.g., `'a`)
in the above code.  Don't read too much into it.  The lifetime
specifier `'a` is telling the Rust compiler that the input
text and its associated iterator live at least as long as the
`Tokenizer` instance lives.  It makes complete sense that this would
be the case.  Rust will be happy with this code.

Using this code, here's how you might scan for a word:

```
let s = "Hello World";
let mut tokenizer = Tokenizer::new(s);
while !tokenizer.peek().is_whitespace() {
    tokenizer.advance();
}
let word = tokenizer.make_token(TokType::TName);
```

Obviously, you'll need to piece it all together and you might decide
to modify the code in various ways to clean it up.  The most important
thing is the final result--the tokenizer must produce a vector of
tokens.

## Tips

Most of the literal symbols and operators can be matched by 
pattern matching on single characters.

More complex tokens such as names and numbers may require more complex
matching involving loops.  For example, to match a number, you would
first check that the current character is a digit. You would then read
all digits that immediately follow until a non-digit character is
encountered.  See the above code sample for an example.

Special keywords such as `if`, `else`, `print`, and `while` can be
matched as a special case of names. For example, you would match a
generic name first and then check to see if matches a keyword.  Like
most other programming languages, special keywords in Wab can not
be used for other purposes.  For example, you can't name a variable
`if`.

A tokenizer must account for all possible text that might appear in
the input.  This includes whitespace and comments.  However, be aware
that the parser isn't interested in whitespace.  Therefore, you'll
probably have your tokenizer ignore these elements.  It is true that
certain kinds of programming tools such as code formatters might want
to know about such things.  However, that's something that can be
added later if you need it.

Don't confuse tokenizing with parsing.  A tokenizer is NOT concerned
with any part of program correctness or correct syntax.  It is merely
taking the input text and breaking it into tokens for later analysis.

## Testing

To test your tokenizer, you should be able to write some basic unit
tests.  For example:

```
#[cfg(test)]
mod tests {
    use super::*;
	fn test_symbols() {
		assert_eq!(token("+ * < =="), vec![
			Token::new(TokType::TPlus, "+"),
			Token::new(TokType::TTimes, "*"),
			Token::new(TokType::TLt, "<"),
			Token::new(TokType::TEq, "==")
			]);
    }
}
```

The main focus of your testing should be verifying that every possible
token that can appear in a Wab program is properly matched and
nothing more. 

[Next Project](Wab7_Parsing.md)
