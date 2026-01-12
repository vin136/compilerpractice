# Wabbit 3 - Type Inferrence

**All expressions must have a known type.**  That is your task in this project.

## Primitive Values

For primitive values such as `42`, `4.2`, or `'x'`, the type is
immediately known during parsing because its associated with the
token.  As such, the parser can attach the appropriate Wabbit type to
the AST node right away.  For example:

```
EInteger(WType::int, 42)
Eloat(WType::float, 4.2)
ECharacter(WType::char, "x")
```

## Type Specifiers

For uninitialized variables and functions, the types are given with
specifiers.  For example:

```
var x int;
func f(a int) int {
    ...
}
```

These can also be directly handled by the parser.  When creating
AST nodes, the types would be included:

```
SVarDecl("x", WType::int)
SFunction("f", ["a"], [WType::int], WType::int, [ ... ])
```

## Names and Operators

Consider the problem of parsing the following statements:

```
var x = a;     // type?
print x;       // type?
print x + y;   // type?
```

Taken in isolation, we simply have no information about the
type of the associated expressions.  This is because we don't have
any knowledge of the types of `a`, `x` or `y`.

You could try to fix this problem by building more smarts
into the parser. However, a different approach is to
"underthink" the problem and introduce an `unknown` datatype instead.
You would use `unknown` as the type in all situations where you
don't have enough information.  So, when creating AST nodes,
the parser might represent the above program like this:

```
[
  EVariable("x", EName(WType::unknown, "a")),
  SPrint(EName(WType::unknown, "x")),
  SPrint(EAdd(WType::unknown, EName(WType::unknown, "x"), EName(WType::unknown, "y"))),
]
```

This is easy to implement--basically at any point in the parser where
you're creating an AST node and you don't know the required type
of something, just use `unknown` as the type.

## Adding a Type Resolver

At some point, the `unknown` types need to be resolved.  Thus, your
task is to write a new compiler pass that figures out all of the
unknown datatypes.  This pass will need to do two critical things:

1. Track known type information about variable names.
2. Replace all "unknown" types with a concrete type such as `int` or `float`.

Conceptually, this pass will look a lot like the "resolver" pass that
determined the scope of variables.  However, instead of concerning
itself with local/global scopes, this pass will concern itself with
types instead.  Like the resolver, variable names will need to be tracked.
Specifically, you will need to record the type of each variable name
that is declared and use that type when figuring out the type of
later expressions.

## Catching Type Errors

Wabbit follows some basic rules concerning the mixing of types.
Specifically, mixed type operations are NEVER allowed.  So, an
expression such as `x + y` is illegal if `x` and `y` are different
types.  For arithmetic operations, the result type is always the same
as the input types.  For relations such as `x < y`, `x` and `y` must
be the same type and the result is always a boolean.

If your type resolver encounters a type-related problem, it should
report a type error and stop futher compilation.

## Where to Put the Type Resolver

Resolution of types should take place *early* in the compilation 
process.  You could put it right after parsing or perhaps after
constant folding.   It should almost certainly take place before
other parts of the compiler that start to rewrite the AST in
various ways.  

## Expected Output

The expected output of the resolver is an AST where every 
occurrence of a datatype has been fully resolved to a *KNOWN*
type.  There should be no instances of the `unknown` type anywhere
after type resolution.

## Testing

This project is mostly concerned with the internals of the compiler
and may be somewhat difficult to test directly.   You should try to
implement some defensive programming to ensure that the first requirement
is met (all expressions must have a type).

Type-related errors can probably be tested by trying some simple
examples like this:

```
func f(x int, y float) int {
    var z = x + y;      // Type error. int + float
    return z;
}
```

Note: almost all of the Wabbit related tests involve properly structured
programs that are free of errors.  When starting out, it's fine to
code on the "happy path."  However, you should still make some effort
to *NOT* compile programs that have obvious type errors.

Finally, as you work on this project, try to make sure that programs
involving only involving integers still work.  For example, make sure
the `wabbit/tests/fact.wb` and `wabbit/tests/fib.wb` programs can
compile and still produce proper output.

[Next Project](Wabbit4_Floats.md)

