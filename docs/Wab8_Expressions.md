# Wab 8 - Expression Code

Up to this point, the AST has represented program structure in the
domain of the source language. Yes, we have made some simplifications
and added some additional features to make certain facets of program
representation more explicit (for example, the separation of names
into local and global scope).  However, we're still mostly working
within the abstract world of "Wab."

In this project, we're going to make the leap from the abstract world
of Wab programs to the more concrete world of machines.  To do this,
we need to develop a machine-focused abstraction for programs.  In this
project, we'll start by focusing on expressions.

## A Machine View of Values and Expressions

In programs, a value is represented by an expression. An expression could be
a simple value like `42`, but it could also be something more complicated
like `(42 + x) * y`.  Expressions can be arbitrarily complicated as you
introduce more operators, function calls, and other features.  The most
important point though, is that expressions are abstract.

On a machine, a value is a collection of bits. Those
bits exist in reality (e.g., on hardware).  This might
mean a CPU register or perhaps a specific location in memory.
Regardless of where the value lives, it's an actual thing that
you can point at and say "those bits there... that's the value." Values
are concrete.

Machines have low-level instructions that consume values as input and
produce new values as a result.  For example, primitive mathematical
operations such as add, subtract, and multiply.

## Abstract Machines

In thinking about machines, it is often useful to think at a slightly
higher level than the specifics of a single CPU model. Instead, you can define an
"idealized" machine that looks a lot like hardware, but makes certain
simplifications. 

A common approach in compilers is to generate code for just such an
abstract machine.  The code for this machine is often called
"intermediate representation" referring to the fact that it sits
somewhere in-between the source program (e.g. "Wab") and the actual
machine code of a specific CPU (e.g., i386 assembler).  Although
intermediate representation is not actual machine code, it is easily
translated into such code--a step we will take in a later project.

## Expression Evaluation via Stack Machines

One useful machine abstraction for managing values and expression
computation is a stack.  A stack is a collection of stored values
along with two operations `PUSH(value)` and `POP()`.  `PUSH(value)`
creates and stores a new value and `POP()` consumes a value.  Here is a stack
implementation in Python just to illustrate (note: we're *NOT* implementing
a stack machine in Rust, this is purely to show the idea).

```
# The stack data
stack = [ ]

def PUSH(value):
    stack.append(value)

def POP():
    return stack.pop()
```

Here's are the two core operations in action:

```
>>> PUSH(23)   # stack = [ 23 ]
>>> PUSH(45)   # stack = [ 23, 45 ]
>>> POP()      # stack = [ 23 ]
45
>>> POP()      # stack = [ ] 
23
>>>
```

A stack can form the basis of implementing various machine operations such as
arithmetic. Here are some examples:

```
def ADD():
    right = POP()
    left = POP()
    PUSH(left + right)

def MUL():
    right = POP()
    left = POP()
    PUSH(left * right)
```

Here is an example of calculating `2 + 3*4` using the above
"instructions".  I strongly advise you to try this yourself:

```
>>> PUSH(2)         # stack = [ 2 ]
>>> PUSH(3)         # stack = [ 2, 3 ]
>>> PUSH(4)         # stack = [ 2, 3, 4 ]
>>> MUL()           # stack = [ 2, 12 ]
>>> ADD()           # stack = [ 14 ]
>>> POP()
14
>>>
```

Carefully notice that all of the operations such as `ADD` and `MUL`
implicitly operate on the stack.  That is, they only take their inputs from
the stack, and put their outputs (if any) back onto the stack.  Values
are not passed around or returned in any other way.

Digression: Stack-based computation is the basis of [Reverse Polish
Notation](https://en.wikipedia.org/wiki/Reverse_Polish_notation) and
is a style of calculation popularized on HP calculators.

## Operations and Function Calls

In the above code, mathematical operators pulled their operands from
the stack.  This approach extends to making user-defined
functions. Suppose you have a Wab function like this:

```
func add1(x) {
    return x + 1;
}
```

This function could be implemented on a stack machine as follows:

```
def add1():
    x = POP()
    PUSH(x)
    PUSH(1)
    ADD()
```

To make a function call such as `f(10)`, the following steps take place:

```
PUSH(10)        # Push arguments onto the stack
add1()          # Call the function 
```

Like operators, functions consume the stack to get their arguments.
The final result is placed on the stack with the function completes.

## A Machine View of Variables

In Wab, variable declarations such as `var x` are used to declare the
existence of a variable.  A variable name represents a place to hold a
value.  The purpose of the `var` declaration is to reserve this place. 
To illustrate, imagine that memory is an array of values, initially set to 0:

```
>>> MEMORYSIZE = 100
>>> memory = [ 0 ] * MEMORYSIZE
>>>
```

The `var x` declaration will establish a location within the
memory.  For example, suppose that `x` is located at memory location 12 
(picked arbitrarily). In that case, the name `x` would be set to 
12 like this:

```
>>> x = 12        # var x; located at memory[12]
>>>
```

To connect memory with the stack machine, you need a `LOAD` instruction
that reads memory and puts the value on the stack.

```
def LOAD(address):
    PUSH(memory[address])
```

With this new instruction, here are the steps that carry out the
calculation `(42 + x)`

```
PUSH(42)
LOAD(x)
ADD()
```

Aside: The value assigned to `x` in this example is an example of a pointer or
a reference.  It's not the actual value of `x`--it points to the location
where the value lives.

## Global vs. Local Variables

Although memory is viewed as large array of values, a distinction must
be made between global and local variables.  Globals are variables
that persist for the entire duration of a running program.  Locals only
persist for the duration of a single function call.  Due to this difference,
global and local variables are managed in a slightly different way.

A global variable is represented by a fixed absolute memory address
that never changes. For example, you might say that `global x` is
located at memory address `12`.  If so, that's where `x` lives for all
eternity as the program runs.

A local variable is represented by an offset relative to a "frame"
pointer.  Imagine a function like this:

```
func f(x, y) {
    var z = x + y;
    return z;
}
```

In this function, there are three local variables, `x`, `y`, and `z`.
To hold these variables, a so called "activation frame" will be
created somewhere in memory.  We don't know exactly where it will
be (and frankly, we don't need to care much about that detail),
but think of a frame as a small array located somewhere in memory.

```
    +-------+
    |   z   | 2
    |-------|
    |   y   | 1 
    |-------|
    |   x   | 0
    +-------+  <--- frame pointer
```

When a function executes, an implicit variable `frame` on the machine
will point to this memory region.  Local variables are assigned
unique indices like `x=0`, `y=1` and `z=2` that represent memory
locations within the frame.

To access a local variable, you need a slightly different load
instruction that incorporates the frame pointer into the address.  For
example:

```
frame = ...  # Current frame pointer (value varies during execution)

def LOAD_LOCAL(offset):
    PUSH(memory[frame + offset])
```

## An Instruction Model for Expressions

With some preliminaries out of the way, our goal is to define an
instruction model for expression evaluation.   Using the model of a stack
machine described above, let's define the following machine "instructions"

```
PUSH(value)         # Push a new value on the stack
ADD                 # +
MUL                 # *
LT                  # <
EQ                  # ==
LOAD_GLOBAL(name)   # Load global variable into stack
LOAD_LOCAL(name)    # Load local variable into stack
CALL(name, n)       # Call function name with n arguments
```

Your first task is to add these instructions to your model in some way.  Go to the
`model.rs` file and add a new enum called `Instruction`.
Then, define all of the above instructions as variants.  This is
going to look pretty similar to what you already did with expressions
except that everything is going to be much more stripped down.

```
// model.rs

#[derive(Debug, PartialEq)]
pub enum Instruction {
    PUSH(i32),
	ADD,
	MUL,
	LOAD_GLOBAL(String),
	...
}
```

One mental difficulty is keeping track of the difference between
expressions, statements, and instructions.   I'm going to adopt a naming
convention of all-caps for instructions and anything else related to
the "machine" side of the compiler.  Thus, whenever you see anything
in `ALLCAPS`, assume that it is related to low-level machine code.

In addition to the above instructions, define a new expression variant
that holds a list of instructions.  For example:

```
// model.rs

#[derive(Debug, PartialEq)]
pub enum Expr {
    ...
	CodeE { instructions: Vec<Instruction> }
}

// Constructor
pub fn ECode(instructions : &[Instruction]) -> Expr {
    Expr::CodeE { instructions : instructions.into() }
}	
```

The purpose of `CodeE` is to be a container for the instructions that
comprise an expression.  For example, the expression `(42 + x)*y` might
get encoded as:

```
use Instruction::*;

ECode(&[
   PUSH(42),
   LOAD_LOCAL("x"),
   ADD,
   LOAD_LOCAL("y"),
   MUL,
   ])
```

Since `CodeE` is a variant of `Expression`, you can freely use
it with other AST nodes that used `Expression`.  For example, a
statement such as `print 42 + x;` could now be represented as:

```
SPrint(ECode(&[PUSH(42), LOAD_LOCAL('x'), ADD]))
```

This substitution is the basis of this project.  Note: We are only
concerned with the instructions.  We are not actually building an
interpreter or running the code (although you could certainly think
about that as a side project).

## Your Task

Your task is to write a new compiler pass that replaces *all*
expressions in the AST with `Expr::CodeE` instances containing the
instructions for that expression. To start, make a function
for converting expressions to instructions:

```
fn expression_instructions(e : &Expr) -> Expr {
    ...
	ECode(...)
}
```

The result of `expression_instructions()` is always going be a *single* `Expr::CodeE`
variant that contains a complete list of instructions needed to arrive
at the final value for that expression.  Instructions are flat in the sense
that there is no tree structure or recursive definition.

Once you have `expression_instructions()` working, you need to write
code that walks through the AST and replaces all expressions contained within
statements.  This will work in the same way that you've already
written for other compiler passes--for example, it will look a lot like
the constant folding pass.

## Formatting

You should modify your code formatter to show `Expr::CodeE` in an
easy-to-read form so that you can easily debug your compiler.  I'm
going suggest an approach that formats instructions into something
like this:

```
[LOAD_LOCAL(n), PUSH(2), LT]
```

Admittedly, this is probably going to make the output look a little
"weird".  However, you should ideally have some way to see what's
happening without a lot of extra "line noise".

## A Complex Example

The file `tests/fact.wb` has the following Wab program which you should
now be able to parse:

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

When processed through this pass, the result will look something like this:

```
func fact(n) {
    if [LOAD_LOCAL(n), PUSH(2), LT] {
        return [PUSH(1)];
    } else {
        local x;
        local[x] = [PUSH(1)];
        local result;
        local[result] = [PUSH(1)];
        while [LOAD_LOCAL(x), LOAD_LOCAL(n), LT] {
            local[result] = [LOAD_LOCAL(result), LOAD_LOCAL(x), MUL];
            local[x] = [LOAD_LOCAL(x), PUSH(1), ADD];
        }
        return [LOAD_LOCAL(result), LOAD_LOCAL(n), MUL];
    }
    return [PUSH(0)];
}
global x;
func main() {
    global[x] = [PUSH(1)];
    while [LOAD_GLOBAL(x), PUSH(10), LT] {
        print [LOAD_GLOBAL(x), CALL(fact, 1)];
        global[x] = [LOAD_GLOBAL(x), PUSH(1), ADD];
    }
    return [PUSH(0)];
}
```

In this code, all expressions should be replaced by sequences of instructions
enclosed in square-brackets.  For example `[LOAD_LOCAL(n), PUSH(2), LT]`.
Yes, it looks like a weird hybrid of Wab and machine code, but that's
basically what you've got at the moment.

## Hints

One complication concerns the flattening of expressions.  Expressions are
represented by trees.  However, the result of `expression_instructions()` is
a now a single `Expr::CodeE` variant with a list of instructions.  Dealing
with this is going to be a bit of a mess.   I'm going to suggest that
you write a bit of helper code and follow this template:

```
impl Expr {
    fn code(&self) -> Vec<Instruction> {
	     match self {
		     Expr::CodeE { instructions } => instructions,
			 _ => panic!()
		 }
    }
}	

fn expression_instructions(e : &Expr) -> Expr {
    match e {
	   Expr::AddE { left, right } => {
		   let lefti = expression_instructions(left).code();
		   let righti = expression_instructions(right).code();
		   let mut instructions = Vec::new();
		   instructions.append(lefti);
		   instructions.append(righti);
		   instructions.push(Instruction::ADD);
		   ECode(&instructions)
       }
	   ...
    }	   
}	
```

We are ONLY focused on expressions right now.  If you find yourself
trying to implement assignment, printing, or other features, you're
working on the wrong problem.   That's a different project.

[Next Project](Wab9_Statements.md)



