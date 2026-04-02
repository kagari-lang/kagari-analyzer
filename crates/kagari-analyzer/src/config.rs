#[derive(Debug, Clone)]
pub struct Config {
    pub pull_diagnostics: bool,
    pub semantic_tokens: bool,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            pull_diagnostics: true,
            semantic_tokens: false,
        }
    }
}
