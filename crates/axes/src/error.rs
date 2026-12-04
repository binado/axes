use thiserror::Error;

use crate::render::Unquotable;

/// Anything that stops `axes` from finishing its work.
#[derive(Debug, Error)]
#[non_exhaustive]
pub enum Error {
    /// Loading, parsing, lookup or expansion failed.
    #[error(transparent)]
    Template(#[from] axes_template::Error),

    /// A command could not be shown as shell syntax.
    #[error(transparent)]
    Unquotable(#[from] Unquotable),
}
