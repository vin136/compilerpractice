// llvmcode.rs
//
// Convert stack machine instructions into LLVM instructions

use crate::imodel::*;

pub fn generate_llvm(program : Program) -> Program {
    let mut codegen = LLVMGen::new();
    let mut decls = Vec::new();
    for d in program.statements.into_iter() {
	match d {
	    Stmt::GlobalVar { .. } => decls.push(d),
	    Stmt::Func { name, parameters, body } => {
		let body = codegen.generate_statements(body);
		decls.push(SFunc!(name, parameters, body));
	    }
	    _ => panic!()
	}
    }
    Program::new(decls)
}

struct LLVMGen {
    n : usize,
    stack : Vec<String>,
}

impl LLVMGen {
    fn new() -> LLVMGen {
	LLVMGen { n : 0, stack : Vec::new() }
    }
    fn new_register(&mut self) -> String {
	self.n += 1;
	format!("%.{}", self.n)
    }
    fn push(&mut self, value : String) {
	self.stack.push(value)
    }
    fn pop(&mut self) -> String {
	self.stack.pop().unwrap()
    }
    fn generate_statements(&mut self, statements : Statements) -> Statements {
	let mut new_statements = Vec::new();
	for s in statements.into_iter() {
	    match s {
		Stmt::BasicBlock { label, instructions} => {
		    new_statements.push(SBasicBlock!(label, self.create_llvm(instructions)))
		}
		_ => panic!()
	    }
	}
	new_statements
    }
    fn create_llvm(&mut self, instructions : Vec<Instruction>) -> Vec<Instruction> {
	use Instruction::*;
	let mut code = Vec::new();
	for instr in instructions.iter() {
	    match instr {
		PUSH(value) => {
		    self.push(format!("{value}"))
		}
		ADD => {
		    let right = self.pop();
		    let left = self.pop();
		    let result = self.new_register();
		    code.push(LLVM(format!("{result} = add i32 {left}, {right}")));
		    self.push(result);   // Where the value placed
		}
		MUL => {
		    let right = self.pop();
		    let left = self.pop();
		    let result = self.new_register();
		    code.push(LLVM(format!("{result} = mul i32 {left}, {right}")));
		    self.push(result);
		}
		LT => {
		    let right = self.pop();
		    let left = self.pop();
		    let result = self.new_register();
		    code.push(LLVM(format!("{result} = icmp slt i32 {left}, {right}")));
		    self.push(result);
		}
		EQ => {
		    let right = self.pop();
		    let left = self.pop();
		    let result = self.new_register();
		    code.push(LLVM(format!("{result} = icmp eq i32 {left}, {right}")));
		    self.push(result);
		}
		LOAD_LOCAL(name) => {
		    let result = self.new_register();
		    code.push(LLVM(format!("{result} = load i32, i32* %{name}")));
		    self.push(result)
		}
		LOAD_GLOBAL(name) => {
		    let result = self.new_register();
		    code.push(LLVM(format!("{result} = load i32, i32* @{name}")));
		    self.push(result)
		}
		STORE_LOCAL(name) => {
		    let value = self.pop();
		    code.push(LLVM(format!("store i32 {value}, i32* %{name}")));
		}
		STORE_GLOBAL(name) => {
		    let value = self.pop();
		    code.push(LLVM(format!("store i32 {value}, i32* @{name}")));
		}
		GOTO(name) => {
		    code.push(LLVM(format!("br label %{name}")));
		}
		CBRANCH(consequence, alternative) => {
		    let test = self.pop();
		    code.push(LLVM(format!("br i1 {test}, label %{consequence}, label %{alternative}")));
		    
		}
		LOCAL(name) => {
		    code.push(LLVM(format!("%{name} = alloca i32")));
		}
		CALL(name, nargs) => {
		    // Function arguments should already be on the stack
		    let mut args = Vec::new();
		    let mut sig = Vec::new();
		    for _ in 0..*nargs {
			args.push(format!("i32 {}", self.pop()));
			sig.push("i32".to_string());
		    }
		    let sargs = args.join(",");
		    let sig = sig.join(",");
		    let result = self.new_register();
		    code.push(LLVM(format!("{result} = call i32 ({sig}) @{name}({sargs})")));
		    self.push(result);
		}
		PRINT => {
		    let value = self.pop();
		    code.push(LLVM(format!("call i32 (i32) @_print_int(i32 {value})")));
		}
		RETURN => {
		    let value = self.pop();
		    code.push(LLVM(format!("ret i32 {value}")));
		}
		POP => {
		    self.pop();
		}
		LLVM(..) => panic!()
	    }
	}
	code
    }
}
