/// A simple in-memory session history log for interactive console inputs.
pub struct ReplHistory {
    entries: Vec<String>,
}

impl ReplHistory {
    pub fn new() -> Self {
        Self { entries: Vec::new() }
    }

    /// Appends a new command string to the session log.
    pub fn push(&mut self, entry: String) {
        if !entry.trim().is_empty() {
            self.entries.push(entry);
        }
    }

    /// Retrieves all logged entries.
    pub fn list(&self) -> &Vec<String> {
        &self.entries
    }
}
