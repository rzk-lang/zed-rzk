# Rzk for Zed

This extension provides syntax highlighting, bracket matching, indentation,
and an outline for `.rzk` and `.rzk.md` files. It runs `rzk lsp` for diagnostics, hover,
completion, navigation, and formatting.

## Local installation

1. Install [Rzk](https://github.com/rzk-lang/rzk) and check that
   `rzk lsp --help` works in the project terminal, or
   [choose an executable](#choosing-an-rzk-executable) in Zed.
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

## Choosing an Rzk executable

By default, the extension runs `rzk lsp` using the executable on `PATH`.
To use a different build, add the following to your Zed settings or to
`.zed/settings.json` in the project root. Replace the example path with
the absolute path to the executable.

```json
{
  "lsp": {
    "rzk": {
      "binary": {
        "path": "/absolute/path/to/rzk",
        "arguments": ["lsp"]
      }
    }
  }
}
```

[Zed's binary override](https://zed.dev/docs/configuring-languages)
replaces the whole command, so include `"arguments": ["lsp"]` even if you
only change the path. Run `editor: restart language server` to apply the
change. The setting covers both Rzk and Literate Rzk.

## Unicode input

In a `.rzk` file or an `rzk` code block, type `\to` and press Enter with
the completion selected to insert `→`. If the menu is hidden, run
`editor: show completions`. A backslash on its own still starts a lambda.

| Type | Insert |
| --- | --- |
| `\to`, `\mapsto`, `\implies` | →, ↦, ⇒ |
| `\Sigma`, `\pi1`, `\pi2` | Σ, π₁, π₂ |
| `\equiv`, `\le`, `\land`, `\lor` | ≡, ≤, ∧, ∨ |
| `\top`, `\bot`, `\sqcup`, `\sqcap` | ⊤, ⊥, ⊔, ⊓ |
| `\flat`, `\sharp`, `\op` | ♭, ♯, ᵒᵖ |
| `\bbI`, `0\_i`, `1\_2`, `x\_1` | 𝕀, 0ᵢ, 1₂, x₁ |

The [full list](snippets/rzk.json) includes Greek letters and subscripts.
The abbreviations follow Nikolai Kudasov's
[Agda-style input method for the Rzk playground](https://github.com/rzk-lang/rzk/blob/95f71ef9b68a8f538be9f91589dda1ee6a577f6b/rzk-playground/src/editor/agda-input.ts).
The extension adds `\pi1`, `\pi2`, `\bbI`, `\II`, and `\op` for Rzk.

## Literate Rzk

Zed selects **Literate Rzk** for `.rzk.md` files. Include the file in
`rzk.yaml` just as you would a plain `.rzk` file. Start each Rzk block
with three backticks followed by `rzk` at the beginning of a line.
Put `#lang rzk-1` in the first block only.

Zed uses its Markdown parser for the document and highlights each fenced
block in the language named on the opening line. The Rzk server sees the
whole file, so a later block can refer to an earlier definition. Ordinary
`.md` files keep their Markdown mode.

To try it, open [examples/literate](examples/literate) as a project.
In [arrows.rzk.md](examples/literate/arrows.rzk.md), go to definition on
`constant` in the second block. Then replace the last `a` in
`constant A a 1₂ = a` with `unit` and save. Rzk should report a type
error on that line. Undo the change and save to clear the error.

## Limitations

- For hover ranges and diagnostics on save, use a build containing
  [Rzk PR #417](https://github.com/rzk-lang/rzk/pull/417).
  With Rzk 0.11.5, run `editor: restart language server` to refresh
  diagnostics after saving.
- Zed 1.33 only offers its built-in preview in Markdown mode.
  Use the language selector to switch to **Markdown** for preview and
  back to **Literate Rzk** for the Rzk server.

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

Unicode completions use [Zed's snippet format](https://zed.dev/docs/extensions/snippets).
Registering them for Rzk also covers injected Rzk blocks and leaves Markdown
prose alone.

The literate mode uses the fenced code and inline Markdown conventions
from [Zed's guide to code injections](https://zed.dev/docs/extensions/languages#code-injections).
The list settings and query captures follow
[Zed's Markdown support](https://github.com/zed-industries/zed/tree/v1.33.0/crates/grammars/src/markdown).
CI checks the queries against Zed's pinned fork of
[Matthias Deiml's Markdown grammar](https://github.com/zed-industries/tree-sitter-markdown).
The constant arrow example uses the standard definition of a constant function.

CI also checks a fixed revision of [sHoTT](https://github.com/rzk-lang/sHoTT)
by the [sHoTT contributors](https://github.com/rzk-lang/sHoTT/blob/f3176d918c293faa42efbdda729963aba05bbf7e/src/CONTRIBUTORS.md).
It checks Markdown injections, parses each Rzk block independently, compares
highlighted function names with declarations, and counts outline entries.
