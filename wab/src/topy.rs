// topy.rs
//
// Transpile Wab to Python.

use crate::rmodel::*;

pub fn to_python(program : &Program) -> String {
    let header = "
global_vars = { }
";
    let footer = "
main()
";
    format!("{}{}{}", header, py_statements(&program.statements, false), footer)
}

pub fn py_statements(statements : &Vec<Stmt>, indent: bool) -> String {
    let mut code = String::new();
    for s in statements.iter() {
	code.push_str(&py_statement(s));
    }
    if indent {
	let mut indented = String::new();
	for line in code.lines() {
	    indented.push_str(&format!("    {line}\n"));
	}
	indented
    } else {
	code
    }
}

// Format a single statement
pub fn py_statement(s : &Stmt) -> String {
    match s {
	Stmt::Print { value } => format!("print({})\n",
					 py_expression(value)),
	Stmt::LocalVar { name } => format!("local_vars[{name:?}] = None\n"),
	Stmt::GlobalVar { name } => format!("global_vars[{name:?}] = None\n"),
	Stmt::Assign { left, right } => format!("{} = {}\n",
						py_expression(left),
						py_expression(right)),
	Stmt::If { test, consequence, alternative } => {
	    let mut s = format!("if {}:\n", py_expression(test));
	    s.push_str(&py_statements(consequence, true));
	    s.push_str("else:\n");
	    s.push_str(&py_statements(alternative, true));
	    s
	}
	Stmt::While { test, body } => {
	    let mut s = format!("while {}:\n", py_expression(test));
	    s.push_str(&py_statements(body, true));
	    s
	}
	Stmt::Func { name, parameters, body } => {
	    let sparms = parameters.join(", ");
	    let mut s = format!("def {}({}):\n", name, sparms);
	    s.push_str("    local_vars = { }\n");
	    for parm in parameters.iter() {
		s.push_str(&format!("    local_vars[{parm:?}] = {parm}\n"));
	    }
	    s.push_str(&py_statements(body, true));
	    s.push_str("\n");
	    s
	}
	Stmt::Return { value } => format!("return {}\n",
					  py_expression(value)),
    }
}

// Format a single expression
pub fn py_expression(e : &Expr) -> String {
    match e {
	Expr::Integer { n } => format!("{n}"),
	Expr::LocalName { name } => format!("local_vars[{name:?}]"),
	Expr::GlobalName { name } => format!("global_vars[{name:?}]"),
	Expr::BinOp { op, left, right } => format!("({} {} {})",
						   py_expression(left),
						   py_op(op),
						   py_expression(right)),
	Expr::Call { func, arguments } => {
	    let mut args = Vec::new();
	    for arg in arguments.iter() {
		args.push(py_expression(arg));
	    }
	    format!("{}({})", func, args.join(", "))
	}
    }
}

pub fn py_op(op : &Op) -> &'static str {
    match op {
	Op::Add => "+",
	Op::Mul => "*",
	Op::Lt => "<",
	Op::Eq => "==",
    }
}
