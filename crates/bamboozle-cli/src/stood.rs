/// Where a person stands: the rows opened from Home down, and the row they
/// are on; and the names on the way to what they last went about, with what
/// was known of Studio then.
#[derive(Debug, Default)]
pub(crate) struct Stood {
    pub(crate) opened: Vec<usize>,
    pub(crate) at: usize,
    pub(crate) trail: Vec<String>,
    pub(crate) context: String,
}

impl Stood {
    /// Goes a level down, onto the first row, when the row opens.
    pub(crate) fn down(&mut self, opens: bool) {
        if opens {
            self.opened.push(self.at);
            self.at = usize::MIN;
        }
    }

    /// Goes a level up, onto the row that was opened; on Home it stays.
    pub(crate) fn up(&mut self) {
        self.at = self.opened.pop().unwrap_or(self.at);
    }
}
