use wig_lex::Place;

use crate::position::Position;

#[derive(Clone, Copy, Debug, Default)]
pub enum Encoding {
    #[default]
    Utf16,
    Utf32,
}

impl Encoding {
    pub fn place(self, text: &str, position: Position) -> Place {
        let line = text.lines().nth(position.line as usize).unwrap_or_default();
        let mut units = 0;
        let mut column = 0;

        for found in line.chars() {
            if units >= position.character as usize {
                break;
            }

            units += self.width(found);
            column += 1;
        }

        Place::new(position.line as usize + 1, column + 1)
    }

    pub fn position(self, text: &str, place: Place) -> Position {
        let line = text
            .lines()
            .nth(place.line.saturating_sub(1))
            .unwrap_or_default();
        let character: usize = line
            .chars()
            .take(place.column.saturating_sub(1))
            .map(|found| self.width(found))
            .sum();

        Position {
            line: place.line.saturating_sub(1) as u32,
            character: character as u32,
        }
    }

    pub fn end(self, text: &str) -> Position {
        let line = text.matches('\n').count();
        let last = text.rsplit('\n').next().unwrap_or_default();

        Position {
            line: line as u32,
            character: last.chars().map(|found| self.width(found)).sum::<usize>() as u32,
        }
    }

    fn width(self, found: char) -> usize {
        match self {
            Self::Utf16 => found.len_utf16(),
            Self::Utf32 => 1,
        }
    }
}
