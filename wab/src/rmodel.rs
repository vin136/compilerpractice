// rmodel.rs
//
// AST as represented after the scope resolution phase.

pub type Op = crate::model::Op;

// Expressions (values)
#[derive(Debug,PartialEq)]
pub enum Expr {
    Integer { n : i32 },
    LocalName { name : String },
    GlobalName { name : String },    
    BinOp { op: Op, left: Box<Expr>, right: Box<Expr> },
    Call { func : String, arguments : Vec<Expr> },
}

// Statements
#[derive(Debug,PartialEq)]
pub enum Stmt {
    Print { value : Expr },
    Assign { left : Expr, right : Expr },
    If { test : Expr, consequence : Statements, alternative : Statements },
    While { test : Expr, body : Vec<Stmt> },
    Func { name : String, parameters: Vec<String>, body : Statements },
    Return { value : Expr },
    GlobalVar { name : String },
    LocalVar { name : String },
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




