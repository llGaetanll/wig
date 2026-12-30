use pango::FontDescription;
use pango::SCALE;
use pango::Weight;

pub fn describe(family: &str, size: f64, given: f64) -> FontDescription {
    let mut description = FontDescription::new();
    description.set_family(family);
    description.set_absolute_size(size * f64::from(SCALE));
    description.set_weight(weight(given).unwrap_or(Weight::Normal));

    description
}

pub fn weight(given: f64) -> Option<Weight> {
    const WEIGHTS: [(f64, Weight); 9] = [
        (100.0, Weight::Thin),
        (200.0, Weight::Ultralight),
        (300.0, Weight::Light),
        (400.0, Weight::Normal),
        (500.0, Weight::Medium),
        (600.0, Weight::Semibold),
        (700.0, Weight::Bold),
        (800.0, Weight::Ultrabold),
        (900.0, Weight::Heavy),
    ];

    WEIGHTS
        .iter()
        .find(|(number, _)| *number == given)
        .map(|(_, weight)| *weight)
}
