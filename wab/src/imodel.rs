// imodel.rs
//
// Instruction model

#[derive(Debug,PartialEq)]
pub struct Program {
    pub statements : Vec<Stmt>
}

impl Program {
    pub fn new(statements : impl Into<Statements>) -> Program {
	Program { statements : statements.into() }
    }
}

pub type Statements = Vec<Stmt>;
pub type Instructions = Vec<Instruction>;

#[derive(Debug, PartialEq)]
pub enum Stmt {
    GlobalVar { name : String },
    Func { name : String, parameters: Vec<String>, body : Statements },    
    BasicBlock { label : String, instructions : Instructions },
    If { test : Instructions, consequence : Statements, alternative : Statements },
    While { test: Instructions, body : Statements }
}

#[allow(non_camel_case_types)]
#[derive(Debug, PartialEq)]
pub enum Instruction {
    PUSH(i32),
    POP,
    ADD,
    MUL,
    LT,
    EQ,
    LOAD_GLOBAL(String),
    LOAD_LOCAL(String),
    CALL(String, usize),

    // Statement related instructions
    STORE_GLOBAL(String),
    STORE_LOCAL(String),
    PRINT,
    RETURN,
    LOCAL(String),

    // Control-related instructions
    GOTO(String),
    CBRANCH(String, String),

    // LLVM
    LLVM(String),
}
