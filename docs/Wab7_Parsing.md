# Wab 7 - Parsing

In this project, we'll write a parser for Wab that allows us to build data
models directly from source code as opposed to having to build them by
hand.  Once we're done, we'll have something that makes everything a LOT
easier for testing as we'll be able to read Wab source files and turn
them into the AST.

Parsing is often one of the more complex parts of writing a compiler and
parsing theory is usually major topic in compiler books.  However, the
fundamental idea behind how parsing works is actually fairly
straightforward.  In this project, we'll write the parser by hand.
Lucky for us, Wab is fairly simple.

## The Problem

In a nutshell, parsing is a problem of pattern matching on tokens.  The Wab
language has a variety of different features.  For example, a `print`
statement:

```
print 42;
```

Or an binary expression representing addition:

```
1 + 2
```

The goal of a parser is to recognize these patterns in the token
sequence and convert those patterns into the AST/model that you
already defined.  For example:

```
SPrint(EInteger(42))
EAdd(EInteger(1), EInteger(2))
```

## Syntax Specification

The first problem involves the specification of syntax.  How do you
precisely define the above patterns?  One approach is to use a grammar
written as a [BNF](https://en.wikipedia.org/wiki/Backus–Naur_form) or
[EBNF](https://en.wikipedia.org/wiki/Extended_Backus–Naur_form). In a
BNF, each language feature is described by a kind of "equation."
Here's the definition of a `print` statement:

```
print_statement := PRINT expression SEMI
```

In this definition, words in all-caps such as `PRINT` and `SEMI`
represent tokens.  The lowercase `expression` refers to a pattern that
must be parsed separately and which is defined by its own equation
(not shown here).

Every feature of Wab can be described in such manner. You will find
an example if you look at the end of the [Wab
Specification](Wab-Specification.md).

## How Parsing Works at a High Level

Parsing algorithms generally work by performing a left-to-right scan
of tokens.  This scanning process is managed by keeping a variable that
stores the current token position.  This can be managed by a struct such as
this:

```rust
struct Parser<'a> {
    tokens : &'a Vec<Token>,
	n : usize
}

impl<'a> Parser<'a> {
    pub fn new(tokens : &'a Vec<Token>) -> Parser<'a> {
	    Parser { tokens, n : 0 }
    }
}
```

A parser operates on a vector of tokens that has already been created.
The use of a lifetime here simply indicates that the tokens can't
move or go away as long as the `Parser` is alive.

In addition to keeping the current position, you also need a way to
advance the position. One way to do this is with an `expect()` method
that tries to match the current token against an expected type.

```
impl<'a> Parser<'a> {
    fn expect(&mut self, toktype : TokenType, msg : &str) -> Result<&Token, String> {
	    let tok = self.tokens[self.n];
		if tok.toktype == toktype {
		    self.n += 1;
			Ok(tok)
		} else {
		    Err(format!("Syntax error at {}. {}", tok.tokvalue, msg))
        }
     }
}
```

Using `expect()`, you can write a dedicated parsing method
for each type of node in the AST.   For example:

```
impl <'a> Parser<'a> {
    ...
    fn parse_print(&mut self) -> Result<Stmt, String> {
        self.expect(TokType::TPrint, "Expected 'print'.")?;
        let value = self.parse_expression()?;
        self.expect(TokType::TSemi, "Expected ';' after value.")?;
        Ok(SPrint(value)
		
    fn parse_return(&mut self) -> Result<Stmt, String> {
        self.expect(TokType::TReturn, "Expected 'return'.")?;
        let value = self.parse_expression()?;
        self.expect(TokType::TSemi, "Expected ';' after value.")?;
        Ok(SReturn(value))

    fn parse_expression(&mut self) -> Result<Expr, String> {
	    ...
    }
}	
```

Each method will work left-to-right either matching a token directly or
descending into a lower-level parsing rule such as the
`self.parse_expression()` method being used in the `parse_print()`
method above. The final result of each parsing function is a node from
the AST.

Note: A parser needs to account for the possibility of parsing errors.
That's why `Result<>` is being used here.  In general, every parsing
rule is going to utilize this.  Any descent into a low-level 
parsing rule should use `?` to propagate the error (if any).

## Step 1: Bootstrapping a Parser

One challenge is knowing how to get started without having to code
everything all at once.  We're going to take a few initial steps to help simplify
this process.

Start by hard-wiring a few "generic" parts of the parser by writing
three methods as shown here:

```
impl<'a> Parser<'a> {
    ...
    fn parse_statements(&mut self) -> Result<Vec<Stmt>, String> {
        Ok(Vec::new())
    }
    fn parse_expression(&mut self) -> Result<Expr, String> {
        let tok = self.expect(TokType::TInteger, "Expected integer.")?;
        Ok(EInteger(tok.tokvalue.parse().unwrap()))
    }
	fn parse_relop(&mut self) -> Result<Expr, String> {
        let left = self.parse_expression()?;
        self.expect(TokType::TEq, "Expected '=='.");
        let right = self.parse_expression()?;
        Ok(EEq(left, right))
    }
}	
```

The `parse_statements()` method returns an empty list. This
represents an empty code block like `{ }`.  The `parse_expression()`
method only recognizes a single integer value like `1`.  The
`parse_relop()` method only recognizes the `==` operator so when
combined with expressions, you can write things like `1 == 1`.

## Step 2 : Statement Parsing

With the above definitions in place, our next task is to write parsing
rules that recognize each Wab statement type.  Specifically, you
should be able to individually parse each of the following statements.

```
print 1;
var x = 1;
x = 1;
if 1 == 1 { } else { }
while 1 == 1 { }
func f(x) { }
return 1;
```

To do this, write a method dedicated to each statement.
Here is an example of the `while` statement:

```
impl<'a> Parser<'a> {
    ...
    fn parse_while(&mut self) -> Result<Stmt, String> {
        self.expect(TokType::TWhile, "Expected 'while'.")?;
        let test = self.parse_relop()?;
        self.expect(TokType::TLBrace, "Expected '{'.")?;
        let body = self.parse_statements()?;
        self.expect(TokType::TRBrace, "Expected '}'.")?;
        Ok(SWhile(test, body))
    }
}	
```

Now, write a short unit-test to verify that the method works.  This test will
assume the use of our hard-wired `parse_expression()`, `parse_statements()`, and
`parse_relop()` methods so the code will be syntactically correct, but look
rather primitive as far as programs go.

```
let mut p = Parser(tokenize("while 1 == 1 { }"));
assert_eq!(p.parse_while(), SWhile(EEq(Integer(1), EInteger(1)), vec![]));
```

**Suggestion** For parsing function definitions, start out by assuming that
functions take only a single argument.  For example:

```
impl<'a> Parser<'a> {
    ...
    fn parse_function(&mut self) -> Result<Stmt, String> {
        self.expect(TokenType::TFunc, "Expected 'func'.")?;
        let nametok = self.expect(TokenType::TName, "Expected name")?;
        let name = nametok.tokvalue.clone();
        self.expect(TokenType::TLParen, "Expected ')'.")?;
        let parmtok = self.expect(TokenType::TName, "Expected name")?;  // Temporary hack (later expand to multiple)
        let parms = vec![ parmtok.tokvalue.clone() ];
        self.expect(TokenType::TRParen, "Expected ')'.")?;
        self.expect(TokenType::TLBrace, "Expected '{'.")?;
        let body = self.parse_statements()?;
        self.expect(TokenType::TRBrace, "Expected '}'.")?;
        Ok(Function(name, parms, body))
    }
}	
```

When you're done, you should have seven methods for the seven different Wab
statements and seven unit tests.

## Step 3 : Generic Statements

Your next task is to write a generic statement parsing method `parse_statement()`
that parses any valid Wab statement.

```
impl<'a> Parser<'a> {
    ...
    fn parse_statement(&mut self) -> Result<Stmt, String> {
        ...
    }
}	
```

To do this, you need some way to distinguish between statements.  There are two
approaches you can take.  First, you can "peek" ahead at the input token to
decide what to do next:

```
impl <'a> Parser<'a> {
    ...
    // Look at the next token without consuming it
    fn peek(&self, toktype : TokenType) -> bool {
        self.tokens[self.n].toktype == toktype
    }

    fn parse_statement(&mut self) -> Result<Stmt, String> {
        if self.peek(TokenType::TPrint) {
            return self.parse_print();
		}
        if self.peek(TokenType::TIf) {
            return self.parse_if();
			
		}
		if self.peek(TokenType::TWhile) {
		    return self.parse_while();
        }
		...
		// More cases here
		...
		// If no match. An error.
		Err(format!("Expected a statement at {}", self.tokens[self.n].tokvalue))
	}
	...
}	
```

This approach is called "predictive parsing." The current token
predicts what is coming next.  Most parsers work in this way. One
limitation, however, is that looking at a single token might not be
enough to predict what is being parsed.  That is not the case for Wab
however.

The other way to solve the problem is to simply "try it" combined with
some error recovery and backtracking.

```
impl<'a> Parser<'a> {
    ...
    fn parse_statement(&mut self) -> Result<Stmt, String> {
        let start = self.n;
		let s = self.parse_print();
		if s.is_ok() {
		    return s;
        }
		self.n = start;   // Backtrack
		let s = self.parse_if();
		if s.is_ok() {
		    return s;
        }
		self.n = start;   // Backtrack
		let s = self.parse_while();
		if s.is_ok() {
		    return s;
        }
		self.n = start;   // Bracktrack
		...
        // More cases here ...
		Err(format!("Expected a statement at {}", self.tokens[self.n].tokvalue))
	}
}	
```

You need to pick one of these approaches and implement `parse_statement()`.
To test, change all of your prior unit tests to use `parse_statement()`.  For example:

```
let mut p = Parser(tokenize("while 1 == 1 { }"));
assert_eq!(p.parse_statement(), Ok(SWhile(EEq(EInteger(1), EInteger(1)), vec![])));

let mut p = Parser(tokenize("print 1;"));
assert_eq!(p.parse_statement(), Ok(SPrint(EInteger(1))));
```

Again, there are only seven statement types in Wab. The `parse_statement()`
method should recognize all of them.

## Step 4 : Multiple Statements

Your next step is to fix the `parse_statements()` method by having it
repeatedly called `parse_statement()`.  For example:

```
impl<'a> Parser<'a> {
    ...
    fn parse_statements(&mut self) -> Result<Vec<Stmt>, String> {
        let mut statements = Vec::new();
        while ... {      //  How do you get out???
            statements.push(self.parse_statement()?);
		}
        Ok(statements)
    }
}	
```

The challenge here is determining when to break out of the loop (the `...`).
Clearly you don't loop forever.    To solve this problem, think about places in
the Wab syntax where multiple statements can appear.   Is there any kind of
token or feature of the syntax that would clearly indicate the "end" of statements?

Also, handling "end of file" is an edge case that you will have to consider.
Otherwise, your parser might "fall off" the end of the source file with
an error when it runs out of tokens and there are no more statements.

To test this portion, you could make a more complex test case:

```
let mut p = Parser(tokenize("print 1; while 1==1 { print 2; }"));
assert_eq!(p.parse_statements(), Ok(vec![
    SPrint(EInteger(1)),
    SWhile(EEq(EInteger(1), EInteger(1)), vec![ SPrint(SInteger(2)) ])
    ]));
```

A similar technique can be used to parse multiple function parameter names.
Modify your `parse_function()` method so that multiple parameter names
can be properly handled.  For example:

```
let mut p = Parser(tokenize("func f(x, y, z) { return 1; }"));
assert_eq!(p.parse_statements(), Ok(vec![
    SFunction("f", vec!["x", "y", "z"], vec![ SReturn(EInteger(1)) ])
    ]));
```

## Step 5 : Values

Expressions in Wab are formed from terms.  A term can be a number like `1`,
a name like `xyz`, a parenthesized expression like `(1)`, or a
function call like `f(x,y,z)`.

Your task is to write a generic `parse_term()` method that recognizes any
of these possibilities and returns an appropriate AST node.

When you're done, change the `parse_expression()` method to call `parse_term()`.
For example:

```
impl<'a> Parser<'a> {
    ...
    fn parse_expression(&mut self) -> Result<Expr, String> {
        self.parse_term()
    }
    fn parse_term(&mut self) -> Result<Expr, String> {
        // Parse a number, name, (), or f(x, y, z)
        ...
    }
}	
```

Hint: the `parse_term()` method will need to use the same general technique
that `parse_statement()` used to decide what it is parsing (i.e., looking ahead
at the token or backtracking).

Note: Parsing function calls will require you to parsing multiple
arguments.   This will be somewhat similar to parsing multiple statements
or multiple function parameter names. 

For testing, you should be able to incorporate more complex cases into
your unit tests.

```
let mut p = Parser(tokenize("print 1; print xyz; print (2); print f(1,x,2);"));
assert_eq!(p.parse_statements(), vec![
    SPrint(EInteger(1)),
    SPrint(EName("xyz")),
    SPrint(EInteger(2)),
    SPrint(EApplication("f", [EInteger(1), EName("x"), EInteger(2)]))
    ]);
```

## Step 6 : Operators

Modify the `parse_expression()` method so that it recognizes `term + term` and `term * term`
in addition to a singular `term`.  Hint: After parsing the first term, the parser can
peek ahead to see if there is an operator.  If so, it can try to parse the second term.

Modify the `parse_relop()` method so that it recognizes both `term == term` and `term < term`.

Once you've done this, you should have most of the Wab syntax working.  You should be
able to write more complex tests:

```
let mut p = Parser(tokenize("print 1 + xyz;"));
assert_eq!(p.parse_statements(), vec![
    SPrint(EAdd(EInteger(1), EName("xyz")))
    ]);
```

A reminder: Wab only allows operations between two specific terms. You are NOT allowed to
write more complex expressions like `2 + 3 * 4`.  If you want to do that, you need to add
explicit parenthesis and write `2 + (3 * 4)`. 

## Step 7 : Top-level Program

As a final step, write a top-level `parse_tokens()` function that takes
a list of tokens, parses them into a complete program.  This should return
the AST in the same form that you've been using in the rest of the compiler.
It might look something like this:

```
fn parse_tokens(tokens : list[Token]) -> Result<Program, String> {
    let mut p = Parser(&tokens);
    Ok(Program { statements : p.parse_statements()? }))
}	
```

## Testing

The directory `tests/wab` has some sample programs that you can
compile to see if things are working.  The `program1.wb`,
`program2.wb`, `program3.wb`, and `program4.wb` files contain the
original programs that you started with on project 1.  One possible
thing to try is to modify your compile `main()` program so that
it can read input from a file, parse it, and run it through 
all of the other compiler passes written so far.

The programs `tests/fact.wb` and `tests/factre.wb` provide 
more complex tests that you can try.  See if you can parse these
files and process the resulting AST through all of your earlier
compiler passes.

## Hints

Parsing can potentially be a very complex problem depending on the
syntax of the language being passed.  Wab is intentionally designed to
be very straightforward to parse.  Every feature of the language can
be parsed using a basic left-to-right rule and token peek-ahead as shown.
If you find yourself coding crazy "hacks", you may want to step back
and rethink your approach.

If you have read about parsing before, you may have encountered a
lengthy discussion about math operator precedence and associativity
(for example, how to properly parse complex expressions like `2 + 3*x*y + 7`).
Wab does *not* have this issue because it only allows
operators to have two operands.  Thus, `2 + x` is legal, but `2 + x * y` is not.
For complicated expressions, you must include explicit parentheses and write
something like `2 + (x * y)`.  This restriction makes all precedence
and associativity handling explicit in the syntax.

[Next Project](Wab8_Expressions.md)
