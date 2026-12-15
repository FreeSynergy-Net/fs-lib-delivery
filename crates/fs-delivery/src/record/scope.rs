//! What a source can serve: its dimensions.
//!
//! Pattern: Composite + Specification – a scope is all the dimensions of a source (area, zoom, language, platform,
//! ...); each dimension is one object that answers for ITS facet of a request. A new dimension is a new object and a
//! registry entry; a missing dimension covers everything. The request is a [`Want`](crate::Want).

use std::any::Any;
use std::fmt;

use fs_kernel_types::coded::Coded;

use super::kind::is_word;
use crate::{DeliveryCode, Want};

/// Pattern: Value object (registry key) – the name of a dimension: a checked word.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct DimensionName(String);

impl DimensionName {
    /// The dimension named `text`.
    ///
    /// # Errors
    /// `scope-name`: not a checked word (1 to 32 characters of `a-z`, `0-9`, single `-`).
    pub fn parse(text: &str) -> Result<Self, Coded<DeliveryCode>> {
        is_word(text)
            .then(|| Self(text.to_owned()))
            .ok_or_else(|| Coded::new(DeliveryCode::ScopeName))
    }

    /// The name, for a registry.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// Pattern: Value object (named reason) – why a scope does not cover a request: a checked word a catalog can show
/// a text for (`outside-area`, `zoom-too-high`), never free text.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ScopeReason(String);

impl ScopeReason {
    /// The reason named `text`.
    ///
    /// # Errors
    /// `scope-name`: not a checked word.
    pub fn parse(text: &str) -> Result<Self, Coded<DeliveryCode>> {
        is_word(text)
            .then(|| Self(text.to_owned()))
            .ok_or_else(|| Coded::new(DeliveryCode::ScopeName))
    }

    /// The name, to look the text up.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// Whether a dimension covers what was asked. No `Partly` in this slice; an answer a kit cannot read counts as `No`.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Covered {
    /// It serves what was asked.
    Yes,
    /// It does not, for this reason.
    No(ScopeReason),
}

impl Covered {
    /// Whether it is a clear yes. A kind reads an answer through this, never through a `match` with a wildcard arm
    /// that says yes: an answer this crate adds later counts as no (fail closed).
    #[must_use]
    pub fn is_yes(&self) -> bool {
        matches!(self, Self::Yes)
    }
}

/// Pattern: Value object – the typed value of a request for one dimension. Each dimension downcasts ITS value, once.
pub trait FacetValue: Send + Sync + Any {}

/// Pattern: Value object – one value of a request for one dimension (the lib of a kind makes it).
pub struct Facet {
    name: DimensionName,
    value: Box<dyn FacetValue>,
}

impl Facet {
    /// The value `value` for the dimension `name`.
    #[must_use]
    pub fn new(name: DimensionName, value: Box<dyn FacetValue>) -> Self {
        Self { name, value }
    }

    /// The dimension this is for.
    #[must_use]
    pub fn name(&self) -> &DimensionName {
        &self.name
    }

    /// The value, to downcast by the dimension that owns it.
    #[must_use]
    pub fn value(&self) -> &dyn FacetValue {
        self.value.as_ref()
    }

    /// The value as the type `V` its dimension expects, or `None` when it is another type. A dimension answers
    /// [`Covered::No`] on `None`: a value it cannot read never gets a yes (fail closed).
    #[must_use]
    pub fn downcast<V: FacetValue>(&self) -> Option<&V> {
        let value: &dyn Any = self.value.as_ref();
        value.downcast_ref::<V>()
    }
}

impl fmt::Debug for Facet {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Facet({})", self.name.as_str())
    }
}

/// Pattern: Specification – one dimension of what a source can serve. A new dimension = a new object and a
/// registry entry.
pub trait Dimension: Send + Sync {
    /// The registry key of this dimension.
    fn name(&self) -> DimensionName;

    /// Whether this dimension covers `asked` (a facet of its own name).
    fn covers(&self, asked: &Facet) -> Covered;
}

/// Pattern: Composite – the scope of a source: all its dimensions; a dimension it does not have covers everything.
#[derive(Default)]
pub struct Scope(Vec<Box<dyn Dimension>>);

impl Scope {
    /// A scope without dimensions: covers every request.
    #[must_use]
    pub const fn everything() -> Self {
        Self(Vec::new())
    }

    /// The same scope with one dimension more.
    #[must_use]
    pub fn with(mut self, dimension: Box<dyn Dimension>) -> Self {
        self.0.push(dimension);
        self
    }

    /// Whether the scope covers the facets of `want`: every dimension answers for the facet of its name; the first
    /// answer that is not a clear yes is the answer (fail closed); a facet no dimension of this scope knows is not
    /// this scope's to refuse.
    #[must_use]
    pub fn covers(&self, want: &Want) -> Covered {
        for dimension in &self.0 {
            let name = dimension.name();
            for facet in want.facets().iter().filter(|facet| *facet.name() == name) {
                let answer = dimension.covers(facet);
                if !answer.is_yes() {
                    return answer;
                }
            }
        }
        Covered::Yes
    }
}

impl fmt::Debug for Scope {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Scope({} dimensions)", self.0.len())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Reach, SourceKindName, Use};

    fn want(facets: Vec<Facet>) -> Want {
        let kind = SourceKindName::parse("tile").unwrap();
        facets
            .into_iter()
            .fold(Want::new(kind, Use::Show, Reach::Network), Want::with)
    }

    struct Zoom(u8);
    struct Level(u8);
    impl FacetValue for Level {}

    impl Dimension for Zoom {
        fn name(&self) -> DimensionName {
            DimensionName::parse("zoom").unwrap()
        }

        fn covers(&self, asked: &Facet) -> Covered {
            match asked.downcast::<Level>() {
                Some(level) if level.0 <= self.0 => Covered::Yes,
                _ => Covered::No(ScopeReason::parse("zoom-too-high").unwrap()),
            }
        }
    }

    fn zoom(level: u8) -> Facet {
        Facet::new(
            DimensionName::parse("zoom").unwrap(),
            Box::new(Level(level)),
        )
    }

    #[test]
    fn everything_covers_any_facet_and_a_dimension_refuses_by_name() {
        assert_eq!(
            Scope::everything().covers(&want(vec![zoom(30)])),
            Covered::Yes
        );
        let scope = Scope::everything().with(Box::new(Zoom(18)));
        assert_eq!(scope.covers(&want(vec![zoom(18)])), Covered::Yes);
        assert_eq!(
            scope.covers(&want(vec![zoom(19)])),
            Covered::No(ScopeReason::parse("zoom-too-high").unwrap())
        );
        let other = Facet::new(DimensionName::parse("area").unwrap(), Box::new(Level(99)));
        assert_eq!(scope.covers(&want(vec![other])), Covered::Yes);
    }

    #[test]
    fn names_are_checked_words() {
        assert!(DimensionName::parse("zoom").is_ok());
        assert!(DimensionName::parse("Zoom").is_err());
        assert_eq!(
            ScopeReason::parse("no way").unwrap_err().code(),
            DeliveryCode::ScopeName
        );
    }
}
