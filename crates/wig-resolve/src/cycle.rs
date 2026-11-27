use std::collections::BTreeMap;
use std::collections::BTreeSet;

pub fn cycle(uses: &BTreeMap<String, BTreeSet<String>>) -> Option<Vec<String>> {
    let mut finished = BTreeSet::new();

    for start in uses.keys() {
        let mut path = Vec::new();

        if let Some(found) = visit(start, uses, &mut path, &mut finished) {
            return Some(found);
        }
    }

    None
}

fn visit(
    module: &str,
    uses: &BTreeMap<String, BTreeSet<String>>,
    path: &mut Vec<String>,
    finished: &mut BTreeSet<String>,
) -> Option<Vec<String>> {
    if let Some(at) = path.iter().position(|seen| seen == module) {
        let mut found = path[at..].to_vec();
        found.push(module.to_owned());

        return Some(found);
    }

    if finished.contains(module) {
        return None;
    }

    path.push(module.to_owned());

    for used in uses.get(module).into_iter().flatten() {
        if let Some(found) = visit(used, uses, path, finished) {
            return Some(found);
        }
    }

    path.pop();
    finished.insert(module.to_owned());

    None
}
