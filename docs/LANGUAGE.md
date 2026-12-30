# The wig language

A language for writing interfaces, in the shape of Haskell: a type signature
above its equation, the parameters on the left of the `=`, application by
juxtaposition, no semantic whitespace.

A signature is written with `:`, as in Elm and OCaml, rather than Haskell's
`::`. That leaves `::` with one meaning, a path into a module: `ui::panel`.
Both could have shared `::`, since nothing in an expression is annotated yet,
but the day an expression can be, `(ui :: Node)` and `ui::panel` would be
the same tokens asking two different questions.

A signature is a name and a type, and nothing else. An equation begins with
`let`, the only keyword the language needs for one. It is not decoration.
Application by juxtaposition with no layout rule would otherwise leave the top
level ambiguous — after `let main = panel x`, a following `swatch { id } = ..`
could be another argument — and nothing resolves it until the `=` arrives,
which is past what any fixed lookahead can see. A signature needs no keyword
because its second token says what it is: a name followed by `:` cannot be an
argument, since `:` appears in no expression. So the grammar is read with two
tokens of lookahead at most, and a plain recursive descent parser needs no
backtracking. That is also why an expression that is one day annotated will
have to be in parentheses, `(e : T)`.

`let` sits on the equation rather than the signature because the equation is
the half a definition cannot do without. Signatures are optional, and an
equation with none above it still has to say where it starts.

```wig
panel : { id : Str, width : Size } -> [Node] -> Node
let panel { id, width } cs =
    box { id, width, padding = { x = 24, y = 24 }, background = theme.paper } cs

main : Node
let main =
    panel { id = "card", width = px 320 } [
        swatch { id = "swatch", fill = theme.accent },
        label { id = "title", content = "wig" }
    ]
```

Attributes are a record, not positional arguments, because an element has many
properties and most calls set a few. A field may be punned: `box { id, width }`
is `box { id = id, width = width }`. A parameter may be a record pattern:
`{ id, fill }` binds those two fields of the record it is given. The two
together are why a component reads like an element.

A field is read back out with `.`: `theme.paper`, and `theme.ink.paper` for a
record inside a record. It binds tighter than application, so `panel theme.ink`
passes one argument rather than two. A palette is therefore one record a
component can take whole, instead of loose definitions it has to name one by
one. There are no tuples: a padding is `{ x = 24, y = 24 }`, so one accessor
reaches everything a program can hold. A tuple would have needed a second kind
of accessor to serve one field, while `padding.x` needs nothing new.

Arithmetic is `+ - * /` on numbers. Multiplication binds tighter than
addition, a level runs left to right, and parentheses override both.
Application binds tighter than every operator, so `half 20 + 4` is
`(half 20) + 4`: an operator takes values, and application is what makes one.
An operator is a method of a class in the prelude: `+` is `add`, `-` is `sub`,
`*` is `mul`, `/` is `div` and a prefix `-` is `neg`, all of the class `Num`,
whose only impl is the type `Num`. See [Classes](#classes).

A `-` where a value is expected negates, as in `{ x = -4 }` or `2 - -3`. In
argument position it cannot: nothing in the grammar depends on whitespace, so
`half 20 -1` is the same tokens as `half 20 - 1` and both are subtraction.
`half (-1)` says the other thing. Haskell reads it the same way, for the same
reason.

Dividing by zero is an error with a line and a column rather than an infinity.

`true` and `false` are a `Bool`, and are keywords, so nothing can define them
again. `==` is `eq` of the class `Eq`, and `!=` is its negation. Numbers,
booleans, strings, colours and nodes have an impl, and so does a list whose
items do. `<` and `<=` are `lt` and `le` of `Ord`, which numbers and strings
have, and `a > b` is `b < a`. Records have no impls at all, so comparing two is
refused, and so is comparing two functions, which have no answer to whether
they are equal. `&&`, `||` and a prefix `!` are logic, built in rather than
methods, and `&&` and `||` stop as soon as their left side has decided.

Comparisons bind looser than arithmetic and tighter than logic, so
`1 + 1 == 2 && 2 < 3` means what it says. They do not chain: `1 < n < 3` is
refused rather than read as `(1 < n) < 3`, which would compare a `Bool` with a
number. `&&` binds tighter than `||`.

`if c then a else b` is an expression, so it always has an `else`, and its two
branches have one type between them. Only the branch taken is evaluated. It
binds looser than everything else, so it extends as far right as it can, and
an `if` given as an argument is written in parentheses.

Children are the second argument, an ordinary list. There is no block syntax
and no indentation rule: the formatting above is a convention a formatter can
keep, not something the grammar knows about.

An element is an ordinary function returning a `Node`, so the element set and
the style set are a library rather than keywords.

Ids are written out. The element tree requires them and the language does not
invent them, because a component used twice would otherwise produce two nodes
claiming the same identity.

Comments are `--` to the end of a line, or `--[[` to `]]--` across as many
lines as you like. Tao's `#` was given up so that `#c84b31` can be a colour: a
UI language writes far more colours than comments.

There are no local bindings. A name inside a body is a parameter or a
definition. A value worth naming is a definition of its own, private to its
module unless it says `pub`. `let .. in` was in the language and came out: it
was the one place `let` meant two things, and a binding inside a body is a
second place types would be generalised. Putting it back would break no
program.

Everything inside a definition is an expression. There are no statements, no
blocks and no sequencing: a body is one expression, and a record, a list and
an application are expressions wherever they appear. The only thing that is
not an expression is a declaration, and the top level is a list of them —
which is Haskell's answer too. A file is not an expression either: it is a
module, and a module is a namespace rather than a value.

A function given fewer arguments than it takes is a function waiting for the
rest. `plus 10` is `Num -> Num`, and can be named, passed on or given its
last argument later:

```wig
let plus a b = a + b
let twice f x = f (f x)

let main = box { id = "a", width = px (twice (plus 3) 1) } []
```

That is partial application, and it is how wig has functions that remember
something without having lambdas. Every function is still a definition with a
name; one waiting for arguments is that name and the arguments it has been
given so far. An element waits the same way, so `box { .. }` alone is a
function from children to a node. A function given more arguments than it
takes passes the rest to what it returns, which is what lets
`let adder n = plus n` be called as `adder 2 3`. A method waits the same way,
so `eq 2` is a function asking whether its argument is 2.

Present: records, field access, lists, arithmetic, booleans, comparisons,
conditionals, application, partial application, defaults, type inference with
row-polymorphic records, type variables in signatures, type aliases, modules,
classes.
Absent: local bindings, state, effects, pattern matching, an import statement,
lambdas, tuples, optional fields, `Option`, named types, and any way to pipe.

`tree-sitter-wig/install.sh` builds the parser and points neovim at it without
writing anything into the neovim config.

## Types

Nothing needs a type written down. Every type is inferred, by Hindley–Milner
extended with row polymorphism for records, so a definition with no signature
has the most general type its body allows:

```wig
let same x = x
let wide r = r.width
let swatch { id, fill } = box { id, width = px 96, height = px 64, background = fill } []
```

`same` is `a -> a`, and can be used at a number in one place and a string in
the next. `wide` is `{ width : a | r } -> a`: it takes any record with a
`width`, whatever else the record holds. `swatch` takes any record with at
least an `id` and a `fill`, and its body fixes what those are, because `box`
says so.

Definitions are inferred in the order they use each other. A group of
definitions that use each other is inferred together, and only once the
group is done does each of them become polymorphic. Modules being forbidden to
use each other in a circle is what makes this a module at a time: a module's
types are known before any module that uses it is looked at.

A signature is still allowed, directly above its equation, and is checked
rather than trusted. A lowercase name in it is a type variable, and means
every type: `same : a -> a` with a body of `1` is refused. A record type in a
signature lists every field a value of it has, unless it ends in a row
variable: `{ width : Num | r }` is a record with a `width` and anything else.
A record written as a value is always exact.

A field may have a default, written in the type where the field is declared:

```wig
panel : { id : Str, width : Size, radius : Num = 16 } -> [Node] -> Node
```

A call that leaves `radius` out gets 16, and one that gives it wins. The
default is an ordinary expression, so it can name anything the file defines.
It lives in the type, and a type is written in a signature, so a definition
whose record has defaults is the one kind that needs a signature: no body can
say what a missing field should be. A default is applied where a record
written at a call is checked against a type that declares it, which is also
true through a definition with no signature that passes its record on. A record
inside a record is filled in the same way, so `padding = { x = 8 }` has a `y`.

Defaults are the reason wig needs no optional fields. The three things that
get confused with each other are a field that may be absent, a value that may
be empty, and a field that has a default when it is left out. Elements want
the third. A `Str` that might be nothing wants the second, which an `Option`
would do if anything needed one yet. The first, nothing needs.

`box`, `row`, `col` and `text` have ordinary signatures, with defaults, and the checker
judges a call to one exactly as it judges a call to anything else. The
signatures are declared in Rust, in `crates/wig-elements`, because what an
element does with its record is building a `Node`, which nothing written in
wig can do. Only the evaluator treats them differently, and only at the end:
the record it is handed becomes a node rather than a body to run. What each one
takes is in `docs/ELEMENTS.md`.

A size is a `Size`: `px 320`, or `auto` for as large as what it holds. It is a
type of its own because a `Num` has no way to say `auto`, and a field has no way
to be absent. `Direction` is `down` or `over`, and `Align` is `start`, `center`,
`finish` or `stretch`. All of these names are ordinary definitions in the
prelude, so nothing may define them again, though a parameter or a field may be
called by one.

Every definition is checked before a program runs. What that catches: a
body that is not what its signature promises, a field given that the type it
is checked against does not declare, a missing field with no default,
arithmetic on a colour, a value given an argument as though it were a
function, an attribute of the wrong type, a type name nothing defines, a
type that would have to contain itself, and a method used at a type with no
impl of its class. What it cannot: a definition in terms
of itself and a division by zero, both of which wait for evaluation.

Inference moves some errors from where a mistake is made to where it shows.
`wide r = r.width` is accepted on its own, and a record with no `width`
passed to it is refused at the call. An error always names the line and
column of the expression whose type did not fit, and the file it is in.

`[]` is a list of something, `[a]`, and what it holds is settled by where it
is used. There is no way to annotate an expression.

### Aliases

`type` gives a type a name:

```wig
pub type Look = { fill : Color, ink : Color, radius : Num = 8 }

button : { id : Str, look : Look = primary } -> Node
```

An alias is a name and nothing more. `Look` and the record it stands for are the
same type, so any record with those fields is a `Look`, and an error or a hover
shows the record. An impl for an alias is an impl for what it stands for, which
means an alias of a record still cannot have one.

It is how a record's defaults are written once. A default belongs to the module
the alias is in, as one in a signature does, so it can name something private
there. An alias is reached like anything else, `ui::Look`, and only when it says
`pub`.

An alias takes no parameters, so it cannot mention a type variable, and it cannot
be a name for itself. The names of the built-in types are taken. One record
cannot yet include the fields of another.

## Modules

Every file in a project's `src/` is a module, named by its path:
`src/ui.wig` is `ui`, and `src/widgets/chip.wig` is `widgets::chip`. A
directory is only part of a name; it is not a module of its own. A
definition in another module is reached through its path:

```wig
main : Node
let main = ui::panel { id = "card", width = px 320 } []
```

There is no import statement. A path is the whole of how one module uses
another, so every use of another module says where it comes from, at the
place it is used.

A module is a namespace and nothing else. It is not a record: `ui` alone is
not a value, and cannot be passed, bound or reached into with `.`. That is
why the path has a separator of its own. `.` reaches into a value and `::`
into a namespace, so `ui::theme.paper` is the field `paper` of the value
`ui::theme`. Keeping modules out of the values also keeps them out of the
checker, and leaves a module free to hold what a record cannot, like the
types it names.

A definition is private to its module unless its equation says `pub`:

```wig
panel : { id : Str, width : Size } -> [Node] -> Node
pub let panel { id, width } cs = box { id, width } cs
```

`pub` goes before the `let` of the equation and only there: saying it on both
lines would be saying it twice, and it belongs with the keyword that marks
where a definition starts. The cost is that the two lines no longer line up,
which the formatter leaves alone rather than padding one of them. A default
in a signature belongs to the module that wrote it, so a `pub` component can
default a field to something private beside it.

`src/main.wig` is the root. Its definitions have no path, `main` among them,
and nothing can use them: there is no `main::` and nothing in it may be `pub`.
`main` is what a widget draws, so it must be a `Node`, and the checker refuses
a `main` of any other type, a function included.

Modules may not use each other in a circle. That started as the cautious
choice, the direction that can be relaxed later without breaking a program,
and inference made it load-bearing: with no signatures to go on, a module's
types are inferred before any module that uses it, which a circle would make
impossible. Definitions within one module may still use each other in any
order.

The elements are visible from every module without a path, and nothing
may define them again. Nor may anything define a name the prelude does, since
the prelude is seen from every module too.

## Classes

A class names operations that several types provide in their own way. An
impl says how one type provides them:

```wig
pub class Mix a where
    mix : a -> a -> Num -> a
    half : a -> a -> a

    let half a b = mix a b 0.5
end

impl Mix for Num where
    let mix a b t = a + (b - a) * t
end

impl Mix for Color where
    let mix a b t = if t < 0.5 then a else b
end
```

A class has one type variable, and every method's type must mention it. A
method may have a default, written as an equation inside the class, which an
impl uses unless it defines the method itself. An impl must define every method
that has no default and nothing else. `where` and `end` mark where a class or
impl starts and stops, so the body of one is not read by its indentation, and
the grammar still has no layout rule.

A function that uses a method needs whatever its type is to have an impl, and
inference works that out like any other part of its type:

```wig
let fade from to t = mix from to t
```

`fade` is `Mix a => a -> a -> Num -> a`. A signature may say the same thing,
and a signature that leaves the constraint out is refused, since it promises
`fade` works on every type. Several constraints go in parentheses:
`(Eq a, Mix a) => ..`. A list can have an impl that needs one of its items,
`impl Mix a => Mix for [a]`, which is how `[[1], [2]] == [[1], [2]]` works.

An impl is for a type with a name, `Num`, `Str`, `Bool`, `Color` and `Node`,
or for a list `[a]`. It is never for a record: a record is a convenience for
writing arguments, not a type anyone declares, and two records with the same
fields are the same type wherever they are written. A type has at most one
impl of a class in the whole project. An impl has no name and no `pub`: it holds
wherever its class is seen, the way an impl of a trait does in Rust. There is
only one project, so there is no need for Rust's rule about where an impl may
be written, and an impl may sit in any module, beside its class, beside the
type or neither.

A class and its methods are names in their module like any other, private
unless the class says `pub`, and are reached through a path:
`impl anim::Mix for Str`, `anim::mix a b 0.5`. The prelude is a module seen
from every module without a path. It holds `Eq`, `Ord` and `Num` and their
impls, and the operators are their methods. It also holds the sizes, directions
and alignments, none of which has an impl, and the alias `Shadow`.

Nothing is decided while the program runs. The compiler makes a copy of each
function for each type it is used at, starting from the definitions that are
not polymorphic, and each copy calls the impl of its own type directly. That is
what Rust does with generics, and it is why a method can be chosen by the type
it returns:

```wig
class Zero a where
    zero : a
end
```

`zero + 5` uses the impl for `Num` and `{ id = zero }` the one for `Str`,
though neither is given anything to look at. The price is that something has
to decide the type. `zero == zero` is refused, because nothing says which
`zero` is meant, and so is `[] == []`. A function that calls itself at a type
that grows, like `grow x = grow [x]`, is refused too, since it would need a
copy for every size of list.

## What writing components asked for

`components/` is the library, written in wig. It is thin, and each thing it
cannot do is a language feature:

- **Passing the rest on.** A component that wraps `box` names each attribute
  it lets through, since a record cannot be spread into another.
