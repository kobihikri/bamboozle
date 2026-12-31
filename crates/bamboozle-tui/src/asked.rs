use bamboozle_run::Brought;

/// One question put to the person, with an answer a row. The view's cursor
/// says which row they are on.
/// Contract: docs/contracts/screen.md
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Asked {
    /// The step it is, such as `Start 1 of 5`.
    pub step: String,
    /// The question itself.
    pub question: String,
    /// Each answer, with a few words saying what it means.
    pub answers: Vec<(String, String)>,
    /// The file the person is to bring, when that is what is asked.
    pub brought: Option<Brought>,
    /// Whether there is a question before this one to go back to.
    pub back: bool,
}
