//! A custom filament's id is `P` and the first seven hex digits of an MD5
//! over the filament's name, as Studio derives it; the digests here were
//! computed by the system's own `md5` tool.

use bamboozle_preset::filament_id;

const FILAMENT: &str = "Polymaker HT-PLA Pro";
const USER: &str = "3141592653";
/// md5("Polymaker HT-PLA Pro") begins d2e4b84.
const ID_ALONE: &str = "Pd2e4b84";
/// md5("Polymaker HT-PLA Pro@3141592653") begins 3b6ce60.
const ID_FOR_USER: &str = "P3b6ce60";
/// md5("Polymaker HT-PLA Pro#1") begins 642207a.
const ID_SECOND_ATTEMPT: &str = "P642207a";

// contract: PRE-17
#[test]
fn identity_id_matches_known_vectors() {
    assert_eq!(
        filament_id(FILAMENT, None, &[]),
        ID_ALONE,
        "the name alone is hashed"
    );
    let for_user = filament_id(FILAMENT, Some(USER), &[]);
    assert_eq!(
        for_user, ID_FOR_USER,
        "a logged-in user's id joins the hashed name"
    );
}

// contract: PRE-18
#[test]
fn identity_id_salts_a_collision() {
    let taken = [ID_ALONE.to_string()];

    let id = filament_id(FILAMENT, None, &taken);

    assert_eq!(
        id, ID_SECOND_ATTEMPT,
        "an id another filament owns is retried with the attempt appended"
    );
}
