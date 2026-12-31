/// The file a person brings for a vendor the tool does not fetch from.
/// Contract: docs/contracts/face.md
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Brought {
    /// The name the vendor publishes the file under.
    pub file: String,
    /// The page the person downloads it from.
    pub page: String,
    /// The folder it is looked for in.
    pub folder: String,
}
