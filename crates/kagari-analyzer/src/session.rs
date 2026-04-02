#[derive(Debug, Clone)]
pub struct Session {
    pub root_uri: Option<String>,
}

impl Session {
    pub fn new(root_uri: Option<String>) -> Self {
        Self { root_uri }
    }
}
