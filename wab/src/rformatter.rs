// rformatter.rs
//
// Code formatter for resolved AST

use crate::rmodel::*;
use crate::formatter::format_op;

pub fn format_program(program : &Program) -> String {
    format_statements(&program.statements, false)
}

// Format multiple statements
pub fn format_statements(statements : &Vec<Stmt>, indent: bool) -> String {
    let mut code = String::new();
    for s in statements.iter() {
	code.push_str(&format_statement(s));
    }
    if indent {
	let mut indented = String::new();
	for line in code.lines() {
	    indented.push_str(&format!("    {line}\n"));
	}
	indented
    } else {
	code
    }
}

// Format a single statement
pub fn format_statement(s : &Stmt) -> String {
    match s {
	Stmt::Print { value } => format!("print {};\n",
					 format_expression(value)),
	Stmt::Assign { left, right } => format!("{} = {};\n",
						format_expression(left),
						format_expression(right)),
	Stmt::If { test, consequence, alternative } => {
	    let mut s = format!("if {} {{\n", format_expression(test));
	    s.push_str(&format_statements(consequence, true));
	    s.push_str("} else {\n");
	    s.push_str(&format_statements(alternative, true));
	    s.push_str("}\n");
	    s
	}
	Stmt::While { test, body } => {
	    let mut s = format!("while {} {{\n", format_expression(test));
	    s.push_str(&format_statements(body, true));
	    s.push_str("}\n");
	    s
	}
	Stmt::Func { name, parameters, body } => {
	    let sparms = parameters.join(", ");
	    let mut s = format!("func {}({}) {{\n", name, sparms);
	    s.push_str(&format_statements(body, true));
	    s.push_str("}\n");
	    s
	}
	Stmt::Return { value } => format!("return {};\n",
					  format_expression(value)),
	Stmt::LocalVar { name } => format!("local {name};\n"),
	Stmt::GlobalVar { name } => format!("global {name};\n"),
    }
}

// Format a single expression
pub fn format_expression(e : &Expr) -> String {
    match e {
	Expr::Integer { n } => format!("{n}"),
	Expr::LocalName { name } => format!("local[{name}]"),
	Expr::GlobalName { name } => format!("global[{name}]"),
	Expr::BinOp { op, left, right } => format!("{} {} {}",
						   format_expression(left),
						   format_op(op),
						   format_expression(right)),
	Expr::Call { func, arguments } => {
	    let mut args = Vec::new();
	    for arg in arguments.iter() {
		args.push(format_expression(arg));
	    }
	    format!("{}({})", func, args.join(", "))
	}
    }
}
