# Elements

An interface is a tree of nodes, and an element is a function that makes one.
Every node has an id. It is how a node is recognised as the same node in
another tree, which is what animation is built on.

- `box` holds children.
- `row` and `col` are `box` with its direction already set.
- `text` holds a string.

## Layout

Every box is a flex container. It puts its children one after another, `down`
or `over`, and that is the only way a node gets a position. The names and
behaviour are close to CSS flexbox where that is unsurprising, but this is not
CSS: there is no other kind of layout to switch to.

What `box`, `row` and `col` take:

| attribute | type | default | |
| --- | --- | --- | --- |
| `width`, `height` | `Size` | `auto` | `px 320`, or `auto` for what it holds |
| `grow` | `Num` | `0` | its share of the space its siblings leave over |
| `direction` | `Direction` | `down` | `down` or `over`; only `box` takes it |
| `gap` | `Num` | `0` | between children |
| `padding` | `{ x : Num, y : Num }` | `0` each | inside the edge |
| `align` | `Align` | `stretch` | across the direction |
| `justify` | `Align` | `start` | along the direction; not `stretch` |
| `radius` | `Num` | `0` | |
| `background` | `Color` | clear | |
| `opacity` | `Num` | `1` | |

Children that do not fit shrink, one with a size in `px` included, but never
below what they hold. After that they overflow. The root has no limit on its
size, so it is as large as it says or as what it holds.

## Text

`text` takes `content`, `font`, `size`, `color` and `opacity`. It wraps between
words when it has less room than it needs. A word wider than the room it has
overflows.

`font` is the name of an installed font. One that is not installed is an error,
because a different font in its place would be a different layout. The default is
Liberation Sans at 14.

## Who decides

`wig-layout` turns a tree into a placed one, between evaluation and the
backend: taffy does the flexbox arithmetic and Pango measures the text. Doing it
once is what makes every backend agree. Positions and sizes are whole pixels,
because GTK has no others. It runs where the widget is drawn, since the fonts
are the ones installed there, so a program cannot ask how large something came
out.

## Not in

Margins, borders, shadows, transforms, overlap, percentages, minimum and maximum
sizes, font weight, ellipsis. A style is added when something needs it.
