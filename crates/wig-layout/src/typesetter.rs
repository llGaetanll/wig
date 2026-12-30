use pango::Context;
use pango::FontDescription;
use pango::Layout;
use pango::SCALE;
use pango::WrapMode;
use pango::prelude::FontFamilyExt;
use pango::prelude::FontMapExt;
use wig_tree::Line;
use wig_tree::Paragraph;
use wig_tree::Text;

pub struct Typesetter {
    context: Context,
    families: Vec<String>,
}

impl Default for Typesetter {
    fn default() -> Self {
        Self::new()
    }
}

impl Typesetter {
    pub fn new() -> Self {
        let fonts = pangocairo::FontMap::default();
        let families = fonts
            .list_families()
            .iter()
            .map(|family| family.name().to_lowercase())
            .collect();

        Self {
            context: fonts.create_context(),
            families,
        }
    }

    pub fn has(&self, font: &str) -> bool {
        self.families.contains(&font.to_lowercase())
    }

    pub fn measure(&self, text: &Text, width: Option<f32>) -> (f32, f32) {
        let layout = self.set(text, width);
        let (_, height) = self.line(text);

        (
            ceil(layout.size().0) as f32,
            (layout.line_count() * height) as f32,
        )
    }

    pub fn paragraph(&self, text: &Text, width: f32) -> Paragraph {
        let layout = self.set(text, Some(width));
        let (ascent, height) = self.line(text);

        let lines = layout
            .lines_readonly()
            .iter()
            .enumerate()
            .map(|(at, line)| {
                let start = line.start_index() as usize;
                let end = start + line.length() as usize;

                Line {
                    text: text.content[start..end].trim_end().to_owned(),
                    baseline: at as i32 * height + ascent,
                }
            })
            .collect();

        Paragraph {
            font: text.font.clone(),
            size: text.size,
            color: text.color,
            lines,
        }
    }

    fn set(&self, text: &Text, width: Option<f32>) -> Layout {
        let layout = Layout::new(&self.context);
        layout.set_font_description(Some(&describe(text)));
        layout.set_wrap(WrapMode::Word);
        layout.set_width(width.map_or(-1, |width| {
            (f64::from(width.max(0.0)) * f64::from(SCALE)).ceil() as i32
        }));
        layout.set_text(&text.content);

        layout
    }

    fn line(&self, text: &Text) -> (i32, i32) {
        let metrics = self.context.metrics(Some(&describe(text)), None);
        let ascent = ceil(metrics.ascent());

        (ascent, ascent + ceil(metrics.descent()))
    }
}

fn describe(text: &Text) -> FontDescription {
    let mut description = FontDescription::new();
    description.set_family(&text.font);
    description.set_absolute_size(text.size * f64::from(SCALE));

    description
}

fn ceil(units: i32) -> i32 {
    (f64::from(units) / f64::from(SCALE)).ceil() as i32
}
