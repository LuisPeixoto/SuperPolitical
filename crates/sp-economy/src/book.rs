//! The accounts of a country, in double entry (SIM-12, ECO-01): whatever leaves somebody arrives at somebody else.
//!
//! Amounts are cents of a dollar of the first day of the data, counted by what they buy at home. So a thousand is as much bread in 2055 as in 2026,
//! and prices that rise are written as what they are: whoever has money loses a little to whoever owes it.

use sp_core::codec::{Decode, DecodeError, Encode, Reader, Writer};
use sp_core::{codec, part};

macro_rules! list {
    ($(#[$doc:meta])* $name:ident { $($(#[$item:meta])* $variant:ident),* $(,)? }) => {
        $(#[$doc])*
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
        pub enum $name { $($(#[$item])* $variant),* }

        impl $name {
            pub const ALL: &'static [Self] = &[$(Self::$variant),*];
            pub const COUNT: usize = Self::ALL.len();

            pub const fn index(self) -> usize {
                self as usize
            }
        }
    };
}
pub(crate) use list;

list!(
    /// Who has money in the bank.
    Holder { Families, Companies, Nation, Regions, Towns }
);

list!(
    /// Who owes money to the banks. The nation owes in bonds.
    Debtor { Families, Companies, Regions, Towns }
);

list!(
    /// Why money changed hands. The amounts of the last month are kept for each one.
    Flow {
        Wages,
        PublicWages,
        Purchases,
        Consumption,
        Exports,
        Imports,
        IncomeTax,
        ProfitTax,
        ConsumptionTax,
        TradeTax,
        Contributions,
        OtherRevenue,
        LocalTax,
        Pensions,
        Assistance,
        RegionTransfers,
        TownTransfers,
        Dividends,
        BankDividends,
        DepositInterest,
        FamilyInterest,
        CompanyInterest,
        RegionInterest,
        TownInterest,
        BondInterest,
        ForeignInvestment,
        ForeignIncome,
        NewLoans,
        LoansRepaid,
        Defaults,
        BondsSold,
        BondsBought,
        /// What prices took from the banks and gave to who owes them, or the other way.
        Erosion,
        /// What the exchange rate gave to the banks or took from them.
        Revaluation,
        Rescue,
        /// Money that families receive from abroad.
        Support,
        /// Debts between countries that nobody expects to be paid.
        Relief,
    }
);

/// Money in the bank, debts and what the country has abroad.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Book {
    /// In the bank, by `Holder`.
    cash: [i64; Holder::COUNT],
    /// Owed to the banks, by `Debtor`.
    loans: [i64; Debtor::COUNT],
    /// Bonds of the nation held by banks and by families.
    bonds: [i64; 2],
    /// What the banks have abroad less what they owe there, in cents of dollar of the world. All the countries together have nothing.
    abroad: i64,
    /// The same, by what it buys at home.
    foreign: i64,
    /// What the banks have of their own.
    equity: i64,
    /// By `Flow`, since the month began.
    flows: [i64; Flow::COUNT],
}

codec!(Book { cash, loans, bonds, abroad, foreign, equity, flows });

/// The first day: who has what. The families have everything the others do not, so the accounts begin closed.
pub struct Opening {
    pub loans: [i64; Debtor::COUNT],
    pub bonds: i64,
    /// Share of the bonds that families hold, in millionths.
    pub families: i64,
    /// Money of the companies, the nation, the regions and the towns.
    pub cash: [i64; Holder::COUNT - 1],
    pub equity: i64,
}

impl Book {
    pub fn open(opening: &Opening) -> Self {
        let held = part(opening.bonds, opening.families);
        let bonds = [opening.bonds - held, held];
        let [companies, nation, regions, towns] = opening.cash;
        let assets: i64 = opening.loans.iter().sum::<i64>() + bonds[0];
        let families = assets - opening.equity - opening.cash.iter().sum::<i64>();
        Self {
            cash: [families, companies, nation, regions, towns],
            loans: opening.loans,
            bonds,
            abroad: 0,
            foreign: 0,
            equity: opening.equity,
            flows: [0; Flow::COUNT],
        }
    }

    /// Between two holders of money.
    pub fn pay(&mut self, why: Flow, from: Holder, to: Holder, amount: i64) {
        self.cash[from.index()] -= amount;
        self.cash[to.index()] += amount;
        self.flows[why.index()] += amount;
    }

    /// To the banks. A negative amount comes from them.
    pub fn pay_banks(&mut self, why: Flow, from: Holder, amount: i64) {
        self.cash[from.index()] -= amount;
        self.equity += amount;
        self.flows[why.index()] += amount;
    }

    /// Money that comes from another country, in cents of dollar of the world and by what they buy here. Negative when it goes there.
    pub fn from_abroad(&mut self, why: Flow, to: Holder, dollars: i64, here: i64) {
        self.abroad += dollars;
        self.foreign += here;
        self.cash[to.index()] += here;
        self.flows[why.index()] += here;
    }

    /// The banks lend, which makes new money, or receive back what they lent, which ends it.
    pub fn lend(&mut self, debtor: Debtor, amount: i64) {
        self.loans[debtor.index()] += amount;
        self.cash[debtor.holder().index()] += amount;
        self.flows[if amount > 0 { Flow::NewLoans } else { Flow::LoansRepaid }.index()] += amount.abs();
    }

    /// Somebody will never pay. The banks lose it.
    pub fn default(&mut self, debtor: Debtor, amount: i64) {
        self.loans[debtor.index()] -= amount;
        self.equity -= amount;
        self.flows[Flow::Defaults.index()] += amount;
    }

    /// The nation sells bonds to the banks and to the families, or buys them back with a negative amount.
    pub fn sell_bonds(&mut self, to_banks: i64, to_families: i64) {
        self.bonds[0] += to_banks;
        self.bonds[1] += to_families;
        self.cash[Holder::Families.index()] -= to_families;
        self.cash[Holder::Nation.index()] += to_banks + to_families;
        let total = to_banks + to_families;
        self.flows[if total > 0 { Flow::BondsSold } else { Flow::BondsBought }.index()] += total.abs();
    }

    /// The nation will not pay a part of its bonds. Banks and families lose it.
    pub fn cut_bonds(&mut self, share: i64) -> i64 {
        let lost = [part(self.bonds[0], share), part(self.bonds[1], share)];
        self.bonds[0] -= lost[0];
        self.bonds[1] -= lost[1];
        self.equity -= lost[0];
        self.flows[Flow::Defaults.index()] += lost[0] + lost[1];
        lost[0] + lost[1]
    }

    /// Prices rose by a share: all the money and all the debts buy less. Each region and each town counts its own loss, so they come added up:
    /// money and debt of the regions, and money and debt of the towns.
    pub fn erode(&mut self, share: i64, regions: (i64, i64), towns: (i64, i64)) {
        let mut banks = 0;
        let own = |amount: i64| part(amount, share);
        let cash = [own(self.cash[0]), own(self.cash[1]), own(self.cash[2]), regions.0, towns.0];
        for (cash, lost) in self.cash.iter_mut().zip(cash) {
            *cash -= lost;
            banks += lost;
        }
        let loans = [own(self.loans[0]), own(self.loans[1]), regions.1, towns.1];
        for (loan, lost) in self.loans.iter_mut().zip(loans) {
            *loan -= lost;
            banks -= lost;
        }
        for (at, bonds) in self.bonds.iter_mut().enumerate() {
            let lost = part(*bonds, share);
            *bonds -= lost;
            if at == 0 {
                banks -= lost;
            }
        }
        self.equity += banks;
        self.flows[Flow::Erosion.index()] += banks;
    }

    /// What was owed abroad will not be paid, or what was lent there will not come back when it is negative. The banks win or lose it.
    pub fn forgive(&mut self, dollars: i64, here: i64) {
        self.abroad += dollars;
        self.foreign += here;
        self.equity += here;
        self.flows[Flow::Relief.index()] += here;
    }

    /// What is abroad is worth another amount at home. `worth` is what a dollar of the world buys here, in millionths.
    pub fn revalue(&mut self, worth: i64) {
        let now = part(self.abroad, worth);
        let change = now - self.foreign;
        self.foreign = now;
        self.equity += change;
        self.flows[Flow::Revaluation.index()] += change;
    }

    pub fn begin_month(&mut self) {
        self.flows = [0; Flow::COUNT];
    }

    pub fn cash(&self, holder: Holder) -> i64 {
        self.cash[holder.index()]
    }

    pub fn owed(&self, debtor: Debtor) -> i64 {
        self.loans[debtor.index()]
    }

    pub fn bonds(&self) -> i64 {
        self.bonds.iter().sum()
    }

    /// Bonds in the hands of families.
    pub fn bonds_of_families(&self) -> i64 {
        self.bonds[1]
    }

    pub fn lent(&self) -> i64 {
        self.loans.iter().sum()
    }

    /// All the money in the banks.
    pub fn money(&self) -> i64 {
        self.cash.iter().sum()
    }

    pub fn equity(&self) -> i64 {
        self.equity
    }

    /// In cents of dollar of the world.
    pub fn abroad(&self) -> i64 {
        self.abroad
    }

    pub fn foreign(&self) -> i64 {
        self.foreign
    }

    pub fn flow(&self, flow: Flow) -> i64 {
        self.flows[flow.index()]
    }

    /// What the banks have is what they owe plus what is theirs. Every line of the book keeps it, to the last cent.
    pub fn is_closed(&self) -> bool {
        self.lent() + self.bonds[0] + self.foreign == self.money() + self.equity
    }
}

impl Debtor {
    pub fn holder(self) -> Holder {
        match self {
            Self::Families => Holder::Families,
            Self::Companies => Holder::Companies,
            Self::Regions => Holder::Regions,
            Self::Towns => Holder::Towns,
        }
    }
}

impl Encode for Flow {
    fn encode(&self, out: &mut Writer) {
        (*self as u8).encode(out);
    }
}

impl Decode for Flow {
    fn decode(from: &mut Reader<'_>) -> Result<Self, DecodeError> {
        Self::ALL.get(usize::from(u8::decode(from)?)).copied().ok_or(DecodeError::Invalid("flow"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use sp_core::ONE;

    #[test]
    fn whatever_happens_the_accounts_stay_closed() {
        let mut book = Book::open(&Opening {
            loans: [400, 900, 50, 70],
            bonds: 1000,
            families: 300_000,
            cash: [200, 40, 10, 30],
            equity: 150,
        });
        assert!(book.is_closed());
        assert_eq!(book.bonds(), 1000);
        book.pay(Flow::Wages, Holder::Companies, Holder::Families, 90);
        book.pay_banks(Flow::FamilyInterest, Holder::Families, 7);
        book.pay_banks(Flow::DepositInterest, Holder::Families, -3);
        book.from_abroad(Flow::Exports, Holder::Companies, 101, 133);
        book.from_abroad(Flow::Imports, Holder::Companies, -40, -53);
        book.lend(Debtor::Companies, 77);
        book.lend(Debtor::Families, -13);
        book.default(Debtor::Families, 11);
        book.sell_bonds(31, 17);
        book.sell_bonds(-5, 0);
        book.erode(123_457, (1, 6), (3, 8));
        book.revalue(1_377_777);
        book.forgive(-9, -12);
        book.cut_bonds(ONE / 3);
        assert!(book.is_closed(), "{book:?}");
        assert_eq!(book.flow(Flow::Wages), 90);
        assert_eq!(book.abroad(), 52);
        book.begin_month();
        assert_eq!(book.flow(Flow::Wages), 0);
    }
}
