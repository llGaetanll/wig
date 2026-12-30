use crate::error::Error;
use wig_ast::Alias;
use wig_ast::Class;
use wig_ast::Constraint;
use wig_ast::Definition;
use wig_ast::Expr;
use wig_ast::Impl;
use wig_ast::Item;
use wig_ast::Kind;
use wig_ast::Method;
use wig_ast::Name;
use wig_ast::Operator;
use wig_ast::Parameter;
use wig_ast::Type;
use wig_ast::TypeField;
use wig_lex::Span;
use wig_lex::Spanned;
use wig_lex::Token;

pub struct Parser {
    tokens: Vec<Spanned>,
    at: usize,
}

impl Parser {
    pub fn new(mut tokens: Vec<Spanned>) -> Self {
        tokens.retain(|spanned| !spanned.token.is_comment());

        Self { tokens, at: 0 }
    }

    pub fn items(&mut self) -> Result<Vec<Item>, Error> {
        let mut out = Vec::new();

        while self.peek().is_some() {
            let span = self.span();
            let public = self.eat(&Token::Pub);

            let item = match self.peek() {
                Some(Token::Type) => Item::Alias(self.alias(span, public)?),
                Some(Token::Class) => Item::Class(self.class(span, public)?),
                Some(Token::Impl) if public => return Err(Error::PublicImpl { span }),
                Some(Token::Impl) => Item::Impl(self.implementation(span)?),
                _ => Item::Definition(self.definition(span, public)?),
            };

            out.push(item);
        }

        Ok(out)
    }

    fn definition(&mut self, span: Span, public: bool) -> Result<Definition, Error> {
        if !self.signature_ahead() {
            return self.equation(span, public, None);
        }

        let name = self.name()?;

        if public {
            return Err(Error::PublicSignature { span, name });
        }

        self.expect(&Token::Colon)?;
        let (constraints, signature) = self.signature()?;

        let equation = self.span();
        let public = self.eat(&Token::Pub);

        if self.peek() != Some(&Token::Let) {
            return Err(Error::NoEquation { span, name });
        }

        let definition = self.equation(equation, public, Some((constraints, signature)))?;

        if definition.name != name {
            return Err(Error::NoEquation { span, name });
        }

        Ok(Definition {
            span: span.to(definition.span),
            ..definition
        })
    }

    fn equation(
        &mut self,
        span: Span,
        public: bool,
        declared: Option<(Vec<Constraint>, Type)>,
    ) -> Result<Definition, Error> {
        self.expect(&Token::Let)?;
        let site = self.span();
        let name = self.name()?;

        if self.peek() == Some(&Token::Colon) {
            return Err(Error::LetSignature { span, name });
        }

        let parameters = self.parameters()?;
        self.expect(&Token::Equals)?;
        let body = self.expression()?;
        let (constraints, signature) = match declared {
            Some((constraints, signature)) => (constraints, Some(signature)),
            None => (Vec::new(), None),
        };

        Ok(Definition {
            name,
            site,
            public,
            constraints,
            signature,
            parameters,
            body,
            span: span.to(self.ended()),
        })
    }

    fn alias(&mut self, span: Span, public: bool) -> Result<Alias, Error> {
        self.expect(&Token::Type)?;
        let site = self.span();
        let name = self.type_name("a type's name, which starts with a capital")?;
        self.expect(&Token::Equals)?;
        let of = self.type_expression()?;

        Ok(Alias {
            name,
            site,
            public,
            of,
            span: span.to(self.ended()),
        })
    }

    fn class(&mut self, span: Span, public: bool) -> Result<Class, Error> {
        self.expect(&Token::Class)?;
        let site = self.span();
        let name = self.type_name("a class")?;
        let var = self.name()?;
        self.expect(&Token::Where)?;

        let mut methods = Vec::new();
        let mut defaults = Vec::new();

        while !self.eat(&Token::End) {
            let start = self.span();

            if self.eat(&Token::Pub) {
                return Err(Error::PublicMember { span: start });
            }

            if !self.signature_ahead() {
                defaults.push(self.equation(start, false, None)?);
                continue;
            }

            let site = self.span();
            let name = self.name()?;
            self.expect(&Token::Colon)?;
            let signature = self.type_expression()?;

            methods.push(Method {
                name,
                site,
                signature,
                span: start.to(self.ended()),
            });
        }

        Ok(Class {
            name,
            site,
            public,
            var,
            methods,
            defaults,
            span: span.to(self.ended()),
        })
    }

    fn implementation(&mut self, span: Span) -> Result<Impl, Error> {
        self.expect(&Token::Impl)?;
        let context = self.context()?;
        let site = self.span();
        let class = self.type_path("a class")?;
        self.expect(&Token::For)?;
        let head = self.type_expression()?;
        self.expect(&Token::Where)?;

        let mut methods = Vec::new();

        while !self.eat(&Token::End) {
            let start = self.span();

            if self.eat(&Token::Pub) {
                return Err(Error::PublicMember { span: start });
            }

            methods.push(self.equation(start, false, None)?);
        }

        Ok(Impl {
            context,
            class,
            site,
            head,
            methods,
            span: span.to(self.ended()),
        })
    }

    fn signature(&mut self) -> Result<(Vec<Constraint>, Type), Error> {
        let constraints = self.context()?;

        Ok((constraints, self.type_expression()?))
    }

    fn context(&mut self) -> Result<Vec<Constraint>, Error> {
        if !self.context_ahead() {
            return Ok(Vec::new());
        }

        let grouped = self.eat(&Token::OpenParen);
        let mut out = vec![self.constraint()?];

        if grouped {
            while self.eat(&Token::Comma) {
                out.push(self.constraint()?);
            }

            self.expect(&Token::CloseParen)?;
        }

        self.expect(&Token::FatArrow)?;

        Ok(out)
    }

    fn context_ahead(&self) -> bool {
        let mut ahead = usize::from(self.peek() == Some(&Token::OpenParen));

        while matches!(self.look(ahead), Some(Token::Identifier(_)))
            && matches!(self.look(ahead + 1), Some(Token::DoubleColon))
        {
            ahead += 2;
        }

        let starts = matches!(self.look(ahead), Some(Token::TypeIdentifier(_)))
            && matches!(self.look(ahead + 1), Some(Token::Identifier(_)));

        if !starts {
            return false;
        }

        let mut ahead = ahead + 2;

        if self.peek() == Some(&Token::OpenParen) {
            while !matches!(self.look(ahead), Some(Token::CloseParen) | None) {
                ahead += 1;
            }

            ahead += 1;
        }

        self.look(ahead) == Some(&Token::FatArrow)
    }

    fn constraint(&mut self) -> Result<Constraint, Error> {
        let span = self.span();
        let class = self.type_path("a class")?;
        let var = self.name()?;

        Ok(Constraint {
            class,
            var,
            span: span.to(self.ended()),
        })
    }

    fn type_path(&mut self, wanted: &str) -> Result<String, Error> {
        let mut path = String::new();

        while matches!(self.peek(), Some(Token::Identifier(_))) {
            path.push_str(&self.name()?);
            self.expect(&Token::DoubleColon)?;
            path.push_str("::");
        }

        path.push_str(&self.type_name(wanted)?);

        Ok(path)
    }

    fn type_name(&mut self, wanted: &str) -> Result<String, Error> {
        let span = self.span();

        match self.take(wanted)? {
            Token::TypeIdentifier(name) => Ok(name),
            found => Err(Error::Unexpected {
                span,
                wanted: wanted.into(),
                found: found.to_string(),
            }),
        }
    }

    fn type_expression(&mut self) -> Result<Type, Error> {
        let left = self.type_atom()?;

        if self.eat(&Token::Arrow) {
            let right = self.type_expression()?;

            return Ok(Type::Function(Box::new(left), Box::new(right)));
        }

        Ok(left)
    }

    fn type_atom(&mut self) -> Result<Type, Error> {
        let span = self.span();

        match self.peek() {
            Some(Token::OpenBracket) => {
                self.at += 1;
                let of = self.type_expression()?;
                self.expect(&Token::CloseBracket)?;

                Ok(Type::List(Box::new(of)))
            }
            Some(Token::OpenParen) => {
                self.at += 1;
                let inner = self.type_expression()?;
                self.expect(&Token::CloseParen)?;

                Ok(inner)
            }
            Some(Token::OpenBrace) => self.record_type(),
            Some(Token::Identifier(_)) if self.look(1) == Some(&Token::DoubleColon) => {
                Ok(Type::Name(self.type_path("a type")?))
            }
            _ => match self.take("a type")? {
                Token::TypeIdentifier(name) => Ok(Type::Name(name)),
                Token::Identifier(name) => Ok(Type::Var(name)),
                found => Err(Error::Unexpected {
                    span,
                    wanted: "a type".into(),
                    found: found.to_string(),
                }),
            },
        }
    }

    fn record_type(&mut self) -> Result<Type, Error> {
        self.expect(&Token::OpenBrace)?;
        let mut fields = Vec::new();

        while !self.eat(&Token::CloseBrace) {
            if self.eat(&Token::Pipe) {
                let rest = self.name()?;
                self.expect(&Token::CloseBrace)?;

                return Ok(Type::Record(fields, Some(rest)));
            }

            let name = self.name()?;
            self.expect(&Token::Colon)?;
            let of = self.type_expression()?;

            let default = if self.eat(&Token::Equals) {
                Some(self.expression()?)
            } else {
                None
            };

            fields.push(TypeField { name, of, default });

            if !self.eat(&Token::Comma) {
                if self.eat(&Token::Pipe) {
                    let rest = self.name()?;
                    self.expect(&Token::CloseBrace)?;

                    return Ok(Type::Record(fields, Some(rest)));
                }

                self.expect(&Token::CloseBrace)?;
                break;
            }
        }

        Ok(Type::Record(fields, None))
    }

    fn parameters(&mut self) -> Result<Vec<Parameter>, Error> {
        let mut out = Vec::new();

        while matches!(self.peek(), Some(Token::Identifier(_) | Token::OpenBrace)) {
            out.push(self.parameter()?);
        }

        Ok(out)
    }

    fn parameter(&mut self) -> Result<Parameter, Error> {
        if !self.eat(&Token::OpenBrace) {
            return Ok(Parameter::Name(self.named()?));
        }

        let mut fields = vec![self.named()?];

        while self.eat(&Token::Comma) {
            if self.peek() == Some(&Token::CloseBrace) {
                break;
            }

            fields.push(self.named()?);
        }

        self.expect(&Token::CloseBrace)?;

        Ok(Parameter::Fields(fields))
    }

    fn expression(&mut self) -> Result<Expr, Error> {
        if self.peek() == Some(&Token::If) {
            return self.condition();
        }

        self.or()
    }

    fn condition(&mut self) -> Result<Expr, Error> {
        let span = self.span();
        self.expect(&Token::If)?;
        let condition = self.expression()?;
        self.expect(&Token::Then)?;
        let then = self.expression()?;
        self.expect(&Token::Else)?;
        let otherwise = self.expression()?;

        Ok(Expr {
            kind: Kind::If {
                condition: Box::new(condition),
                then: Box::new(then),
                otherwise: Box::new(otherwise),
            },
            span: span.to(self.ended()),
        })
    }

    fn or(&mut self) -> Result<Expr, Error> {
        let mut left = self.and()?;

        while self.eat(&Token::OrOr) {
            left = binary(Operator::Or, left, self.and()?);
        }

        Ok(left)
    }

    fn and(&mut self) -> Result<Expr, Error> {
        let mut left = self.comparison()?;

        while self.eat(&Token::AndAnd) {
            left = binary(Operator::And, left, self.comparison()?);
        }

        Ok(left)
    }

    fn comparison(&mut self) -> Result<Expr, Error> {
        let left = self.sum()?;

        let Some(operator) = self.comparator() else {
            return Ok(left);
        };

        self.at += 1;
        let compared = binary(operator, left, self.sum()?);

        if self.comparator().is_some() {
            return Err(Error::Chained { span: self.span() });
        }

        Ok(compared)
    }

    fn comparator(&self) -> Option<Operator> {
        match self.peek()? {
            Token::EqualEqual => Some(Operator::Equal),
            Token::BangEqual => Some(Operator::NotEqual),
            Token::Less => Some(Operator::Less),
            Token::LessEqual => Some(Operator::LessEqual),
            Token::Greater => Some(Operator::Greater),
            Token::GreaterEqual => Some(Operator::GreaterEqual),
            _ => None,
        }
    }

    fn sum(&mut self) -> Result<Expr, Error> {
        let mut left = self.product()?;

        loop {
            let operator = match self.peek() {
                Some(Token::Plus) => Operator::Add,
                Some(Token::Minus) => Operator::Subtract,
                _ => return Ok(left),
            };

            self.at += 1;
            left = binary(operator, left, self.product()?);
        }
    }

    fn product(&mut self) -> Result<Expr, Error> {
        let mut left = self.negated()?;

        loop {
            let operator = match self.peek() {
                Some(Token::Star) => Operator::Multiply,
                Some(Token::Slash) => Operator::Divide,
                _ => return Ok(left),
            };

            self.at += 1;
            left = binary(operator, left, self.negated()?);
        }
    }

    fn negated(&mut self) -> Result<Expr, Error> {
        let span = self.span();

        if self.eat(&Token::Minus) {
            let inner = self.negated()?;

            return Ok(Expr {
                kind: Kind::Negate(Box::new(inner)),
                span: span.to(self.ended()),
            });
        }

        if self.eat(&Token::Bang) {
            let inner = self.negated()?;

            return Ok(Expr {
                kind: Kind::Not(Box::new(inner)),
                span: span.to(self.ended()),
            });
        }

        self.applied()
    }

    fn applied(&mut self) -> Result<Expr, Error> {
        let mut left = self.atom()?;

        while self.starts_atom() {
            let argument = self.atom()?;
            let span = left.span.to(argument.span);

            left = Expr {
                kind: Kind::Apply {
                    function: Box::new(left),
                    argument: Box::new(argument),
                },
                span,
            };
        }

        Ok(left)
    }

    fn signature_ahead(&self) -> bool {
        matches!(self.peek(), Some(Token::Identifier(_)))
            && matches!(self.look(1), Some(Token::Colon))
    }

    fn starts_atom(&self) -> bool {
        if self.signature_ahead() {
            return false;
        }

        matches!(
            self.peek(),
            Some(
                Token::Identifier(_)
                    | Token::True
                    | Token::False
                    | Token::Number(_)
                    | Token::Text(_)
                    | Token::Colour(_)
                    | Token::OpenBrace
                    | Token::OpenBracket
                    | Token::OpenParen
            )
        )
    }

    fn atom(&mut self) -> Result<Expr, Error> {
        let mut left = self.simple()?;

        while self.eat(&Token::Dot) {
            let from = left.span;
            let name = self.name()?;

            left = Expr {
                kind: Kind::Field {
                    record: Box::new(left),
                    name,
                },
                span: from.to(self.ended()),
            };
        }

        Ok(left)
    }

    fn simple(&mut self) -> Result<Expr, Error> {
        let span = self.span();

        match self.peek() {
            Some(Token::OpenBrace) => self.record(),
            Some(Token::OpenBracket) => self.list(),
            Some(Token::OpenParen) => self.grouped(),
            _ => {
                let kind = match self.take("an expression")? {
                    Token::Number(value) => Kind::Number(value),
                    Token::True => Kind::Bool(true),
                    Token::False => Kind::Bool(false),
                    Token::Text(value) => Kind::Text(value),
                    Token::Colour(value) => Kind::Colour(value),
                    Token::Identifier(name) => Kind::Name(self.path(name)?),
                    found => {
                        return Err(Error::Unexpected {
                            span,
                            wanted: "an expression".into(),
                            found: found.to_string(),
                        });
                    }
                };

                Ok(Expr {
                    kind,
                    span: span.to(self.ended()),
                })
            }
        }
    }

    fn record(&mut self) -> Result<Expr, Error> {
        let span = self.span();
        self.expect(&Token::OpenBrace)?;
        let mut fields = Vec::new();

        while !self.eat(&Token::CloseBrace) {
            let span = self.span();
            let name = self.name()?;

            let value = if self.eat(&Token::Equals) {
                self.expression()?
            } else {
                Expr {
                    kind: Kind::Name(name.clone()),
                    span,
                }
            };

            fields.push((name, value));

            if !self.eat(&Token::Comma) {
                self.expect(&Token::CloseBrace)?;
                break;
            }
        }

        Ok(Expr {
            kind: Kind::Record(fields),
            span: span.to(self.ended()),
        })
    }

    fn list(&mut self) -> Result<Expr, Error> {
        let span = self.span();
        self.expect(&Token::OpenBracket)?;
        let mut items = Vec::new();

        while !self.eat(&Token::CloseBracket) {
            items.push(self.expression()?);

            if !self.eat(&Token::Comma) {
                self.expect(&Token::CloseBracket)?;
                break;
            }
        }

        Ok(Expr {
            kind: Kind::List(items),
            span: span.to(self.ended()),
        })
    }

    fn grouped(&mut self) -> Result<Expr, Error> {
        self.expect(&Token::OpenParen)?;
        let inner = self.expression()?;
        self.expect(&Token::CloseParen)?;

        Ok(inner)
    }

    fn path(&mut self, first: String) -> Result<String, Error> {
        let mut path = first;

        while self.eat(&Token::DoubleColon) {
            path.push_str("::");
            path.push_str(&self.name()?);
        }

        Ok(path)
    }

    fn named(&mut self) -> Result<Name, Error> {
        let span = self.span();
        let text = self.name()?;

        Ok(Name { text, span })
    }

    fn name(&mut self) -> Result<String, Error> {
        let span = self.span();

        match self.take("a name")? {
            Token::Identifier(name) => Ok(name),
            found => Err(Error::Unexpected {
                span,
                wanted: "a name".into(),
                found: found.to_string(),
            }),
        }
    }

    fn peek(&self) -> Option<&Token> {
        self.look(0)
    }

    fn look(&self, ahead: usize) -> Option<&Token> {
        self.tokens
            .get(self.at + ahead)
            .map(|spanned| &spanned.token)
    }

    fn ended(&self) -> Span {
        self.tokens
            .get(self.at.saturating_sub(1))
            .or_else(|| self.tokens.last())
            .map(|spanned| spanned.span)
            .unwrap_or_default()
    }

    fn span(&self) -> Span {
        self.tokens
            .get(self.at)
            .or_else(|| self.tokens.last())
            .map(|spanned| spanned.span)
            .unwrap_or_default()
    }

    fn take(&mut self, wanted: &str) -> Result<Token, Error> {
        match self.tokens.get(self.at) {
            Some(spanned) => {
                self.at += 1;

                Ok(spanned.token.clone())
            }
            None => Err(Error::UnexpectedEnd {
                span: Span::at(self.ended().end),
                wanted: wanted.to_owned(),
            }),
        }
    }

    fn eat(&mut self, token: &Token) -> bool {
        if self.peek() == Some(token) {
            self.at += 1;

            return true;
        }

        false
    }

    fn expect(&mut self, token: &Token) -> Result<(), Error> {
        let span = self.span();

        if self.eat(token) {
            return Ok(());
        }

        Err(Error::Unexpected {
            span,
            wanted: token.to_string(),
            found: self
                .peek()
                .map_or_else(|| "the end of the file".to_owned(), Token::to_string),
        })
    }
}

fn binary(operator: Operator, left: Expr, right: Expr) -> Expr {
    let span = left.span.to(right.span);

    Expr {
        kind: Kind::Binary {
            operator,
            left: Box::new(left),
            right: Box::new(right),
        },
        span,
    }
}

#[cfg(test)]
mod tests {
    use crate::parser::Parser;
    use wig_lex::Lexer;

    #[test]
    fn a_span_reaches_the_end_of_what_it_covers() {
        let source = "main : Node\nlet main = box { id = \"root\" } []";
        let tokens = Lexer::new(source).tokens().expect("the source lexes");
        let items = Parser::new(tokens).items().expect("it parses");
        let span = items[0].span();

        assert_eq!((span.start.line, span.start.column), (1, 1));
        assert_eq!((span.end.line, span.end.column), (2, 34));
    }
}
