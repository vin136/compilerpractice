// flow.rs (project 11)
//
// Eliminate all if/while statements, replacing with goto and conditional
// branch instructions.

use crate::imodel::*;
use Instruction::*;

pub fn make_control_flow(program : Program) -> Program {
    let mut decls = Statements::new();
    let mut maker = MakeControlFlow::new();
    
    // At the top-level, there are only GlobalVar and Func definitions
    for d in program.statements.into_iter() {
	match d {
	    Stmt::GlobalVar { .. } => decls.push(d),
	    Stmt::Func { name, parameters, mut body } => {
		// Note: There is *ALWAYS* a final statement, because we added one
		// in the "returns" pass.
		let mut last = vec![body.pop().unwrap()];
		let destination = get_first_label(&last);

		// Make all of the other statements link to the last one.
		let mut body = maker.link_statements(body, destination);

		// Put the last statement back on.
		body.append(&mut last);
		decls.push(SFunc!(name, parameters, body));
	    }
	    _ => unreachable!()
	}
    }
    Program::new(decls)
}

// Helper function to extra block label off of statements
fn get_first_label(blocks : &[Stmt]) -> &String {
    let b = blocks.first().unwrap();
    match b {
	Stmt::BasicBlock { label, .. } => label,
	_ => unreachable!()
    }
}

// Discussion: For control flow, it might be necessary to make
// new block labels (just like the previous pass).  However, we didn't
// preserve any global state related to the label names.  So, I'm
// going to have to replicate part of that code and pick a different
// labelling scheme to avoid clashes.

struct MakeControlFlow {
    n : usize
}

impl MakeControlFlow {
    fn new() -> MakeControlFlow {
	MakeControlFlow { n : 0 }
    }
    fn new_label(&mut self) -> String {
	self.n += 1;
	format!("C{}", self.n)
    }
    // Discussion about the algorithm.  All statements go somewhere.
    // This leads to a high-level description like this.  You give
    // me some statements and a final target, I'll link the statements together
    // in a way that they get there.
    fn link_statements(&mut self, mut statements : Statements, target : &String) -> Statements {
	if let Some(last) = statements.pop() {
	    // Link the last statement to the target
	    let mut blocks = self.link_statement(last, target);
	    // Link the prior blocks to the last statement label
	    let mut prior = self.link_statements(statements, get_first_label(&blocks));
	    // Join all of the blocks together
	    prior.append(&mut blocks);
	    prior
	} else {
	    // No more statements
	    Statements::new()
	}
    }
    // All individual statements go somewhere.  At the end of project 11, there are
    // really only three types of "statements".  Basic blocks, if, and while. 
    fn link_statement(&mut self, s: Stmt, destination : &String) -> Statements {
	match s {
	    Stmt::BasicBlock { label, mut instructions } => {
		// A basic block goes someplace by just going there with GOTO.
		instructions.push(GOTO(destination.clone()));
		vec![SBasicBlock!(label, instructions)]
	    }
	    Stmt::If { test, consequence, alternative } => {
		// An if statement must evaluate its test condition,
		// and conditionally branch.   Each branch must eventually
		// go to the destination.
		let mut consequence_blocks = self.link_statements(consequence, destination);
		let mut alternative_blocks = self.link_statements(alternative, destination);

		// We have to append a CBRANCH at the end of code for the test to
		// make control split into two paths.
		let mut test_code = test;
		test_code.push(CBRANCH(get_first_label(&consequence_blocks).clone(),
				       get_first_label(&alternative_blocks).clone()));

		// We have to make a new basic block just for the test.
		let mut if_blocks = vec![SBasicBlock!(self.new_label(), test_code)];
		
		// Finally, we need to append all of the blocks together and
		if_blocks.append(&mut consequence_blocks);
		if_blocks.append(&mut alternative_blocks);
		if_blocks
	    }
	    Stmt::While { test, body } => {
		// The test conditional needs to be put into its own block and given a label
		let test_label = self.new_label();
		let mut test_code = test;

		// The body needs to be linked back to the start of the test block.
		// This is looping.
		let mut body_blocks = self.link_statements(body, &test_label);

		// A CBranch needs to put on the test_code.
		test_code.push(CBRANCH(get_first_label(&body_blocks).clone(),
				       destination.clone()));
		let mut while_blocks = vec![SBasicBlock!(test_label, test_code)];
		while_blocks.append(&mut body_blocks);
		while_blocks
	    }
	    _ => unreachable!()
	}
    }
}


 
