//! The economy of one country: what it can produce, who buys it, who works, and what prices do.

use sp_core::{ONE, Topic, codec, part, ratio, scale, toward};
use sp_geo::{Country, Measure};

use crate::book::{Book, Debtor, Flow, Holder, Opening};
use crate::sector::{Area, Basket, INVESTED, PAYROLL, PURCHASED, Product, Sector, Tax};

/// What can be going on in a country, by its position in `Nation::going` and `Nation::since`.
pub const RECESSION: usize = 0;
pub const PRICES: usize = 1;
pub const IDLE: usize = 2;
pub const BANKS: usize = 3;
pub const RATING: usize = 4;
pub const DEFAULT: usize = 5;
/// The parliament refused a budget.
pub const BLOCKED: usize = 6;
/// A month of a yearly amount or rate.
const MONTHS: i64 = 12;
/// Part of the capital that wears out in a year.
const WEAR: i64 = 50_000;
/// How much more than what is comfortable a country can produce.
pub const STRETCH: i64 = 1_030_000;
/// Share of trade in services, which no source of the game gives.
const SERVICES: i64 = 200_000;
/// Where regions and towns spend, in thousandths.
pub const REGION_SPENDING: [i64; Area::COUNT] = [280, 350, 0, 110, 0, 170, 90, 0];
pub const TOWN_SPENDING: [i64; Area::COUNT] = [280, 330, 0, 230, 0, 40, 120, 0];
/// Part of the interest of the central bank that banks pay to whoever keeps money in them.
const DEPOSITS: i64 = 600_000;
/// No price grows faster than five times a year.
pub const WILDEST: i64 = 4 * ONE;

/// Who bought what was produced in a month.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Demand {
    pub consumption: i64,
    pub investment: i64,
    pub public: i64,
    pub exports: i64,
    pub imports: i64,
}

codec!(Demand { consumption, investment, public, exports, imports });

impl Demand {
    pub fn total(&self) -> i64 {
        self.consumption + self.investment + self.public + self.exports - self.imports
    }
}

/// What the laws and the government of a country add to its economy, in millionths. Zero is a country nobody governs.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Policy {
    /// More to produce each year.
    pub productivity: i64,
    /// People at work who would not be.
    pub hiring: i64,
    /// Part of the production that goes to workers.
    pub wages: i64,
    pub confidence: i64,
    pub exports: i64,
}

codec!(Policy { productivity, hiring, wages, confidence, exports });

/// What the rest of the world gives to the economy of a country this month. Shares and indexes in millionths.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Around {
    /// People who work or want to work.
    pub force: i64,
    pub people: i64,
    /// 65 years old or more.
    pub old: i64,
    /// Roads, energy, water and internet against the first day.
    pub networks: i64,
    /// School of who works against the first day.
    pub schooling: i64,
    /// How many people approve the government.
    pub approval: i64,
    /// From the state (0) to the market (100), what who governs believes.
    pub market: i64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Nation {
    /// Nobody lives or produces there, so nothing happens.
    pub active: bool,
    pub book: Book,
    /// A month of production with everybody comfortable.
    pub capacity: i64,
    /// How much more it could produce last month, in billionths. Never less than nothing.
    grows: i64,
    pub capital: i64,
    pub demand: Demand,
    pub output: [i64; Sector::COUNT],
    pub exports: [i64; Product::COUNT],
    pub imports: [i64; Product::COUNT],
    /// Production of the last 13 months, the newest first.
    pub months: Vec<i64>,
    pub employed: i64,
    pub force: i64,
    force_before: i64,
    /// Unemployment that does not push wages, in millionths.
    pub usual_idle: i64,
    /// Growth of what a job produces, a year.
    pub progress: i64,
    /// What a job produces against the first day.
    pub productivity: i64,
    pub wages: i64,
    pub public_wages: i64,
    /// What companies keep after wages and taxes on what they sell.
    pub profits: i64,
    /// What families can spend in a month, without its ups and downs.
    pub income: i64,
    /// Share of the production paid to workers of companies.
    pub wage_share: i64,
    usual_wage_share: i64,
    /// Share of what the country can make that families buy when nothing is wrong.
    consumption_share: i64,
    /// Income of the families against what the country can make, and their wealth against a year of production, when nothing is wrong.
    usual_income: i64,
    usual_wealth: i64,
    /// Money that families receive from abroad, or send when it is negative, as a share of the production: remittances, help, and whatever
    /// else pays for buying more than what is sold. The sources do not explain it, so it starts as the difference.
    pub support: i64,
    /// Interest above prices that people and companies are used to.
    pub(crate) usual_rate: i64,
    investment_share: i64,
    import_share: i64,
    import_mix: [i64; Product::COUNT],
    /// Where families spend, by sector.
    tastes: [i64; Sector::COUNT],
    /// Mood of who invests and buys. A million is neither good nor bad.
    pub confidence: i64,
    /// Prices against the first day.
    pub level: i64,
    /// The same of each part of what families buy.
    pub parts: [i64; Basket::COUNT],
    /// `parts` and `level` of the last 13 months, the newest first.
    pub past_prices: Vec<[i64; Basket::COUNT + 1]>,
    pub basket: [i64; Basket::COUNT],
    /// What everybody expects prices to do in a year.
    pub expected: i64,
    /// How much a dollar of the world buys here against the first day.
    pub worth: i64,
    /// Average interest of the public debt.
    pub debt_rate: i64,
    /// What lenders ask for the risk of this country.
    pub premium: i64,
    pub spread: i64,
    /// Rates of the taxes, over what each one is charged on.
    pub taxes: [i64; Tax::COUNT],
    pub local_tax: i64,
    /// What the nation, the regions and the towns spend in a year in each area.
    pub areas: [i64; Area::COUNT],
    /// The same before the last budget.
    pub areas_before: [i64; Area::COUNT],
    /// What a person of 65 years or more receives in a year.
    pub pension: i64,
    /// Share of the revenue of the nation given to regions and to towns.
    pub to_regions: i64,
    pub to_towns: i64,
    /// 0 is the safest and 20 is who does not pay.
    pub notch: i64,
    /// Months since each of the things above happened, so the same news is not told every month.
    pub since: [u16; 7],
    /// What is going on now: recession, inflation, unemployment, banks.
    pub going: [bool; 6],
    /// Rain and other luck of the crops, and how many months are left.
    pub drought: u8,
    /// Capital that foreigners own here and that this country owns abroad, in dollars of the world.
    pub foreign_owned: i64,
    pub owned_abroad: i64,
    /// Money that foreigners bring in a year to own something here, as a share of the production.
    pub attracts: i64,
    /// Growth published for the last year, until the game has lived one.
    pub first_growth: i64,
    /// What regions and towns spend in a month.
    pub by_regions: i64,
    pub by_towns: i64,
    /// Pace of prices last month, as if it lasted a year.
    pub pace: i64,
    /// Debts of families and companies against a year of income and against the capital, when nothing is wrong.
    credit: [i64; 2],
    /// Share of the loans that were not paid in the last year.
    pub unpaid: [i64; 2],
    /// The last 13 months, the newest first.
    pub past_demand: Vec<Demand>,
    pub past_idle: Vec<i64>,
    pub people: i64,
    pub policy: Policy,
}

codec!(Nation {
    active,
    book,
    capacity,
    grows,
    capital,
    demand,
    output,
    exports,
    imports,
    months,
    employed,
    force,
    force_before,
    usual_idle,
    progress,
    productivity,
    wages,
    public_wages,
    profits,
    income,
    wage_share,
    usual_wage_share,
    consumption_share,
    usual_income,
    usual_wealth,
    support,
    usual_rate,
    investment_share,
    import_share,
    import_mix,
    tastes,
    confidence,
    level,
    parts,
    past_prices,
    basket,
    expected,
    worth,
    debt_rate,
    premium,
    spread,
    taxes,
    local_tax,
    areas,
    areas_before,
    pension,
    to_regions,
    to_towns,
    notch,
    since,
    going,
    drought,
    foreign_owned,
    owned_abroad,
    attracts,
    first_growth,
    by_regions,
    by_towns,
    pace,
    credit,
    unpaid,
    past_demand,
    past_idle,
    people,
    policy,
});

/// What a country starts from, before the world closes its trade.
pub struct Beginning<'a> {
    pub country: &'a Country,
    /// Production of a year.
    pub product: i64,
    pub around: Around,
    pub employed: i64,
    /// Spending and debt of all the municipalities.
    pub town_spending: i64,
    pub town_debt: i64,
    pub regions: usize,
    pub policy: i64,
}

/// Trade of the first day, in dollars of a month.
pub struct FirstTrade {
    pub exports: [i64; Product::COUNT],
    pub imports: [i64; Product::COUNT],
}

/// What regions and towns pay for what they owe: a little more than the nation and the central bank.
pub fn local_interest(debt_rate: i64, policy: i64) -> i64 {
    debt_rate.max(policy) + 10_000
}

fn mix(shares: [i64; 4]) -> [i64; Product::COUNT] {
    let sum = shares.iter().map(|&s| s.max(0)).sum::<i64>().max(1);
    // What the source does not classify is counted with the manufactured goods.
    let [food, fuel, ore, goods] = shares.map(|share| scale(share.max(0), ONE - SERVICES, sum.max(ONE)));
    [food, fuel, ore, goods + (ONE - SERVICES - food - fuel - ore - goods).max(0), SERVICES]
}

pub fn wanted_trade(country: &Country, product: i64) -> FirstTrade {
    let of = |measure| country.measure(measure);
    let month = product / MONTHS;
    let split = |total: i64, mix: [i64; Product::COUNT]| mix.map(|share| part(total, share).max(1));
    FirstTrade {
        exports: split(
            part(month, of(Measure::Exports).clamp(10_000, 1_800_000)),
            mix([
                of(Measure::FoodExports),
                of(Measure::FuelExports),
                of(Measure::OreExports),
                of(Measure::ManufacturedExports),
            ]),
        ),
        imports: split(
            part(month, of(Measure::Imports).clamp(20_000, 1_500_000)),
            mix([
                of(Measure::FoodImports),
                of(Measure::FuelImports),
                of(Measure::OreImports),
                of(Measure::ManufacturedImports),
            ]),
        ),
    }
}

impl Nation {
    pub fn empty() -> Self {
        let nothing = Opening { loans: [0; 4], bonds: 0, families: 0, cash: [0; 4], equity: 0 };
        Self {
            active: false,
            book: Book::open(&nothing),
            capacity: 0,
            grows: 0,
            capital: 0,
            demand: Demand::default(),
            output: [0; Sector::COUNT],
            exports: [0; Product::COUNT],
            imports: [0; Product::COUNT],
            months: vec![0; 13],
            employed: 0,
            force: 0,
            force_before: 0,
            usual_idle: 0,
            progress: 0,
            productivity: ONE,
            wages: 0,
            public_wages: 0,
            profits: 0,
            income: 0,
            wage_share: 0,
            usual_wage_share: 0,
            consumption_share: 0,
            usual_income: 0,
            usual_wealth: 0,
            support: 0,
            usual_rate: 0,
            investment_share: 0,
            import_share: 0,
            import_mix: [0; Product::COUNT],
            tastes: [0; Sector::COUNT],
            confidence: ONE,
            level: ONE,
            parts: [ONE; Basket::COUNT],
            past_prices: vec![[ONE; Basket::COUNT + 1]; 13],
            basket: [0; Basket::COUNT],
            expected: 0,
            worth: ONE,
            debt_rate: 0,
            premium: 0,
            spread: 0,
            taxes: [0; Tax::COUNT],
            local_tax: 0,
            areas: [0; Area::COUNT],
            areas_before: [0; Area::COUNT],
            pension: 0,
            to_regions: 0,
            to_towns: 0,
            notch: 10,
            since: [600; 7],
            going: [false; 6],
            drought: 0,
            foreign_owned: 0,
            owned_abroad: 0,
            attracts: 0,
            first_growth: 0,
            by_regions: 0,
            by_towns: 0,
            pace: 0,
            credit: [0; 2],
            unpaid: [0; 2],
            past_demand: vec![Demand::default(); 13],
            past_idle: vec![0; 13],
            people: 0,
            policy: Policy::default(),
        }
    }

    /// The first day, from what is published about the country.
    pub fn new(from: &Beginning<'_>, trade: &FirstTrade) -> Self {
        let of = |measure| from.country.measure(measure);
        let month = from.product / MONTHS;
        let (exports, imports) = (trade.exports.iter().sum::<i64>(), trade.imports.iter().sum::<i64>());
        let public = part(month, of(Measure::PublicConsumption).clamp(40_000, 400_000));
        let mut investment = part(month, of(Measure::Investment).clamp(80_000, 420_000));
        // Families buy the rest of what is produced, so the accounts of the first month close.
        let mut consumption = month - public - investment - exports + imports;
        let least = month / 5;
        if consumption < least {
            let taken = (least - consumption).min(investment / 2);
            investment -= taken;
            consumption = (consumption + taken).max(least);
        }
        let demand = Demand { consumption, investment, public, exports, imports };
        let output = demand.total();
        let year = output * MONTHS;

        // Workers receive about half of what is produced, more where people produce more.
        let each = year / from.around.people.max(1) / 100;
        let paid = 430_000 + (each.clamp(500, 60_000) - 500) * 130_000 / 59_500;
        let public_wages = part(public, PAYROLL);
        let private = part(output, paid).max(public_wages * 5 / 4) - public_wages;
        let wage_share = ratio(private, output - public_wages).clamp(200_000, 640_000);
        let wages = part(output - public_wages, wage_share);

        // Budget. The source is often about the central government alone, so the revenue follows what is spent by all of them.
        let revenue = of(Measure::Revenue).clamp(60_000, 550_000);
        let debt = part(year, of(Measure::Debt).clamp(20_000, 2_500_000));
        let paid_interest = part(part(year, revenue), of(Measure::InterestPaid).clamp(1000, 400_000));
        let debt_rate = ratio(paid_interest, debt).clamp(8_000, 220_000);
        let interest = part(debt, debt_rate);
        let public_year = public * MONTHS;
        let spending = part(year, of(Measure::Spending).clamp(60_000, 600_000));
        let old = scale(from.around.old, ONE, from.around.people.max(1));
        let assistance = year / 70;
        let pensions =
            (spending - interest - public_year - assistance).clamp(part(year, old / 7), part(year, old + 20_000));
        let deficit = part(year, of(Measure::Spending) - of(Measure::Revenue)).clamp(-(year / 50), year / 20);
        let all_spent = interest + public_year + pensions + assistance;
        let collected = (all_spent - deficit).max(year / 25);

        let mut nation = Self::empty();
        nation.active = true;
        nation.demand = demand;
        nation.exports = trade.exports;
        nation.imports = trade.imports;
        nation.capacity = output;
        nation.grows = of(Measure::Growth).clamp(0, 60_000) * 1000 / MONTHS;
        nation.months = vec![output; 13];
        nation.force = from.around.force;
        nation.force_before = from.around.force;
        nation.employed = from.employed;
        nation.usual_idle = ratio(from.around.force - from.employed, from.around.force).clamp(5_000, 400_000);
        nation.wages = wages;
        nation.public_wages = public_wages;
        nation.wage_share = wage_share;
        nation.usual_wage_share = wage_share;
        nation.investment_share = ratio(investment, output);
        nation.capital = scale(investment * MONTHS, ONE, WEAR + 25_000).clamp(year * 3 / 2, year * 4);
        nation.first_growth = of(Measure::Growth).clamp(-60_000, 90_000);
        nation.progress = (nation.first_growth - 8_000).clamp(0, 45_000);
        nation.import_share = ratio(imports, consumption + investment + public + exports);
        nation.import_mix = trade.imports.map(|amount| ratio(amount, imports));
        // Published prices are the ones of the year that ended. Where they ran, people already expected them to slow down.
        let lived = of(Measure::Inflation).clamp(-10_000, 1_500_000);
        nation.expected = if lived > 400_000 { 400_000 + (lived - 400_000) / 5 } else { lived };
        nation.spread =
            ((of(Measure::LendingRate) - of(Measure::DepositRate)).clamp(15_000, 300_000) / 2).clamp(12_000, 80_000);
        nation.debt_rate = debt_rate;

        // Food weighs more where people are poor.
        let food = 480_000 - (each.clamp(500, 60_000) - 500) * 370_000 / 59_500;
        let rest = ONE - food;
        nation.basket = [food, part(rest, 270_000), part(rest, 170_000), part(rest, 100_000), part(rest, 70_000), 0];
        nation.basket[Basket::Other.index()] = ONE - nation.basket.iter().sum::<i64>();
        // Twelve months of prices from before the first day, at the published pace.
        nation.past_prices = (0..13)
            .map(|ago| {
                let level = ONE - scale(part(ONE, nation.expected), ago, 12) * ONE / (ONE + nation.expected);
                [level; Basket::COUNT + 1]
            })
            .collect();

        nation.set_taxes(from, collected, year);
        let region_spending = if from.regions > 1 { public_year / 4 } else { 0 };
        let town_spending = from.town_spending.min(public_year * 45 / 100);
        (nation.by_regions, nation.by_towns) = (region_spending / MONTHS, town_spending / MONTHS);
        nation.set_areas(from, public_year, assistance);
        nation.pension = pensions / from.around.old.max(1);
        let credit = part(year, of(Measure::Credit).clamp(30_000, 1_900_000));
        let town_debt = from.town_debt.min(year / 5);
        let region_debt = if from.regions > 1 { year / 50 } else { 0 };
        let loans = [credit * 42 / 100, credit - credit * 42 / 100, region_debt, town_debt];
        let bonds = (debt - town_debt - region_debt).max(year / 100);
        // On the first day regions and towns receive what they spend, with the interest of what they owe.
        let to_nation = collected - part(year, nation.local_tax);
        let owed = |debt| part(debt, local_interest(debt_rate, from.policy));
        nation.to_regions = ratio(region_spending + owed(region_debt), to_nation).clamp(0, 400_000);
        nation.to_towns =
            ratio(town_spending + owed(town_debt) - part(year, nation.local_tax), to_nation).clamp(0, 400_000);
        let assets = loans.iter().sum::<i64>() + bonds * 6 / 10;
        nation.book = Book::open(&Opening {
            loans,
            bonds,
            families: 400_000,
            cash: [assets / 4, all_spent / 12, region_spending / 12, town_spending / 12],
            equity: assets / 10,
        });
        nation.support = ratio(imports - exports, output);
        nation.consumption_share = ratio(consumption, output);
        nation.usual_wealth = ratio(nation.wealth(), year);
        nation.usual_rate = from.policy + nation.spread - nation.expected;
        nation.set_tastes(from.country, output);
        nation.output = nation.by_sector(output);
        nation.attracts = of(Measure::ForeignInvestment).clamp(0, 80_000);
        nation.foreign_owned = part(year, nation.attracts * 8);
        nation.owned_abroad = part(year / 3, (each * 20).min(ONE));
        nation.pace = nation.expected;
        // What families are used to is what a month like this one pays them, so that nobody gets poorer on the second day.
        nation.income = nation.clone().pay(&from.around, from.policy, output, trade.imports, trade.exports);
        nation.usual_income = ratio(nation.income, output);
        nation.credit = [
            ratio(nation.book.owed(Debtor::Families), nation.income * MONTHS),
            ratio(nation.book.owed(Debtor::Companies), nation.capital),
        ];
        nation.unpaid = [20_000, 15_000];
        nation.past_demand = vec![demand; 13];
        nation.past_idle = vec![nation.idle(); 13];
        nation.people = from.around.people;
        nation
    }

    fn set_taxes(&mut self, from: &Beginning<'_>, collected: i64, year: i64) {
        let of = |measure| from.country.measure(measure).clamp(0, 900_000);
        let weights = [
            of(Measure::IncomeTax) * 55 / 100,
            of(Measure::IncomeTax) * 45 / 100,
            of(Measure::ConsumptionTax),
            of(Measure::TradeTax),
            of(Measure::SocialContributions),
        ];
        let known: i64 = weights.iter().sum();
        let whole = known.max(ONE);
        let amounts = weights.map(|weight| scale(collected, weight, whole));
        let mut rest = collected - amounts.iter().sum::<i64>();
        let bases = [self.wages + self.public_wages, 0, self.demand.consumption, self.demand.imports, self.wages];
        for (at, (amount, base)) in
            amounts.into_iter().zip(bases).enumerate().filter(|&(at, _)| at != Tax::Profit.index())
        {
            self.taxes[at] = ratio(amount, base * MONTHS).clamp(0, 600_000);
            rest += amount - part(base * MONTHS, self.taxes[at]);
        }
        let own = (from.town_spending / 3).min(year / 25).min(rest.max(0));
        self.local_tax = ratio(own, year);
        self.taxes[Tax::Other.index()] = ratio((rest - own).max(0), year).clamp(0, 500_000);
        // What companies gain is what is left after everything else, as in every month.
        let on_sales = collected - amounts[Tax::Income.index()] - amounts[Tax::Profit.index()];
        let gained = year - (self.wages + self.public_wages) * MONTHS - on_sales - year / 40;
        self.taxes[Tax::Profit.index()] = ratio(amounts[Tax::Profit.index()], gained.max(year / 20)).clamp(0, 600_000);
    }

    fn set_areas(&mut self, from: &Beginning<'_>, public_year: i64, assistance: i64) {
        let of = |measure| from.country.measure(measure);
        let known: [i64; Area::COUNT] = [
            of(Measure::HealthSpending).clamp(3_000, 120_000),
            of(Measure::EducationSpending).clamp(8_000, 100_000),
            0,
            25_000,
            of(Measure::Defence).clamp(0, 150_000),
            13_000,
            20_000,
            (of(Measure::Research) * 4 / 10).clamp(300, 20_000),
        ];
        let sum: i64 = known.iter().sum();
        let (regions, towns) = (self.by_regions * MONTHS, self.by_towns * MONTHS);
        // What regions and towns already do is not done twice.
        let left: [i64; Area::COUNT] = std::array::from_fn(|area| {
            let all = scale(public_year, known[area], sum);
            (all - scale(regions, REGION_SPENDING[area], 1000) - scale(towns, TOWN_SPENDING[area], 1000)).max(all / 10)
        });
        // Only the nation has armies, and what each one spends on them is published: it comes first, and the rest shares what is left.
        let own = public_year - regions - towns;
        let defence = part(from.product, known[Area::Defence.index()]).min(own * 45 / 100).max(0);
        let mut left = left;
        left[Area::Defence.index()] = 0;
        let sum: i64 = left.iter().sum::<i64>().max(1);
        self.areas = left.map(|amount| scale(own - defence, amount, sum));
        self.areas[Area::Defence.index()] = defence;
        self.areas[Area::Assistance.index()] = assistance;
        self.areas_before = self.areas;
    }

    /// What the nation, the regions and the towns spend together in a year in each area.
    pub fn spent_by_area(&self) -> [i64; Area::COUNT] {
        std::array::from_fn(|area| {
            self.areas[area]
                + scale(self.by_regions * MONTHS, REGION_SPENDING[area], 1000)
                + scale(self.by_towns * MONTHS, TOWN_SPENDING[area], 1000)
        })
    }

    /// A month of public services, by who pays them: the nation, the regions and the towns.
    pub fn public_spending(&self) -> [i64; 3] {
        let own = self.areas.iter().sum::<i64>() - self.areas[Area::Assistance.index()];
        [own / MONTHS, self.by_regions, self.by_towns]
    }

    fn set_tastes(&mut self, country: &Country, output: i64) {
        let of = |measure| country.measure(measure).clamp(0, ONE);
        let making = of(Measure::Manufacturing).min(of(Measure::Industry));
        let other = of(Measure::Industry) - making;
        let digging = (part(of(Measure::Exports).min(700_000), of(Measure::FuelExports) + of(Measure::OreExports)) * 8
            / 10)
            .min(other * 7 / 10);
        let services = (of(Measure::Services) - ratio(self.public_wages, output)).max(150_000);
        let known: [i64; Sector::COUNT] = [
            of(Measure::Agriculture).max(2_000),
            digging,
            making.max(5_000),
            (other - digging) * 3 / 10,
            (other - digging) * 7 / 10,
            services * 76 / 100,
            services * 14 / 100,
            services * 10 / 100,
            0,
        ];
        let sum: i64 = known.iter().sum::<i64>().max(1);
        let private = output - self.public_wages;
        let others = self.elsewhere();
        // What is known of each sector, less what is sold to companies, governments and the world, is what families buy.
        let mut left: [i64; Sector::COUNT] =
            std::array::from_fn(|s| (scale(private, known[s], sum) - others[s]).max(self.demand.consumption / 400));
        left[Sector::Public.index()] = 0;
        let sum: i64 = left.iter().sum::<i64>().max(1);
        self.tastes = left.map(|amount| scale(ONE, amount, sum));
    }

    /// What everyone but the families asks of each sector. Imports take the place of what is made here.
    fn elsewhere(&self) -> [i64; Sector::COUNT] {
        let bought = self.demand.public - part(self.demand.public, PAYROLL);
        let mut asked: [i64; Sector::COUNT] = std::array::from_fn(|s| {
            scale(self.demand.investment, INVESTED[s], 1000) + scale(bought, PURCHASED[s], 1000)
        });
        for &product in Product::ALL {
            asked[Sector::of(product).index()] += self.exports[product.index()] - self.imports[product.index()];
        }
        asked
    }

    /// Divides the production of a month among the sectors, by who asked for it.
    pub fn by_sector(&self, output: i64) -> [i64; Sector::COUNT] {
        let others = self.elsewhere();
        let mut asked: [i64; Sector::COUNT] = std::array::from_fn(|s| {
            // Nobody closes a whole sector because of imports.
            let own = part(self.demand.consumption, self.tastes[s]);
            (own + others[s]).max(own / 3)
        });
        asked[Sector::Public.index()] = 0;
        let private = (output - self.public_wages).max(0);
        let parts = sp_core::apportion(private as u64, &asked.map(|a| a.max(0) as u64));
        let mut sectors: [i64; Sector::COUNT] = std::array::from_fn(|s| parts[s] as i64);
        sectors[Sector::Public.index()] = output - private;
        sectors
    }

    /// What families have less what they owe.
    pub fn wealth(&self) -> i64 {
        (self.book.cash(Holder::Families) + self.book.bonds_of_families() - self.book.owed(Debtor::Families)).max(0)
    }

    /// The wealth of the families in years of production. A place that shrinks for decades keeps what it had, so there is a limit to count it.
    fn years_saved(&self) -> i64 {
        ratio(self.wealth(), self.year()).min(20 * ONE)
    }

    pub fn year(&self) -> i64 {
        self.months[..12].iter().sum()
    }

    pub fn idle(&self) -> i64 {
        ratio(self.force - self.employed, self.force)
    }

    /// How prices changed in twelve months.
    pub fn inflation(&self) -> i64 {
        ratio(self.past_prices[0][Basket::COUNT], self.past_prices[12][Basket::COUNT]) - ONE
    }

    /// How much each part of what families buy added to the inflation of twelve months.
    pub fn inflation_by_part(&self) -> [i64; Basket::COUNT] {
        let whole = self.inflation();
        let each: [i64; Basket::COUNT] = std::array::from_fn(|at| {
            part(ratio(self.past_prices[0][at], self.past_prices[12][at]) - ONE, self.basket[at])
        });
        let left = whole - each.iter().sum::<i64>();
        let mut each = each;
        each[Basket::Other.index()] += left;
        each
    }

    /// Production of three months against the same three months of the year before.
    pub fn growth(&self) -> i64 {
        ratio(self.months[..3].iter().sum(), self.months[10..].iter().sum()) - ONE
    }

    /// How much of what it can produce the country is producing.
    pub fn heat(&self) -> i64 {
        ratio(self.months[0], self.capacity)
    }

    pub fn debt(&self) -> i64 {
        self.book.bonds()
    }

    pub fn debt_share(&self) -> i64 {
        ratio(self.debt(), self.year())
    }

    /// What everyone wants to buy this month, from what they earned and expect. Trade is decided by the world.
    pub fn plan(&mut self, policy: i64, prices: &[i64; Product::COUNT]) {
        let real = policy + self.spread + self.premium / 2 - self.expected;
        // Good and bad news change what people do by half of what they feel.
        let mood = ONE + (self.confidence - ONE) / 2;
        // Dear money makes people wait.
        let patience = ONE - (real - self.usual_rate).clamp(-60_000, 120_000) / 3;
        // Families spend by the life they are used to. A bad month takes less than half of itself, and savings help.
        let earned =
            (ratio(self.income, part(self.capacity, self.usual_income)) - ONE).clamp(-300_000, 300_000) * 45 / 100;
        let saved = ((self.years_saved() - self.usual_wealth) / 8).clamp(-150_000, 150_000);
        let usual = part(self.capacity, self.consumption_share);
        let goal = part(part(part(usual, ONE + earned + saved), mood), patience);
        // Everybody counts on the growth they are used to. Only what is out of the ordinary takes them time.
        let with_growth = |amount: i64| amount + scale(amount, self.grows, 1_000_000_000);
        let (consumption, investment) = (with_growth(self.demand.consumption), with_growth(self.demand.investment));
        self.demand.consumption = toward(consumption, goal, 5).max(self.capacity / 10);

        let heat = self.heat() - ONE;
        let eager = (ONE + heat * 3 / 2 - (real - self.usual_rate).clamp(-60_000, 150_000) * 5 / 2
            + (self.confidence - ONE) * 6 / 10)
            .clamp(350_000, 1_700_000);
        let goal = part(part(self.capacity, self.investment_share), eager);
        self.demand.investment = toward(investment, goal, 8).max(self.capacity / 50);
        let public = self.public_spending().iter().sum();
        self.demand.public = public;

        let asked = self.demand.consumption + self.demand.investment + public + self.demand.exports;
        // A weak currency makes what comes from outside dearer. Who owes too much abroad finds nobody to sell on credit, and who has a lot there
        // uses it to buy.
        let abroad = ratio(self.book.foreign(), self.year());
        let credit = (abroad - 400_000).clamp(0, 3 * ONE) / 5 - (-abroad - 400_000).clamp(0, 2 * ONE) / 5;
        let dear = (ONE - (self.worth - ONE) / 2 + credit).clamp(400_000, 1_800_000);
        let wanted = part(part(asked, self.import_share), part(dear, ONE + heat / 2));
        for product in 0..Product::COUNT {
            // People buy less of what gets dearer, but not so much less that they pay the same.
            let paid = ONE + (prices[product] - ONE) * 6 / 10;
            self.imports[product] = part(part(wanted, self.import_mix[product]), paid).max(0);
        }
    }

    /// What was bought abroad, in dollars of a month.
    pub fn asks_the_world(&self) -> [i64; Product::COUNT] {
        self.imports.map(|amount| scale(amount, ONE, self.worth))
    }

    /// The month happens: things are made, sold and paid. `sold` is what the world bought, in dollars.
    pub fn settle(&mut self, around: &Around, policy: i64, bought: [i64; Product::COUNT], sold: [i64; Product::COUNT]) {
        self.book.begin_month();
        self.people = around.people;
        let worth = self.worth;
        self.imports = bought.map(|dollars| part(dollars, worth));
        self.exports = sold.map(|dollars| part(dollars, worth));
        self.demand.imports = self.imports.iter().sum();
        self.demand.exports = self.exports.iter().sum();
        let limit = part(self.capacity, STRETCH);
        let over = self.demand.total() - limit;
        if over > 0 {
            // There is not enough for everyone. Who buys and who invests waits.
            let waits = (over / 2).min(self.demand.investment / 2);
            self.demand.investment -= waits;
            self.demand.consumption -= (over - waits).min(self.demand.consumption / 2);
        }
        let output = self.demand.total().max(self.capacity / 4);
        self.demand.consumption += output - self.demand.total();
        self.months.pop();
        self.months.insert(0, output);
        self.past_demand.pop();
        self.past_demand.insert(0, self.demand);

        self.hire(around);
        let income = self.pay(around, policy, output, bought, sold);
        self.lend_and_lose(policy);
        self.income = toward(self.income, income, 6);
        self.output = self.by_sector(output);
        self.grow(around);
    }

    fn hire(&mut self, around: &Around) {
        let heat = self.heat() - ONE;
        self.force = around.force;
        let idle = (self.usual_idle - heat * 45 / 100 - self.policy.hiring).clamp(4_000, 600_000);
        let goal = self.force - part(self.force, idle);
        // Companies take months to hire and to fire.
        self.employed = toward(self.employed.min(self.force), goal, 4).clamp(0, self.force);
        // Who stays long without work gets used to it, and so do companies without them.
        self.usual_idle = toward(self.usual_idle, self.idle(), 200).clamp(5_000, 400_000);
        self.usual_idle = toward(self.usual_idle, 55_000, 600);
        let tight = self.usual_idle - self.idle();
        self.wage_share = (toward(self.wage_share, self.usual_wage_share + self.policy.wages, 48) + tight / 120)
            .clamp(200_000, 700_000);
    }

    /// Everybody pays what they owe. Returns what is left for the families to spend.
    fn pay(
        &mut self,
        around: &Around,
        policy: i64,
        output: i64,
        bought: [i64; Product::COUNT],
        sold: [i64; Product::COUNT],
    ) -> i64 {
        use Holder::{Companies, Families, Nation, Regions, Towns};
        let tax = |tax: Tax| self.taxes[tax.index()];
        let book = &mut self.book;
        let before = book.cash(Companies);
        // Trade. Each amount is written in dollars and in what it buys here.
        for product in 0..Product::COUNT {
            book.from_abroad(Flow::Exports, Companies, sold[product], self.exports[product]);
            book.from_abroad(Flow::Imports, Companies, -bought[product], -self.imports[product]);
        }
        book.pay(Flow::Consumption, Families, Companies, self.demand.consumption);

        // Public services: the workers are paid and the rest is bought from companies.
        let own = self.areas.iter().sum::<i64>() - self.areas[Area::Assistance.index()];
        let mut payroll = 0;
        for (payer, amount) in [(Nation, own / MONTHS), (Regions, self.by_regions), (Towns, self.by_towns)] {
            let wages = part(amount, PAYROLL);
            book.pay(Flow::PublicWages, payer, Families, wages);
            book.pay(Flow::Purchases, payer, Companies, amount - wages);
            payroll += wages;
        }
        self.public_wages = payroll;
        self.wages = part(output - payroll, self.wage_share);
        book.pay(Flow::Wages, Companies, Families, self.wages);

        // Interest. Banks receive more than they pay, and that is what they live from.
        let lending = (policy + self.spread).max(10_000);
        let owed = part(book.owed(Debtor::Companies), lending) / MONTHS;
        book.pay_banks(Flow::CompanyInterest, Companies, owed);
        let from_families = part(book.owed(Debtor::Families), lending + 10_000) / MONTHS;
        book.pay_banks(Flow::FamilyInterest, Families, from_families);
        // Banks pay for the money they can lend. The rest of it only waits there, as in a country that sells much more than it buys.
        let working = book.lent() + book.bonds() - book.bonds_of_families();
        let waiting = book.cash(Families).max(0) + book.cash(Companies).max(0);
        let used = ratio(working, waiting.max(1)).clamp(0, ONE);
        for holder in [Families, Companies] {
            // Where prices run, banks have to pay almost as much as they charge.
            let rate = part(part(policy, DEPOSITS).max(policy - 40_000).max(0), used);
            let paid = part(book.cash(holder).max(0), rate) / MONTHS;
            book.pay_banks(Flow::DepositInterest, holder, -paid);
        }

        // Taxes.
        let mut on_sales = 0;
        for (flow, rate, base) in [
            (Flow::ConsumptionTax, tax(Tax::Consumption), self.demand.consumption),
            (Flow::TradeTax, tax(Tax::Trade), self.demand.imports),
            (Flow::OtherRevenue, tax(Tax::Other), output),
            (Flow::Contributions, tax(Tax::Contributions), self.wages),
        ] {
            let amount = part(base, rate);
            book.pay(flow, Companies, Nation, amount);
            on_sales += amount;
        }
        let local = part(output, self.local_tax);
        book.pay(Flow::LocalTax, Companies, Towns, local);
        let gained = output - payroll - self.wages - on_sales - local - owed;
        let on_profit = part(gained.max(0), tax(Tax::Profit));
        book.pay(Flow::ProfitTax, Companies, Nation, on_profit);
        self.profits = gained - on_profit;
        let on_income = part(self.wages + payroll, tax(Tax::Income));
        book.pay(Flow::IncomeTax, Families, Nation, on_income);

        // What the nation gives to families, regions and towns, and to who lent to it.
        let pensions = self.pension * around.old / MONTHS;
        book.pay(Flow::Pensions, Nation, Families, pensions);
        let assistance = self.areas[Area::Assistance.index()] / MONTHS;
        book.pay(Flow::Assistance, Nation, Families, assistance);
        let revenue = on_sales + on_profit + on_income;
        book.pay(Flow::RegionTransfers, Nation, Regions, part(revenue, self.to_regions));
        book.pay(Flow::TownTransfers, Nation, Towns, part(revenue, self.to_towns));
        let held = part(book.bonds_of_families(), self.debt_rate) / MONTHS;
        book.pay(Flow::BondInterest, Nation, Families, held);
        let held_by_banks = part(book.bonds() - book.bonds_of_families(), self.debt_rate) / MONTHS;
        book.pay_banks(Flow::BondInterest, Nation, held_by_banks);

        // Owners take most of what is left, and more when the company has too much money.
        let kept = book.cash(Companies) - before;
        let enough = output * 3;
        let dividends = (kept * 9 / 10 + (book.cash(Companies) - enough) / 18).max(0);
        book.pay(Flow::Dividends, Companies, Families, dividends);
        // When the banks would not lend more, the owners put their own money back, if they have it. Without this, a debt that only pays its interest
        // would grow for ever, and so would what the owners receive from it.
        let safe = part(self.capital, self.credit[1]).max(output * 6) * 5 / 4;
        let spare = book.cash(Families) - self.income.max(output) * 6;
        let returned = (book.owed(Debtor::Companies) - safe).min(spare).max(0) / 18;
        book.pay(Flow::Dividends, Families, Companies, returned);

        let received = self.wages + payroll + pensions + assistance + dividends + held + part(output, self.support)
            - on_income
            - from_families
            - book.flow(Flow::DepositInterest) * 9 / 10;
        // The interest that only makes up for prices is not income.
        let eaten = part(book.cash(Families).max(0) + book.bonds_of_families(), self.pace.max(0)) / MONTHS;
        (received - eaten).max(output / 10)
    }

    /// Banks lend, some never pay, and the banks keep what they need to be safe.
    fn lend_and_lose(&mut self, policy: i64) {
        let real = policy + self.spread + self.premium / 2 - self.expected;
        let easy = (ONE - (real - self.usual_rate).clamp(-60_000, 200_000) * 3 / 2 + (self.confidence - ONE) / 2)
            .clamp(400_000, 1_400_000);
        let stress = (self.idle() - self.usual_idle).max(0) / 3 + (-self.growth()).max(0) / 5;
        let goals = [part(self.income * MONTHS, self.credit[0]), part(self.capital, self.credit[1])];
        let least = [self.income / 2, self.months[0]];
        for (at, debtor) in [Debtor::Families, Debtor::Companies].into_iter().enumerate() {
            let lost = part(self.book.owed(debtor), self.unpaid[at]) / MONTHS;
            self.unpaid[at] = toward(self.unpaid[at], 12_000 + stress + self.pace.clamp(0, 300_000) / 40, 6);
            self.book.default(debtor, lost);
            let change = (part(goals[at], easy) - self.book.owed(debtor)) / 24;
            // Nobody pays back with money they do not have, and who has none has to borrow.
            let need = least[at] - self.book.cash(debtor.holder());
            self.book.lend(debtor, change.max(-self.book.owed(debtor) / 30).max(need));
        }
        let assets = self.book.lent() + self.debt() - self.book.bonds_of_families();
        let extra = self.book.equity() - part(assets, 110_000);
        if extra > 0 {
            self.book.pay_banks(Flow::BankDividends, Holder::Families, -extra / MONTHS);
        }
    }

    /// What the banks have of their own against what they lent.
    pub fn bank_capital(&self) -> i64 {
        ratio(self.book.equity(), self.book.lent() + self.debt() - self.book.bonds_of_families())
    }

    /// What the country can make next month: machines, people and what they know.
    fn grow(&mut self, around: &Around) {
        let worn = part(self.capital, WEAR) / MONTHS;
        let more = ratio(self.demand.investment - worn, self.capital);
        self.capital += self.demand.investment - worn;
        // Who is behind learns from who is ahead, if there are schools and roads to do it.
        let each = self.capacity * MONTHS / 100 / around.people.max(1);
        let behind = (ONE - ratio(each, 80_000)).clamp(0, ONE);
        let goal = 9_000 + part(24_000, part(behind, around.networks.min(1_300_000)));
        self.progress = toward(self.progress, goal, 180);
        // A country that had almost no school can have five times more of it, and still nobody learns everything in a year.
        let better = |now: i64| (now - ONE).clamp(-ONE / 2, ONE / 2);
        let learned =
            self.progress + better(around.networks) / 25 + better(around.schooling) / 25 + self.policy.productivity;
        let people = ratio(around.force - self.force_before, self.force_before.max(1)).clamp(-20_000, 20_000);
        self.force_before = around.force;
        // Monthly, in billionths, so that small countries do not lose their growth to rounding.
        // Factories closed for long do not open again, and what is wanted for long is made.
        let slack = (self.heat() - ONE).clamp(-200_000, 30_000) / 10;
        let growth = more.clamp(-50_000, 50_000) * 1000 * 35 / 100
            + people * 1000 * 65 / 100
            + (learned + slack) * 1000 / MONTHS;
        self.capacity += scale(self.capacity, growth, 1_000_000_000);
        self.grows = growth.max(0);
        // What people are used to changes in years.
        let share = part(self.consumption_share, (ONE - self.heat()).clamp(-50_000, 100_000));
        self.consumption_share = (self.consumption_share + share / 60).clamp(150_000, 1_500_000);
        self.usual_income = toward(self.usual_income, ratio(self.income, self.capacity), 72);
        self.usual_wealth = toward(self.usual_wealth, self.years_saved(), 120);
        self.usual_rate = toward(self.usual_rate, 45_000, 200);
        self.productivity += scale(self.productivity, learned, ONE * MONTHS);
    }

    /// Prices of a month. `slide` is how much dearer a dollar got beyond the difference of prices, and `world` how much each product did, both in the month.
    pub fn price(&mut self, slide: i64, world: &[i64; Product::COUNT], noise: i64) -> i64 {
        let heat = (self.heat() - ONE).clamp(-100_000, 60_000);
        // Prices go up more easily than they go down.
        let push = if heat > 0 { heat * 30 / 100 } else { heat * 11 / 100 };
        self.pace = (self.pace * 6 + self.expected * 4) / 10 + push + noise;
        self.pace = self.pace.clamp(-60_000, WILDEST);
        let outside = part(slide, self.import_share.min(600_000));
        let (food, fuel) = (world[Product::Food.index()], world[Product::Fuel.index()]);
        let drought = if self.drought > 0 { 9_000 } else { 0 };
        // What each part adds in the month to the pace of all of them.
        let own: [i64; Basket::COUNT] = [
            outside + food * 3 / 10 + drought,
            outside / 4 + fuel / 12,
            outside + fuel * 3 / 10,
            outside / 2,
            0,
            outside,
        ];
        let base = self.pace / MONTHS;
        let mut month = 0;
        for at in 0..Basket::COUNT {
            let change = (base + own[at]).clamp(-50_000, 400_000);
            self.parts[at] += part(self.parts[at], change);
            month += part(change, self.basket[at]);
        }
        self.level += part(self.level, month);
        // Part of what came from outside stays in what everybody charges.
        self.pace += ((month - base) * MONTHS / 6).clamp(-30_000, 30_000);
        self.past_prices.pop();
        let mut now = [self.level; Basket::COUNT + 1];
        now[..Basket::COUNT].copy_from_slice(&self.parts);
        self.past_prices.insert(0, now);
        self.drought = self.drought.saturating_sub(1);
        month
    }

    /// What people expect of prices, and how they feel about the rest of the year.
    pub fn feel(&mut self, target: i64, credibility: i64, approval: i64, noise: i64) {
        // When prices slow down fast, people look at the last months and not at the whole year.
        let year = self.inflation();
        let lived = if self.pace < year / 2 { self.pace.max(0) + (year - self.pace) / 5 } else { year };
        let hoped = part(target, credibility) + part(lived, ONE - credibility);
        self.expected = toward(self.expected, hoped, 5).clamp(-20_000, WILDEST / 2);
        let trust =
            ONE + self.growth() * 3 / 2 - ((lived - target).abs() / 3).min(150_000) - self.premium.min(200_000) / 2
                + (approval - 450_000) / 6
                + self.policy.confidence
                + noise;
        self.confidence = toward(self.confidence, trust.clamp(600_000, 1_350_000), 5);
    }

    /// The nation closes its month: borrows what is missing and pays back what is left.
    pub fn finance(&mut self, policy: i64) {
        let month = self.nation_spending();
        let cash = self.book.cash(Holder::Nation);
        let missing = month - cash;
        if missing > 0 {
            let families = (missing * 35 / 100).min(self.book.cash(Holder::Families).max(0) / 40);
            self.book.sell_bonds(missing - families, families);
        } else if -missing > month {
            let back = (-missing - month).min(self.debt() / 20).max(0);
            let families = scale(back, self.book.bonds_of_families(), self.debt().max(1));
            self.book.sell_bonds(-(back - families), -families);
        }
        // Where interest is high, nobody lends for long.
        let years = if self.debt_rate > 150_000 { 12 } else { 60 };
        self.debt_rate =
            toward(self.debt_rate, (policy + self.premium).min(self.expected.max(0) + 130_000).max(5_000), years);
    }

    /// Everything that leaves the nation in a month, without the interest.
    pub fn nation_spending(&self) -> i64 {
        let book = &self.book;
        self.areas.iter().sum::<i64>() / MONTHS
            + book.flow(Flow::Pensions)
            + book.flow(Flow::RegionTransfers)
            + book.flow(Flow::TownTransfers)
    }

    /// What the nation collected last month.
    pub fn revenue(&self) -> i64 {
        [
            Flow::IncomeTax,
            Flow::ProfitTax,
            Flow::ConsumptionTax,
            Flow::TradeTax,
            Flow::Contributions,
            Flow::OtherRevenue,
        ]
        .into_iter()
        .map(|flow| self.book.flow(flow))
        .sum()
    }

    pub fn interest(&self) -> i64 {
        self.book.flow(Flow::BondInterest)
    }

    /// What is missing to pay for everything, in a year at the pace of last month. Below zero, it is what is left.
    pub fn deficit(&self) -> i64 {
        (self.nation_spending() + self.interest() - self.revenue()) * MONTHS
    }

    /// What companies pay for a year of work, on average.
    pub fn average_wage(&self) -> i64 {
        (self.wages + self.public_wages) * MONTHS / self.employed.max(1)
    }

    /// The least somebody receives for a year of work. It follows the average.
    pub fn least_wage(&self) -> i64 {
        self.average_wage() * 42 / 100
    }

    /// People at work in each sector.
    pub fn jobs(&self) -> [i64; Sector::COUNT] {
        let weights: [u64; Sector::COUNT] = std::array::from_fn(|s| {
            (i128::from(self.output[s].max(0)) * 1000 / i128::from(Sector::ALL[s].output_of_a_job())) as u64
        });
        let parts = sp_core::apportion(self.employed.max(0) as u64, &weights);
        std::array::from_fn(|s| parts[s] as i64)
    }

    /// How much others want to buy from here: more when the money of the country is cheap and when it makes more than before.
    pub fn appeal(&self) -> i64 {
        if self.active {
            (1000 + (self.worth - ONE) * 12 / 10_000 + self.policy.exports / 1000).clamp(400, 2_200)
        } else {
            0
        }
    }

    /// Why less was produced than half a year ago: the part of the demand that fell the most, and what moves it.
    pub fn why_less(&self, policy: i64) -> Topic {
        let (now, then) = (&self.past_demand[0], &self.past_demand[7]);
        // Who invests waits when the parliament and the government do not agree, when money is dear or when banks are in trouble.
        let investment = if self.since[BLOCKED] < 15 {
            Topic::Budget
        } else if policy - self.expected > 40_000 {
            Topic::Interest
        } else if self.since[BANKS] < 24 {
            Topic::Banks
        } else {
            Topic::Mood
        };
        let falls = [
            (then.consumption - now.consumption, if self.inflation() > 80_000 { Topic::Prices } else { Topic::Jobs }),
            (then.investment - now.investment, investment),
            (then.public - now.public, Topic::Budget),
            ((then.exports - then.imports) - (now.exports - now.imports), Topic::Trade),
        ];
        falls.into_iter().max_by_key(|&(fall, _)| fall).map_or(Topic::Production, |(_, topic)| topic)
    }

    /// The country has new money. With three zeros less, every price is a thousand times smaller.
    pub fn change_money(&mut self, zeros: bool) {
        if zeros {
            self.level = (self.level / 1000).max(1);
            self.parts.iter_mut().for_each(|part| *part = (*part / 1000).max(1));
            self.past_prices.iter_mut().flatten().for_each(|price| *price = (*price / 1000).max(1));
        }
        // New money comes with a plan, and people give it a chance.
        (self.expected, self.pace) = (self.expected / 5, self.pace / 5);
        self.debt_rate = self.debt_rate.min(120_000);
    }

    /// The lists have the length every rule expects. Data from outside passes here first.
    pub fn fits(&self) -> bool {
        self.months.len() == 13
            && self.past_prices.len() == 13
            && self.past_demand.len() == 13
            && self.past_idle.len() == 13
            && self.past_prices.iter().flatten().all(|&price| price > 0)
            && (0..=20).contains(&self.notch)
            && self.worth > 0
            && self.rates().all(|rate| rate.abs() <= 100 * ONE)
            && (!self.active || self.is_right())
    }

    /// Everything that multiplies an amount. None of them is ever near a hundred times.
    fn rates(&self) -> impl Iterator<Item = i64> {
        let one = [
            self.grows / 1000,
            self.usual_idle,
            self.progress,
            self.wage_share,
            self.usual_wage_share,
            self.consumption_share,
            self.usual_income,
            self.usual_wealth,
            self.support,
            self.usual_rate,
            self.investment_share,
            self.import_share,
            self.confidence,
            self.expected,
            self.worth,
            self.debt_rate,
            self.premium,
            self.spread,
            self.local_tax,
            self.to_regions,
            self.to_towns,
            self.attracts,
            self.first_growth,
            self.pace,
        ];
        let many = [&self.import_mix[..], &self.tastes, &self.basket, &self.taxes, &self.credit, &self.unpaid];
        one.into_iter().chain(many.concat()).chain(self.past_idle.clone())
    }

    /// Everything adds up.
    pub fn is_right(&self) -> bool {
        let produced: i64 = self.output.iter().sum();
        self.book.is_closed()
            && produced == self.months[0]
            && self.demand.total() == self.months[0]
            && (0..=self.force).contains(&self.employed)
            && self.capacity > 0
            && self.level > 0
    }
}
