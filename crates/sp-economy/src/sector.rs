//! What is produced, what is traded and what money is spent on.

use crate::book::list;

list!(
    /// What people work in.
    Sector { Farming, Mining, Industry, Energy, Building, Commerce, Finance, Technology, Public }
);

list!(
    /// What crosses borders.
    Product { Food, Fuel, Ore, Goods, Services }
);

list!(
    /// What families buy, which is what inflation is made of.
    Basket { Food, Housing, Transport, Health, School, Other }
);

list!(
    /// Where a government spends what it decides.
    Area { Health, Education, Assistance, Infrastructure, Defence, Safety, Administration, Science }
);

list!(
    /// Taxes, in the order of their rates.
    Tax { Income, Profit, Consumption, Trade, Contributions, Other }
);

impl Sector {
    /// How much a job produces against the average of the country, in thousandths.
    pub const fn output_of_a_job(self) -> u64 {
        [420, 3000, 1150, 2800, 720, 760, 2400, 2000, 950][self as usize]
    }

    /// The sector that makes each product.
    pub const fn of(product: Product) -> Self {
        match product {
            Product::Food => Self::Farming,
            Product::Fuel | Product::Ore => Self::Mining,
            Product::Goods => Self::Industry,
            Product::Services => Self::Commerce,
        }
    }
}

/// Where the money of an investment goes, in thousandths.
pub const INVESTED: [i64; Sector::COUNT] = [0, 0, 330, 20, 480, 60, 10, 100, 0];
/// Where the purchases of governments go.
pub const PURCHASED: [i64; Sector::COUNT] = [10, 0, 260, 60, 230, 320, 20, 100, 0];
/// Share of what governments spend on services that pays their own workers, in millionths. The rest is bought.
pub const PAYROLL: i64 = 580_000;
