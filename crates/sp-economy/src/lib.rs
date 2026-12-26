//! Money, work and prices of the whole world, month by month (`docs/economy-guide.md`).
//!
//! Shares, rates and indexes are counted in millionths. Nothing here uses floating point.

pub mod book;
pub mod companies;
pub mod economy;
pub mod links;
pub mod locals;
pub mod money;
pub mod nation;
pub mod sector;
pub mod trade;

pub use book::{Book, Debtor, Flow, Holder};
pub use companies::{Companies, Company};
pub use economy::{Economy, Outside};
pub use links::Links;
pub use locals::Locals;
pub use money::Currency;
pub use nation::{Around, Demand, Nation, Policy};
pub use sector::{Area, Basket, Product, Sector, Tax};
pub use trade::Trade;
