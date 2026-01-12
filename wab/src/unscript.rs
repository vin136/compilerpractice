// unscript.rs
//
// Take all "free floating" statements and put them into a main function.

use crate::rmodel::*;

pub fn unscript_toplevel(program : Program) -> Program {
    let mut decls = Statements::new();
    let mut main = Statements::new();

    for s in program.statements.into_iter() {
	match s {
	    Stmt::GlobalVar { .. } | Stmt::Func { .. } => {
		decls.push(s);
	    }
	    _ => {
		main.push(s);
	    }
	}
    }
    decls.push(SFunc!("main", parms([]), main));
    Program::new(decls)
}
