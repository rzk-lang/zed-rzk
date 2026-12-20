# Rzk for Zed

This extension provides syntax highlighting, bracket matching, indentation,
and an outline for `.rzk` files. It runs `rzk lsp` for diagnostics, hover,
completion, navigation, and formatting.

## Local installation

1. Install [Rzk](https://github.com/rzk-lang/rzk) and check that
   `rzk lsp --help` works in the project terminal.
2. Install Rust with [rustup](https://rustup.rs/). In Zed, run
   `zed: install dev extension` and select this repository.
3. Open the directory containing `rzk.yaml` and a file listed in its
   `include` section.

For example, save the following as `main.rzk`.

```rzk
#lang rzk-1
#define id (A : U) (x : A) : A := x
#check id Unit unit : Unit
```

In `rzk.yaml`, include this file.

```yaml
include:
  - main.rzk
```

Go to definition on `id` in the last line should take you to the preceding
declaration.

## Limitations

The extension leaves `.rzk.md` files in Markdown mode.
Rzk 0.11.5 relies on file watchers for rechecking. If diagnostics are stale
after saving, run `editor: restart language server` in Zed.

## Development

The extension follows [Zed's language extension API](https://zed.dev/docs/extensions/languages)
and uses the same server command as the
[Rzk VS Code extension](https://github.com/rzk-lang/vscode-rzk).
The language server is part of Rzk, with contributions by Abdelrahman Abounegm
and Ekaterina Maximova.

When updating [tree-sitter-rzk](https://github.com/rzk-lang/tree-sitter-rzk),
pin its commit in `extension.toml` and copy `queries/highlights.scm` to
`languages/rzk/`. To test an unpublished grammar commit, set the grammar
repository to a local `file://` URL in your development copy.
