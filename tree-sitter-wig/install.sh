#!/bin/sh
# Builds the parser and points neovim at it. Nothing is written to the neovim
# config repo: the parser and the queries land in nvim's site directory, and
# the queries are symlinked so editing them here takes effect immediately.
set -e

here=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
site=${XDG_DATA_HOME:-$HOME/.local/share}/nvim/site
tree_sitter=${TREE_SITTER:-$HOME/.local/share/nvim/mason/bin/tree-sitter}

mkdir -p "$site/parser" "$site/queries" "$site/ftdetect" "$site/ftplugin"

"$tree_sitter" generate --output "$here/src" "$here/grammar.js"
"$tree_sitter" build --output "$site/parser/wig.so" "$here"

rm -rf "$site/queries/wig"
ln -s "$here/queries" "$site/queries/wig"

cat > "$site/ftdetect/wig.lua" <<'LUA'
vim.filetype.add { extension = { wig = "wig" } }
LUA

cat > "$site/ftplugin/wig.lua" <<'LUA'
local root = vim.fs.root(0, "wig.toml")

if root then
  vim.lsp.start { name = "wig", cmd = { "wig", "lsp" }, root_dir = root }
end
LUA

echo "installed: $site/parser/wig.so"
