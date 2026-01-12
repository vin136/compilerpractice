# Wab 9 - Statement Code

What is the difference between an expression and a statement?  Whereas
an expression represents a value, a statement represents an
action like printing, storing a value, etc.  Actions consume values.
In some sense, statements are almost the opposite of expressions.

In this project, we're going to expand our code generation from
Project 8 with additional instructions representing "actions"
involving expressions. We'll then replace most of the statement nodes
in the AST with these instructions.

## Basic Actions

The Wab language is pretty simple and only has a few core "actions"
that involve values. Here they are in instruction form:

```
STORE_GLOBAL(name)   # Store into a global variable
STORE_LOCAL(name)    # Store into a local variable
PRINT                # Print a value
RETURN               # Return from a function
LOCAL(name)          # Create a new local variable
```

With the exception of `LOCAL()`, all of these instructions consume the
top element of the expression stack.

## Some Statement Examples

Suppose you had the following Wab code:

```
# x and y are local variables
print (2 + x)*y;
```

Here are the corresponding instructions:

```
PUSH(2)
LOAD_LOCAL("x")
ADD
LOAD_LOCAL("y")
MUL
PRINT           # <<<< Action
```

Suppose that the above code was an assignment instead:

```
z = (2 + x)*y;
```

Here are the instructions:

```
PUSH(2)
LOAD_LOCAL("x")
ADD
LOAD_LOCAL("y")
MUL
STORE_LOCAL("z")   # <<<< Action
```

Almost every statement is going to involve instructions like this.  Code
to evaluate an expression will come first.  At the end, there's an
instruction to consume the value in some way.

## Your Task

Your task is to add the above instructions to your model.  These should
be added as variants of `Instruction` just like earlier instructions.
For example:

```
// model.rs

#[derive(Debug, PartialEq)]
pub enum Instruction {
    ...
    PRINT,
	STORE_LOCAL(String),
	...
}
```

In addition to the above instructions, define a new statement variant
to `Stmt` that holds a list of instructions. For example:

```
// mode.rs

#[derive(Debug, PartialEq)]
pub enum Stmt {
    ...
    CodeS { instructions : Vec<Instruction> }
}

// Constructor
pub fn SCode(instructions : &[Instruction]) -> Stmt {
    Stmt::CodeS { instructions : instructions.into() }
}
```

The purpose of this class is to be a container for the entire set of
instructions that comprise a statement. For example, the statement
`print (42 + x)*y` would be represented as:

```
SCode([
   PUSH(42),
   LOAD_LOCAL("x"),
   ADD,
   LOAD_LOCAL("y"),
   MUL,
   PRINT()
   ])
```

Since `Stmt::CodeS` is a variant of `Stmt`, you can freely use
it with other AST nodes that used `Statement`.  

Now, write a compiler pass that replaces value-oriented statements in
the AST with `Stmt::CodeS` variants that contain the instructions for
that statement. To start, make a function for converting statements to
instructions:

```
fn statement_to_instructions(statement : &Stmt) -> Stmt {
   ...
   Stmt::CodeS { ... }
}
```

This function takes a statement and converts it into an instruction
representation.  It requires that all expressions already be
converted to instructions (from the previous project). 

Once you have `statement_instructions()` working, you need to write
additional code that walks through the entire AST and replaces statements.

## What about if/while?

As you've probably noticed, nothing has been said about `if` and
`while` statements.  For now, you're going to leave `if` and `while`
statements in the AST as is. However, you will replace the bodies of
those statements with code.  Here is an example that illustrates the
intended result:

```
// Original code
if x < 10 { 
    print x + 1; 
} else { 
    print x * 5; 
}

// Code after expressions have been generated
if [LOAD_LOCAL("x"), PUSH(10), LT] {
   print [ LOAD_LOCAL("x"), PUSH(1), ADD];
} else {
   print [ LOAD_LOCAL("x"), PUSH(5), MUL];
}

// Code after statements have been generated
if [LOAD_LOCAL("x"), PUSH(10), LT] {
   [LOAD_LOCAL("x"), PUSH(1), ADD, PRINT])) ],
} else {
   [ LOAD_LOCAL("x"), PUSH(5), MUL, PRINT]
}
```

Carefully notice that it is only the two branches of the `if` that have
been altered.  The test and the `if` statement itself remain.

## Formatting

As with expressions, I suggest having some way to easily view the
instructions that are being generated.  For statements, I would enclose
the instructions in square brackets, but print each instruction on its
own line.   So, you might format code to look like this:

```
[
   PUSH(42)
   LOCAL_LOCAL(x)
   ADD
   PUSH(65)
   MUL
   STORE_LOCAL(z)
]
```

Again, this is going to make the formatted output look pretty strange as it
evolves from Wab to machine code. 

## Complex Examples

Here's a more complex program found in `tests/fact.wb`:

```
// fact.wb
func fact(n) {
   if n < 2 {
       return 1;
   } else {
       var x = 1;
       var result = 1;
       while x < n {
           result = result * x;
           x = x + 1;
       }
       return result * n;
   }
}

var x = 1;
while x < 10 {
    print fact(x);
    x = x + 1;
}
```

Here's what that formatted program should look like after this compiler pass:

```
func fact(n) {
    if [LOAD_LOCAL(n), PUSH(2), LT] {
        [
            PUSH(1)
            RETURN
        ]
    } else {
        [
            LOCAL(x)
        ]
        [
            PUSH(1)
            STORE_LOCAL(x)
        ]
        [
            LOCAL(result)
        ]
        [
            PUSH(1)
            STORE_LOCAL(result)
        ]
        while [LOAD_LOCAL(x), LOAD_LOCAL(n), LT] {
            [
                LOAD_LOCAL(result)
                LOAD_LOCAL(x)
                MUL
                STORE_LOCAL(result)
            ]
            [
                LOAD_LOCAL(x)
                PUSH(1)
                ADD
                STORE_LOCAL(x)
            ]
        }
        [
            LOAD_LOCAL(result)
            LOAD_LOCAL(n)
            MUL
            RETURN
        ]
    }
    [
        PUSH(0)
        RETURN
    ]
}
global x;
func main() {
    [
        PUSH(1)
        STORE_GLOBAL(x)
    ]
    while [LOAD_GLOBAL(x), PUSH(10), LT] {
        [
            LOAD_GLOBAL(x)
            CALL(fact, 1)
            PRINT
        ]
        [
            LOAD_GLOBAL(x)
            PUSH(1)
            ADD
            STORE_GLOBAL(x)
        ]
    }
    [
        PUSH(0)
        RETURN
    ]
}
```

In reading this output, the code for each individual statement will be enclosed in
square brackets.

[Next Project](Wab10_BasicBlocks.md)

        



