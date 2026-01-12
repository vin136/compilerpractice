// main.rs

// Silence some warning messages
#![allow(non_snake_case)]
#![allow(dead_code)]
#![allow(unused_variables)]

// As you add files to your compiler project, list them here.
#[macro_use] mod constructors;

mod model;
mod rmodel;
mod tokenize;
mod formatter;
mod rformatter;
mod foldconstants;
mod deinit;
mod resolver;
mod unscript;
mod returns;
mod parser;
mod topy;

// Code generation
mod imodel;
mod codegen;
mod bblocks;
mod flow;
mod iformatter;
mod llvmcode;
mod llvmentry;
mod llvmformat;

use model::*;

fn compile(program : Program) -> imodel::Program {
    // Fold constants
    let program = foldconstants::fold_constants(program);

    // Separate variable declaration and initialization
    let program = deinit::deinit_variables(program);

    // Resolve variable scopes
    let program = resolver::resolve_scopes(program);

    // Move free statements into a main() function
    let program = unscript::unscript_toplevel(program);

    // Add return statements at the end if missing
    let program = returns::add_returns(program);

    // Generate stack machine code
    let program = codegen::generate_code(program);

    // Combine code for individual statements into basic blocks
    let program = bblocks::make_basic_blocks(program);

    // Add goto/branches
    let program = flow::make_control_flow(program);

    // Make LLVM
    let program = llvmcode::generate_llvm(program);

    // Fix LLVM entry points
    let program = llvmentry::fix_function_entry(program);
    
    // Return final program
    program
}


// Main program for the compiler. Eventually this will grow to glue
// everything together.  For now, this is where you will debug things.
fn main() {
    println!("Hello, compiler!");

    // Add code to read source from a file specified on the command line.
    // TODO
    let args: Vec<String> = std::env::args().collect();
    if args.len() > 1 {
	let filename = &args[1];
	let source = std::fs::read_to_string(filename).expect("Can't read file");

	let tokens = tokenize::tokenize(&source);
	for tok in tokens.iter() {
	    println!("{tok:?}");
	}

	let program = parser::parse_tokens(tokens).unwrap();
	// Run it through the compiler steps
	let program = compile(program);
	println!("{program:?}");
	
	let llvm = llvmformat::format_llvm(&program);
	println!("{llvm}");	
	std::fs::write("out.ll", llvm).expect("Can't write out.ll");
	println!("Output written to out.ll");

	// Example of transpiling to Python code (see topy.rs)
	// let pycode = topy::to_python(&program);
	// std::fs::write("out.py", pycode).expect("Can't write out.py");
	std::process::exit(0);
    }
    

    // We need to be able to represent Wab programs using abstract syntax.
    // For example, if the program looks like this:
    //
    //     print 42;
    //
    // We might express the program using Rust code like this:
    //
    //     SPrint(EInteger(42))
    //
    // In this code "SPrint" and "EInteger" are constructor functions
    // that build some kind of data structure for us.  The naming
    // convention: "S" - Statement, "E" - Expression.

    // let s = SPrint(EInteger(42));
    let s = SPrint!(EAdd!(EName!("x"), EInteger!(42)));
    // Make sure I can debug print it
    println!("{s:?}");
    // Pretty print it using my formatter
    println!("{}", formatter::format_statement(&s));

    // Program 1:
    println!("\n---- Program 1");
    let prog1 = Program::new([
	SVariable!("x", EInteger!(10)),
	SAssign!(EName!("x"),EAdd!(EName!("x"), EInteger!(1))),
	SPrint!(EAdd!(EGrouping!(EMul!(EInteger!(23), EInteger!(45))), EName!("x")))
    ]);
    let prog1 = compile(prog1);
    println!("{prog1:?}");    
    // println!("{}", formatter::format_program(&prog1));

    // Program 2:
    println!("\n---- Program 2");
    let prog2 = Program::new([
	SVariable!("x", EInteger!(3)),
	SVariable!("y", EInteger!(4)),
	SVariable!("min", EInteger!(0)),
	SIf!(ELt!(EName!("x"), EName!("y")),
	    [
		SAssign!(EName!("min"), EName!("x"))
	    ],
	    [
		SAssign!(EName!("min"), EName!("y"))
	    ]),
	SPrint!(EName!("min"))
    ]);

    let prog2 = compile(prog2);
    println!("{prog2:?}");
    
    // println!("{}", formatter::format_program(&prog2));

    // Program 3:
    println!("\n---- Program 3");
    let prog3 = Program::new([
	SVariable!("result", EInteger!(1)),
	SVariable!("x", EInteger!(1)),
	SWhile!(ELt!(EName!("x"), EInteger!(10)),
	       [
		   SAssign!(EName!("result"), EMul!(EName!("result"), EName!("x"))),
		   SAssign!(EName!("x"), EAdd!(EName!("x"), EInteger!(1)))
	       ]),
	SPrint!(EName!("result"))
    ]);
    let prog3 = compile(prog3);
    println!("{prog3:?}");    
    // println!("{}", formatter::format_program(&prog3));

    // Program 4:
    println!("\n---- Program 4");
    let prog4 = Program::new([
	SFunc!("add1", parms(["x"]), [
	    SAssign!(EName!("x"), EAdd!(EName!("x"), EInteger!(1))),
	    SReturn!(EName!("x"))
	]),
	SVariable!("x", EInteger!(10)),
	SPrint!(EAdd!(EGrouping!(EMul!(EInteger!(23), EInteger!(45))),
		    ECall!("add1", [EName!("x")]))),
	SPrint!(EName!("x"))
    ]);
    let prog4 = compile(prog4);
    println!("{prog4:?}");
    
    // println!("{}", formatter::format_program(&prog4));
}
