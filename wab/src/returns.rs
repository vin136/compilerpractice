// returns.rs
//
// Look at all function definitions.  If function doesn't end with a return
// statement, add one.

use crate::rmodel::*;

pub fn add_returns(program : Program) -> Program {
    let mut decls = Statements::new();
    for d in program.statements.into_iter() {
	match d {
	    Stmt::Func { name, parameters, body } => {
		if let Some(Stmt::Return { value }) = body.last() {
		    decls.push(SFunc!(name, parameters, body));
		} else {
		    let mut body = body;
		    body.push(SReturn!(EInteger!(0)));
		    decls.push(SFunc!(name, parameters, body));
		}
	    },
	    _ => decls.push(d)
	}
    }
    Program::new(decls)
}
