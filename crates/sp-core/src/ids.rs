//! Entities are dense numbers that start at zero, so a column is an array and an identifier is a position in it.

use crate::codec::{Decode, DecodeError, Encode, Reader, Writer};

macro_rules! id {
    ($(#[$doc:meta])* $name:ident) => {
        $(#[$doc])*
        #[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
        pub struct $name(pub u32);

        impl $name {
            pub fn index(self) -> usize {
                self.0 as usize
            }

            /// # Panics
            /// When there are more than four billion of them, which the data limits make impossible.
            pub fn from_index(index: usize) -> Self {
                Self(u32::try_from(index).expect("more entities than an identifier can name"))
            }
        }

        impl Encode for $name {
            fn encode(&self, out: &mut Writer) {
                self.0.encode(out);
            }
        }

        impl Decode for $name {
            fn decode(from: &mut Reader<'_>) -> Result<Self, DecodeError> {
                u32::decode(from).map(Self)
            }
        }
    };
}

id!(
    /// A country, a dependent territory or an area with a government of its own.
    CountryId
);
id!(
    /// The first division of a country: state, province, department.
    RegionId
);
id!(
    /// The place with a local government and a budget.
    MunicipalityId
);
id!(
    /// An inhabited place inside a municipality. It has no government of its own.
    LocalityId
);
id!(
    /// A person with a name. Everyone else is counted in groups.
    PersonId
);
