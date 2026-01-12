# Wabbit 4 - Floats

In this project, you will add a "float" datatype to Wabbit.  First,
you'll modify Wabbit to recognize `float` literals:

```
var x = 12345;    // int
var y = 12.345;   // float
```

Second, you'll allow `int` and `float` type specifiers on variables
and functions. For example:

```
func square(x int) int {
    return x*x;
}

func fsquare(x float) float {
    return x*x;
}
```

Finally, you'll modify code generation to recognize and emit
float-related machine instructions.

## Intermediate Code

In our compiler, we developed our own "intermediate code" 
for an abstract virtual machine.  This machine had instructions
such as the following:

```
PUSH(value)
ADD
SUB
MUL
DIV
LT
LE
GT
GE
EQ
NE
LOCAL(name)
LOAD_LOCAL(name)
LOAD_GLOBAL(name)
STORE_LOCAL(name)
STORE_GLOBAL(name)
RETURN
PRINT
```

All of these instructions assumed the use of integers.   The introduction
of a floating point type introduces a weird complication.  Do all
of these instructions now get modified to include a type?  

Instead of breaking the code you already have, a more sensible strategy
might be to introduce floating point variants of the above instructions:

```
FPUSH(value)
FADD
FSUB
FMUL
FDIV
FLT
FLE
FGT
FGE
FEQ
FNE
FLOCAL(name)
FLOAD_LOCAL(name)
FLOAD_GLOBAL(name)
FSTORE_LOCAL(name)
FSTORE_GLOBAL(name)
FRETURN
FPRINT
```

Based on the type of a given expression, you can now modify your code
generator to create an appropriate instruction.  For example, use
`ADD` to encode `x + y` for integers and `FADD` to encode
`x + y` for floats.

## Low-level Code Generation

Integers and floats are not handled in the same way at the 
machine level either.  For example, LLVM makes a distinction
between the types and offers a different set of instructions
for floats:

```
Operator           LLVM Code for floats
--------------     -----------------------------------------
left + right       {result} = fadd double {left}, {right}
left - right       {result} = fsub double {left}, {right}
left * right       {result} = fmul double {left}, {right}
left / right       {result} = fdiv double {left}, {right}
left < right       {result} = fcmp olt double {left}, {right}
left <= right      {result} = fcmp ole double {left}, {right}
left > right       {result} = fcmp ogt double {left}, {right}
left >= right      {result} = fcmp oge double {left}, {right}
left == right      {result} = fcmp oeq double {left}, {right}
left != right      {result} = fcmp one double {left}, {right}
```

The `{left}`, `{right}`, and `{result}` placeholders need
to be filled in just like you did for generating integer
instructions.

Memory operations will need to be modified to incorporate
the type.  For the `float` type, they will look like this:

```
%{name} = alloca double                       ; local name float;
{result} = load double, double* %{name}       ; result = local[name]
store double {value}, double* %{name}         ; local[name] = value
{result} = load double, double* @{name}       ; result = global[name]
store double {value}, double* @{name}         ; global[name] = value
```

To print a floating point number, you'll need to add a new runtime
function to the LLVM generator and use it to produce output.

```
// runtime.c
#include <stdio.h>

int _print_float(double x) {
    printf("%lf\n", x);
    return 0;
}
```

If you are creating intermediate code with different instructions
for `int` and `float` types, it should be extremely straightforward
to translate to LLVM.  Basically, you'll take the same approach 
you took for the integer operations.

## The Headache of Function Calls

One major headache in code translation will be the handling of
function calls.  This is because functions can involve many
different datatypes all at once and the datatypes can be 
mixed together.  For example:

```
func f(x int) float {
   ...
}

func g(x int, y float) float {
   ...
}
```

You will need to think hard about how you want to handle this.
The `CALL()` instruction in the intermediate code will almost
certainly have to be modified.   You'll also need to be extremely
careful in how LLVM code gets generated.

Hint: If you had a low-level instruction like `CALL(func, nargs)`, it
might need to be upgraded into something like `CALL(func, [WType::int, WType::float], WType::float)` 
to incorporate details about the function type signature.

## The Headache of Generic Operations

Another headache in this project concerns the mixing of types and
handling of generic operations.  Consider the `print` statement.

```
print x;
```

`print` is supposed to work on any `x`. However, the code that gets
generated will vary depending on its type.  This implies that the type
needs to be known during code generation.  If you've been properly
attaching the type to expressions, you should have it though!

## Other Odds and Ends

The introduction of a `float` type is unlikely to require major changes
to most of the intermediate parts of the compiler. However, you will need to make some
minor changes to account for the new float literal object created by
the parser.  If you want features such as constant folding to work, you'll
also need to add a bit of extra code for it.

## Advice on How to Proceed

There are many parts to getting floats to work.  I suggest taking it in
small parts.   First, try to get printing of simple numbers to work:

```
print 2;
print 3.5;
```

Next, see if you can print expressions:

```
print 2 + 3;
print 2.3 + 4.5;
```

Finally, work up to variables:

```
var x = 2;
var y = 3.5;

print x + 10;
print y + 5.5;
```

Variables may involve the most work due to complexity surrounding variable
names.  When a name like `x` is referenced, you'll need to know what type it is.
So, some kind of extra metadata needs to be maintained somewhere. 

## Testing

The file `wabbit/tests/floats.wb` has a test program you
can try to verify the floating point operations.

If you want to try a more advanced program, you can try
`wabbit/tests/sqrt.wb`.

[Next Project](Wabbit5_Characters.md)
