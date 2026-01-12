// codegen.rs
//
// Walk through the AST and create stack-machine code

use crate::imodel::*;
use Instruction::*;

use crate::rmodel::Op;
type IProgram = crate::rmodel::Program;
type IStatements = crate::rmodel::Statements;
type IStmt = crate::rmodel::Stmt;
type IExpr = crate::rmodel::Expr;

pub fn generate_code(program : IProgram) -> Program {
    Program::new(traverse_statements(program.statements))
}

fn traverse_statements(statements : IStatements) -> Statements {
    statements.into_iter().map(statement_instructions).collect()
}

fn statement_instructions(s : IStmt) -> Stmt {
    match s {
	IStmt::Print { value } => {
	    let mut code = expression_instructions(value);
	    code.push(PRINT);
	    SBasicBlock!("", code)
	}
	IStmt::Return { value } => {
	    let mut code = expression_instructions(value);
	    code.push(RETURN);
	    SBasicBlock!("",code)
	}
	IStmt::Assign { left, right } => {
	    let mut code = expression_instructions(right);
	    code.push(match left {
		IExpr::LocalName { name } => STORE_LOCAL(name),
		IExpr::GlobalName { name } => STORE_GLOBAL(name),
		_ => unreachable!()
	    });
	    SBasicBlock!("",code)
	}
	IStmt::GlobalVar { name } => {
	    SGlobalVar!(name)
	}
	IStmt::LocalVar { name } => {
	    SBasicBlock!("",[LOCAL(name)])
	}
	IStmt::If { test, consequence, alternative } => {
	    SIf!(expression_instructions(test),
		traverse_statements(consequence),
		traverse_statements(alternative))
	}
	IStmt::While { test, body } => {
	    SWhile!(expression_instructions(test),
		   traverse_statements(body))
	}
	IStmt::Func { name, parameters, body } => {
	    SFunc!(name,
		  parameters,
		  traverse_statements(body))
	}
    }
}

fn expression_instructions(e : IExpr) -> Vec<Instruction> {
    match e {
	IExpr::Integer { n } => vec![ PUSH(n) ],
	IExpr::LocalName { name } => vec![ LOAD_LOCAL(name) ],
	IExpr::GlobalName { name } => vec![ LOAD_GLOBAL(name) ],
	IExpr::BinOp { op, left, right } => {
	    // Generate the code for the left and right sides
	    let mut leftcode = expression_instructions(*left);
	    let mut rightcode = expression_instructions(*right);
	    let opcode = match op {
		Op::Add => ADD,
		Op::Mul => MUL,
		Op::Lt => LT,
		Op::Eq => EQ,
	    };
	    // Now, combine all of the code together along with an op.
	    // Note: The append() method of vectors *MOVES* items from one vector
	    // to another.  This is why `mut` is used below.  Also, `rightcode` will
	    // be empty afterwards!
	    leftcode.append(&mut rightcode);
	    leftcode.push(opcode);
	    leftcode
	}
	IExpr::Call { func, arguments } => {
	    // Must evaluate all of the function arguments, one by one
	    let mut code = Vec::new();
	    let argcount = arguments.len();
	    for arg in arguments.into_iter() {
		code.append(&mut expression_instructions(arg));
	    }
	    code.push(CALL(func, argcount));
	    code
	}
    }
}

