use crate::error::Error;
use crate::room::Room;
use crate::settings::Settings;
use wig_ast::Definition;
use wig_ast::Expr;
use wig_ast::Kind;
use wig_ast::Level;
use wig_ast::level;
use wig_ast::pattern;
use wig_ast::punned;
use wig_ast::single;
use wig_ast::spine;
use wig_ast::wrap;
use wig_lex::Lexer;
use wig_lex::Spanned;
use wig_lex::Token;
use wig_parse::Parser;

pub struct Formatter {
    settings: Settings,
}

impl Formatter {
    pub fn new(settings: Settings) -> Self {
        Self { settings }
    }

    pub fn format(&self, source: &str) -> Result<String, Error> {
        let tokens = Lexer::new(source).tokens()?;

        let comments: Vec<Spanned> = tokens
            .iter()
            .filter(|spanned| spanned.token.is_comment())
            .cloned()
            .collect();

        let definitions = Parser::new(tokens).definitions()?;
        let mut out: Vec<String> = Vec::new();
        let mut at = 0;

        for definition in &definitions {
            if !out.is_empty() {
                out.push(String::new());
            }

            while let Some(comment) = comments.get(at) {
                if comment.span.start.line >= definition.span.start.line {
                    break;
                }

                let next = comments
                    .get(at + 1)
                    .map_or(definition.span.start.line, |later| {
                        later.span.start.line.min(definition.span.start.line)
                    });

                out.push(comment.token.to_string());
                at += 1;

                if next > comment.span.end.line + 1 {
                    out.push(String::new());
                }
            }

            out.extend(self.definition(definition));

            if let Some(comment) = comments.get(at) {
                let trailing = comment.span.start.line == definition.span.end.line
                    && matches!(comment.token, Token::Comment(_));

                if trailing {
                    if let Some(last) = out.last_mut() {
                        last.push(' ');
                        last.push_str(&comment.token.to_string());
                    }

                    at += 1;
                }
            }
        }

        for comment in &comments[at..] {
            if !out.is_empty() {
                out.push(String::new());
            }

            out.push(comment.token.to_string());
        }

        out.push(String::new());

        Ok(out.join("\n"))
    }

    fn definition(&self, definition: &Definition) -> Vec<String> {
        let mut out: Vec<String> = definition
            .signature
            .iter()
            .map(|signature| format!("{} : {signature}", definition.name))
            .collect();

        let public = if definition.public { "pub " } else { "" };
        let mut opening = format!("{public}let {}", definition.name);

        for parameter in &definition.parameters {
            opening.push(' ');
            opening.push_str(&pattern(parameter));
        }

        opening.push_str(" =");

        let body = single(&definition.body);
        let whole = format!("{opening} {body}");

        if !breaks(&definition.body) && self.settings.fits(Room::at(0), &whole) {
            out.push(whole);

            return out;
        }

        out.push(opening);
        out.extend(self.placed(&definition.body, Room::at(1)));

        out
    }

    fn placed(&self, expr: &Expr, room: Room) -> Vec<String> {
        let mut block = self.block(expr, room);
        block[0] = format!("{}{}", self.settings.pad(room.depth), block[0]);

        block
    }

    fn block(&self, expr: &Expr, room: Room) -> Vec<String> {
        let line = single(expr);

        if !breaks(expr) && self.settings.fits(room, &line) {
            return vec![line];
        }

        match &expr.kind {
            Kind::Record(fields) => {
                let written: Vec<Vec<String>> = fields
                    .iter()
                    .enumerate()
                    .map(|(at, (name, value))| {
                        let room = self.item(room, at + 1 == fields.len());

                        if punned(name, value) {
                            return vec![name.clone()];
                        }

                        let opening = format!("{name} = ");
                        let mut block = self.block(value, room.after(opening.len()));
                        block[0] = format!("{opening}{}", block[0]);

                        block
                    })
                    .collect();

                self.wrapped("{", "}", written, room.depth)
            }
            Kind::List(items) => {
                let written: Vec<Vec<String>> = items
                    .iter()
                    .enumerate()
                    .map(|(at, item)| self.block(item, self.item(room, at + 1 == items.len())))
                    .collect();

                self.wrapped("[", "]", written, room.depth)
            }
            Kind::Apply { .. } => {
                let mut arguments = Vec::new();
                let function = spine(expr, &mut arguments);
                let pad = self.settings.pad(room.depth).len();
                let mut out = Vec::new();
                let mut tail = wrap(function, Level::Apply);
                let mut column = pad + room.used + tail.len();

                for (at, argument) in arguments.iter().enumerate() {
                    let written = wrap(argument, Level::Atom);
                    let last = at + 1 == arguments.len();
                    let reserved = if last { room.reserved } else { 0 };

                    let fits = column + 1 + written.len() + reserved <= self.settings.width;

                    if !breaks(argument) && fits {
                        tail = format!("{tail} {written}");
                        column += 1 + written.len();
                        continue;
                    }

                    let parenthesised = level(argument) > Level::Atom;
                    let (open, close) = match parenthesised {
                        true => ("(", ")"),
                        false => ("", ""),
                    };
                    let inner = Room::at(room.depth)
                        .after(column + 1 + open.len() - pad)
                        .before(reserved + close.len());
                    let mut block = self.block(argument, inner);

                    if let Some(last) = block.last_mut() {
                        last.push_str(close);
                    }

                    out.push(format!("{tail} {open}{}", block[0]));
                    out.extend(block[1..].iter().cloned());
                    tail = out.pop().unwrap_or_default();
                    column = tail.len();
                }

                out.push(tail);

                out
            }
            Kind::If {
                condition,
                then,
                otherwise,
            } => self.condition(condition, then, otherwise, room),
            _ => vec![line],
        }
    }

    fn condition(
        &self,
        condition: &Expr,
        then: &Expr,
        otherwise: &Expr,
        room: Room,
    ) -> Vec<String> {
        let mut out = vec![format!("if {} then", single(condition))];
        out.extend(self.placed(then, Room::at(room.depth + 1)));

        let pad = self.settings.pad(room.depth);

        let Kind::If {
            condition,
            then,
            otherwise,
        } = &otherwise.kind
        else {
            out.push(format!("{pad}else"));
            out.extend(self.placed(otherwise, Room::at(room.depth + 1).before(room.reserved)));

            return out;
        };

        let mut chain = self.condition(condition, then, otherwise, room);
        chain[0] = format!("{pad}else {}", chain[0]);
        out.extend(chain);

        out
    }

    fn item(&self, room: Room, last: bool) -> Room {
        match last {
            true => room.inside(),
            false => room.inside().before(1),
        }
    }

    fn wrapped(
        &self,
        open: &str,
        close: &str,
        written: Vec<Vec<String>>,
        depth: usize,
    ) -> Vec<String> {
        let mut out = vec![open.to_owned()];
        let pad = self.settings.pad(depth + 1);
        let last = written.len();

        for (at, block) in written.into_iter().enumerate() {
            let comma = if at + 1 == last { "" } else { "," };

            for (line, text) in block.iter().enumerate() {
                match line {
                    0 => out.push(format!("{pad}{text}")),
                    _ => out.push(text.clone()),
                }
            }

            if let Some(line) = out.last_mut() {
                line.push_str(comma);
            }
        }

        out.push(format!("{}{close}", self.settings.pad(depth)));

        out
    }
}

fn breaks(expr: &Expr) -> bool {
    match &expr.kind {
        Kind::List(items) => !items.is_empty(),
        Kind::Record(fields) => fields.iter().any(|(_, value)| breaks(value)),
        Kind::Apply { function, argument } => breaks(function) || breaks(argument),
        Kind::If {
            condition,
            then,
            otherwise,
        } => breaks(condition) || breaks(then) || breaks(otherwise),
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use crate::formatter::Formatter;
    use crate::settings::Settings;
    use wig_compile::Source;
    use wig_compile::compile;

    const UI: &str = include_str!("../../../components/src/ui.wig");
    const MAIN: &str = include_str!("../../../components/src/main.wig");
    const CARD: &str = include_str!("../../../examples/card.wig");

    fn format(source: &str) -> String {
        formatted(Settings::default(), source)
    }

    fn formatted(settings: Settings, source: &str) -> String {
        match Formatter::new(settings).format(source) {
            Ok(formatted) => formatted,
            Err(err) => panic!("{err}"),
        }
    }

    #[test]
    fn every_wig_file_in_the_repo_is_already_formatted() {
        for source in [UI, MAIN, CARD] {
            assert_eq!(format(source), source);
        }
    }

    #[test]
    fn formatting_is_idempotent() {
        let once = format(&format!("{UI}\n{MAIN}"));

        assert_eq!(format(&once), once);
    }

    #[test]
    fn formatting_does_not_change_the_tree() {
        let library = |main: &str, ui: &str| {
            compile(&[Source::root(main), Source::new("ui", "src/ui.wig", ui)])
                .expect("it compiles")
        };
        let before = library(MAIN, UI);
        let after = library(&format(MAIN), &format(UI));

        assert_eq!(
            before.node("main").expect("the tree builds"),
            after.node("main").expect("the tree builds")
        );
    }

    #[test]
    fn pub_and_a_path_are_written_as_they_are_read() {
        let source = "card : Node\nlet card = ui::panel { id = \"card\" } []\n";

        assert_eq!(format(source), source);
    }

    #[test]
    fn a_type_variable_and_an_open_record_are_written_as_they_are_read() {
        let source = "wide : { width : a | r } -> a\nlet wide r = r.width\n\nlet same x = x\n";

        assert_eq!(format(source), source);
    }

    #[test]
    fn a_short_condition_stays_on_one_line() {
        let source = "let pick n = if n > 2 && !small n then 1 else 2\n";

        assert_eq!(format(source), source);
    }

    #[test]
    fn a_long_condition_puts_each_branch_under_it() {
        let source = concat!(
            "let shade n = if n > 100 then theme.accent else if n > 50 then ",
            "theme.muted else theme.paper\n"
        );

        assert_eq!(
            format(source).lines().collect::<Vec<&str>>(),
            vec![
                "let shade n =",
                "    if n > 100 then",
                "        theme.accent",
                "    else if n > 50 then",
                "        theme.muted",
                "    else",
                "        theme.paper",
            ]
        );
    }

    #[test]
    fn a_comparison_inside_a_comparison_keeps_its_parentheses() {
        let source = "let same a b c = (a == b) == c\n";

        assert_eq!(format(source), source);
    }

    #[test]
    fn parentheses_the_meaning_depends_on_are_kept() {
        assert!(format("main : Num\nlet main = (2 + 3) * 4\n").contains("(2 + 3) * 4"));
        assert!(format("main : Num\nlet main = 10 - (3 - 2)\n").contains("10 - (3 - 2)"));
        assert!(format("main : Num\nlet main = half (half 8)\n").contains("half (half 8)"));
    }

    #[test]
    fn parentheses_that_change_nothing_are_dropped() {
        assert!(format("main : Num\nlet main = (2 + 3)\n").contains("= 2 + 3\n"));
        assert!(format("main : Num\nlet main = 2 + (3 * 4)\n").contains("= 2 + 3 * 4\n"));
    }

    #[test]
    fn a_field_is_written_punned_either_way_it_came_in() {
        let source = "main : Node\nlet main = box { id = id, width }\n";

        assert!(format(source).contains("box { id, width }"));
    }

    #[test]
    fn a_record_too_long_for_one_line_takes_one_field_per_line() {
        let source = concat!(
            "main : Node\n",
            "let main = box { id = \"a_rather_long_identifier_indeed\", ",
            "width = 320, height = 200, radius = 16 } []\n"
        );

        assert_eq!(
            format(source).lines().collect::<Vec<&str>>(),
            vec![
                "main : Node",
                "let main =",
                "    box {",
                "        id = \"a_rather_long_identifier_indeed\",",
                "        width = 320,",
                "        height = 200,",
                "        radius = 16",
                "    } []",
            ]
        );
    }

    #[test]
    fn a_list_puts_every_item_on_its_own_line() {
        let source = "main : Node\nlet main = box { id = \"a\", width = 1, height = 1 } [b, c]\n";

        assert_eq!(
            format(source).lines().collect::<Vec<&str>>(),
            vec![
                "main : Node",
                "let main =",
                "    box { id = \"a\", width = 1, height = 1 } [",
                "        b,",
                "        c",
                "    ]",
            ]
        );
    }

    #[test]
    fn an_empty_list_stays_on_its_line() {
        let source = "main : Node\nlet main = box { id = \"a\", width = 1, height = 1 } []\n";

        assert_eq!(format(source), source);
    }

    #[test]
    fn an_argument_that_breaks_keeps_its_parentheses() {
        let source = "main : Node\nlet main = outer (inner [a])\n";

        assert_eq!(
            format(source).lines().collect::<Vec<&str>>(),
            vec![
                "main : Node",
                "let main =",
                "    outer (inner [",
                "        a",
                "    ])",
            ]
        );
    }

    #[test]
    fn a_comment_keeps_its_place() {
        let source = "-- leading\nmain : Num\nlet main = 1 -- trailing\n";

        assert_eq!(format(source), source);
    }

    #[test]
    fn a_signature_is_never_broken_across_lines() {
        let source = concat!(
            "tile : { id : Str, width : Num, height : Num, radius : Num = 16 } -> Node\n",
            "let tile { id, width, height, radius } = text { id, content = id }\n"
        );

        assert_eq!(format(source), source);
    }

    #[test]
    fn the_settings_say_how_wide_and_how_deep() {
        let source = "main : Node\nlet main = box { id = \"root\", width = 1 } []\n";

        let narrow = Settings {
            indent: 2,
            tabs: false,
            width: 30,
        };

        assert!(formatted(narrow, source).contains("\n    id = \"root\","));

        let tabbed = Settings {
            indent: 4,
            tabs: true,
            width: 30,
        };

        assert!(formatted(tabbed, source).contains("\n\t\tid = \"root\","));
    }
}
