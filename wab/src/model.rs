// model.rs
//
// The Abstract Syntax Tree. As presented by the original program and created
// by the parser.

// Operators
#[derive(Debug,PartialEq)]
pub enum Op { Add, Mul, Lt, Eq }

// Expressions (values)
#[derive(Debug,PartialEq)]
pub enum Expr {    // <- top level type
    // Variants
    Integer { n : i32 },
    Name { name : String },
    BinOp { op: Op, left: Box<Expr>, right: Box<Expr> },
    Grouping { value : Box<Expr> },
    Call { func : String, arguments : Vec<Expr> },
}

// Statements
#[derive(Debug,PartialEq)]
pub enum Stmt {
    Print { value : Expr },
    Variable { name : String, value : Expr },
    Assign { left : Expr, right : Expr },
    If { test : Expr, consequence : Statements, alternative : Statements },
    While { test : Expr, body : Vec<Stmt> },
    Func { name : String, parameters: Vec<String>, body : Statements },
    Return { value : Expr },
    VarDecl { name : String },
}

pub type Statements = Vec<Stmt>;

// Top-level program
#[derive(Debug)]
pub struct Program {
    pub statements : Statements
}

impl Program {
    pub fn new(statements : impl Into<Statements>) -> Program {
	Program { statements : statements.into() }
    }
}

// A helper function to create parameter lists from arrays of string literals.
pub fn parms<const N: usize>(parameters : [&str; N]) -> Vec<String> {
    let mut p = Vec::new();
    for name in parameters.iter() {
	p.push(name.to_string());
    }
    p
}
