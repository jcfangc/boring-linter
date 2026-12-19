use errors_derive::Error as DeriveError;
#[derive(DeriveError)]
pub(crate) struct DetachedError;
