// bblocks.rs
//
// Scan the AST for adjacent BasicBlocks and merge them together
// into a single block with a uniquely generated block label.

use crate::imodel::*;

pub fn make_basic_blocks(program : Program) -> Program {
    Program::new(BlockBuilder::new().make_blocks(program.statements))
}

// Discussion: For making basic blocks, I need to maintain some kind
// of counter/state in order to create unique block labels.  Could try
// to use a mutable global variable for that, but Rust hates that
// kind of thing.   Might be better to package everything up in an object
// of some kind.

struct BlockBuilder {
    n : usize
}

impl BlockBuilder {
    fn new() -> BlockBuilder {
	BlockBuilder { n: 0 }
    }
    fn new_label(&mut self) -> String {
	self.n += 1;
	format!("L{}", self.n)
    }
    fn make_blocks(&mut self, statements: Statements) -> Statements {
	let mut new_statements = Statements::new();
	let mut code = Vec::new();
	for s in statements.into_iter() {
	    if let Stmt::BasicBlock { mut instructions, .. } = s {
		code.append(&mut instructions);
		continue;
	    }
	    if code.len() > 0 {
		new_statements.push(SBasicBlock!(self.new_label(), code));
		code = Vec::new();
	    }
	    match s {
		Stmt::If { test, consequence, alternative } => {
		    new_statements.push(SIf!(test,
					    self.make_blocks(consequence),
					    self.make_blocks(alternative)));
		}
		Stmt::While { test, body } => {
		    new_statements.push(SWhile!(test,
					       self.make_blocks(body)));
		}
		Stmt::Func { name, parameters, body } => {
		    new_statements.push(SFunc!(name,
					      parameters,
					      self.make_blocks(body)));
		}
		Stmt::GlobalVar { .. } => {
		    new_statements.push(s);
		}
		// There should be no other kinds of statements at this point
		_ => unreachable!()
	    }
	}
	// If there are any leftover instructions at end, those get
	// put in a block as well.
	if code.len() > 0 {
	    new_statements.push(SBasicBlock!(self.new_label(), code));
	}

	// If there are no statements at all. We should make an empty basicblock.
	if new_statements.len() == 0 {
	    new_statements.push(SBasicBlock!(self.new_label(), []));
	}
	new_statements
    }
}
