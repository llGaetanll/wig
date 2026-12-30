# wig

wig is a statically typed functional programming language for writing user
interfaces for gtk. It comes with a formatter, a tree sitter plugin, and even an
lsp.

See `docs/LANGUAGE.md` for details on the language, and `docs/FORMATTER.md` for
details on the format.

```
wig new bar                             a project: wig.toml and src/main.wig
wig build                               the project you are in, stored as a widget
wig daemon                              the runtime widgets are drawn by
wig load bar / wig unload bar           a stored widget, shown or closed
wig list                                what is stored, and what is loaded
wig render --svg card.svg               a project or one file, drawn once
wig fmt                                 the project you are in, formatted
wig lsp                                 the language server an editor starts
```

Loaded widgets belong to the running daemon: a restart starts empty.

## A project

```
bar/
  wig.toml        [project] name, and [format] for wig fmt
  src/main.wig    where main is defined: the widget's entry point
```

```toml
[project]
name = "bar"

[format]
indent = 4
tabs = false
width = 79
```

The name is what the widget is stored and loaded as, so it is letters,
digits, `-` and `_`. `[format]` may be left out for the defaults. Every
other `.wig` file in `src/` is a module named by its path, so
`src/widgets/chip.wig` is `widgets::chip`; `docs/LANGUAGE.md` says how they
use each other.

## The crates

The compiler is a chain, and each link is a crate that depends only on the
ones before it:

| crate | what it does |
| --- | --- |
| `wig-tree` | the vocabulary: `Color`, `Style`, `Node` — what a program makes |
| `wig-lex` | source to tokens, with places, spans, and comments kept |
| `wig-ast` | the tree a program parses to, and its one-line spelling |
| `wig-prelude` | the module every module sees: `Eq`, `Ord`, `Num`, and what their impls call |
| `wig-parse` | tokens to definitions, classes and impls |
| `wig-resolve` | a name to the module that defines it, and whether it may be used there |
| `wig-elements` | what `box`, `row`, `col` and `text` take, as ordinary signatures |
| `wig-check` | the type of every definition, inferred, and checked against any signature |
| `wig-mono` | a copy of each polymorphic function per type it is used at, with its methods chosen |
| `wig-eval` | definitions to a `Node` |
| `wig-compile` | the six of them in order, and the file each error is in |
| `wig-ir` | a checked program as stored on disk, and the store it lives in |
| `wig-fmt` | definitions back to text |
| `wig-project` | a project on disk: its manifest, and its files as modules |
| `wig-layout` | a tree to a placed one: where everything goes, and where text breaks |
| `wig-animate` | between two trees, over time |
| `wig-backend` | the one trait a backend implements |
| `wig-svg` | a placed tree to SVG |
| `wig-gtk` | a placed tree to a GTK window, and to a PNG |
| `wig-daemon` | the runtime: a socket, and a window per loaded widget |
| `wig-compare` | the two backends against each other, pixel by pixel |
| `wig-lsp` | the language server: types on hover, definitions, uses, errors, formatting |
| `wig-cli` | the `wig` binary |

## Working on it

```
git config core.hooksPath .githooks   # refuses unformatted code and clippy lints
cargo test --workspace
(cd components && cargo run -p wig-cli -- fmt)
tree-sitter-wig/install.sh            # the parser, queries and language server, for neovim
cargo install --path crates/wig-cli   # puts wig on the PATH, which the language server needs
```

The language server answers hover with a type, goes to a definition, finds
the uses of one, reports the first error in the project as it is typed, and
formats a file. Neovim starts it for any `.wig` file under a `wig.toml`. It
keeps answering from the last version of the project that compiled while the
current one does not.

`cargo test -p wig-check` does not build GTK, and neither does
`cargo test -p wig-svg`: only `wig-gtk`, `wig-compare` and the binary
depend on it.
