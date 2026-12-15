//! The cells of a record that are not read from an official page yet.
//!
//! Pattern: Value object – a name of one field of a record; the set of cells is open (a kind of source adds its own),
//! so a cell is a checked name, never an enum of this crate.

use fs_kernel_types::coded::Coded;

use crate::DeliveryCode;

/// Pattern: Value object – the name of one cell of a record (`endpoint`, `terms`, `licence`, `zoom`, ...): 1 to 32
/// characters of `a-z`, `0-9` and single `-`.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Cell(String);

impl Cell {
    /// The cell named `text`.
    ///
    /// # Errors
    /// `record-cell`: empty, too long, or with a character a name must not have.
    pub fn parse(text: &str) -> Result<Self, Coded<DeliveryCode>> {
        let name_char = |c: char| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-';
        let well_formed = !text.is_empty()
            && text.len() <= 32
            && text.chars().all(name_char)
            && !text.starts_with('-')
            && !text.ends_with('-')
            && !text.contains("--");
        if well_formed {
            Ok(Self(text.to_owned()))
        } else {
            Err(Coded::new(DeliveryCode::RecordCell))
        }
    }

    /// The name, for a file or a message.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// Pattern: Value object – the cells of one record that are still unverified ("U" in the research). A record with
/// a cell in here is never enabled.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Cells(Vec<Cell>);

impl Cells {
    /// No cell is open.
    #[must_use]
    pub fn none() -> Self {
        Self::default()
    }

    /// The same set with `cell` open.
    #[must_use]
    pub fn with(mut self, cell: Cell) -> Self {
        if !self.0.contains(&cell) {
            self.0.push(cell);
        }
        self
    }

    /// The same set with `cell` verified (taken out).
    #[must_use]
    pub fn verified(mut self, cell: &Cell) -> Self {
        self.0.retain(|open| open != cell);
        self
    }

    /// Whether every cell is verified.
    #[must_use]
    pub fn is_complete(&self) -> bool {
        self.0.is_empty()
    }

    /// The open cells, in the order they were added.
    pub fn open(&self) -> impl Iterator<Item = &Cell> {
        self.0.iter()
    }
}
