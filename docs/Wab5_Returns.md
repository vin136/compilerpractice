# Wab 5 - Returns

Wab functions always return an integer result.  If no `return` statement
is present, 0 is returned.   Although we might debate the merits of this
design, that is not our goal here.  Instead, we're merely going to
make this implicit behavior explicit.

## Your Task

Your task is to write a compiler pass that checks every function to see
if it ends with an explicit `return` statement or not.  If not, you'll
add an explicit `return 0;` at the end.   As an example, suppose
this is your Wab function:

```
func f(x) {
    print 2*x;
}
```

You'll change the function into the following:

```
func f(x) {
    print 2*x;
    return 0;
}
```

If the function already ends with a `return` statement, you'll
do nothing. Leave the function "as is."

## Why do we care?

This pass continues the process of preparing Wab programs for further 
processing. In this case, we're addressing a very focused problem of 
what to do when functions don't have a final `return`.

Right now, we're adding a `return` statement if one is missing.  However,
this is potentially something we might want to change later.  For example,
perhaps a missing `return` should warrant an error message or warning. Perhaps
the language is changed to return `None` or some other kind of result.  Either
way, this pass establishes a place in the compiler to address this issue.

## Hints

This pass should require very little work.  You can probably implement it with
a single for-loop and a few checks to make sure functions have the proper form.
This pass should be added *after* the previous pass which added a `main()`
function.

## Big Picture

The first five projects have been almost entirely focused on data transforms
of the input program. Just to summarize, we started with a program like this:

```
var v = 4 + 5;

func square(x) {
    var r = x * x;
    return r;
}

var result = square(v);
print result;
```

We then performed a constant folding simplification that evaluated math
expressions involving constants.  This produced the following:

```
var v = 9;

func square(x) {
    var r = x * x;
    return r;
}

var result = square(v);
print result;
```

After that, we separated variable declaration and initialization into two 
statements. This produced the following program:

```
var v;
v = 9;

func square(x) {
    var r;
    r = x * x;
    return r;
}

var result;
result = square(v);
print result;
```

We then resolved the scope of variable names.  This produced the
following:

```
global v;
global[v] = 9;

func square(x) {
    local r;
    local[r] = local[x] * local[x];
    return local[r];
}

global result;
global[result] = square(global[v]);
print global[result];
```

Top-level statements were then moved into a function called `main()`:

```
global v

func square(x) {
    local r;
    local[r] = local[x] * local[x];
    return local[r];
}

global result;

func main() {
    global[v] = 9;
    global[result] = square(global[v]);
    print global[result];
}
```

Finally, we patched up all of the functions to make sure they had a 
`return` statement even if none was explicitly given:

```
global v

func square(x) {
    local r;
    local[r] = local[x] * local[x];
    return local[r];
}

global result;

func main() {
    global[v] = 9;
    global[result] = square(global[v]);
    print global[result];
    return 0;
}
```

All of this preparatory work is going to help us as we move forward into code generation.
The resulting code is not as "high level" as what we started with.  Yet, it's not entirely
"low level" either.   Think of it as a happy medium where certain features have been
simplified, yet there is still an overall program structure that's understandable.

An important part of our work has been to make every part of the
program as "explicit" as possible and to resolve tricky edge cases.

[Next Project](Wab6_Tokenizing.md)
