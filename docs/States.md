# Statements and State

[Previously](<Syntax Tree#Evaluating Expressions>), we looked at how to parse and evaluate expressions. An expression produces a value, but evaluating an expression alone is not particularly useful if we cannot do anything with the resulting value.

Statements allow us to perform actions such as printing a value, declaring a variable or modifying the state of a program.

For example:

```txt
1 + 2
```

is an expression that evaluates to `3`, whereas:

```lox
print 1 + 2;
```

is a statement that evaluates the expression and prints its resulting value.

Unlike expressions, statements do not produce a value that can be used as part of another expression.

## Representing Statements

We introduce a separate enum to represent statements in our AST.

```rust
#[derive(Debug, PartialEq, Clone)]
pub enum Stmt {
    Expression(Expr),
    Print(Expr),
}
```

Both types of statements contain an expression. The difference is what we do with the value after evaluating the expression.

An expression statement evaluates the expression and discards the resulting value, while a print statement evaluates the expression and prints the resulting value.

## Grammar

We expand the grammar to include two new features: expression statements and print statements.

```txt
program         → statement* EOF
statement       → expression_stmt | print_stmt
expression_stmt → expression ";"
print_stmt      → "print" expression ";"
```

A program consists of zero or more statements followed by an EOF token.

Previously, our parser was responsible for parsing a single expression. We now introduce another layer above expressions that is responsible for parsing statements.

```txt
program()
    |
    stmt()
    |
    ├── expr_stmt()
    |       |
    |   expression()
    |
    └── print_stmt()
            |
        expression()
```

We can reuse our existing expression parser without making any changes to it.
