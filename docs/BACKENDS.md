# Backends

The element tree is not GTK. A backend translates it into whatever its target
understands, and nothing in the tree may name a GTK type.

A backend does not decide where anything goes. It is given a `Placed` tree, in
which `wig-layout` has settled every position and size in whole pixels and every
line of text, and it paints that. See `docs/ELEMENTS.md`.

GTK is the first target, there will be another target to serve as a harness for
debugging. It should render identically to GTK, however it is out of scope for
now.

- Box → a `GtkFixed` holding a styled `GtkBox` and then the children
- Text → a `GtkDrawingArea` that draws each line with Pango
- styles → GTK CSS

Two backends keep the tree from quietly becoming a GTK wrapper.

Two traps found already. `GtkFixed` does not paint a CSS background, so the
background is a `GtkBox` of its own. A GTK container also grows to fit what is
in it, which would undo the layout when a child overflows, so that `GtkBox` is
beside the children rather than around them, and the root sits in a `GtkLayout`,
which keeps the size it is given.

GTK 3 also blurs a shadow twice as far as CSS says to and stacks a list of them
the other way up. The GTK backend corrects for both.

Text is drawn by each target in its own way: GTK hints glyphs and spaces them in
whole pixels, and librsvg does neither. Every line starts at the same place and
holds the same words, but its end can be a few pixels apart. Everything else
matches.

`wig compare <dir>` renders the demo, or with `--path` a project, through both backends and writes `gtk.png`,
`svg.png`, `svg.svg`, and a `diff.png` marking every pixel that differs. GTK is
drawn into a `GtkOffscreenWindow`, so the check needs no compositor, no
screenshot, and no window to be found on screen.
