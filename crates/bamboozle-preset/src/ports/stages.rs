//! Every stage one import is composed from, wired at one site.

use super::{BundleReader, Flattener, Identity, Installer, Journal, ProfileLibrary};

/// The five stages in pipeline order, then the journal they record through.
pub type Stages<'a> = (
    &'a dyn BundleReader,
    &'a dyn ProfileLibrary,
    &'a dyn Flattener,
    &'a dyn Identity,
    &'a dyn Installer,
    &'a dyn Journal,
);
