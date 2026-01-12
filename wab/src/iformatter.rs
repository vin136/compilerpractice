// iformatter.rs
//
// Code formatter for instruction AST

use crate::imodel::*;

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
	Stmt::If { test, consequence, alternative } => {
	    let mut s = format!("if {:?} {{\n", test);
	    s.push_str(&format_statements(consequence, true));
	    s.push_str("} else {\n");
	    s.push_str(&format_statements(alternative, true));
	    s.push_str("}\n");
	    s
	}
	Stmt::While { test, body } => {
	    let mut s = format!("while {:?} {{\n", test);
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
	Stmt::GlobalVar { name } => format!("global {name};\n"),
	Stmt::BasicBlock { label, instructions } => {
	    let mut s = format!("{label}:\n");
	    for instr in instructions.iter() {
		s.push_str(&format!("   {instr:?}\n"));
	    }
	    s
	}
    }
}
