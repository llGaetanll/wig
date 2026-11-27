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
the half a definition cannot do without. If signatures ever become optional,
an equation with none above it still has to say where it starts.

```wig
    panel : { id : Str, width : Num, height : Num } -> [Node] -> Node
let panel { id, width, height } cs =
    box { id, width, height, radius = 16, background = theme.paper } cs

    margin : Num
let margin = 24

    main : Node
let main =
    panel { id = "card", width = 320, height = 200 } [
        swatch {
            id = "swatch",
            fill = theme.accent,
            at = { x = margin, y = 24 }
        },
        label { id = "title", content = "wig", at = { x = margin, y = 104 } }
    ]
```

Attributes are a record, not positional arguments, because an element has many
properties and most calls set a few. A field may be punned: `box { id, width }`
is `box { id = id, width = width }`. A parameter may be a record pattern:
`{ id, fill, at }` binds those three fields of the record it is given. The two
together are why a component reads like an element.

A field is read back out with `.`: `theme.paper`, and `theme.ink.paper` for a
record inside a record. It binds tighter than application, so `panel theme.ink`
passes one argument rather than two. A palette is therefore one record a
component can take whole, instead of loose definitions it has to name one by
one. There are no tuples: a position is `{ x = 24, y = 24 }`, so one accessor
reaches everything a program can hold. A tuple would have needed a second kind
of accessor to serve one field, while `at.x` is what arithmetic derives a
position from.

Arithmetic is `+ - * /` on numbers. Multiplication binds tighter than
addition, a level runs left to right, and parentheses override both.
Application binds tighter than every operator, so `half 20 + 4` is
`(half 20) + 4`: an operator takes values, and application is what makes one.
There is one number type and no operator is overloaded — `+` is
`Num -> Num -> Num` and nothing else — which keeps type classes out of the
language.

A `-` where a value is expected negates, as in `{ x = -4 }` or `2 - -3`. In
argument position it cannot: nothing in the grammar depends on whitespace, so
`half 20 -1` is the same tokens as `half 20 - 1` and both are subtraction.
`half (-1)` says the other thing. Haskell reads it the same way, for the same
reason.

Dividing by zero is an error with a line and a column rather than an infinity.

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
definition, and both have a type that was written down, so the checker never
has to work out what a name holds. A value worth naming is a definition of its
own, private to its module unless it says `pub`. `let .. in` was in the
language and came out: it was the one name without a declared type, and the
one place `let` meant two things. Putting it back would break no program.

Every definition carries a signature, and one without it is an error naming
it. That is not politeness: with a declared type for everything at the top
level, a checker can check a body against a known type instead of inferring
one, which is what keeps records out of row polymorphism and the language out
of type classes. A signature must sit directly above its equation.

A record type is exact. It lists the fields a value of it has, all of them,
and no field may be absent. A field may have a default, written in the type
where the field is declared:

```wig
panel : { id : Str, width : Num, radius : Num = 16 } -> [Node] -> Node
```

A call that leaves `radius` out gets 16, and one that gives it wins. The
default is an ordinary expression, so it can name anything the file defines,
and it lives in the type rather than in the parameter pattern because the type
is what a call site is judged against: a pattern saying a field may be missing
while the type says it must be there would be two answers to one question.

Defaults are the reason wig needs no optional fields. The three things that
get confused with each other are a field that may be absent, a value that may
be empty, and a field that has a default when it is left out. Elements want
the third. A `Str` that might be nothing wants the second, which an `Option`
would do if anything needed one yet. The first, nothing needs.

`box` and `text` have ordinary signatures, with defaults, and the checker
judges a call to one exactly as it judges a call to anything else. The
signatures are declared in Rust, in `crates/wig-elements`, because what an
element does with its record is building a `Node`, which nothing written in
wig can do. Only the evaluator treats them differently, and only at the end:
the record it is handed becomes a node rather than a body to run.

Every definition is checked before a program runs. The checker is
monomorphic and bidirectional: it checks a body against the type its
signature declares rather than inferring one, and it has no type variables,
because with no lambdas and nothing like `map` there is nothing yet for a
variable to stand for. When those arrive, variables arrive with them.

What that catches, before anything is evaluated: a body that is not what its
signature promises, a field the record it is given does not declare, a
missing field with no default, arithmetic on a colour, a function given too
few arguments, an attribute of the wrong type, a type name nothing defines.
What it cannot: a definition in terms of itself and a division by zero, both
of which wait for evaluation.

An empty list has no type on its own, so `[]` is only legal where something
says what it holds — a parameter's type, or an element's children. There is
no way to annotate an expression.

Everything inside a definition is an expression. There are no statements, no
blocks and no sequencing: a body is one expression, and a record, a list and
an application are expressions wherever they appear. The only thing that is
not an expression is a declaration, and the top level is a list of them —
which is Haskell's answer too. A file is not an expression either: it is a
module, and a module is a namespace rather than a value.

Present: records, field access, lists, arithmetic, application, defaults, a
type checker, modules. Absent: local bindings, state, effects, pattern
matching, conditionals, an import statement, lambdas, tuples, partial
application, type variables, optional fields, `Option`, named types, and any
way to pipe.

`tree-sitter-wig/install.sh` builds the parser and points neovim at it without
writing anything into the neovim config.

## Modules

Every file in a project's `src/` is a module, named by its path:
`src/ui.wig` is `ui`, and `src/widgets/chip.wig` is `widgets::chip`. A
directory is only part of a name; it is not a module of its own. A
definition in another module is reached through its path:

```wig
    main : Node
let main = ui::panel { id = "card", width = 320, height = 200 } []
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
types it will one day name.

A definition is private to its module unless its equation says `pub`:

```wig
        panel : { id : Str, width : Num, height : Num } -> [Node] -> Node
pub let panel { id, width, height } cs = box { id, width, height } cs
```

`pub` goes before the `let` of the equation and only there: saying it on both
lines would be saying it twice, and it belongs with the keyword that marks
where a definition starts. The two lines would then start differently, so the
formatter indents the signature until its name sits over the equation's. A
default in a signature belongs to the module that wrote it, so a `pub`
component can default a field to something private beside it.

`src/main.wig` is the root. Its definitions have no path, `main` among them,
and nothing can use them: there is no `main::` and nothing in it may be `pub`.

Modules may not use each other in a circle. Mandatory signatures would make a
circle cheap to allow, since checking a use of `ui::panel` needs only its
signature and no module has to be checked before another. It is refused
anyway, because it is the direction that can be relaxed: allowing circles
later breaks no program, while forbidding them later would break every
program that came to rely on one. Definitions within one module may still use
each other in any order.

`box` and `text` are visible from every module without a path, and nothing
may define them again.

## What writing components asked for

`components/` is the library, written in wig. It is thin, and each thing it
cannot do is a language feature:

- **Type aliases.** `{ x : Num, y : Num }` is written out at every
  signature that takes a position.
- **Layout.** Every child is placed by hand, so components take an `at` that a
  layout would own instead. Arithmetic made the margins derive from one
  another, which is as far as placing things by hand can go.
