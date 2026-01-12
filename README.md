# Write a Compiler in Rust, August 11-15, 2025

Hello! This is the course project repo for the "Write a Compiler"
course.  This project will serve as the central point of discussion, code
sharing, debugging, and other matters related to the compiler project.

Although each person will work on their own compiler, it is requested
that all participants work from this central project, but in a separate
branch.   You'll perform these setup steps:

    bash % git clone https://github.com/dabeaz-course/rusty_compiler_2025_08
    bash % cd rusty_compiler_2025_08
    bash % git checkout -b yourname
    bash % git push -u origin yourname

This makes it easier for me to look at your code and answer questions
(you can point me at your code, raise an issue, etc.).  It also makes
it easier for everyone else to look at your code and to get ideas.
Writing a compiler is difficult. Everyone is going to have different
ideas about the implementation, testing, and other matters.  By having
all of the code in one place and in different branches, it will be
better.

## Instructor Solution

I will also be coding the compiler from scratch.  You can follow along by
looking in the "dabeaz" branch of the GitHub repo.

## Live Session 

The course is conducted live from 09:30 to 17:30 US Central Daylight/Chicago (UTC-5:00)
on Zoom.  The meeting will be open about 30 minutes prior
to the start time. Meeting details are as follows:

Topic: Write a Compiler in Rust, August 11-15, 2025

Join Zoom Meeting  
https://us02web.zoom.us/j/82028132129?pwd=aUZwNjAwVjBVT0JOTjVLZVBHMHdkdz09

Meeting ID: 820 2813 2129  
Passcode: 195233

## Chat

Zoom chat can be used for discussion during the course.  Use GitHub discussions
for more in-depth technical discussion. 

## Course Requirements

You are free to write the compiler in any language that you wish.
However, for later code generation, you will minimally need the
following tools installed:

* The clang C/C++ compiler (for LLVM)
* Node-JS and WABT (for WebAssembly)

Solution code will be written in Rust. All code is written
from scratch using no third-party libraries.  

## Preparation

To prepare for writing a compiler, there are certain background topics
that you might want to review.  First, as a general overview, you
might look at the first part of the excellent book [Crafting Interpreters](https://craftinginterpreters.com).
Writing a compiler is similar to an interpreter--especially in terms of the data
structures involved. As for specific topics, here
are some important facets of the project:

* Trees and recursion.  Most of the data structures in a compiler are
  based on trees and recursively defined data structures. As such,
  much of the data processing also involves recursive functions.
  Recursion is often not a part of day-to-day coding so it's something
  that you might want to review in advance.  I strongly advise
  working the [Warmup Exercise](docs/Warmup-Exercises.md) to see examples of
  the kind of recursion used in a compilers project. 

* Computer architecture.  A compiler translates high-level programs
  into low-level "machine code" that's typically based on the von Neumann architecture
  (https://en.wikipedia.org/wiki/Von_Neumann_architecture).  I don't
  assume prior experience writing machine language, but you should
  know that computers work by executing simple arithmetic instructions,
  loading and storing values from memory, and making "goto" jumps.

* Programming language semantics.  Writing a compiler also means that
  you're implementing a programming language.  That means knowing a
  lot of the fine details about how programming languages work. This
  includes rules for variables, expression evaluation (e.g., precedence),
  function calls, control flow, type checking, and other matters.
  In this course, we're creating a very simple language.  However,
  there are still many opportunities for confusion.  One such area
  is understanding the difference between an "expression" and a
  "statement."  In Python, that can be studied further by exploring
  the difference between the `eval()` and the `exec()` built-in
  functions.  Why are these functions different?

* Working interactively from the command line. The compiler project
  is a command-line based application.  You should be able to navigate
  the file-system, write command-line based scripts, and interactively
  debug programs from the command-line. 

* String processing. Part of the project involves writing a
  parser.  This involves a certain amount of text processing.
  You should be comfortable iterating over characters, splitting
  strings apart, and performing other common string operations.
  Knowing things like regular expressions might help, but aren't
  really needed for the project.

## Warmup work

It is requested that you work on the following project PRIOR to
the first day of the class.   Although not strictly required, this
will make the project easier.

* [Warmup Exercise](docs/Warmup-Exercise.md)
* [The Metal](docs/The_Metal.md)

## The Project

Our goal is to implement as much of the [Wabbit Language](docs/Wabbit-Specification.md)
as possible.  To do that, the project is project into three parts.

### Part 1 : The Wab Language

In the first part, we will write a compiler for a simplified language
called [Wab](docs/Wab-Specification.md).  The goal is to see all of the
parts of the compiler working without getting bogged down in tricky
edge cases.  Wab looks a lot like the final Wabbit language, but it's
missing a number of features that will get added later.

Program Representation and Rewriting

* [1. The Model](docs/Wab1_The_Model.md)
* [2. The Simplifier](docs/Wab2_The_Simplifier.md)
* [3. The Resolver](docs/Wab3_The_Resolver.md)
* [4. The Unscripted](docs/Wab4_The_Unscripted.md)
* [5. The Returns](docs/Wab5_Returns.md)

Parsing:

* [6. Tokenizing](docs/Wab6_Tokenizing.md)
* [7. Parsing](docs/Wab7_Parsing.md)

Intermediate Code:

* [8. Generating Code for Expressions](docs/Wab8_Expressions.md)
* [9. Generating Code for Statements](docs/Wab9_Statements.md)
* [10. Basic Blocks](docs/Wab10_BasicBlocks.md)
* [11. Control Flow](docs/Wab11_ControlFlow.md)

LLVM:

* [12. LLVM Code](docs/Wab12_LLVMCode.md)
* [13. LLVM Entry Blocks](docs/Wab13_LLVMEntry.md)
* [14. LLVM Output Code](docs/Wab14_LLVMFormat.md)
* [15. Runtime](docs/Wab15_Runtime.md)

When you're done, see if you can compile a program to print factorials.
See `wab/tests/fact.wb` and `wab/tests/factre.wab`.

### Part 2 : The Wabbi Language

In this part, we're going to take the Wab language and make a bit of
improvement ("bi") to it to create the [Wabbi](docs/Wabbi-Specification.md)
language.  This is going to make it feel a lot more like a proper
programming language.  These projects can be worked in any order. Some
are quite short.  Those marked with a (*) are optional.  Only work
those if you feel like you have the time and interest.  The "effort"
numbers represent the time it took me to implement the various
projects--view these as a rough estimate of the implementation
complexity.

* [1. Operators](docs/Wabbi1_Operators.md)  (effort 1.0)
* [2. Optional Else](docs/Wabbi2_OptionalElse.md) (effort 0.25)
* [3. Optional Value](docs/Wabbi3_OptionalValue.md) (effort 0.10)
* [4. Expression Statements](docs/Wabbi4_ExpressionStatements.md) (effort: 0.35)
* [5. Line Numbers*](docs/Wabbi5_LineNumbers.md) (effort: 0.35)
* [6. A User Error*](docs/Wabbi6_UserError.md) (effort: 0.25)
* [7. Braces*](docs/Wabbi7_Braces.md) (effort: 0.5)
* [8. Abstractions*](docs/Wabbi8_Abstraction.md) (effort: ????)
* [9. Web Assembly*](docs/Wabbi9_WebAssembly.md) (effort: ????)

When you're done, see if you can compile a program to print fibonacci numbers.
See `wabbi/tests/fib.wb`. 

### Part 3 : The Wabbit Language

This part of the project attempts to implement the complete Wabbit
language by adding support for different datatypes including ints,
floats and characters.  As this potentially involves making changes
in every part of the compiler, it will test your wits as a software
engineer. It fact, it might be best to view it as challenge in refactoring.
How do you add a new "requirement" to the system without breaking
the entire universe?

Before you begin this part, you should copy your code to the `wabbit`
directory and work on it there.  You will likely break a lot of
things and it will probably be a good idea to have an old "working"
version of the compiler around.

The projects below describe the main steps involved.

* [1. Understanding Types](docs/Wabbit1_UnderstandingTypes.md)
* [2. Type Specifiers](docs/Wabbit2_TypeSpecifiers.md)
* [3. Type Inferrence](docs/Wabbit3_TypeInferrence.md)
* [4. Floats](docs/Wabbit4_Floats.md)
* [5. Characters](docs/Wabbit5_Characters.md)

When you're done, see if you can compile a program to print a fancy
Mandelbrot set. See `wabbit/tests/mandel.wb`.

### Challenge Projects

These projects add some new features to Wabbit
and will probably stretch your brain.  They explore different "tricky"
things that you might want to add to your programming language as it gets
big.  All of these are optional.

* [1. For Loops](docs/Challenge1_For.md)
* [2. Inferred Return](docs/Challenge2_InferredReturn.md)
* [3. Short Circuit](docs/Challenge3_ShortCircuit.md)
* [4. Break/Continue](docs/Challenge4_BreakContinue.md)
* [5. Operator Precedence](docs/Challenge5_Precedence.md)

## Live Session Recordings

Videos from the live sessions will be posted here.


