# Wab 1 - The Model

Writing a compiler is mainly a project in data
manipulation.  In this case, the "data" represents a computer
program itself.   Thus, our starting point is the problem of representing
programs as data structures.

We will be working with the Wab language which is a subset of Wabbit.
See the [Wab Specifiction](Wab-Specification.md).

## Setup

Before you begin, make sure you remember to make your own branch
of the repo.

```
bash $ git checkout -b yourname
bash $ git push -u origin yourname
```

Find the `wab/` directory.  This is where you will code the first part
of your compiler implementation.   This directory should already be 
configured for use as a Rust project.  Try using `cargo run` to 
run the compiler:

```
bash $ cd wab
bash $ cargo run
   Compiling wab v0.1.0 (...)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 1.15s
     Running `target/debug/wab`
Hello, world!
bash $
```

The source code for the compiler will be written in the `wab/src` directory.

## Programs as Data

The input to a compiler is text called source code.  However, a
compiler doesn't want to work with your program as raw text. Instead,
a compiler prefers to use data representing the structure of the
program.  Usually this is a tree known as an "Abstract Syntax Tree"
(although I'll often use a more generic term "model" to refer to the
data representation of a program).

As an example, suppose you had a Wab statement such as this:

```
print 2 + 3;
```

One way to encode this statement is using some kind of "abstract
syntax" that constructs a data structure representing the program. 
For example:

```rust
let statement = SPrint(EAdd(EInteger(2), EInteger(3)));
```

Larger programs consist of multiple statements.  For example:

```
print 42;
print 2 + 3;
print x;
```

For multiples, you might use a list or vector:

```rust
let statements = vec![
       SPrint(EInteger(42)),
       SPrint(EAdd(Integer(2), EInteger(3))),
       SPrint(EName("x"))
   ];
```

In the above examples, `SPrint()`, `EInteger()`, and `EAdd()` are
constructor functions that create a data structure.  The functions will have 
signatures such as the following:

```rust
pub fn SPrint(e : Expr) -> Stmt {
    todo!()
}

pub fn EInteger(n: i32) -> Expr {
    todo!()
}

pub fn EAdd(left : Expr, right: Expr) -> Expr {
    todo!()
}

pub fn EName(name : &str) -> Expr {
    todo!()
}

```

The underlying data structures themselves could be represented using Rust enums.  
For example:

```rust
// model.rs

// Expressions represent values
#[derive(Debug)]
pub enum Expr {
    IntegerE { n : i32 },
	NameE { name : String },
    AddE { left : Box<Expr>, right : Box<Expr> },
}

// Statements represent actions
#[derive(Debug)]
pub enum Stmt {
    PrintS { value: Expr }
}
```

You will also want some kind of top-level data structure that represents
the entire program:

```
#[derive(Debug)]
pub struct Program {
    statements : Vec<Stmt>
}
```

## Expressions vs. Statements

The top-level `Expr` and `Stmt` enums are being used
to organize different programming concepts.  Expressions represent
anything that produces a value (like mathematical formulas) 
whereas statements represent actions (like printing, assignment, etc.). 
Variants of each enum represent different programming language 
features grouped into one those categories.

Throughout the compiler, a naming convention of using `E` or `S` will
be used to more clearly indicate the nature of a given feature. 
This can be useful in Rust if you decide to include statements such as `use
Expr::*` or `use Stmt::*`.

## Data Abstraction and Abstract Syntax

There is a slight disconnect between the use of constructor functions
such as `EAdd()` and enum variants such as `Expr::AddE` in the above
example code.  Rust sometimes requires the programmer to specify
low-level details related to data representation and management.  For
example, the use of `Box<>` in the definition of `Expr::AddE` is
required by Rust due to the recursive nature of the data structure.
However, `Box<>` is also an internal implementation detail that
doesn't need to be exposed to the outside.  A constructor function can
help hide it.  For example:

```rust
pub fn EAdd(left : Expr, right : Expr) -> Expr {
    Expr::AddE { left: Box::new(left), right: Box::new(right) }
}
```

A constructor function can also be useful if you decide to change the 
internal data representation in some way.   For example, perhaps you
later decide to represent mathematical operators in a different manner.
This can be done without breaking code that uses the constructor
function.  For example:

```rust

#[derive(Debug)]
pub enum Op { Plus, Minus, Times, Divide }

#[derive(Debug)]
pub enum Expr {
    IntegerE { n : i32 },
    BinOpE { op: Op, left : Box<Expr>, right : Box<Expr> },
}

// Revised constructor function (name and signature unchanged)
pub fn EAdd(left : Expr, right : Expr) -> Expr {
    Expr::BinOpE { op: Plus, left: Box::new(left), right: Box::new(right) }
}
```

The precise mechanism for specifying abstract syntax is largely up to
you.   Just know that under the hood, programs will ultimately be represented
using some combination of `enum` and `struct` definitions.  You should
make a conscious effort to write constructor functions that isolate details.

## Working with the Model

The data model forms the core of the whole compiler.  Almost
everything that you'll do later needs to work with this data
structure.  To learn how to use it, one of the first tools you should
write is a code formatter.  A code formatter takes a program,
represented using the model, and turns it back into nicely presented
source code text.  In some sense, a formatter is like a reverse
compiler.  It is also rather useful for debugging.

Here is an example of how you might write a formatter.

```rust
// formatter.rs

use crate::model::*;

// Format a complete program
pub fn format_program(program : &Program) -> String {
    format_statements(&program.statements)
}

// Format a list of statements
pub fn format_statements(statements : &Vec<Stmt>) -> String {
    let mut code = String::new();
    for s in statements.iter() {
        code.push_str(format_statement(s));
    }
    code
}

// Format a single statement
pub fn format_statement(s: &Stmt) -> String {
    match s {
        Stmt::PrintS { value } => format!("print {};\n",
                                          format_expression(value))
    }
}

// Format a single expression
pub fn format_expression(e : &Expr) -> String {
    match e {
        Expr::IntegerE { n } => format!("{v}"),
		Expr::NameE { name } => format!("{name}"),
	    Expr::AddE { left, right } => format!("{} + {}", 
                                             format_expression(left),
                                             format_expression(right))
    }
}
```

A key aspect of working with the data model is case-analysis.  You'll
write a generic function that is presented with a statement/expression and
then carries out some kind of action using some form of pattern matching.

Another essential aspect of working with the model is recursion.
Programs almost always involve nested structures (for example, the
left and right sides of the `+` operator).  To handle this, formatting
will involve recursive calls to navigate the tree structure as
individual parts are formatted.

## Your Task

Your task is to define the core data structures used by the compiler
and to write a formatting function that turns those data structures
into source.  To do this, you will work with four small programs
that encode all of Wab's basic functionality.  

### Program 1: Variables, Math, and Printing

First, figure out how to encode and format the following program:

```
var x = 10;
x = x + 1;
print (23 * 45) + x;    // -> 1046
```

To do this, you'll need to figure out how to represent numbers, variables,
assignment, printing, addition, and multiplication.  You'll also
need to worry about multiple statements.

Note: The comment next to the `print` statement can be ignored. It is there
to indicate the expected output of the `print` statement
(which will be useful to know later).

### Program 2: Decision making

Your next task is to encode `if` statements.  How would you encode
and format this program?

```
var x = 3;
var y = 4;
var min = 0;
if x < y {
    min = x;
} else {
    min = y;
}
print min;   // -> 3
```

One complication here is that the program now includes nested code blocks
(e.g., the different branches of the `if` statement).   Although only
one statement is shown in each branch here, an arbitrary number of statements
can appear (this includes the possibility of having no statements).

An additional complexity arises in formatting.  When writing your
formatter, you should make it add indentation to nested blocks as appropriate to make
the output look nice.  The final output should look a lot like the
code shown above.

### Program 3: Looping

You should be able to have repeated operations.  Encode and format
the following program containing a `while` loop:

```
var result = 1;
var x = 1;
while x < 10 {
    result = result * x;
    x = x + 1;
}
print result;   // -> 362880
```

Like `if`, the body of a `while` loop can contain multiple statements
(or no statements).   Your formatter should indent the body to make it
look nice.

### Program 4: Functions

Your final task is to encode a function call.  How would you encode
and format this program?

```
func add1(x) {
    x = x + 1;
    return x;
}

var x = 10;
print (23 * 45) + add1(x);   // -> 1046
print x;                     // -> 10
```

Again, when formatting a function, the body should be appropriately
indented to make the output look nice.  Note: Although only one
function argument is shown, functions can take multiple arguments (or
no arguments).

## How to Structure Your Code

Since we're starting from scratch, it might be a bit hard to know how to
structure the project.  My advice is to create a Rust project consisting
of three files,  `main.rs`, `model.rs`, and `formatter.rs`.  All of your
data structures will go in `model.rs`.   The `main.rs` file will be used
for assembling everything together and for debugging.  Eventually, it will
become the whole compiler. The `formatter.rs` has the code formatter.

In the `main.rs` file, I'd use the `main()` function as a kind of working
area for running the test programs.  For example:

```rust
// main.rs

mod model;
mod formatter;

use crate::model::*;
use crate::formatter::format_program;

fn main() {
    println!("--- Sample program");
    let program = Program { statements : vec![
         SPrint(EInteger(42)),
         SPrint(EAdd(EInteger(2), EInteger(3))) ] 
    };
    println!("{}", format_program(&program));

    // Other test programs follow
    println!("--- Program 1");
    let program1 = Program { statements : vec![ ... ] };
    println!("{}", format_program(&program1));

    println!("\n--- Program 2");
    let program2 = Program { statements : vec![ ... ] };
    println!("{}", format_program(&program2));

    println!("\n--- Program 3");
    let program3 = Program { statements : vec![ ... ] };
    println!("{}", format_program(&program3));

    println!("\n--- Program 4");
    let program4 = Program { statements : vec![ ... ] };
    println!("{}", format_program(&program4));

}
```

Eventually, `main()` will get rewritten into something more
proper, but this is fine for now.   You are certainly free to write
more proper unit-tests in your project as well.

## Tips

This first part of the project can involve a steep learning curve as
you figure out the basics. This is normal!  Take it slow and work
out the details.  Other parts of the compiler project will reuse a lot
of the project that you work out here.   Also expect some refactoring 
as the project evolves.

Finally, keep in mind that we're only concerned with program structure.
We're not doing anything to verify correctness.  Nor are we running
the program.   This is purely an exercise in data structures.  You
shouldn't be adding any other functionality.

## The Importance of the Formatter

The code formatter that's written in this first project will be of central
importance throughout the entire course.  Compilers involve fairly
complex tree-structures that are difficult to look at.  Although
you can certainly just "print" the raw data structure, doing so
might make your head explode. For the purposes of debugging, it may be
useful to see programs represented in a more "human-readable"
form.

As we complete later project stages, we'll make minor modifications to
the formatter to incorporate new features and to adapt to changes that
we've made.  By the end of the final project, the formatter that we
started here should be able to output a program produced by any of
the later compiler stages.

## More on the Four Test Programs

The four test programs are correct Wab programs.  Eventually we'll
turn these programs into binary executables that can run.  However,
the programs are also meant to be simple.  You should be able to
understand what the programs are doing in your mind based on your past
experience with programming.  Wab is NOT meant to be tricky or mysterious.

[Next Project](Wab2_The_Simplifier.md)








