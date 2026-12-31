/// What a person went to do: with which manufacturers, by their places, and
/// whether filaments are to be removed, not added.
#[derive(Clone, Debug, Default)]
pub(crate) struct Errand {
    pub(crate) makers: Vec<usize>,
    pub(crate) removing: bool,
}
