# wig

A language for writing interfaces, in the shape of Haskell, and the tools
that read it. `docs/LANGUAGE.md` is what the language is;
`docs/FORMATTER.md` is how it is written down.

```
wig render components --svg card.svg    a tree, drawn
wig fmt components --write              the same files, formatted
```

## The crates

The compiler is a chain, and each link is a crate that depends only on the
ones before it:

| crate | what it does |
| --- | --- |
| `wig-tree` | the vocabulary: `Color`, `Style`, `Node` — what a program makes |
| `wig-lex` | source to tokens, with places, spans, and comments kept |
| `wig-ast` | the tree a program parses to, and its one-line spelling |
| `wig-parse` | tokens to definitions |
| `wig-elements` | what `box` and `text` take, as ordinary signatures |
| `wig-check` | every definition against the type it declares |
| `wig-eval` | definitions to a `Node` |
| `wig-compile` | the four of them in order, and the errors they raise |
| `wig-fmt` | definitions back to text |
| `wig-animate` | between two trees, over time |
| `wig-backend` | the one trait a backend implements |
| `wig-svg` | a tree to SVG |
| `wig-gtk` | a tree to a GTK window, and to a PNG |
| `wig-compare` | the two backends against each other, pixel by pixel |
| `wig-cli` | the `wig` binary |

## Working on it

```
git config core.hooksPath .githooks   # refuses unformatted code and clippy lints
cargo test --workspace
cargo run -p wig-cli -- fmt components
tree-sitter-wig/install.sh            # the parser and queries, for neovim
```

`cargo test -p wig-check` does not build GTK, and neither does
`cargo test -p wig-svg`: only `wig-gtk`, `wig-compare` and the binary
depend on it.
