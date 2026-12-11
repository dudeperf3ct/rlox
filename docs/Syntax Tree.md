# Abstract Syntax Tree

In [scanning](./Scanning.md), we looked at how to convert raw source code into tokens.

Input: `1 + 2`

Lexer output:

```txt
[
    INumber(1),
    Plus,
    INumber(2),
    Eof,
]
```

Above, we identify what each token is, but we don't know how they are related to each other. This is where creating a representation that expresses the relationship between tokens is helpful.

An Abstract Syntax Tree (AST) is a tree data structure that represents the syntactic structure of the source code.

```txt
       Binary(+)
       /       \
      /         \
Literal(1)    Literal(2)
```

For a slightly more complex expression, `1 + 2 * 3`, we need to represent operator precedence as well.

```txt
       Binary(+)
       /       \
 Literal(1)   Binary(*)
              /       \
        Literal(2)  Literal(3)
```

The tree represents that multiplication needs to be evaluated before addition.

## Parsing Expressions

Grammar can be used to describe the syntax of a language. It defines the rules for constructing valid expressions from tokens.

An expression is a piece of code that can be evaluated to produce a value. For example:

```txt
42
1 + 2
(1 + 2) * 3
true or false
```

We start by defining the different types of expressions that our language supports.

```rust
pub enum Expr {
    Int(i64),
    Float(f64),
    Boolean(bool),
    String(String),
    Nil,

    Binary(Box<Expr>, BinaryOp, Box<Expr>),
    Unary(UnaryOp, Box<Expr>),
    Grouping(Box<Expr>),
    Logical(Box<Expr>, LogicalOp, Box<Expr>),
}
```

An expression can contain other expressions. For example, a binary expression consists of a left expression, an operator and a right expression.

Since `Expr` is a recursive data structure, we use `Box` to provide indirection and allow Rust to determine the size of the enum at compile time.

### Grammar

The grammar for the expressions supported by our interpreter is:

```txt
expression → logic_or
logic_or   → logic_and ("or" logic_and)*
logic_and  → equality ("and" equality)*
equality   → comparison (("==" | "!=") comparison)*
comparison → term ((">" | ">=" | "<" | "<=") term)*
term       → factor (("+" | "-") factor)*
factor     → unary (("*" | "/") unary)*
unary      → ("!" | "-") unary | primary
primary    → NUMBER | STRING | "true" | "false" | "nil"
           | "(" expression ")"
```

Each rule represents a different level of operator precedence.

Operators with higher precedence appear deeper in the AST, while operators with lower precedence appear closer to the root.

### Recursive Descent Parsing

We use a technique called recursive descent parsing, where each rule in the grammar corresponds to a function in the parser.

```txt
expression()
    └── logic_or()
          └── logic_and()
                └── equality()
                      └── comparison()
                            └── term()
                                  └── factor()
                                        └── unary()
                                              └── primary()
```

Each function is responsible for consuming the tokens belonging to its grammar rule and constructing the corresponding AST.

For example, consider the grammar for `term`:

```txt
term → factor (("+" | "-") factor)*
```

We first parse a factor, look at the next token and check whether it is an addition or subtraction operator. If it is, we consume the operator, parse another factor and construct a binary expression.

```rust
fn term(&mut self) -> ParserResult<Expr> {
    let mut ast = self.factor()?;

    while let Some(token) = self.peek() {
        match token.kind {
            TokenKind::Plus | TokenKind::Minus => {
                let binop = token.kind.clone().into();
                self.next_token()?;
                let right = self.factor()?;

                ast = Expr::Binary(
                    Box::new(ast),
                    binop,
                    Box::new(right),
                );
            }
            _ => break,
        }
    }

    Ok(ast)
}
```

We call `factor()` instead of `primary()` because multiplication and division have higher precedence than addition and subtraction.

We repeatedly update the AST to also handle left associativity. For example, `10 - 5 - 2` is represented as `(10 - 5) - 2`.

```txt
           -
          / \
         -   2
        / \
       10  5
```

### Grouping

Parentheses allow us to override the default operator precedence.

For example, `(1 + 2) * 3` produces the following AST:

```txt
          Binary(*)
          /       \
      Grouping   Literal(3)
          |
       Binary(+)
       /       \
Literal(1)   Literal(2)
```

When `primary()` encounters an opening parenthesis, it calls `expression()` again to parse the expression inside the parentheses.

Once the expression has been parsed, it expects and consumes a closing parenthesis.

This is another example of recursion in our parser.

### Parser Errors

The parser is also responsible for identifying invalid syntax.

For example:

```txt
1 +
1 + * 2
(1 + 2
1 2
```

These are all valid sequences of individual tokens from the lexer's perspective, but they do not follow the grammar of our language.

The parser returns an error when it encounters an unexpected token or when an expected token is missing.

## Evaluating Expressions

So far, we have converted the source code into tokens and constructed an AST expressing the relationship between those tokens.

However, we have not performed any computation yet.

The evaluator is responsible for traversing the AST and producing a runtime value.

```txt
Source Code
     |
   Lexer
     |
   Tokens
     |
   Parser
     |
    AST
     |
  Evaluator
     |
   Value
```

We introduce a separate enum to represent runtime values.

```rust
pub enum Value {
    Int(i64),
    Float(f64),
    Boolean(bool),
    String(String),
    Nil,
}
```

While `Expr` represents the syntax of the language, `Value` represents the result of evaluating an expression.

Our implementation distinguishes between integers and floating-point numbers, unlike standard Lox, which uses a single double-precision floating-point numeric type.

### Recursive Evaluation

Similar to parsing, evaluation is also recursive.

Consider the expression `1 + 2 * 3`.

```txt
        Binary(+)
        /       \
     Int(1)   Binary(*)
              /       \
           Int(2)    Int(3)
```

To evaluate the binary expression, we first evaluate its left and right expressions and then apply the operator to the resulting values.

```txt
        Binary(+)
        /       \
       1         6
        \       /
            7
```

The evaluator does not need to know anything about operator precedence. This information is already captured in the AST constructed by the parser.

### Runtime Errors

While the parser checks whether an expression is syntactically valid, the evaluator checks whether the operation can be performed on the given values.

For example:

```txt
"hello" - 2
true * false
```

Both expressions are syntactically valid but cannot be evaluated according to the rules of our language.

We return a `RuntimeError` in such cases.

### Truthiness and Logical Expressions

In Lox, only `false` and `nil` are considered falsy. All other values are truthy.

This allows us to evaluate expressions such as:

```txt
!nil          // true
!42           // false
"hello" or 42 // "hello"
nil or 42     // 42
```

Logical operators differ from other binary operators because they support short-circuit evaluation.

For example:

```txt
true or (1 / 0)
```

Since the left operand is truthy, there is no need to evaluate the right operand.

Similarly, for:

```txt
false and (1 / 0)
```

Since the left operand is falsy, we can return it without evaluating the right operand.

This is why we represent logical expressions separately from binary expressions in our AST.