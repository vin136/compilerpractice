# Wabbi 9 - Generating Web Assembly (Optional)

One possible target for your compiler is Web Assembly (Wasm).  Wasm is
an intermediate representation that follows the architecture of a
stack machine, but also has structured control flow for conditionals
and loops.  You can watch a
[talk](https://www.youtube.com/watch?v=VUT386_GKI8) I gave wherein I
implemented a Wasm interpreter from scratch to get an idea.

A short overview of Wasm follows along with some examples
that you can try before adding such features to your compiler.  

## Overview

In this project, you will generate Wasm, much in the same
way you generated LLVM. For this, you are going to generate output in the Wasm Text
format (WAT).  The "wat2wasm" tool will then be used to convert
this to the WASM binary encoding.  Ultimately your compiler needs to
produce a file called "out.wasm" that will be loaded by the
corresponding script "test.js" (found in the `wabbi/misc`
directory).

The first part of this project talks you through the process of creating
Wasm and getting things to run.  Consider it to be a tutorial
that you should try on your own first.

## Requirements

You will need to install some dependencies. Specifically, a recent
version of "node-js" (https://nodejs.org).  You will also need to
install "wabt" using `npm install wabt`. Of particular interest is the
script `wat2wasm` found in `./nodes_modules/wabt/bin/wat2wasm`.

## Web Assembly Overview

Wasm is a stack-based architecture.  If you want to compute 2 + 3 * 4,
the sequence of instructions for doing it looks like this.
Comments are prefixed by `;;`.

```
i32.const 2         ;; push 2
i32.const 3         ;; push 3
i32.const 4         ;; push 4
i32.mul             ;; 3 * 4 -> 12
i32.add             ;; 2 + 12 -> 14
```

Wasm has two primitive datatypes. "i32" is a 32-bit
integer and "f64" is a 64-bit floating point number. Since Wabbi only
understands integers, we will only be working with the "i32" type.

Wasm code is placed into a module. Here is a template of the
format that matches up with what's required by the `misc/test.js` file:

```
;; out.wat
(module
    ;; foreign functions (imported from JavaScript)
    ;; See the file misc/test.js for their implementation.
    (import "env" "_print_int" (func $_print_int (param i32)))
    (func $main (export "main")
       (result i32)
       ;; instructions go here
       ;; ...
       
       ;; Return the final result
       (i32.const 0)
       return
    )  ;; end main
)  ;; end module
```

Your first task is to create an `out.wat` file containing the code
above.  Once you have done this, you need to test it with
the required tool chain to make sure your setup is working.
Type these commands:

```
bash % cp misc/test.js test.js
bash % ./node_modules/wabt/bin/wat2wasm out.wat
bash % node test.js
Program returned: 0
bash %
```

If it is working, you will get no errors, and see a message about the
final return value.  Note: the `out.wasm` file created by `wat2wasm`
needs to be located in the SAME directory as the `test.js` program.

## "Hello World" Example

You will start out by putting further instructions into the main()
function.  Here is an example that prints "42" to the screen.

```
(func $main (export "main")
     (result i32)
     i32.const 42
     call $_print_int
     i32.const 0
     return
)
```

Modify the `main` function in `out.wat` to look like this and use `wat2wasm` to create `out.wasm`.
Run "node test.js" and verify that 42 gets printed to the screen.

```
bash % ./node_modules/wabt/bin/wat2wasm out.wat
bash % node test.js
42
Program returned: 0
bash %
```

## Module Structure

The starting point for this project should be the basic-block
program structure as produced by the [Wab 10](Wab10_BasicBlocks.md)
project.    In Wab 10, the top-level program consisted of
global variable declarations and function definitions.  For
example, it might be structured like this:

```
global x;
global y;
...
func main() {
   ...
   code
   ...
   return 0;
}
```

These definitions will turn into a Wasm module that looks like this:

```
(module
    (import "env" "_print_int" (func $_print_int (param i32)))
    (global $x (mut i32) (i32.const 0))
    (global $y (mut i32) (i32.const 0))
    (func $main (export "main")
        (result i32)
        ...
        code
        ...
        i32.const 0
        return
    )
)
```

The `import` declaration provides a function for printing.  This
function is implemented in JavaScript.  You can see its definition
in the `misc/test.js` file.  The `global` declaration declares a
new global variable.  The `func` declaration declares a function.

## Instruction Mapping

Part of your task is to map instructions in the Wabbi IR to
Wasm.   This is mostly a direct translation as shown in the
following table:

```
Instruction             Wasm Instruction
-----------             -----------------------
PUSH(value)             i32.const value
ADD                     i32.add
SUB                     i32.sub
MUL                     i32.mul
DIV                     i32.div_s
LT                      i32.lt
LE                      i32.le
GT                      i32.gt
GE                      i32.ge
EQ                      i32.eq
NE                      i32.ne
LOAD_LOCAL(name)        local.get $name
LOAD_GLOBAL(name)       global.get $name
STORE_LOCAL(name)       local.get $name
STORE_GLOBAL(name)      global.set $name
CALL(name, nargs)       call $name
RETURN                  return
```

Just as example, here's the original `program1.wb`:

```
var x = 10;
x = x + 1;
print (23 * 45) + x;
```

Here's what the program looks like after translation to Wasm:

```
(module
    (import "env" "_print_int" (func $_print_int (param i32)))
    (global $x (mut i32) (i32.const 0))
    (func $main (export "main")
       (result i32)
       i32.const 10      ;; x = 10
       global.set $x
       global.get $x     ;; x = x + 1
       i32.const 1
       i32.add
       global.set $x
       i32.const 1035    ;; print 1035 + x
       global.get $x
       i32.add
       call $_print_int
       i32.const 0
       return
    )
)
```

## Encoding Control Flow

The following instructions are used to encode control flow in Wasm:

```
if ... else ... end   ;; Conditional
block $label ... end  ;; Code block
loop $label ... end   ;; Loop block
br $label             ;; Unconditional break from enclosing block/loop label
br_if $label          ;; Conditional break from enclosing block/loop label
```

### Encoding if-statements

To encode an if-statement, you directly translate it to a Wasm `if` instruction.
For example, suppose you had the following Wab code:

```
if a < b {
   print a;
} else {
   print b;
}
```

The resulting Wasm code will look like this:

```
global.get $a    ;; evaluate a < b
global.get $b
i32.lt
if
   global.get $a
   call $_print_int
else
   global.get $b
   call $_print_int
end
```

The `if` instruction assumes the top of the stack contains the result of
evaluating the relation.

## Encoding while-loops

Loops in Wasm are strange.   It's probably better to think of it
in terms of "break" and "continue" statements from looping in a
structured language.  For example, suppose you had a while-loop in
Python:

```
# Python
while n < 0:
    statements
    ...
    n = n + 1
```

One way to rewrite this loop would be as follows:

```
# Python
while True:
    if n < 0:
        statements
        ...
        n = n + 1
        continue           # Go to next iteration
    break
```

Stylistically, that looks weird, but it technically "works."  It's
also how looping gets structured in Wasm. You set up an infinite outer
loop and then inject explicit "break" and "continue" operations to
escape or jump to the next iteration.

Now, in terms of practicalities, here's what it looks like to encode a
while-loop in WAT:

```
block $a
    loop $b  <<-----------------------------------+
        global.get $n     ;; Evaluate the test    ^
        i32.const 0                               |
        i32.lt                                    |
        if                                        |
            instructions                          |
            ...                                   |
            global.get $n  ;; n = n + 1           |
            i32.const 1                           |
            i32.add                               |
            global.set $n                         |
            br $b          ;; continue ---------->+
        end
        br $a ----->+ break
    end             |
end                 |
  <<----------------+
```

In this code, `$a` and `$b` must be uniquely generated block labels--similar
to the unique labels you used for basic blocks.  The `br $label` instruction is
used to alter control flow.  If the corresponding `$label` is a `loop` block,
control goes back to the top of the loop.  If the corresponding `$label` is
a `block`, then control goes to the first instruction after the block.

To encode while-loops, you should use the above code as a template. It
should mostly straightforward except for an unusual amount of nesting with
the associated `block`, `loop`, and `if` constructs.   

## Functions.

Here's an example of how a Wabbi function maps to a Wasm function.  Just a reminder
than Wabbi only supports integers.

```
func add(x, y) {
     var r = x + y;
     return r;
}
```

Corresponding Wasm

```
(func $add (export "add")
    (param $x i32)
    (param $y i32)
    (result i32)
    (local $r)
    local.get $x
    local.get $y
    i32.add
    local.set $r
    local.get $r
    return
)
```

To call this function from elsewhere, use instructions like this.
For example, to call add(2, 3)

```
i32.const 2    ;; push arguments on stack
i32.const 3
call $add
```

There is one somewhat annoying technicality concerning functions--all
local variables must be declared at the top of the function.  Thus,
if you had a function like this:

```
func f(x) {
    var y;
    x = 2;
    var z;
    y = 3;
    return (x + y) + z;
```

The resulting Wasm output is somewhat reordered:

```
(func $f (export "f")
    (param $x i32)
    (result i32)
    (local $y)           ;; All locals must go here, before any instructions
    (local $z)
    i32.const 2
    local.set $y
    i32.const 3
    local.set $z
    local.get $x
    local.get $y
    i32.add
    local.get $z
    i32.add
    return
)
```

## Your Task

Your task is to take all of these examples and put everything together to
create Wasm output in the form of a `.wat` file.  Much of the code
will be similar to things we have done for other parts of the compiler project.

## Testing

If this part of the project is working, you should be able to take any
program in `wabbi/tests` and compile it to a Wasm file.
For example:

```
bash $ cargo run -wasm tests/test_operators.wb
Wrote out.wat
bash $ 
```

To test the program, you can run the `misc/test.js` program using Node.  For example:

```
bash $ ./node_modules/wabt/bin/wat2wasm out.wat
bash $ node test.js
... output from the program ...
bash $
```

Alternatively, you can run it in the browser.  There is a `misc/test.html` file
that will run the `out.wasm` file in the browser.  Run a small web server
in the top-level directory like this:

```
bash $ python3 -m http.server
Serving HTTP on 0.0.0.0 port 8000 (http://0.0.0.0:8000/) ...
```

Now, click on
[http://localhost:8000/test.html](http://localhost:8000/test.html).
If it's working, you should see the program output in the browser.

## Hints

There are a lot of fiddly bits that can go wrong here. Debugging is
often difficult.  If you get no output at all, turn on the debugging
features of your browser. Wasm related errors are often
reported on the JavaScript console.

