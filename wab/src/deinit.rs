// deinit.rs
//
// Break variable definitions into two parts: (a) declaration, (b) assignment.
// For example:
//
//     var x = y + 10;
//
// Becomes
//
//     var x;
//     x = y + 10;
//

use crate::model::*;

pub fn deinit_variables(program : Program) -> Program {
    Program::new(deinit_statements(program.statements))
}

fn deinit_statements(statements : Statements) -> Statements {
    let mut new_statements = Statements::new();
    for s in statements.into_iter() {
	match s {
	    Stmt::Variable { name, value } => {
		// var name = value;
		new_statements.push(SVarDecl!(name.clone()));
		new_statements.push(SAssign!(EName!(name), value));
	    }
	    Stmt::If { test, consequence, alternative } => {
		new_statements.push(SIf!(test,
					deinit_statements(consequence),
					deinit_statements(alternative)));
	    }
	    Stmt::While { test, body } => {
		new_statements.push(SWhile!(test,
					   deinit_statements(body)));
	    }
	    Stmt::Func { name, parameters, body } => {
		new_statements.push(SFunc!(name,
					  parameters,
					  deinit_statements(body)));
	    }
	    s => {
		new_statements.push(s);
	    }
	}
    }
    new_statements
}
