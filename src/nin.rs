use zed::LanguageServerId;
use zed_extension_api::{self as zed, Result};

struct NinExtension;

impl zed::Extension for NinExtension {
    fn new() -> Self {
        Self
    }

    fn language_server_command(
        &mut self,
        _language_server_id: &LanguageServerId,
        worktree: &zed::Worktree,
    ) -> Result<zed::Command> {
        let path = worktree
            .which("niva")
            .or_else(|| {
                let home = std::env::var("HOME").ok()?;
                let path = format!("{home}/.niva/niva/bin/niva");
                std::fs::metadata(&path).is_ok().then_some(path)
            })
            .ok_or_else(|| "niva must be installed in ~/.niva/niva/bin or on your $PATH".to_string())?;
        Ok(zed::Command {
            command: path,
            args: vec!["lsp".to_string()],
            env: Default::default(),
        })
    }
}

zed::register_extension!(NinExtension);
