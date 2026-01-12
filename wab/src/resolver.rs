// resolver.rs
//
// Resolve variables into global variables and local variables.

use crate::rmodel::*;

// Type aliases for input AST types
type IProgram = crate::model::Program;
type IStatements = crate::model::Statements;
type IExpr = crate::model::Expr;
type IStmt = crate::model::Stmt;
    
pub fn resolve_scopes(program : IProgram) -> Program {
    let mut resolver = Resolver::new();
    Program::new(resolver.resolve_statements(program.statements))
}

// Discussion: Conceptually, this is going to work a lot like constant
// folding.   We need to walk the AST looking for variables.  We then
// need to rewrite those variables with more information about their
// context.  Managing the extra context present a bit of a problem.
// To do that, you could write the code as a struct with some methods.

#[derive(Clone,Copy)]
enum Scope {
    Local,
    Global
}

use std::collections::HashMap;

struct Resolver {
    vars : HashMap<String, Scope>,
    current_scope : Scope
}

impl Resolver {
    fn new() -> Resolver {
	Resolver { vars : HashMap::new(), current_scope : Scope::Global }
    }
    fn resolve_statements(&mut self, statements : IStatements) -> Statements {
	let mut rstatements = Statements::new();
	for s in statements.into_iter() {
	    rstatements.push(self.resolve_statement(s));
	}
	rstatements
    }
    fn resolve_statement(&mut self, s : IStmt) -> Stmt {
	match s {
	    IStmt::VarDecl { name } => {
		// Record information about the variable (global or local?)
		self.vars.insert(name.clone(), self.current_scope);
		match self.current_scope {
		    Scope::Global => SGlobalVar!(name),
		    Scope::Local => SLocalVar!(name)
		}
	    }
	    IStmt::If { test, consequence, alternative } => {
		// Must create a new local scope before processing branches
		let rtest = self.resolve_expression(test);
		let orig_vars = self.vars.clone();
		let orig_scope = self.current_scope;
		self.current_scope = Scope::Local;
		let rconsequence = self.resolve_statements(consequence);
		self.vars = orig_vars.clone();
		let ralternative = self.resolve_statements(alternative);
		self.current_scope = orig_scope;
		self.vars = orig_vars;
		SIf!(rtest, rconsequence, ralternative)
	    }
	    IStmt::While { test, body } => {
		// Must create a new local scope when processing body
		let rtest = self.resolve_expression(test);
		let orig_vars = self.vars.clone();
		let orig_scope = self.current_scope;
		self.current_scope = Scope::Local;
		let rbody = self.resolve_statements(body);
		self.vars = orig_vars;
		self.current_scope = orig_scope;
		SWhile!(rtest, rbody)
	    }
	    IStmt::Func { name, parameters, body } => {
		// Must create a new local scope when processing body.
		let orig_vars = self.vars.clone();
		let orig_scope = self.current_scope;
		self.current_scope = Scope::Local;
		
		// Don't forget about parameters! (must be locals)
		for pname in parameters.iter() {
		    self.vars.insert(pname.clone(), Scope::Local);
		}
		let rbody = self.resolve_statements(body);

		// Restore the original scope
		self.vars = orig_vars;
		self.current_scope = orig_scope;
		SFunc!(name, parameters, rbody)
	    }
	    IStmt::Print { value } => {
		SPrint!(self.resolve_expression(value))
	    }
	    IStmt::Return { value } => {
		SReturn!(self.resolve_expression(value))
	    }
	    IStmt::Assign { left, right } => {
		SAssign!(self.resolve_expression(left),
			self.resolve_expression(right))
	    }
	    _ => todo!()	    
	}
    }
    fn resolve_expression(&mut self, e : IExpr) -> Expr {
	match e {
	    IExpr::Integer { n } => EInteger!(n),
	    IExpr::Name { name, .. } => {
		// What kind of variable is it?  Lookup from recorded info
		if let Some(scope) = self.vars.get(&name) {
		    match scope {
			Scope::Global => EGlobalName!(name),
			Scope::Local => ELocalName!(name)
		    }
		} else {
		    panic!("Variable {name} not defined!")
		}
	    }
	    IExpr::BinOp {op, left, right} => {
		let le = self.resolve_expression(*left);
		let re = self.resolve_expression(*right);
		EBinOp!(op, le, re)
	    }
	    IExpr::Grouping { value } => {
		self.resolve_expression(*value)
	    }
	    IExpr::Call { func, arguments } => {
		let mut rargs = Vec::new();
		for arg in arguments.into_iter() {
		    rargs.push(self.resolve_expression(arg));
		}
		ECall!(func, rargs)
	    }
	}
    }
}
