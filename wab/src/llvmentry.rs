// llvmentry.rs
//
// Fix LLVM function entry code

use crate::imodel::*;
use Instruction::*;

pub fn fix_function_entry(program : Program) -> Program {
    let mut decls = Vec::new();
    for d in program.statements.into_iter() {
	match d {
	    Stmt::Func { name, parameters, mut body } => {
		// We need to change the parm names and store args in local vars
		let mut newparms = Vec::new();
		let mut code = Vec::new();
		for parm in parameters.iter() {
		    newparms.push(format!(".arg_{parm}"));
		    code.push(LLVM(format!("%{parm} = alloca i32")));
		    code.push(LLVM(format!("store i32 %.arg_{parm}, i32* %{parm}")));
		}
		let Stmt::BasicBlock { ref label, .. } = body[0] else {
		    panic!();
		};
		code.push(LLVM(format!("br label %{label}")));
		let mut blocks = vec![SBasicBlock!("entry", code)];
		blocks.append(&mut body);
		decls.push(SFunc!(name, newparms, blocks));
	    }
	    _ => decls.push(d)
	}
    }
    Program::new(decls)
}

