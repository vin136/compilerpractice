// constructors.rs
//
// Concept: The AST in all of its various forms will be programmed to use
// a standard naming convention.  For example `Expr` for expressions, `Stmt`
// for statements, and so forth.  These macros can be used to construct
// elements of the AST in any context (they'll just use whatever AST is
// visible in scope).   

#[macro_export]
macro_rules! EInteger {
    ($n:expr) => (Expr::Integer { n : $n })
}

#[macro_export]
macro_rules! EName {
    ($name:expr) => (Expr::Name { name: $name.into() })
}

#[macro_export]
macro_rules! EGrouping {
    ($value:expr) => (Expr::Grouping { value: ($value).into() })
}

#[macro_export]
macro_rules! EBinOp {
    ($op:expr, $left:expr, $right:expr) => (
	Expr::BinOp { op: $op,
		      left : ($left).into(),
		      right : ($right).into() }
    )
}

#[macro_export]
macro_rules! EAdd {
    ($left:expr, $right:expr) => (EBinOp!(Op::Add, $left, $right))
}

#[macro_export]
macro_rules! EMul {
    ($left:expr, $right:expr) => (EBinOp!(Op::Mul, $left, $right))
}

#[macro_export]
macro_rules! ELt {
    ($left:expr, $right:expr) => (EBinOp!(Op::Lt, $left, $right))
}

#[macro_export]
macro_rules! EEq {
    ($left:expr, $right:expr) => (EBinOp!(Op::Eq, $left, $right))
}

#[macro_export]
macro_rules! ECall {
    ($func:expr, $arguments:expr) => (
	Expr::Call { func: $func.into(), arguments: $arguments.into() }
    )
}

#[macro_export]
macro_rules! SPrint {
    ($value:expr) => ( Stmt::Print { value: $value.into() } )
}

#[macro_export]
macro_rules! SVariable {
    ($name:expr, $value:expr) => (
	Stmt::Variable { name: $name.into(), value: $value.into() }
    )
}

#[macro_export]
macro_rules! SAssign {
    ($left:expr, $right:expr) => (
	Stmt::Assign { left: $left.into(), right: $right.into() }
    )
}

#[macro_export]
macro_rules! SVarDecl {
    ($name:expr) => (
	Stmt::VarDecl { name: $name.into() }
    )
}

#[macro_export]
macro_rules! SIf {
    ($test:expr, $consequence:expr, $alternative:expr) => (
	Stmt::If { test: $test.into(),
		   consequence: $consequence.into(),
		   alternative: $alternative.into() }
    )
}

#[macro_export]
macro_rules! SWhile {
    ($test:expr, $body:expr) => (
	Stmt::While { test: $test.into(), body: $body.into() }
    )
}

#[macro_export]
macro_rules! SReturn {
    ($value:expr) => (
	Stmt::Return { value: $value.into() }
    )
}

#[macro_export]
macro_rules! SFunc {
    ($name:expr, $parameters:expr, $body:expr) =>
	(Stmt::Func {name : $name.into(), parameters: $parameters.into(), body: $body.into() })
}

// Resolver 
#[macro_export]
macro_rules! EGlobalName {
    ($name:expr) => (
	Expr::GlobalName { name: $name.into() }
    )
}

#[macro_export]
macro_rules! ELocalName {
    ($name:expr) => (
	Expr::LocalName { name: $name.into() }
    )
}

#[macro_export]
macro_rules! SGlobalVar {
    ($name:expr) => (
	Stmt::GlobalVar { name: $name.into() }
    )
}

#[macro_export]
macro_rules! SLocalVar {
    ($name:expr) => (
	Stmt::LocalVar { name: $name.into() }
    )
}

#[macro_export]
macro_rules! SBasicBlock {
    ($label:expr, $instructions:expr) => (
	Stmt::BasicBlock { label: $label.into(), instructions: $instructions.into() }
    )
}



