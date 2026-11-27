use std::collections::HashMap;

use wig_lex::Place;

use crate::location::Location;
use crate::occurrence::Occurrence;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Analysis {
    pub occurrences: Vec<Occurrence>,
}

impl Analysis {
    pub fn new(types: Vec<(Location, String)>, targets: Vec<(Location, Option<Location>)>) -> Self {
        let mut found: HashMap<Location, Occurrence> = HashMap::new();

        for (at, ty) in types {
            found
                .entry(at.clone())
                .or_insert_with(|| Occurrence {
                    at,
                    ty: None,
                    target: None,
                })
                .ty = Some(ty);
        }

        for (at, target) in targets {
            found
                .entry(at.clone())
                .or_insert_with(|| Occurrence {
                    at,
                    ty: None,
                    target: None,
                })
                .target = target;
        }

        let mut occurrences: Vec<Occurrence> = found.into_values().collect();
        occurrences.sort_by_key(|occurrence| {
            let span = occurrence.at.span;

            (occurrence.at.path.clone(), span.start, span.end)
        });

        Self { occurrences }
    }

    pub fn at(&self, path: &str, place: Place) -> Option<&Occurrence> {
        self.occurrences
            .iter()
            .filter(|occurrence| occurrence.at.path == path && occurrence.at.span.contains(place))
            .min_by(|left, right| match left.at.span.within(right.at.span) {
                true => std::cmp::Ordering::Less,
                false => std::cmp::Ordering::Greater,
            })
    }

    pub fn references(&self, target: &Location) -> Vec<&Occurrence> {
        self.occurrences
            .iter()
            .filter(|occurrence| occurrence.target.as_ref() == Some(target))
            .collect()
    }
}
