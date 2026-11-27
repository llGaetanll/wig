use crate::field::Field;

#[derive(Clone, Debug, PartialEq)]
pub struct Row {
    pub fields: Vec<(String, Field)>,
    pub rest: Option<usize>,
}

impl Row {
    pub fn closed(fields: Vec<(String, Field)>) -> Self {
        Self { fields, rest: None }
    }

    pub fn field(&self, name: &str) -> Option<&Field> {
        self.fields
            .iter()
            .find(|(field, _)| field == name)
            .map(|(_, field)| field)
    }
}
