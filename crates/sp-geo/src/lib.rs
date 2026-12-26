//! What a game starts from and never changes: the places of the world, their first values with the origin of each one, and the rules of
//! each country. It is loaded once from the data package and shared by everything.

pub mod fact;
pub mod geography;
pub mod package;
pub mod past;
pub mod shapes;

pub use fact::{Confidence, Fact, Facts, Field, Measure, Method, MethodId};
pub use geography::{
    Country, Culture, Currency, Geography, Localities, Municipalities, Offices, Region, RuleOrigin, SpecialArea,
    Standing, Vital,
};
pub use package::{PackageError, Provenance, SourceNote};
pub use shapes::Shapes;
