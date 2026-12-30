use std::fmt::Write;
use std::sync::atomic::AtomicUsize;
use std::sync::atomic::Ordering;

use gtk::glib::BoolError;
use gtk::glib::Propagation;
use gtk::pango::SCALE;
use gtk::prelude::Cast;
use gtk::prelude::ContainerExt;
use gtk::prelude::CssProviderExt;
use gtk::prelude::FixedExt;
use gtk::prelude::GtkWindowExt;
use gtk::prelude::LayoutExt;
use gtk::prelude::StyleContextExt;
use gtk::prelude::WidgetExt;
use gtk_layer_shell::Edge;
use gtk_layer_shell::Layer;
use gtk_layer_shell::LayerShell;
use tracing::error;

use wig_backend::Backend;
use wig_layout::describe;
use wig_tree::Border;
use wig_tree::Content;
use wig_tree::Paragraph;
use wig_tree::Placed;
use wig_tree::Shadow;

const MARGIN: i32 = 16;

// GTK 3 blurs twice as far as CSS says a radius should, and paints the first
// shadow at the bottom rather than on top.
const GTK_BLUR: f64 = 0.5;

static WINDOWS: AtomicUsize = AtomicUsize::new(0);

pub struct GtkBackend {
    window: gtk::Window,
    provider: gtk::CssProvider,
    screen: gtk::gdk::Screen,
    prefix: String,
}

impl GtkBackend {
    pub fn new() -> Result<Self, BoolError> {
        gtk::init()?;

        let window = gtk::Window::new(gtk::WindowType::Toplevel);
        window.init_layer_shell();
        window.set_layer(Layer::Overlay);
        window.set_anchor(Edge::Top, true);
        window.set_anchor(Edge::Right, true);
        window.set_layer_shell_margin(Edge::Top, MARGIN);
        window.set_layer_shell_margin(Edge::Right, MARGIN);

        let provider = gtk::CssProvider::new();

        let Some(screen) = gtk::gdk::Screen::default() else {
            return Err(BoolError::new("no screen", file!(), "new", line!()));
        };

        gtk::StyleContext::add_provider_for_screen(
            &screen,
            &provider,
            gtk::STYLE_PROVIDER_PRIORITY_APPLICATION,
        );

        Ok(Self {
            window,
            provider,
            screen,
            prefix: prefix(),
        })
    }

    pub fn run(&self) {
        gtk::main();
    }

    pub fn close(&self) {
        gtk::StyleContext::remove_provider_for_screen(&self.screen, &self.provider);
        self.window.close();
    }
}

impl Backend for GtkBackend {
    fn render(&mut self, root: &Placed) {
        for child in self.window.children() {
            self.window.remove(&child);
        }

        let (widget, css) = build_tree(root, &self.prefix);

        if let Err(err) = self.provider.load_from_data(css.as_bytes()) {
            error!(%err, "generated stylesheet rejected");
        }

        self.window.add(&widget);
        self.window.show_all();
    }
}

pub(crate) fn prefix() -> String {
    format!("wig{}", WINDOWS.fetch_add(1, Ordering::Relaxed))
}

pub(crate) fn build_tree(root: &Placed, prefix: &str) -> (gtk::Widget, String) {
    let mut css = "window, layout { background-color: transparent; }\n".to_owned();
    let mut next = 0;
    let widget = build(root, prefix, &mut css, &mut next);

    let frame = gtk::Layout::new(gtk::Adjustment::NONE, gtk::Adjustment::NONE);
    frame.set_size_request(root.width, root.height);
    frame.put(&widget, 0, 0);

    (frame.upcast(), css)
}

fn build(node: &Placed, prefix: &str, css: &mut String, next: &mut usize) -> gtk::Widget {
    let class = format!("{prefix}-{next}");
    *next += 1;
    push_rules(&class, node, css);

    let painted = gtk::Box::new(gtk::Orientation::Vertical, 0);
    painted.style_context().add_class(&format!("{class}-fill"));
    painted.set_size_request(node.width, node.height);

    let fixed = gtk::Fixed::new();
    fixed.set_widget_name(&node.id);
    fixed.style_context().add_class(&class);
    fixed.put(&painted, 0, 0);

    match &node.content {
        Content::Children(children) => {
            for child in children {
                fixed.put(&build(child, prefix, css, next), child.x, child.y);
            }
        }
        Content::Text(paragraph) => {
            fixed.put(&write_text(paragraph, node.width, node.height), 0, 0);
        }
    }

    fixed.upcast()
}

fn write_text(paragraph: &Paragraph, width: i32, height: i32) -> gtk::Widget {
    let area = gtk::DrawingArea::new();
    area.set_size_request(width, height);

    let font = describe(&paragraph.font, paragraph.size, paragraph.weight);

    let paragraph = paragraph.clone();
    area.connect_draw(move |area, cairo| {
        let color = paragraph.color;
        cairo.set_source_rgba(
            f64::from(color.r) / 255.0,
            f64::from(color.g) / 255.0,
            f64::from(color.b) / 255.0,
            color.a,
        );

        for line in &paragraph.lines {
            let layout = area.create_pango_layout(Some(&line.text));
            layout.set_font_description(Some(&font));
            let ascent = f64::from(layout.baseline()) / f64::from(SCALE);
            cairo.move_to(0.0, f64::from(line.baseline) - ascent);
            pangocairo::functions::show_layout(cairo, &layout);
        }

        Propagation::Proceed
    });

    area.upcast()
}

fn push_rules(class: &str, node: &Placed, css: &mut String) {
    if node.opacity < 1.0 {
        let _ = writeln!(css, ".{class} {{ opacity: {}; }}", node.opacity);
    }

    let _ = write!(css, ".{class}-fill {{");

    if let Some(c) = node.background {
        let _ = write!(
            css,
            " background-color: rgba({}, {}, {}, {});",
            c.r, c.g, c.b, c.a
        );
    }

    if node.border.width > 0.0 {
        let Border { width, color: c } = node.border;
        let _ = write!(
            css,
            " border: {width}px solid rgba({}, {}, {}, {});",
            c.r, c.g, c.b, c.a
        );
    }

    if !node.shadow.is_empty() {
        let written: Vec<String> = node.shadow.iter().rev().map(shadow_rule).collect();
        let _ = write!(css, " box-shadow: {};", written.join(", "));
    }

    if node.border_radius > 0.0 {
        let _ = write!(css, " border-radius: {}px;", node.border_radius);
    }

    let _ = writeln!(css, " }}");
}

fn shadow_rule(shadow: &Shadow) -> String {
    let c = shadow.color;

    format!(
        "{}px {}px {}px {}px rgba({}, {}, {}, {})",
        shadow.x,
        shadow.y,
        shadow.blur * GTK_BLUR,
        shadow.spread,
        c.r,
        c.g,
        c.b,
        c.a
    )
}
