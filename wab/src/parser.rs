// parser.rs

use crate::model::*;
use crate::tokenize::{Token, TokType};

pub fn parse_tokens(tokens : Vec<Token>) -> Result<Program, String> {
    let mut parser = Parser::new(tokens);
    parser.parse_program()
}

struct Parser {
    tokens : Vec<Token>,
    n : usize
}

impl Parser {
    pub fn new(tokens : Vec<Token>) -> Parser {
	Parser { tokens, n: 0 }
    }
    fn expect(&mut self, toktype: TokType, msg: &str) -> Result<&Token, String> {
	// Require the next token to exactly match an expected type. Otherwise,
	// an error.	
	if self.n >= self.tokens.len() {
	    Err(format!("{msg} at end of input"))
	} else {
	    if self.tokens[self.n].toktype == toktype {
		let tok = &self.tokens[self.n];
		self.n += 1;
		Ok(tok)
	    } else {
		Err(format!("{} at {:?}", msg, self.tokens[self.n].tokvalue))
	    }
	}
    }

    fn peek(&mut self, toktype: TokType) -> bool {
	// Peek ahead at the next token and see if matches an expected type.
	self.n < self.tokens.len() && self.tokens[self.n].toktype == toktype
    }
    
    fn at_end(&self) -> bool {
	self.n >= self.tokens.len()
    }
    
    // Must be able to parse an entire program
    fn parse_program(&mut self) -> Result<Program, String> {
	let statements = self.parse_statements()?;
	Ok(Program::new(statements))
    }
    // Must be a way to parse a sequence of statements
    fn parse_statements(&mut self) -> Result<Statements, String> {
	// Temporary shim
	let mut statements = Statements::new();
	while !self.at_end() && !self.peek(TokType::TRBrace) {
	    statements.push(self.parse_single_statement()?);
	}
	Ok(statements)
    }
    // Must be a way to parse a single arbitrary statement (of any kind)
    fn parse_single_statement(&mut self) -> Result<Stmt, String> {
	// One approach to parsing a choice of statements is to look at the
	// upcoming token and make a decision of what to do.
	if self.peek(TokType::TPrint) {
	    return self.parse_print();
	}
	if self.peek(TokType::TVar) {
	    return self.parse_var();
	}
	if self.peek(TokType::TReturn) {
	    return self.parse_return();
	}
	if self.peek(TokType::TIf) {
	    return self.parse_if();
	}
	if self.peek(TokType::TWhile) {
	    return self.parse_while();
	}
	if self.peek(TokType::TFunc) {
	    return self.parse_func();
	}
	if self.peek(TokType::TName) {
	    return self.parse_assign();
	}
	Err("Syntax error. Expected statement".into())
    }
    // Every Wab statement gets its own method
    fn parse_print(&mut self) -> Result<Stmt, String> {
	// print value;
	self.expect(TokType::TPrint, "Expected 'print'")?;
	let value = self.parse_expression()?;
	self.expect(TokType::TSemi, "Expected ';' after printed value.")?;
	Ok(SPrint!(value))
    }
    fn parse_var(&mut self) -> Result<Stmt, String> {
	// var name = value;
	self.expect(TokType::TVar, "Expected 'var'")?;
	let name = self.expect(TokType::TName, "Expected 'name'")?.tokvalue.clone();
	self.expect(TokType::TAssign, "Expected '=' after name")?;
	let value = self.parse_expression()?;
	self.expect(TokType::TSemi, "Expected ';' after value")?;
	Ok(SVariable!(name, value))
    }
    fn parse_if(&mut self) -> Result<Stmt, String> {
	// if relation { consequence } else { alternative }
	self.expect(TokType::TIf, "Expected 'if'")?;
	let test = self.parse_relation()?;
	self.expect(TokType::TLBrace, "Expected '{'")?;
	let consequence = self.parse_statements()?;
	self.expect(TokType::TRBrace, "Expected '}'")?;
	self.expect(TokType::TElse, "Expected 'else'")?;
	self.expect(TokType::TLBrace, "Expected '{'")?;
	let alternative = self.parse_statements()?;
	self.expect(TokType::TRBrace, "Expected '}'")?;
	Ok(SIf!(test, consequence, alternative))
    }
    fn parse_while(&mut self) -> Result<Stmt, String> {
	// while relation { body }
	self.expect(TokType::TWhile, "Expected 'while'")?;
	let test = self.parse_relation()?;
	self.expect(TokType::TLBrace, "Expected '{'")?;
	let body = self.parse_statements()?;
	self.expect(TokType::TRBrace, "Expected '}'")?;
	Ok(SWhile!(test, body))
    }
    fn parse_func(&mut self) -> Result<Stmt, String> {
	// func name(parameters) { body }
	self.expect(TokType::TFunc, "Expected 'func'")?;
	let name = self.expect(TokType::TName, "Expected name")?.tokvalue.clone();
	self.expect(TokType::TLParen, "Expected '('")?;
	let parameters = self.parse_parameters()?;
	self.expect(TokType::TRParen, "Expected ')'")?;
	self.expect(TokType::TLBrace, "Expected '{'")?;
	let body = self.parse_statements()?;
	self.expect(TokType::TRBrace, "Expected '}'")?;
	Ok(SFunc!(name, parameters, body))
    }

    fn parse_parameters(&mut self) -> Result<Vec<String>, String> {
	// List of parameter names
	let mut parameters = Vec::new();
	// Temporary shim
	while !self.peek(TokType::TRParen) {
	    let name = self.expect(TokType::TName, "Expected name")?.tokvalue.clone();
	    parameters.push(name);
	    if !self.peek(TokType::TRParen) {
		self.expect(TokType::TComma, "Expected ','")?;
	    }
	}
	Ok(parameters)
    }
    
    fn parse_return(&mut self) -> Result<Stmt, String> {
	// return value; 
	self.expect(TokType::TReturn, "Expected 'return'")?;
	let value = self.parse_expression()?;
	self.expect(TokType::TSemi, "Expected ';' after returned value.")?;
	Ok(SReturn!(value))
    }
    fn parse_assign(&mut self) -> Result<Stmt, String> {
	// name = value;
	let name = self.expect(TokType::TName, "Expected name")?.tokvalue.clone();
	self.expect(TokType::TAssign, "Expected '='")?;
	let value = self.parse_expression()?;
	self.expect(TokType::TSemi, "Expected ';' after assigned value.")?;
	Ok(SAssign!(EName!(name), value))
    }

    fn parse_expression(&mut self) -> Result<Expr, String> {
	let left = self.parse_factor()?;
	if self.peek(TokType::TPlus) {
	    self.expect(TokType::TPlus, "")?;
	    return Ok(EAdd!(left, self.parse_factor()?));
	}
	if self.peek(TokType::TTimes) {
	    self.expect(TokType::TTimes, "")?;
	    return Ok(EMul!(left, self.parse_factor()?));
	}
	Ok(left)
    }
	
    fn parse_relation(&mut self) -> Result<Expr, String> {
	// Temporary stub
	let left = self.parse_expression()?;
	if self.peek(TokType::TEq) {
	    self.expect(TokType::TEq, "Expected '=='")?;
	    let right = self.parse_expression()?;
	    return Ok(EEq!(left, right));
	}
	if self.peek(TokType::TLt) {
	    self.expect(TokType::TLt, "Expected '<'")?;
	    let right = self.parse_expression()?;
	    return Ok(ELt!(left, right));
	}
	Err("Expected a relation".into())
    }

    fn parse_factor(&mut self) -> Result<Expr, String> {
	if self.peek(TokType::TInteger) {
	    let tok = self.expect(TokType::TInteger, "")?;
	    return Ok(EInteger!(tok.tokvalue.parse().unwrap()));
	}
	if self.peek(TokType::TName) {
	    let name = self.expect(TokType::TName, "")?.tokvalue.clone();
	    if self.peek(TokType::TLParen) {
		// Function call
		self.expect(TokType::TLParen, "")?;
		let args = self.parse_arguments()?;
		self.expect(TokType::TRParen, "Expected ')'")?;
		return Ok(ECall!(name, args))
	    } else {
		return Ok(EName!(name));
	    }
	}
	if self.peek(TokType::TLParen) {
	    self.expect(TokType::TLParen, "")?;
	    let value = self.parse_expression()?;
	    self.expect(TokType::TRParen, "Expected ')'")?;
	    return Ok(EGrouping!(value));
	}
	Err("Expected a factor".into())
    }
    fn parse_arguments(&mut self) -> Result<Vec<Expr>, String> {
	let mut args = Vec::new();
	while !self.peek(TokType::TRParen) {
	    args.push(self.parse_expression()?);
	    if !self.peek(TokType::TRParen) {
		self.expect(TokType::TComma, "Expected ','")?;
	    }
	}
	Ok(args)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn make_parser(text : &str) -> Parser {
	let tokens = crate::tokenize::tokenize(text);
	Parser::new(tokens)
    }

    #[test]
    fn test_print() {
	let mut p = make_parser("print 1;");
	assert_eq!(p.parse_single_statement().unwrap(), SPrint!(EInteger!(1)));
    }
    #[test]
    fn test_return() {
	let mut p = make_parser("return 1;");
	assert_eq!(p.parse_single_statement().unwrap(), SReturn!(EInteger!(1)));
    }
    #[test]
    fn test_var() {
	let mut p = make_parser("var x = 1;");
	assert_eq!(p.parse_single_statement().unwrap(), SVariable!("x", EInteger!(1)));
    }
    #[test]
    fn test_while() {
	let mut p = make_parser("while 1==1 { }");
	assert_eq!(p.parse_single_statement().unwrap(), SWhile!(EEq!(EInteger!(1), EInteger!(1)), []));
    }
    #[test]
    fn test_if() {
	let mut p = make_parser("if 1==1 { } else { }");
	assert_eq!(p.parse_single_statement().unwrap(), SIf!(EEq!(EInteger!(1), EInteger!(1)), [], []));
    }
    #[test]
    fn test_func() {
	let mut p = make_parser("func f(x) { }");
	assert_eq!(p.parse_single_statement().unwrap(), SFunc!("f", parms(["x"]), []));
    }
    #[test]
    fn test_assign() {
	let mut p = make_parser("x = 123;");
	assert_eq!(p.parse_single_statement().unwrap(), SAssign!(EName!("x"), EInteger!(123)));
    }

    #[test]
    fn test_statements() {
	let mut p = make_parser("print 1; return 1; if 1==1 { } else { } while 1==1 { } func f(x) { } x = 123;");
	assert_eq!(p.parse_statements().unwrap(),
		   vec![
		       SPrint!(EInteger!(1)),
		       SReturn!(EInteger!(1)),
		       SIf!(EEq!(EInteger!(1), EInteger!(1)), [], []),
		       SWhile!(EEq!(EInteger!(1), EInteger!(1)), []),
		       SFunc!("f", parms(["x"]), []),
		       SAssign!(EName!("x"), EInteger!(123))]);
    }
    #[test]
    fn test_factors() {
	let mut p = make_parser("print 1; print x; print (1); print f(1);");
	assert_eq!(p.parse_statements().unwrap(),
		   vec![
		       SPrint!(EInteger!(1)),
		       SPrint!(EName!("x")),
		       SPrint!(EGrouping!(EInteger!(1))),
		       SPrint!(ECall!("f", [EInteger!(1)])),
		   ]);
    }
    #[test]
    fn test_ops() {
	let mut p = make_parser("print 1+2; print 1*2;");
	assert_eq!(p.parse_statements().unwrap(),
		   vec![
		       SPrint!(EAdd!(EInteger!(1),EInteger!(2))),
		       SPrint!(EMul!(EInteger!(1),EInteger!(2))),		       
		   ]);
    }
	
}

    
