use std::collections::HashMap;

use crate::build::element as element_from;
use crate::error::Error;
use crate::value::Value;
use wig_ast::Definition;
use wig_ast::Expr;
use wig_ast::Kind;
use wig_ast::Operator;
use wig_ast::Parameter;
use wig_ast::Type;
use wig_elements::ELEMENTS;
use wig_elements::signature;
use wig_lex::Span;
use wig_prelude::INTRINSIC;
use wig_prelude::intrinsic;
use wig_tree::Align;
use wig_tree::Direction;
use wig_tree::Node;
use wig_tree::Size;

pub struct Program {
    definitions: HashMap<String, Definition>,
}

impl Program {
    pub fn new(given: Vec<Definition>) -> Result<Self, Error> {
        let mut definitions = HashMap::new();

        for definition in given {
            if definitions.contains_key(&definition.name) {
                return Err(Error::Duplicate {
                    span: definition.span,
                    name: definition.name,
                });
            }

            definitions.insert(definition.name.clone(), definition);
        }

        Ok(Self { definitions })
    }

    pub fn definitions(&self) -> &HashMap<String, Definition> {
        &self.definitions
    }

    pub fn signature(&self, name: &str) -> Option<&Type> {
        self.definitions
            .get(name)
            .and_then(|definition| definition.signature.as_ref())
    }

    pub fn names(&self) -> Vec<&str> {
        let mut names: Vec<&str> = self.definitions.keys().map(String::as_str).collect();
        names.sort_unstable();

        names
    }

    pub fn node(&self, entry: &str) -> Result<Node, Error> {
        let Some(definition) = self.definitions.get(entry) else {
            return Err(Error::NoEntry {
                name: entry.to_owned(),
            });
        };

        let value = self
            .eval(
                &definition.body,
                &mut Vec::new(),
                &mut vec![entry.to_owned()],
            )
            .map_err(|err| err.within(entry))?;

        match value {
            Value::Element(node) => Ok(*node),
            found => Err(Error::WrongType {
                span: definition.span,
                wanted: "a node",
                found: found.name(),
            }),
        }
    }

    fn eval(
        &self,
        expr: &Expr,
        locals: &mut Vec<(String, Value)>,
        running: &mut Vec<String>,
    ) -> Result<Value, Error> {
        match &expr.kind {
            Kind::Number(value) => Ok(Value::Number(*value)),
            Kind::Bool(value) => Ok(Value::Bool(*value)),
            Kind::Text(value) => Ok(Value::Text(value.clone())),
            Kind::Colour(value) => Ok(Value::Colour(*value)),
            Kind::Name(name) => self.name(name, expr.span, locals, running),
            Kind::Record(fields) => {
                let mut out = Vec::with_capacity(fields.len());

                for (name, value) in fields {
                    out.push((name.clone(), self.eval(value, locals, running)?));
                }

                Ok(Value::Record(out))
            }
            Kind::List(items) => Ok(Value::List(self.each(items, locals, running)?)),
            Kind::Field { record, name } => self.field(record, name, expr.span, locals, running),
            Kind::Apply { .. } => {
                let mut arguments = Vec::new();
                let function = spine(expr, &mut arguments);

                self.call(function, &arguments, expr.span, locals, running)
            }
            Kind::Binary {
                operator,
                left,
                right,
            } => self.binary(*operator, left, right, expr.span, locals, running),
            Kind::Negate(_) => Err(Error::Unknown {
                span: expr.span,
                name: "-".to_owned(),
            }),
            Kind::Not(inner) => Ok(Value::Bool(!self.boolean(inner, locals, running)?)),
            Kind::If {
                condition,
                then,
                otherwise,
            } => match self.boolean(condition, locals, running)? {
                true => self.eval(then, locals, running),
                false => self.eval(otherwise, locals, running),
            },
        }
    }

    fn binary(
        &self,
        operator: Operator,
        left: &Expr,
        right: &Expr,
        span: Span,
        locals: &mut Vec<(String, Value)>,
        running: &mut Vec<String>,
    ) -> Result<Value, Error> {
        match operator {
            Operator::And => Ok(Value::Bool(
                self.boolean(left, locals, running)? && self.boolean(right, locals, running)?,
            )),
            Operator::Or => Ok(Value::Bool(
                self.boolean(left, locals, running)? || self.boolean(right, locals, running)?,
            )),
            _ => Err(Error::Unknown {
                span,
                name: operator.to_string(),
            }),
        }
    }

    fn boolean(
        &self,
        expr: &Expr,
        locals: &mut Vec<(String, Value)>,
        running: &mut Vec<String>,
    ) -> Result<bool, Error> {
        match self.eval(expr, locals, running)? {
            Value::Bool(value) => Ok(value),
            found => Err(Error::WrongType {
                span: expr.span,
                wanted: "a boolean",
                found: found.name(),
            }),
        }
    }

    fn each(
        &self,
        items: &[Expr],
        locals: &mut Vec<(String, Value)>,
        running: &mut Vec<String>,
    ) -> Result<Vec<Value>, Error> {
        items
            .iter()
            .map(|item| self.eval(item, locals, running))
            .collect()
    }

    fn field(
        &self,
        record: &Expr,
        name: &str,
        span: Span,
        locals: &mut Vec<(String, Value)>,
        running: &mut Vec<String>,
    ) -> Result<Value, Error> {
        let found = self.eval(record, locals, running)?;

        let Value::Record(fields) = found else {
            return Err(Error::WrongType {
                span,
                wanted: "a record",
                found: found.name(),
            });
        };

        match fields.into_iter().find(|(field, _)| field == name) {
            Some((_, value)) => Ok(value),
            None => Err(Error::MissingArgument {
                span,
                field: name.to_owned(),
            }),
        }
    }

    fn name(
        &self,
        name: &str,
        span: Span,
        locals: &mut [(String, Value)],
        running: &mut Vec<String>,
    ) -> Result<Value, Error> {
        if let Some((_, value)) = locals.iter().rev().find(|(bound, _)| bound == name) {
            return Ok(value.clone());
        }

        if let Some(found) = intrinsic_named(name)
            && self.arity(name) == Some(0)
        {
            return self.intrinsic(found, Vec::new(), span, running);
        }

        if ELEMENTS.contains(&name) || intrinsic_named(name).is_some() {
            return Ok(Value::Function {
                name: name.to_owned(),
                given: Vec::new(),
            });
        }

        let Some(definition) = self.definitions.get(name) else {
            return Err(Error::Unknown {
                span,
                name: name.to_owned(),
            });
        };

        if !definition.parameters.is_empty() {
            return Ok(Value::Function {
                name: name.to_owned(),
                given: Vec::new(),
            });
        }

        if running.iter().any(|started| started == name) {
            return Err(Error::Cycle {
                name: name.to_owned(),
            });
        }

        running.push(name.to_owned());
        let value = self
            .eval(&definition.body, &mut Vec::new(), running)
            .and_then(|value| match &definition.signature {
                Some(signature) => self.complete(value, signature, running),
                None => Ok(value),
            });
        running.pop();

        value.map_err(|err| err.within(name))
    }

    fn call(
        &self,
        function: &Expr,
        arguments: &[&Expr],
        span: Span,
        locals: &mut Vec<(String, Value)>,
        running: &mut Vec<String>,
    ) -> Result<Value, Error> {
        let head = self.eval(function, locals, running)?;

        let values = arguments
            .iter()
            .map(|argument| self.eval(argument, locals, running))
            .collect::<Result<Vec<Value>, Error>>()?;

        self.apply(head, values, span, running)
    }

    fn apply(
        &self,
        head: Value,
        values: Vec<Value>,
        span: Span,
        running: &mut Vec<String>,
    ) -> Result<Value, Error> {
        let Value::Function { name, mut given } = head else {
            return Err(Error::NotCallable { span });
        };

        given.extend(values);

        let Some(arity) = self.arity(&name) else {
            return Err(Error::Unknown { span, name });
        };

        if given.len() < arity {
            return Ok(Value::Function { name, given });
        }

        let rest = given.split_off(arity);
        let result = self.invoke(name, given, span, running)?;

        match rest.is_empty() {
            true => Ok(result),
            false => self.apply(result, rest, span, running),
        }
    }

    fn arity(&self, name: &str) -> Option<usize> {
        if ELEMENTS.contains(&name) {
            return signature(name).map(|of| of.arguments().len());
        }

        if let Some(found) = intrinsic_named(name) {
            return intrinsic(found).map(|of| of.arguments().len());
        }

        self.definitions
            .get(name)
            .map(|definition| definition.parameters.len())
    }

    fn invoke(
        &self,
        name: String,
        values: Vec<Value>,
        span: Span,
        running: &mut Vec<String>,
    ) -> Result<Value, Error> {
        if let Some(found) = ELEMENTS.iter().find(|element| **element == name) {
            return self.element(found, values, span, running);
        }

        if let Some(found) = intrinsic_named(&name) {
            return self.intrinsic(found, values, span, running);
        }

        let Some(definition) = self.definitions.get(&name) else {
            return Err(Error::Unknown { span, name });
        };

        if running.contains(&name) {
            return Err(Error::Cycle { name });
        }

        let mut inner = Vec::new();
        let declared = definition
            .signature
            .as_ref()
            .map(Type::arguments)
            .unwrap_or_default();

        for (at, (parameter, value)) in definition.parameters.iter().zip(values).enumerate() {
            let value = match declared.get(at) {
                Some(of) => self
                    .complete(value, of, running)
                    .map_err(|err| err.within(&name))?,
                None => value,
            };

            bind(parameter, value, span, &mut inner)?;
        }

        running.push(name.clone());
        let value = self
            .eval(&definition.body, &mut inner, running)
            .and_then(|value| {
                match definition
                    .signature
                    .as_ref()
                    .and_then(|signature| signature.after(definition.parameters.len()))
                {
                    Some(result) => self.complete(value, result, running),
                    None => Ok(value),
                }
            });
        running.pop();

        value.map_err(|err| err.within(&name))
    }

    fn intrinsic(
        &self,
        name: &str,
        values: Vec<Value>,
        span: Span,
        running: &mut Vec<String>,
    ) -> Result<Value, Error> {
        let wrong = |found: &Value| Error::WrongType {
            span,
            wanted: "what the prelude passes",
            found: found.name(),
        };

        match (name, values.as_slice()) {
            ("same", [left, right]) => Ok(Value::Bool(same(left, right))),
            ("same_by", [function, Value::List(left), Value::List(right)]) => {
                if left.len() != right.len() {
                    return Ok(Value::Bool(false));
                }

                for (left, right) in left.iter().zip(right) {
                    let pair = vec![left.clone(), right.clone()];

                    match self.apply(function.clone(), pair, span, running)? {
                        Value::Bool(true) => {}
                        Value::Bool(false) => return Ok(Value::Bool(false)),
                        found => return Err(wrong(&found)),
                    }
                }

                Ok(Value::Bool(true))
            }
            ("less", [Value::Number(left), Value::Number(right)]) => Ok(Value::Bool(left < right)),
            ("before", [Value::Text(left), Value::Text(right)]) => Ok(Value::Bool(left < right)),
            ("divide", [Value::Number(_), Value::Number(right)]) if *right == 0.0 => {
                Err(Error::DivideByZero { span })
            }
            (operation, [Value::Number(left), Value::Number(right)]) => {
                Ok(Value::Number(match operation {
                    "add" => left + right,
                    "subtract" => left - right,
                    "multiply" => left * right,
                    _ => left / right,
                }))
            }
            ("negate", [Value::Number(value)]) => Ok(Value::Number(-value)),
            ("auto", []) => Ok(Value::Size(Size::Auto)),
            ("px", [Value::Number(size)]) => Ok(Value::Size(Size::Px(*size))),
            ("down", []) => Ok(Value::Direction(Direction::Down)),
            ("over", []) => Ok(Value::Direction(Direction::Over)),
            ("start", []) => Ok(Value::Align(Align::Start)),
            ("center", []) => Ok(Value::Align(Align::Center)),
            ("finish", []) => Ok(Value::Align(Align::Finish)),
            ("stretch", []) => Ok(Value::Align(Align::Stretch)),
            (_, values) => Err(match values.first() {
                Some(found) => wrong(found),
                None => Error::Unknown {
                    span,
                    name: name.to_owned(),
                },
            }),
        }
    }

    fn complete(
        &self,
        value: Value,
        declared: &Type,
        running: &mut Vec<String>,
    ) -> Result<Value, Error> {
        let (fields, mut given) = match (declared, value) {
            (Type::List(of), Value::List(items)) => {
                return items
                    .into_iter()
                    .map(|item| self.complete(item, of, running))
                    .collect::<Result<_, _>>()
                    .map(Value::List);
            }
            (Type::Record(fields, _), Value::Record(given)) => (fields, given),
            (_, value) => return Ok(value),
        };

        for field in fields {
            if let Some(at) = given.iter().position(|(name, _)| *name == field.name) {
                let value = std::mem::replace(&mut given[at].1, Value::Bool(false));
                given[at].1 = self.complete(value, &field.of, running)?;

                continue;
            }

            let Some(default) = &field.default else {
                continue;
            };

            let value = self.eval(default, &mut Vec::new(), running)?;
            let value = self.complete(value, &field.of, running)?;
            given.push((field.name.clone(), value));
        }

        Ok(Value::Record(given))
    }

    fn element(
        &self,
        element: &'static str,
        mut values: Vec<Value>,
        span: Span,
        running: &mut Vec<String>,
    ) -> Result<Value, Error> {
        let Some(Type::Function(attributes, _)) = signature(element) else {
            return Err(Error::Unknown {
                span,
                name: element.to_owned(),
            });
        };

        if values.is_empty() {
            return Err(Error::Arity {
                span,
                name: element.to_owned(),
                wanted: 1,
                found: 0,
            });
        }

        let given = self.complete(values.remove(0), &attributes, running)?;
        let children = (!values.is_empty()).then(|| values.remove(0));

        match given {
            Value::Record(fields) => Ok(Value::Element(Box::new(element_from(
                element, fields, children, span,
            )?))),
            found => Err(Error::WrongType {
                span,
                wanted: "a record",
                found: found.name(),
            }),
        }
    }
}

fn spine<'a>(expr: &'a Expr, arguments: &mut Vec<&'a Expr>) -> &'a Expr {
    match &expr.kind {
        Kind::Apply { function, argument } => {
            let head = spine(function, arguments);
            arguments.push(argument);

            head
        }
        _ => expr,
    }
}

fn bind(
    parameter: &Parameter,
    value: Value,
    span: Span,
    out: &mut Vec<(String, Value)>,
) -> Result<(), Error> {
    let fields = match parameter {
        Parameter::Name(name) => {
            out.push((name.text.clone(), value));

            return Ok(());
        }
        Parameter::Fields(fields) => fields,
    };

    let Value::Record(given) = value else {
        return Err(Error::WrongType {
            span,
            wanted: "a record",
            found: value.name(),
        });
    };

    for field in fields {
        let Some((_, value)) = given.iter().find(|(name, _)| *name == field.text) else {
            return Err(Error::MissingArgument {
                span,
                field: field.text.clone(),
            });
        };

        out.push((field.text.clone(), value.clone()));
    }

    Ok(())
}

fn intrinsic_named(name: &str) -> Option<&str> {
    name.strip_prefix(INTRINSIC)?.strip_prefix("::")
}

fn same(left: &Value, right: &Value) -> bool {
    match (left, right) {
        (Value::List(left), Value::List(right)) => {
            left.len() == right.len()
                && left
                    .iter()
                    .zip(right)
                    .all(|(left, right)| same(left, right))
        }
        (left, right) => left == right,
    }
}
