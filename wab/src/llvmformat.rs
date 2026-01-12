/* llvmformat.rs

Final formatting of LLVM output */

use crate::imodel::*;

pub fn format_llvm(program : &Program) -> String {
    let mut code = String::from("
declare i32 @_print_int(i32)
");
    for d in program.statements.iter() {
	match d {
	    Stmt::GlobalVar { name } => {
		code.push_str(&format!("@{name} = global i32 0\n"));
	    }
	    Stmt::Func { name, parameters, body } => {
		let mut parms = Vec::new();
		for p in parameters.iter() {
		    parms.push(format!("i32 %{p}"));
		}
		let parmstr = parms.join(",");
		code.push_str(&format!("define i32 @{name}({parmstr}) {{\n"));
		for block in body.iter() {
		    let Stmt::BasicBlock { label, instructions } = block else {
			panic!();
		    };
		    code.push_str(&format!("{label}:\n"));
		    for i in instructions.iter() {
			let Instruction::LLVM(op) = i else { panic!() };
			code.push_str(&format!("    {op}\n"));
		    }
		}
		code.push_str("}\n");
	    }
	    _ => panic!()
	}
    }
    code
}
