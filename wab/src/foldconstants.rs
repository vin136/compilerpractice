// foldconstants.rs
//
// Scan the AST and look for places where expressions involving
// literal values can be replaced by a single literal value.
// For example:   2 + 3 ==> 5
//

use crate::model::*;

// There is a subtle issue concerning ownership/borrowing with AST transformations.
// Does a transformation of the AST consume/destroy the input AST or not?  As
// written here, the fold_constants() function will be given ownership of the
// `program` input parameter.   When it returns, a new program will be created,
// but the input program will now be gone.   Is that what we want?  Does it make
// sense to do that (from the problem perspective)?   
pub fn fold_constants(program : Program) -> Program {
    Program::new(fold_statements(program.statements))
}

// We actually have to scan through all of the statements looking for
// expressions contained inside.
pub fn fold_statements(statements : Statements) -> Statements {
    statements.into_iter().map(fold_statement).collect()
}

pub fn fold_statement(s : Stmt) -> Stmt {
    match s {
	Stmt::Print { value } => SPrint!(fold_expression(value)),
	Stmt::Variable { name, value } => SVariable!(name, fold_expression(value)),
	Stmt::Assign { left, right } => SAssign!(fold_expression(left), fold_expression(right)),
	Stmt::If { test, consequence, alternative } => SIf!(fold_expression(test),
							   fold_statements(consequence),
							   fold_statements(alternative)),
	Stmt::While { test, body } => SWhile!(fold_expression(test),
					     fold_statements(body)),
	Stmt::Func { name, parameters, body } => SFunc!(name,
						       parameters,
						       fold_statements(body)),
	Stmt::Return { value } => SReturn!(fold_expression(value)),
	_ => panic!()
    }
}

// Replace expressions with a simplified expression (if possible)
fn fold_expression(e : Expr) -> Expr {
    match e {
	Expr::Integer { n } => EInteger!(n),
	Expr::Name { name } => EName!(name),
	Expr::BinOp { op, left, right } => {
	    let le = fold_expression(*left);   // * needed because of Box<>
	    let re = fold_expression(*right);
	    match (le, op, re) {
		(Expr::Integer { n : x}, Op::Add, Expr::Integer { n : y }) => EInteger!(x + y),
		(Expr::Integer { n : x}, Op::Mul, Expr::Integer { n : y }) => EInteger!(x * y),

		// Default. Do nothing.
		(le, op, re) => EBinOp!(op, le, re),
	    }
	}
	Expr::Grouping { value } => EGrouping!(fold_expression(*value)),
	Expr::Call { func, arguments } => {
	    ECall!(func,
		  arguments.into_iter().map(fold_expression).collect::<Vec<Expr>>())
	}
    }
}
