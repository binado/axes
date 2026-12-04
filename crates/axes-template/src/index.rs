//! Placeholder indices and the order they combine in.

use std::fmt;
use std::str::FromStr;

use crate::error::OrderError;

/// The one-letter label of a placeholder, as `i` in `%i{a,b}`.
///
/// Placeholders with the same index vary together; different indices are
/// crossed.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub struct Index(char);

impl TryFrom<char> for Index {
    type Error = OrderError;

    /// The index named by `c`.
    ///
    /// # Errors
    ///
    /// Returns [`OrderError::NotAnIndex`] unless `c` is a letter from `a` to `z`.
    fn try_from(c: char) -> Result<Self, Self::Error> {
        if c.is_ascii_lowercase() {
            Ok(Self(c))
        } else {
            Err(OrderError::NotAnIndex(c))
        }
    }
}

impl Index {
    /// The letter of this index.
    #[must_use]
    pub fn as_char(self) -> char {
        self.0
    }
}

impl fmt::Display for Index {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

/// Distinct indices, outermost first: the last varies fastest.
///
/// # Examples
///
/// ```
/// use axes_template::Order;
///
/// let order: Order = "ji".parse()?;
/// assert_eq!(order.to_string(), "ji");
/// assert!("ii".parse::<Order>().is_err());
/// # Ok::<(), axes_template::error::OrderError>(())
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Order(Vec<Index>);

impl Order {
    /// The indices, outermost first.
    #[must_use]
    pub fn indices(&self) -> &[Index] {
        &self.0
    }
}

impl FromStr for Order {
    type Err = OrderError;

    /// Reads one letter per index, as `ji`.
    ///
    /// # Errors
    ///
    /// Returns an [`OrderError`] for empty text, a character that is not
    /// `a` to `z`, or an index given twice.
    fn from_str(text: &str) -> Result<Self, Self::Err> {
        if text.is_empty() {
            return Err(OrderError::Empty);
        }
        let mut indices: Vec<Index> = Vec::with_capacity(text.len());
        for c in text.chars() {
            let index = Index::try_from(c)?;
            if indices.contains(&index) {
                return Err(OrderError::Repeated(index));
            }
            indices.push(index);
        }
        Ok(Self(indices))
    }
}

impl fmt::Display for Order {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.iter().try_for_each(|index| write!(f, "{index}"))
    }
}
