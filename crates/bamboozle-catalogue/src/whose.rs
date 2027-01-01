//! The one sentence saying whose a vendor's files are, shared by every
//! vendor and by both ways the files arrive, and where a refused fetch
//! sends the person: to download the file and let the tool find it.

use bamboozle_run::Catalogue;

/// Whose the vendor's files are: downloaded from the manufacturer's own
/// site, and the manufacturer's; or those of who published them instead.
pub(crate) fn said(vendor: &dyn Catalogue) -> String {
    let (maker, page) = (vendor.publisher(), vendor.page());
    format!("These files are downloaded from {maker}'s own site, {page}, and belong to {maker}.")
}

/// The way on from a fetch that was refused: bringing the file.
pub(crate) fn way_on(vendor: &dyn Catalogue) -> Option<String> {
    let (wanted, page) = (vendor.package_name(), vendor.page());
    Some(format!(
        "download {wanted} yourself from {page} and run bamboozle again; it picks the file up"
    ))
}
