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
| `border` | `{ width : Num = 1, color : Color }` | none | inside the edge, in whole pixels |
| `shadow` | `[Shadow]` | `[]` | outside the edge, the first on top |
| `radius` | `Num` | `0` | at most half of the shorter side |
| `background` | `Color` | clear | |
| `opacity` | `Num` | `1` | |

A border takes up room, so what a box holds starts after its border and then its
padding. The background goes under it, which shows when a border is translucent.

A `Shadow` is `{ x : Num = 0, y : Num = 0, blur : Num = 0, spread : Num = 0,
color : Color }`, and means what it does in CSS. A box takes a list of them
because a convincing one is often two: a wide faint one and a tight one under
it. A shadow takes up no room and is not drawn under the box itself, which shows
when the box is translucent. A window is as large as its root, so a root with a
shadow needs padding around it to be seen: put it in a `box` with `padding`.

A shadow kept in a definition needs its type written, `small : [Shadow]`, since
that is what fills in the fields it leaves out.

Children that do not fit shrink, one with a size in `px` included, but never
below what they hold. After that they overflow. The root has no limit on its
size, so it is as large as it says or as what it holds.

## Text

`text` takes `content`, `font`, `size`, `weight`, `color` and `opacity`. It wraps between
words when it has less room than it needs. A word wider than the room it has
overflows.

`font` is the name of an installed font. One that is not installed is an error,
because a different font in its place would be a different layout. The default is
Liberation Sans at 14.

`weight` is a hundred from `100` to `900`, and `400` when left out. It is not
part of the font's name: `Inter` at `500` is Inter Medium.

## Who decides

`wig-layout` turns a tree into a placed one, between evaluation and the
backend: taffy does the flexbox arithmetic and Pango measures the text. Doing it
once is what makes every backend agree. Positions and sizes are whole pixels,
because GTK has no others. It runs where the widget is drawn, since the fonts
are the ones installed there, so a program cannot ask how large something came
out.

## Not in

Margins, inner shadows, transforms, overlap, percentages, minimum and maximum
sizes, ellipsis. A style is added when something needs it.
