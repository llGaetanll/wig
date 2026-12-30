use std::collections::HashMap;
use std::collections::HashSet;

use wig_ast::Constraint;
use wig_ast::Expr;
use wig_ast::Kind;
use wig_ast::Type;
use wig_ast::TypeField;
use wig_ast::context as context_of;
use wig_lex::Span;
use wig_prelude::INTRINSIC;
use wig_prelude::MODULE as PRELUDE;

use crate::checker::display_class;

use crate::clash::Clash;
use crate::field::Field;
use crate::row::Row;
use crate::scheme::Scheme;
use crate::ty::Ty;

const TYPE_NAMES: &str = "abcdefghijklmnopq";
const ROW_NAMES: &str = "rstuvwxyz";

#[derive(Debug, Default)]
pub struct Solver {
    types: Vec<Option<Ty>>,
    rows: Vec<Option<Row>>,
    rigid: HashMap<usize, String>,
    rigid_rows: HashMap<usize, String>,
}

impl Solver {
    pub fn fresh(&mut self) -> Ty {
        self.types.push(None);

        Ty::Var(self.types.len() - 1)
    }

    pub fn fresh_row(&mut self) -> usize {
        self.rows.push(None);

        self.rows.len() - 1
    }

    pub fn rigid(&mut self, name: &str) -> Ty {
        let id = self.types.len();
        self.types.push(None);
        self.rigid.insert(id, name.to_owned());

        Ty::Var(id)
    }

    pub fn rigid_row(&mut self, name: &str) -> usize {
        let id = self.fresh_row();
        self.rigid_rows.insert(id, name.to_owned());

        id
    }

    pub fn shallow(&self, ty: &Ty) -> Ty {
        let mut ty = ty.clone();

        while let Ty::Var(id) = ty {
            match &self.types[id] {
                Some(bound) => ty = bound.clone(),
                None => break,
            }
        }

        ty
    }

    pub fn flatten(&self, row: &Row) -> Row {
        let mut fields = row.fields.clone();
        let mut rest = row.rest;

        while let Some(id) = rest {
            match &self.rows[id] {
                Some(bound) => {
                    fields.extend(bound.fields.iter().cloned());
                    rest = bound.rest;
                }
                None => break,
            }
        }

        Row { fields, rest }
    }

    pub fn resolve(&self, ty: &Ty) -> Ty {
        match self.shallow(ty) {
            Ty::Function(from, to) => {
                Ty::Function(Box::new(self.resolve(&from)), Box::new(self.resolve(&to)))
            }
            Ty::List(of) => Ty::List(Box::new(self.resolve(&of))),
            Ty::Record(row) => {
                let row = self.flatten(&row);
                let fields = row
                    .fields
                    .into_iter()
                    .map(|(name, field)| {
                        let of = self.resolve(&field.of);

                        (name, Field { of, ..field })
                    })
                    .collect();

                Ty::Record(Row {
                    fields,
                    rest: row.rest,
                })
            }
            found => found,
        }
    }

    pub fn unify(&mut self, wanted: &Ty, found: &Ty) -> Result<(), Clash> {
        let wanted = self.shallow(wanted);
        let found = self.shallow(found);

        match (wanted, found) {
            (Ty::Var(left), Ty::Var(right)) if left == right => Ok(()),
            (Ty::Var(id), other) if !self.rigid.contains_key(&id) => self.bind(id, other),
            (other, Ty::Var(id)) if !self.rigid.contains_key(&id) => self.bind(id, other),
            (Ty::Name(left), Ty::Name(right)) if left == right => Ok(()),
            (Ty::Function(from, to), Ty::Function(given, gives)) => {
                self.unify(&from, &given)?;

                self.unify(&to, &gives)
            }
            (Ty::List(left), Ty::List(right)) => self.unify(&left, &right),
            (Ty::Record(left), Ty::Record(right)) => self.rows(&left, &right),
            (wanted, found) => Err(Clash::Mismatch(wanted, found)),
        }
    }

    fn rows(&mut self, wanted: &Row, found: &Row) -> Result<(), Clash> {
        let wanted = self.flatten(wanted);
        let found = self.flatten(found);

        for (name, field) in &wanted.fields {
            if let Some(other) = found.field(name) {
                let other = other.of.clone();
                self.unify(&field.of, &other)?;
            }
        }

        let only_wanted = missing_from(&wanted, &found);
        let only_found = missing_from(&found, &wanted);
        let mismatch = || Clash::Mismatch(Ty::Record(wanted.clone()), Ty::Record(found.clone()));

        match (wanted.rest, found.rest) {
            (None, None) => match (only_found.first(), only_wanted.first()) {
                (Some((name, _)), _) => Err(Clash::Extra(name.clone())),
                (None, Some((name, _))) => Err(Clash::Missing(name.clone())),
                (None, None) => Ok(()),
            },
            (None, Some(rest)) => match only_found.first() {
                Some((name, _)) => Err(Clash::Extra(name.clone())),
                None => self
                    .bind_row(rest, Row::closed(only_wanted))
                    .map_err(|_| mismatch()),
            },
            (Some(rest), None) => match only_wanted.first() {
                Some((name, _)) => Err(Clash::Missing(name.clone())),
                None => self
                    .bind_row(rest, Row::closed(only_found))
                    .map_err(|_| mismatch()),
            },
            (Some(left), Some(right)) if left == right => {
                match only_wanted.is_empty() && only_found.is_empty() {
                    true => Ok(()),
                    false => Err(Clash::Recursive),
                }
            }
            (Some(left), Some(right)) if self.rigid_rows.contains_key(&left) => {
                match only_found.is_empty() {
                    true => self.bind_row(
                        right,
                        Row {
                            fields: only_wanted,
                            rest: Some(left),
                        },
                    ),
                    false => Err(mismatch()),
                }
            }
            (Some(left), Some(right)) if self.rigid_rows.contains_key(&right) => {
                match only_wanted.is_empty() {
                    true => self.bind_row(
                        left,
                        Row {
                            fields: only_found,
                            rest: Some(right),
                        },
                    ),
                    false => Err(mismatch()),
                }
            }
            (Some(left), Some(right)) => {
                let rest = self.fresh_row();
                self.bind_row(
                    left,
                    Row {
                        fields: only_found,
                        rest: Some(rest),
                    },
                )?;

                self.bind_row(
                    right,
                    Row {
                        fields: only_wanted,
                        rest: Some(rest),
                    },
                )
            }
        }
    }

    fn bind(&mut self, id: usize, ty: Ty) -> Result<(), Clash> {
        let mut types = Vec::new();
        self.free(&ty, &mut types, &mut Vec::new());

        if types.contains(&id) {
            return Err(Clash::Recursive);
        }

        self.types[id] = Some(ty);

        Ok(())
    }

    fn bind_row(&mut self, id: usize, row: Row) -> Result<(), Clash> {
        if self.rigid_rows.contains_key(&id) {
            return Err(Clash::Mismatch(
                Ty::Record(Row {
                    fields: Vec::new(),
                    rest: Some(id),
                }),
                Ty::Record(row),
            ));
        }

        let mut rows = Vec::new();
        self.free(&Ty::Record(row.clone()), &mut Vec::new(), &mut rows);

        if rows.contains(&id) {
            return Err(Clash::Recursive);
        }

        self.rows[id] = Some(row);

        Ok(())
    }

    fn free(&self, ty: &Ty, types: &mut Vec<usize>, rows: &mut Vec<usize>) {
        match self.resolve(ty) {
            Ty::Var(id) => {
                if !types.contains(&id) {
                    types.push(id);
                }
            }
            Ty::Name(_) => {}
            Ty::Function(from, to) => {
                self.free(&from, types, rows);
                self.free(&to, types, rows);
            }
            Ty::List(of) => self.free(&of, types, rows),
            Ty::Record(row) => {
                for (_, field) in &row.fields {
                    self.free(&field.of, types, rows);
                }

                if let Some(rest) = row.rest
                    && !rows.contains(&rest)
                {
                    rows.push(rest);
                }
            }
        }
    }

    pub fn generalize(&self, ty: &Ty) -> Scheme {
        let mut types = Vec::new();
        let mut rows = Vec::new();
        self.free(ty, &mut types, &mut rows);

        types.retain(|id| !self.rigid.contains_key(id));
        rows.retain(|id| !self.rigid_rows.contains_key(id));

        Scheme {
            types,
            rows,
            constraints: Vec::new(),
            ty: self.resolve(ty),
        }
    }

    pub fn instantiate(&mut self, scheme: &Scheme) -> Ty {
        self.instantiated(scheme).0
    }

    pub fn instantiated(&mut self, scheme: &Scheme) -> (Ty, HashMap<usize, Ty>) {
        let types: HashMap<usize, Ty> = scheme.types.iter().map(|id| (*id, self.fresh())).collect();
        let rows: HashMap<usize, usize> = scheme
            .rows
            .iter()
            .map(|id| (*id, self.fresh_row()))
            .collect();

        (substitute(&scheme.ty, &types, &rows), types)
    }

    pub fn rigid_name(&self, id: usize) -> Option<&str> {
        self.rigid.get(&id).map(String::as_str)
    }

    pub fn show(&self, ty: &Ty) -> String {
        self.show_constrained(ty, &[])
    }

    pub fn show_constrained(&self, ty: &Ty, constraints: &[(String, usize)]) -> String {
        let resolved = self.resolve(ty);
        let mut types = Vec::new();
        let mut rows = Vec::new();
        self.free(&resolved, &mut types, &mut rows);

        let taken: HashSet<&str> = types
            .iter()
            .filter_map(|id| self.rigid.get(id))
            .chain(rows.iter().filter_map(|id| self.rigid_rows.get(id)))
            .map(String::as_str)
            .collect();
        let names = |ids: &[usize], rigid: &HashMap<usize, String>, pool: &str| {
            let mut spare = pool
                .chars()
                .map(String::from)
                .filter(|name| !taken.contains(name.as_str()));

            ids.iter()
                .map(|id| match rigid.get(id) {
                    Some(name) => (*id, name.clone()),
                    None => (*id, spare.next().unwrap_or_else(|| format!("t{id}"))),
                })
                .collect::<HashMap<usize, String>>()
        };

        let types = names(&types, &self.rigid, TYPE_NAMES);
        let rows = names(&rows, &self.rigid_rows, ROW_NAMES);
        let context: Vec<Constraint> = constraints
            .iter()
            .map(|(class, var)| Constraint {
                class: display_class(class).to_owned(),
                var: match self.shallow(&Ty::Var(*var)) {
                    Ty::Var(id) => types.get(&id).cloned().unwrap_or_default(),
                    found => written(&found, &types, &rows).to_string(),
                },
                span: Span::default(),
            })
            .collect();

        format!(
            "{}{}",
            context_of(&context),
            written(&resolved, &types, &rows)
        )
    }
}

fn missing_from(row: &Row, other: &Row) -> Vec<(String, Field)> {
    row.fields
        .iter()
        .filter(|(name, _)| other.field(name).is_none())
        .cloned()
        .collect()
}

fn substitute(ty: &Ty, types: &HashMap<usize, Ty>, rows: &HashMap<usize, usize>) -> Ty {
    match ty {
        Ty::Var(id) => types.get(id).cloned().unwrap_or(Ty::Var(*id)),
        Ty::Name(_) => ty.clone(),
        Ty::Function(from, to) => Ty::Function(
            Box::new(substitute(from, types, rows)),
            Box::new(substitute(to, types, rows)),
        ),
        Ty::List(of) => Ty::List(Box::new(substitute(of, types, rows))),
        Ty::Record(row) => Ty::Record(Row {
            fields: row
                .fields
                .iter()
                .map(|(name, field)| {
                    let of = substitute(&field.of, types, rows);

                    (
                        name.clone(),
                        Field {
                            of,
                            default: field.default.clone(),
                        },
                    )
                })
                .collect(),
            rest: row
                .rest
                .map(|rest| rows.get(&rest).copied().unwrap_or(rest)),
        }),
    }
}

fn written(ty: &Ty, types: &HashMap<usize, String>, rows: &HashMap<usize, String>) -> Type {
    match ty {
        Ty::Name(name) => Type::Name(name.clone()),
        Ty::Var(id) => Type::Var(types.get(id).cloned().unwrap_or_default()),
        Ty::Function(from, to) => Type::Function(
            Box::new(written(from, types, rows)),
            Box::new(written(to, types, rows)),
        ),
        Ty::List(of) => Type::List(Box::new(written(of, types, rows))),
        Ty::Record(row) => Type::Record(
            row.fields
                .iter()
                .map(|(name, field)| TypeField {
                    name: name.clone(),
                    of: written(&field.of, types, rows),
                    default: field.default.as_ref().map(bare),
                })
                .collect(),
            row.rest
                .map(|rest| rows.get(&rest).cloned().unwrap_or_default()),
        ),
    }
}

fn bare(default: &Expr) -> Expr {
    let mut default = default.clone();

    if let Kind::Name(name) = &mut default.kind
        && let Some((INTRINSIC | PRELUDE, last)) = name.rsplit_once("::")
    {
        *name = last.to_owned();
    }

    default
}
