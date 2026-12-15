//! A part of the bytes of a source, asked and answered.
//!
//! Pattern: Value object – the question and the answer of a range read, without any transport type.

use std::fmt;
use std::num::NonZeroU32;

use fs_kernel_types::coded::Coded;

use crate::DeliveryCode;

/// Pattern: Value object – `length` bytes from `offset` on; the last one still has a number.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ByteRange {
    offset: u64,
    length: NonZeroU32,
}

impl ByteRange {
    /// The range of `length` bytes at `offset`.
    ///
    /// # Errors
    /// `range`: it would end past the last number.
    pub fn new(offset: u64, length: NonZeroU32) -> Result<Self, Coded<DeliveryCode>> {
        match offset.checked_add(u64::from(length.get()) - 1) {
            Some(_) => Ok(Self { offset, length }),
            None => Err(Coded::new(DeliveryCode::Range)),
        }
    }

    /// The index of the first byte.
    #[must_use]
    pub fn offset(&self) -> u64 {
        self.offset
    }

    /// How many bytes.
    #[must_use]
    pub fn length(&self) -> NonZeroU32 {
        self.length
    }

    /// The index of the last byte.
    #[cfg(feature = "http")]
    pub(crate) fn last(self) -> u64 {
        self.offset + (u64::from(self.length.get()) - 1)
    }
}

/// Pattern: Value object – which state of the data an answer came from (`ETag`, else `Last-Modified`), opaque. The
/// text is the server's, so `Debug` does not print it.
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct DataVersion(String);

/// The longest version text; what servers send is far shorter.
const VERSION_BYTES: usize = 256;

impl DataVersion {
    /// A version as a server or a store writes it (an `ETag` or `Last-Modified` value): 1 to 256 bytes of visible
    /// ASCII and space, what a header can hold.
    ///
    /// # Errors
    /// `data-version`.
    pub fn parse(wire: &str) -> Result<Self, Coded<DeliveryCode>> {
        let plain = |b: u8| b == b' ' || b.is_ascii_graphic();
        if wire.is_empty() || wire.len() > VERSION_BYTES || !wire.bytes().all(plain) {
            return Err(Coded::new(DeliveryCode::DataVersion));
        }
        Ok(Self(wire.to_owned()))
    }

    /// The text, for a store or the wire only; `Debug` stays blind.
    #[must_use]
    pub fn as_wire(&self) -> &str {
        &self.0
    }
}

impl fmt::Debug for DataVersion {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DataVersion(..)")
    }
}

/// Pattern: Value object – the bytes of one range, never more than asked.
#[derive(Clone, PartialEq, Eq)]
pub struct RangeAnswer {
    bytes: Vec<u8>,
    version: Option<DataVersion>,
}

impl RangeAnswer {
    /// An answer of `bytes` to `asked`, from any transport. The object keeps its rule: never more bytes than asked.
    ///
    /// # Errors
    /// `too-many-bytes`.
    pub fn within(
        asked: ByteRange,
        bytes: Vec<u8>,
        version: Option<DataVersion>,
    ) -> Result<Self, Coded<DeliveryCode>> {
        // A length past what this device can count is past what any body can reach.
        if bytes.len() > usize::try_from(asked.length().get()).unwrap_or(usize::MAX) {
            return Err(Coded::new(DeliveryCode::TooManyBytes));
        }
        Ok(Self { bytes, version })
    }

    /// The bytes.
    #[must_use]
    pub fn as_bytes(&self) -> &[u8] {
        &self.bytes
    }

    /// The version of the data, if the source names one.
    #[must_use]
    pub fn version(&self) -> Option<&DataVersion> {
        self.version.as_ref()
    }
}

impl fmt::Debug for RangeAnswer {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "RangeAnswer({} bytes)", self.bytes.len())
    }
}

#[cfg(test)]
mod tests;
