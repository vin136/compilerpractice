# Write a Compiler - Warmup Exercise

The `warmup/` directory contains a small project that might help
you prepare for some compiler basics.  You don't need to spend
tons of time on this, but coding a solution will start to
prepare you for the proper mindset.

## Compilers as Code Transformation

At a fundamental level, a compiler transforms a program written
in one programming language to an *equivalent* program written
in another programming language.  Typically this involves
converting a high-level language like Rust to a low-level language
like x86 assembly code. However, compiler techniques can be
used for all sorts of program transformations including code
formatting, high-level language transformation, code optimizations, 
and more.

The warmup project is focused on a small slice of compilers
involving algebraic expressions.   There are two big ideas
at work:

- Representation of expressions as data structures (trees).
- Manipulation of data structures to create equivalent expressions.

The actual project will expand upon both of these ideas in
a more substantial way.



