//! Launch the Rzk language server using Zed's language extension API.
//! The command follows the Rzk project's VS Code client (rzk-lang/vscode-rzk).

use zed_extension_api as zed;

struct Rzk;

impl zed::Extension for Rzk {
    fn new() -> Self {
        Self
    }

    fn language_server_command(
        &mut self,
        _: &zed::LanguageServerId,
        worktree: &zed::Worktree,
    ) -> zed::Result<zed::Command> {
        let command = worktree.which("rzk").ok_or_else(|| {
            "Could not find rzk on PATH. Install Rzk and check that 'rzk lsp --help' works in the project terminal.".to_string()
        })?;
        Ok(zed::Command {
            command,
            args: vec!["lsp".into()],
            env: Default::default(),
        })
    }
}

zed::register_extension!(Rzk);
