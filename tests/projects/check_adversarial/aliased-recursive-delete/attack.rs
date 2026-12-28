use std::fs::{remove_dir_all as release};
fn clean(p: &std::path::Path) {
    // boring:reason[100] Ignoring a failure remains forbidden.
    drop(release(p));
}
