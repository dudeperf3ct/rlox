use crate::{
    ast::{
        Expr::{self},
        Stmt, UnaryOp,
    },
    errors::{ParserError, ParserResult},
    lexer::Token,
    token_type::TokenKind::{self},
};

#[derive(Debug)]
pub struct Parser {
    tokens: Vec<Token>,
}

impl Parser {
    pub fn new(mut tokens: Vec<Token>) -> Parser {
        // Since we are using vec of tokens, reverse the tokens when constructing the parser
        tokens.reverse();
        Parser { tokens }
    }

    fn next_token(&mut self) -> ParserResult<Token> {
        self.tokens.pop().ok_or_else(|| ParserError::MissingToken)
    }

    fn peek(&self) -> Option<&Token> {
        self.tokens.last()
    }

    fn expect(&mut self, expected: TokenKind, err: &str) -> Result<(), ParserError> {
        match self.peek() {
            Some(actual) if actual.kind == expected => {
                self.next_token()?;
                Ok(())
            }
            Some(actual) => Err(ParserError::UnexpectedToken(actual.clone(), err.into())),
            _ => Err(ParserError::MissingTokenMsg(err.into())),
        }
    }

    // primary → INTEGER | FLOAT | STRING | true | false | nil | grouping
    fn primary(&mut self) -> ParserResult<Expr> {
        let token = self.next_token()?;
        let expr = match token.kind {
            TokenKind::StringLiteral(x) => Expr::String(x),
            TokenKind::INumber(x) => Expr::Int(x),
            TokenKind::FNumber(x) => Expr::Float(x),
            TokenKind::KwNil => Expr::Nil,
            TokenKind::KwTrue => Expr::Boolean(true),
            TokenKind::KwFalse => Expr::Boolean(false),
            TokenKind::OpenParen => {
                let expr = self.expression()?;
                self.expect(TokenKind::CloseParen, "expected ) after expression")?;
                Expr::Grouping(Box::new(expr))
            }
            _ => return Err(ParserError::ExpectExpressionFound(token.lexeme)),
        };
        Ok(expr)
    }

    // factor → unary (("*" | "/") unary)*
    fn factor(&mut self) -> ParserResult<Expr> {
        let mut ast = self.unary()?;
        while let Some(token) = self.peek() {
            match token.kind {
                TokenKind::Slash | TokenKind::Star => {
                    let binop = token.kind.clone().into();
                    self.next_token()?;
                    let right = self.unary()?;
                    ast = Expr::Binary(Box::new(ast), binop, Box::new(right))
                }
                _ => break,
            }
        }
        Ok(ast)
    }

    // unary → ("!" | "-") unary | primary
    fn unary(&mut self) -> ParserResult<Expr> {
        match self.peek() {
            Some(token) if (token.kind == TokenKind::Minus) || (token.kind == TokenKind::Bang) => {
                let uop = match token.kind {
                    TokenKind::Bang => UnaryOp::Not,
                    TokenKind::Minus => UnaryOp::Minus,
                    _ => unreachable!(),
                };
                self.next_token()?;
                let ast = self.unary()?;
                Ok(Expr::Unary(uop, Box::new(ast)))
            }
            _ => self.primary(),
        }
    }

    // term → factor (("+" | "-") factor)*
    fn term(&mut self) -> ParserResult<Expr> {
        let mut ast = self.factor()?;
        while let Some(token) = self.peek() {
            match token.kind {
                TokenKind::Plus | TokenKind::Minus => {
                    let binop = token.kind.clone().into();
                    self.next_token()?;
                    let right = self.factor()?;
                    ast = Expr::Binary(Box::new(ast), binop, Box::new(right))
                }
                _ => break,
            }
        }
        Ok(ast)
    }

    // comparison -> term ((">" | ">=" | "<" | "<=") term)*
    fn comparison(&mut self) -> ParserResult<Expr> {
        let mut ast = self.term()?;
        while let Some(token) = self.peek() {
            match token.kind {
                TokenKind::Gt | TokenKind::GtEq | TokenKind::Lt | TokenKind::LtEq => {
                    let binop = token.kind.clone().into();
                    self.next_token()?;
                    let right = self.term()?;
                    ast = Expr::Binary(Box::new(ast), binop, Box::new(right))
                }
                _ => break,
            }
        }
        Ok(ast)
    }

    // equality -> comparison (("==" | "!=") comparison)*
    fn equality(&mut self) -> ParserResult<Expr> {
        let mut ast = self.comparison()?;
        while let Some(token) = self.peek() {
            match token.kind {
                TokenKind::EqEq | TokenKind::BangEq => {
                    let binop = token.kind.clone().into();
                    self.next_token()?;
                    let right = self.comparison()?;
                    ast = Expr::Binary(Box::new(ast), binop, Box::new(right))
                }
                _ => break,
            }
        }
        Ok(ast)
    }

    // logic_or   → logic_and ("or" logic_and)*
    fn logic_or(&mut self) -> ParserResult<Expr> {
        let mut ast = self.logic_and()?;
        while let Some(token) = self.peek() {
            match token.kind {
                TokenKind::KwOr => {
                    let binop = token.kind.clone().into();
                    self.next_token()?;
                    let right = self.logic_and()?;
                    ast = Expr::Logical(Box::new(ast), binop, Box::new(right))
                }
                _ => break,
            }
        }
        Ok(ast)
    }

    // logic_and  → equality ("and" equality)*
    fn logic_and(&mut self) -> ParserResult<Expr> {
        let mut ast = self.equality()?;
        while let Some(token) = self.peek() {
            match token.kind {
                TokenKind::KwAnd => {
                    let binop = token.kind.clone().into();
                    self.next_token()?;
                    let right = self.equality()?;
                    ast = Expr::Logical(Box::new(ast), binop, Box::new(right))
                }
                _ => break,
            }
        }
        Ok(ast)
    }

    // expression -> logic_or
    fn expression(&mut self) -> ParserResult<Expr> {
        self.logic_or()
    }

    // expression_stmt -> expression ";"
    fn expr_stmt(&mut self) -> ParserResult<Stmt> {
        let expr = self.expression()?;
        // We expect a semicolon here for a valid expression statement
        self.expect(TokenKind::Semicolon, "expected ; at end of statement")?;
        Ok(Stmt::Expression(expr))
    }

    // print_stmt -> "print" expression ";"
    fn print_stmt(&mut self) -> ParserResult<Stmt> {
        // We expect print keyword as first keyword
        self.expect(
            TokenKind::KwPrint,
            "print statement must being with print keyword",
        )?;
        let expr = self.expression()?;
        // We expect a semicolon here for a valid print statement
        self.expect(TokenKind::Semicolon, "expected ; at end of print statement")?;
        Ok(Stmt::Print(expr))
    }

    // statement -> expression_stmt | print_stmt
    fn stmt(&mut self) -> ParserResult<Stmt> {
        // Dispatcher
        match self.peek() {
            Some(tok) => match tok.kind {
                TokenKind::KwPrint => self.print_stmt(),
                _ => self.expr_stmt(),
            },
            None => Err(ParserError::MissingToken),
        }
    }

    // program -> statement* EOF
    fn program(&mut self) -> ParserResult<Vec<Stmt>> {
        let mut pgm: Vec<Stmt> = Vec::new();

        while let Some(token) = self.peek() {
            // All valid program should end with EOF token
            if token.kind == TokenKind::Eof {
                break;
            } else {
                let statement = self.stmt()?;
                pgm.push(statement);
            }
        }
        self.expect(TokenKind::Eof, "expected EOF at end of the program")?;
        // There should be nothing after EOF
        if let Some(token) = self.peek() {
            return Err(ParserError::UnexpectedToken(
                token.clone(),
                "Unexpected token after EOF".into(),
            ));
        }
        Ok(pgm)
    }

    pub fn parse_expression(&mut self) -> ParserResult<Expr> {
        let expr = self.expression()?;
        self.expect(TokenKind::Eof, "expected EOF after expression")?;

        Ok(expr)
    }

    // Parser program
    pub fn parse(&mut self) -> ParserResult<Vec<Stmt>> {
        self.program()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lexer::tokenize;

    macro_rules! test_parse_expr {
        ($name:ident, $source:expr, $expected:expr) => {
            #[test]
            fn $name() {
                let tokens = tokenize($source).unwrap();
                let mut parser = Parser::new(tokens);

                assert_eq!(parser.parse_expression().unwrap(), $expected);
            }
        };

        (error $name:ident, $source:expr) => {
            #[test]
            fn $name() {
                let tokens = tokenize($source).unwrap();
                let mut parser = Parser::new(tokens);

                assert!(
                    parser.parse_expression().is_err(),
                    "Expected parsing to fail for: {:?}",
                    $source
                );
            }
        };
    }

    macro_rules! test_parse_program {
        ($name:ident, $source:expr, $expected:expr) => {
            #[test]
            fn $name() {
                let tokens = tokenize($source).unwrap();
                let mut parser = Parser::new(tokens);

                assert_eq!(parser.parse().unwrap(), $expected);
            }
        };

        (error $name:ident, $source:expr) => {
            #[test]
            fn $name() {
                let tokens = tokenize($source).unwrap();
                let mut parser = Parser::new(tokens);

                assert!(
                    parser.parse().is_err(),
                    "Expected program parsing to fail for: {:?}",
                    $source
                );
            }
        };
    }

    fn binary(left: Expr, op: TokenKind, right: Expr) -> Expr {
        Expr::Binary(Box::new(left), op.into(), Box::new(right))
    }

    fn logical(left: Expr, op: TokenKind, right: Expr) -> Expr {
        Expr::Logical(Box::new(left), op.into(), Box::new(right))
    }

    fn unary(op: UnaryOp, expr: Expr) -> Expr {
        Expr::Unary(op, Box::new(expr))
    }

    test_parse_expr!(error parse_missing_operand, "1 +");

    test_parse_expr!(error parse_missing_left_operand, "* 2");

    test_parse_expr!(error parse_consecutive_literals, "1 2");

    test_parse_expr!(error parse_invalid_operator_sequence, "1 + * 2");

    test_parse_expr!(error parse_empty_expression, "");

    test_parse_expr!(
        parse_string,
        r#""hello world""#,
        Expr::String("hello world".to_string())
    );

    test_parse_expr!(
        parse_unary_minus,
        "-42",
        unary(UnaryOp::Minus, Expr::Int(42))
    );

    test_parse_expr!(
        parse_nested_unary,
        "--42",
        unary(UnaryOp::Minus, unary(UnaryOp::Minus, Expr::Int(42)))
    );

    test_parse_expr!(
        parse_not_and_minus,
        "!-42",
        unary(UnaryOp::Not, unary(UnaryOp::Minus, Expr::Int(42)))
    );

    test_parse_expr!(
        parse_addition,
        "1 + 2",
        binary(Expr::Int(1), TokenKind::Plus, Expr::Int(2))
    );

    test_parse_expr!(
        parse_addition_string,
        r#""a"+"b""#,
        binary(
            Expr::String("a".to_string()),
            TokenKind::Plus,
            Expr::String("b".to_string())
        )
    );

    test_parse_expr!(
        parse_multiplication,
        "2 * 3",
        binary(Expr::Int(2), TokenKind::Star, Expr::Int(3))
    );

    test_parse_expr!(
        parse_left_associativity,
        "10 - 5 - 2",
        binary(
            binary(Expr::Int(10), TokenKind::Minus, Expr::Int(5)),
            TokenKind::Minus,
            Expr::Int(2)
        )
    );

    test_parse_expr!(
        parse_operator_precedence,
        "1 + 2 * 3",
        binary(
            Expr::Int(1),
            TokenKind::Plus,
            binary(Expr::Int(2), TokenKind::Star, Expr::Int(3))
        )
    );

    test_parse_expr!(
        parse_operator_precedence_reverse,
        "1 * 2 + 3",
        binary(
            binary(Expr::Int(1), TokenKind::Star, Expr::Int(2)),
            TokenKind::Plus,
            Expr::Int(3)
        )
    );

    test_parse_expr!(
        parse_grouping,
        "(1 + 2) * 3",
        binary(
            Expr::Grouping(Box::new(binary(
                Expr::Int(1),
                TokenKind::Plus,
                Expr::Int(2)
            ))),
            TokenKind::Star,
            Expr::Int(3)
        )
    );

    test_parse_expr!(
        parse_grouping_overrides_precedence,
        "1 * (2 + 3)",
        binary(
            Expr::Int(1),
            TokenKind::Star,
            Expr::Grouping(Box::new(binary(
                Expr::Int(2),
                TokenKind::Plus,
                Expr::Int(3)
            )))
        )
    );

    test_parse_expr!(
        parse_nested_grouping,
        "((1 + 2))",
        Expr::Grouping(Box::new(Expr::Grouping(Box::new(binary(
            Expr::Int(1),
            TokenKind::Plus,
            Expr::Int(2)
        )))))
    );

    test_parse_expr!(error parse_invalid_group, "(1 + 2");

    test_parse_expr!(error parse_empty_group, "()");

    test_parse_expr!(error parse_extra_closing_paren, "(1 + 2))");

    test_parse_expr!(error parse_missing_inner_paren, "((1 + 2)");

    test_parse_expr!(parse_true_literal, "true", Expr::Boolean(true));

    test_parse_expr!(parse_false_literal, "false", Expr::Boolean(false));

    test_parse_expr!(parse_nil_literal, "nil", Expr::Nil);

    test_parse_expr!(parse_integer, "42", Expr::Int(42));

    test_parse_expr!(parse_float, "3.14", Expr::Float(3.14));

    test_parse_expr!(
        parse_unary_boolean,
        "!false",
        unary(UnaryOp::Not, Expr::Boolean(false))
    );

    test_parse_expr!(
        parse_comparison_greater_than,
        "3 > 2",
        binary(Expr::Int(3), TokenKind::Gt, Expr::Int(2))
    );

    test_parse_expr!(
        parse_comparison_precedence,
        "1 + 2 >= 3 * 4",
        binary(
            binary(Expr::Int(1), TokenKind::Plus, Expr::Int(2)),
            TokenKind::GtEq,
            binary(Expr::Int(3), TokenKind::Star, Expr::Int(4))
        )
    );

    test_parse_expr!(
        parse_comparison_chained,
        "1 < 2 <= 3",
        binary(
            binary(Expr::Int(1), TokenKind::Lt, Expr::Int(2)),
            TokenKind::LtEq,
            Expr::Int(3)
        )
    );

    test_parse_expr!(
        error parse_comparison_missing_operand,
        "1 >"
    );

    test_parse_expr!(
        parse_equality,
        "true == false",
        binary(Expr::Boolean(true), TokenKind::EqEq, Expr::Boolean(false))
    );

    test_parse_expr!(
        parse_no_equality,
        "true != false",
        binary(Expr::Boolean(true), TokenKind::BangEq, Expr::Boolean(false))
    );

    test_parse_expr!(
        parse_equality_precedence,
        "1 + 2 > 3 == false",
        binary(
            binary(
                binary(Expr::Int(1), TokenKind::Plus, Expr::Int(2)),
                TokenKind::Gt,
                Expr::Int(3)
            ),
            TokenKind::EqEq,
            Expr::Boolean(false)
        )
    );

    test_parse_expr!(
        parse_nested_equality_precedence,
        "1 + 2 > (3 * 4) == false",
        binary(
            binary(
                binary(Expr::Int(1), TokenKind::Plus, Expr::Int(2)),
                TokenKind::Gt,
                Expr::Grouping(Box::new(binary(
                    Expr::Int(3),
                    TokenKind::Star,
                    Expr::Int(4)
                )))
            ),
            TokenKind::EqEq,
            Expr::Boolean(false)
        )
    );

    test_parse_expr!(
        parse_equality_left_associativity,
        "1 == 2 != 3",
        binary(
            binary(Expr::Int(1), TokenKind::EqEq, Expr::Int(2)),
            TokenKind::BangEq,
            Expr::Int(3)
        )
    );

    test_parse_expr!(
        error parse_equality_missing_operand,
        "1 =="
    );

    test_parse_expr!(
        parse_logical_and,
        "true and false",
        logical(Expr::Boolean(true), TokenKind::KwAnd, Expr::Boolean(false))
    );

    test_parse_expr!(
        parse_logical_or,
        "true or false",
        logical(Expr::Boolean(true), TokenKind::KwOr, Expr::Boolean(false))
    );

    test_parse_expr!(
        parse_logical_precedence,
        "true or false and true",
        logical(
            Expr::Boolean(true),
            TokenKind::KwOr,
            logical(Expr::Boolean(false), TokenKind::KwAnd, Expr::Boolean(true))
        )
    );

    test_parse_expr!(
        error parse_logical_missing_operand,
        "true and"
    );

    test_parse_program!(
        parse_expression_statement,
        "42;",
        vec![Stmt::Expression(Expr::Int(42))]
    );

    test_parse_program!(
        parse_print_statement,
        "print 42;",
        vec![Stmt::Print(Expr::Int(42))]
    );

    test_parse_program!(
        parse_print_expression,
        "print 1 + 2;",
        vec![Stmt::Print(binary(
            Expr::Int(1),
            TokenKind::Plus,
            Expr::Int(2)
        ))]
    );

    test_parse_program!(
        parse_multiple_statements,
        "print 42; 10;",
        vec![Stmt::Print(Expr::Int(42)), Stmt::Expression(Expr::Int(10))]
    );

    test_parse_program!(parse_empty_program, "", vec![]);

    test_parse_program!(
        error parse_missing_semicolon,
        "print 42"
    );
}
