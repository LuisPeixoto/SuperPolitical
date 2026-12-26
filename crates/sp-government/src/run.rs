//! What every government does on its own: brings laws, keeps its friends, names ministers, builds, and decides when something cannot wait. A country
//! that somebody plays goes through the same steps, with the choices left to the player.

use sp_core::random::stream;
use sp_core::{
    Because, CountryId, Date, EffectKind, Event, EventId, EventKind, EventLog, Memory, MunicipalityId, News, ONE,
    PersonId, Place, Random, Seed, Topic, part, scale, toward,
};
use sp_economy::{Area, Companies, Economy, Policy, Sector};
use sp_geo::Geography;
use sp_people::{People, Population, Traits};
use sp_politics::Offices;
use sp_society::society::NO_EXTRA;
use sp_society::{Rule, Service, Society};

use crate::law::{self, Bill, Floor, InForce, SANCTION, Step};
use crate::parliament::{Parliament, Tally, pick};
use crate::rules::{CrisisKind, Kind, Law, Level, Lever, Power, Rules};
use crate::state::{Crisis, Government, Governments, Local, Ministry, Opened, Relief, Work, byte_of};

/// Everything a government can see and touch.
pub struct Scene<'a> {
    pub rules: &'a Rules,
    pub geography: &'a Geography,
    pub population: &'a mut Population,
    pub people: &'a mut People,
    pub offices: &'a Offices,
    pub economy: &'a mut Economy,
    pub companies: &'a Companies,
    pub society: &'a mut Society,
    pub log: &'a mut EventLog,
    pub memory: &'a mut Memory,
    pub seed: Seed,
    pub day: Date,
}

/// The same without the right to change anything, for whoever only looks.
#[derive(Clone, Copy)]
pub struct View<'a> {
    pub geography: &'a Geography,
    pub population: &'a Population,
    pub people: &'a People,
    pub offices: &'a Offices,
    pub economy: &'a Economy,
    pub society: &'a Society,
    pub seed: Seed,
    pub day: Date,
}

impl View<'_> {
    pub fn random(&self, stream: u32, entity: u32) -> Random {
        Random::new(self.seed, stream, entity, self.day)
    }

    pub fn traits(&self, person: PersonId) -> Traits {
        self.people.traits(self.geography, self.seed, person)
    }
}

/// What each area of the laws is about, for whoever looks for causes.
const TOPICS: [Topic; 12] = [
    Topic::Production,
    Topic::Budget,
    Topic::Health,
    Topic::Crime,
    Topic::Jobs,
    Topic::Nature,
    Topic::Works,
    Topic::Production,
    Topic::Government,
    Topic::Works,
    Topic::Production,
    Topic::Government,
];
/// Part of the money for infrastructure that large works can use.
const FOR_WORKS: i64 = 450_000;
/// A bill of the past that everybody forgot leaves the list.
const ENOUGH_LAWS: usize = 80;

impl Scene<'_> {
    pub fn view(&self) -> View<'_> {
        View {
            geography: self.geography,
            population: self.population,
            people: self.people,
            offices: self.offices,
            economy: self.economy,
            society: self.society,
            seed: self.seed,
            day: self.day,
        }
    }

    pub fn random(&self, stream: u32, entity: u32) -> Random {
        Random::new(self.seed, stream, entity, self.day)
    }

    pub fn traits(&self, person: PersonId) -> Traits {
        self.people.traits(self.geography, self.seed, person)
    }

    pub fn head(&self, country: CountryId) -> Option<PersonId> {
        self.offices.holder(self.geography, Place::Country(country)).map(|(person, ..)| person)
    }

    pub fn write(&mut self, news: News) -> EventId {
        news.write(self.log, self.memory, self.day)
    }

    pub fn approval(&self, country: CountryId) -> i64 {
        self.society.climates[country.index()].approval
    }

    pub fn is_lived(&self, country: CountryId) -> bool {
        self.economy.nations[country.index()].active
    }

    /// The countries with people and an economy.
    pub fn lived(&self) -> Vec<CountryId> {
        self.geography.country_ids().filter(|&id| self.is_lived(id)).collect()
    }

    fn people_of(&self, country: CountryId) -> i64 {
        self.population.of_towns(self.geography.municipalities_of(country)) as i64
    }

    pub fn floor<'b>(&self, parliament: &'b Parliament, country: CountryId) -> Floor<'b>
    where
        Self: 'b,
    {
        Floor {
            rules: crate::rules::rules(),
            parliament,
            seed: self.seed,
            country,
            day: self.day,
            approval: self.approval(country),
            sizes: self.society.climates[country.index()].sizes,
        }
    }
}

/// How well somebody would run a ministry, from 0 to 100: management, knowledge and whether it is their trade.
pub fn skill_for(rules: &Rules, body: u8, traits: &Traits) -> u8 {
    let trade = rules.body(body).map_or(5, |body| body.profession());
    let fits = if traits.profession == trade { 95 } else { 35 };
    ((i64::from(traits.skills[2]) * 35 + i64::from(traits.skills[3]) * 30 + fits * 35) / 100) as u8
}

impl Governments {
    /// The governments of the first day.
    pub fn new(scene: &mut Scene<'_>, began: EventId) -> Self {
        let mut nations = Vec::with_capacity(scene.geography.countries.len());
        for id in scene.geography.country_ids() {
            let country = scene.geography.country(id);
            let people = scene.people_of(id);
            let voted = country.offices.legislature.vote.map(|vote| vote.latest(scene.day).unwrap_or(scene.day));
            let parliament =
                Parliament::new(scene.rules, scene.seed, id, &country.code, people.max(1), voted, scene.day);
            let mut government = Government::empty(parliament);
            if scene.is_lived(id) && people > 0 {
                lead_parties(scene, id, &mut government.parliament, began);
                government.form(scene, id, began, true);
                government.begin_works(scene, id, began);
            } else {
                government.parliament.seats =
                    [vec![0; government.parliament.parties.len()], vec![0; government.parliament.parties.len()]];
            }
            nations.push(government);
        }
        let local = Local::new(scene.geography, scene.rules);
        Self { nations, local, local_bills: Vec::new(), me: None, guests: Vec::new(), decisions: Vec::new() }
    }

    /// Whether the player governs a country.
    pub fn is_mine(&self, country: CountryId) -> bool {
        self.me.as_ref().is_some_and(|me| me.place == Place::Country(country) && me.governs(crate::rules::rules()))
    }

    /// Whether somebody who plays governs a country: this player, or another one of the same world.
    pub fn is_held(&self, country: CountryId) -> bool {
        self.is_mine(country) || self.guests.contains(&country)
    }

    /// The day of a player who was not in their place while the world lived it.
    pub fn seat_day(&mut self, scene: &mut Scene<'_>, news: &[(EventId, Event)]) {
        for (_, event) in news {
            self.hear_loss(scene, event);
        }
        self.move_local_bills(scene);
        self.my_day(scene);
        if scene.day.parts().2 == 4 {
            self.my_month(scene);
        }
    }

    /// Somebody else took the office of the player: the vote, a fall or a death. What is left is what they did.
    fn hear_loss(&mut self, scene: &Scene<'_>, event: &Event) {
        if event.kind == EventKind::TookOffice
            && self.me.as_ref().is_some_and(|me| me.place == event.place && me.governs(scene.rules))
            && event.people.first() != self.me.as_ref().map(|me| &me.person)
        {
            self.me = None;
        }
    }

    /// What happens on any day: steps of laws, decisions that expire, new parliaments and new heads. `news` is what the rest of the world wrote
    /// today.
    pub fn day(&mut self, scene: &mut Scene<'_>, news: &[(EventId, Event)]) {
        for (id, event) in news {
            self.hear(scene, *id, event);
        }
        for id in scene.lived() {
            let mine = self.is_held(id);
            let government = &mut self.nations[id.index()];
            if government.bills.iter().any(|bill| bill.due <= scene.day) {
                government.move_bills(scene, id, mine);
            }
            if government.laws.iter().any(|line| line.until.is_some_and(|until| until <= scene.day)) {
                government.end_provisional(scene, id);
            }
            if government.crisis.is_some_and(|crisis| crisis.due <= scene.day) {
                government.end_crisis(scene, id, mine);
            }
        }
        self.move_local_bills(scene);
        self.my_day(scene);
    }

    /// The world does something and governments have to answer.
    fn hear(&mut self, scene: &mut Scene<'_>, id: EventId, event: &Event) {
        self.hear_loss(scene, event);
        let known = |kind: &CrisisKind| kind.event == format!("{:?}", event.kind);
        match (event.kind, event.place) {
            (EventKind::TookOffice, Place::Country(country)) if scene.is_lived(country) => {
                self.nations[country.index()].form(scene, country, id, false);
            }
            (EventKind::LegislatureBegan, Place::Country(country)) if scene.is_lived(country) => {
                let government = &mut self.nations[country.index()];
                let counted = government.elected.take();
                government.parliament.renew(scene.seed, country, scene.day, counted);
                lead_parties(scene, country, &mut government.parliament, id);
                government.look_for_friends(scene, country, id);
            }
            (_, place)
                if (EventKind::RecessionBegan as u16..=EventKind::WorldCrisis as u16)
                    .contains(&(event.kind as u16)) =>
            {
                let Some(kind) = scene.rules.crises.iter().find(|kind| known(kind)) else { return };
                let countries: Vec<CountryId> = match place {
                    Place::Country(country) => vec![country],
                    Place::World => scene.geography.country_ids().collect(),
                    _ => return,
                };
                for country in countries.into_iter().filter(|&country| scene.is_lived(country)) {
                    let mine = self.is_held(country);
                    let government = &mut self.nations[country.index()];
                    if government.crisis.is_none() {
                        // Who does not wait for a player decides in a few days.
                        let days = if mine { i32::from(kind.days) } else { i32::from(kind.days / 4).max(1) };
                        government.crisis = Some(Crisis {
                            kind: kind.number,
                            event: id,
                            since: scene.day,
                            due: scene.day.plus_days(days),
                        });
                    }
                }
            }
            _ => {}
        }
    }

    /// A month of every government: what laws change, who is loyal, what is built and what comes next.
    pub fn month(&mut self, scene: &mut Scene<'_>) {
        let mut opened = Vec::new();
        for id in scene.lived() {
            let mine = self.is_held(id);
            let government = &mut self.nations[id.index()];
            government.apply(scene, id);
            let (approval, head) = (scene.approval(id), government.head.map(usize::from));
            let posts = government.posts();
            government.parliament.month(scene.seed, id, scene.day, approval, head, &posts);
            government.keep_cabinet(scene, id, mine);
            if government.build(scene, id, mine) {
                opened.push(id);
            }
            if !mine {
                government.look_for_friends(scene, id, scene.memory.of(Some(id), Topic::Government));
                government.plan_laws(scene, id);
                government.plan_works(scene, id);
            }
            government.parties_propose(scene, id);
        }
        for id in opened {
            self.refresh(scene, id);
        }
        self.move_bonds(scene);
        self.my_month(scene);
    }

    /// Each region gets along with the capital better when the same kind of people govern both (GOV-07).
    fn move_bonds(&mut self, scene: &mut Scene<'_>) {
        for id in scene.lived() {
            let government = &self.nations[id.index()];
            let Some(head) = government.head.and_then(|at| government.parliament.parties.get(usize::from(at))) else {
                continue;
            };
            let regions = scene.geography.regions_of(id);
            if regions.len() < 2 {
                continue;
            }
            for region in regions {
                let place = Place::Region(sp_core::RegionId::from_index(region));
                let Some((governor, ..)) = scene.offices.holder(scene.geography, place) else { continue };
                let traits = scene.traits(governor);
                let party = government.parliament.natural(scene.seed, governor, &traits);
                let close = party.map_or(50, |at| government.parliament.parties[at].close_to(head));
                let mut random = scene.random(stream::PARTIES, region as u32 | 1 << 28);
                let luck = i64::from(random.below(61)) - 30;
                let before = i64::from(self.local.bonds[region]);
                let now = (toward(before, (close * 13 - 420).clamp(40, 900), 18) + luck).clamp(0, 1000);
                self.local.bonds[region] = now as u16;
                let tension = |kind: EventKind, amount: i64| {
                    let mut news = News::of(kind, id)
                        .because(Because::Of(Topic::Government))
                        .because(Because::Of(Topic::Budget))
                        .person(governor)
                        .with(EffectKind::Share, amount * 1000);
                    news.place = place;
                    news
                };
                if before >= 180 && now < 180 {
                    scene.write(tension(EventKind::LevelsClashed, now));
                } else if before <= 860 && now > 860 {
                    scene.write(tension(EventKind::LevelsAgreed, now));
                }
            }
        }
    }

    /// Once a year, after their budgets, governors and mayors change some of their own rules (SIM-03).
    pub fn local_year(&mut self, scene: &mut Scene<'_>, country: CountryId) {
        let (rules, geography) = (scene.rules, scene.geography);
        let mine = self.me.as_ref().filter(|me| me.governs(rules)).map(|me| me.place);
        let mut changed = 0;
        let places = geography
            .regions_of(country)
            .map(|at| (Level::Region, at, Place::Region(sp_core::RegionId::from_index(at))))
            .chain(
                geography
                    .municipalities_of(country)
                    .map(|at| (Level::Town, at, Place::Municipality(MunicipalityId::from_index(at)))),
            );
        for (level, at, place) in places {
            let mut random =
                scene.random(stream::LAWS, at as u32 | if level == Level::Region { 1 << 29 } else { 1 << 28 });
            if mine == Some(place) || !random.chance(if level == Level::Region { 2 } else { 1 }, 6) {
                continue;
            }
            let Some((holder, ..)) = scene.offices.holder(geography, place) else { continue };
            let beliefs = scene.traits(holder).beliefs;
            let laws: Vec<&Law> = rules.laws_of(level).collect();
            let Some(&law) = random.pick(&laws) else { continue };
            let now = i64::from(
                self.local.of(rules, level, at)[laws.iter().position(|l| l.number == law.number).unwrap_or(0)],
            );
            // Where they would like it to be, from what they believe.
            let start = i64::from(byte_of(law, law.parameters[0].start));
            let goal = (start + wish(law, &beliefs) * 11 / 10 + i64::from(random.below(41)) - 20).clamp(0, 200);
            self.local.set(rules, level, at, law.number, (now + (goal - now) / 2) as u8);
            changed += 1;
        }
        self.refresh(scene, country);
        if changed > 0 {
            scene.write(
                News::of(EventKind::LocalLaws, country)
                    .because(Because::Of(Topic::Budget))
                    .about(Topic::Laws)
                    .with(EffectKind::Offices, changed),
            );
        }
    }

    /// Writes again what local laws and works add to each town, and how much each place charges.
    pub fn refresh(&mut self, scene: &mut Scene<'_>, country: CountryId) {
        let (rules, geography) = (scene.rules, scene.geography);
        let government = &self.nations[country.index()];
        let mut extra: std::collections::BTreeMap<(bool, u32), [i64; Service::COUNT]> =
            std::collections::BTreeMap::new();
        for work in government.opened.iter().filter(|work| work.condition >= 25) {
            let Some(kind) = rules.work(work.kind) else { continue };
            let points = kind.points * i64::from(work.condition.min(80)) / 80;
            extra.entry((false, work.town)).or_default()[kind.service().index()] += points;
            if kind.level() != Level::Town {
                let region = geography.municipalities.regions[work.town as usize];
                extra.entry((true, region.0)).or_default()[kind.service().index()] += (points / 6).max(1);
            }
        }
        let points = |effects: &[i64; Lever::COUNT]| -> [i64; Service::COUNT] {
            std::array::from_fn(|at| {
                effects[Lever::HealthQuality as usize + at] / 1000 - effects[Lever::Spending as usize] / 4000
            })
        };
        for region in geography.regions_of(country) {
            let effects = self.local.effects(rules, Level::Region, region);
            scene.economy.regions.effort[region] =
                (1000 + effects[Lever::LocalTax as usize] / 50).clamp(400, 2000) as u16;
            let of_region = points(&effects);
            let works = extra.get(&(true, region as u32)).copied().unwrap_or_default();
            for town in geography.municipalities_of_region(sp_core::RegionId::from_index(region)) {
                let effects = self.local.effects(rules, Level::Town, town);
                scene.economy.towns.effort[town] =
                    (1000 + effects[Lever::LocalTax as usize] / 50).clamp(400, 2000) as u16;
                let own = points(&effects);
                let here = extra.get(&(false, town as u32)).copied().unwrap_or_default();
                scene.society.towns[town].extra = std::array::from_fn(|at| {
                    (i64::from(NO_EXTRA[at]) + of_region[at] + works[at] + own[at] + here[at].min(110)).clamp(0, 250)
                        as u8
                });
            }
        }
    }

    fn move_local_bills(&mut self, scene: &mut Scene<'_>) {
        if self.local_bills.iter().any(|bill| bill.due <= scene.day) {
            self.advance_my_bills(scene);
        }
    }
}

/// How much somebody wants more of a law, from -100 to 100.
pub fn wish(law: &Law, beliefs: &[u8; 4]) -> i64 {
    let sum: i64 = law.position.iter().zip(beliefs).map(|(&wants, &own)| wants * (i64::from(own) - 50)).sum();
    (sum / 50).clamp(-100, 100)
}

/// Each party has somebody who speaks for it.
fn lead_parties(scene: &mut Scene<'_>, country: CountryId, parliament: &mut Parliament, cause: EventId) {
    for at in 0..parliament.parties.len() {
        let alive = parliament.parties[at].leader.is_some_and(|leader| scene.people.is_alive(leader));
        if alive {
            continue;
        }
        let mut random = scene.random(stream::PARTIES, country.0 << 6 | at as u32 | 1 << 27);
        parliament.parties[at].leader =
            Some(scene.people.invent(scene.geography, country, (42, 72), scene.day, cause, &mut random));
    }
}

impl Government {
    /// Somebody new governs: which party is theirs, who joins and who gets each ministry.
    pub fn form(&mut self, scene: &mut Scene<'_>, country: CountryId, cause: EventId, first: bool) {
        let Some(head) = scene.head(country) else { return };
        let traits = scene.traits(head);
        let before = self.head;
        // Who was chosen by votes brings the party of the campaign.
        let coming = self.coming.take();
        self.head = coming.or_else(|| self.parliament.natural(scene.seed, head, &traits).map(|at| at as u8));
        if !first && before == self.head && !self.ministries.is_empty() {
            return;
        }
        for party in &mut self.parliament.parties {
            party.inside = false;
        }
        let Some(own) = self.head.map(usize::from) else { return };
        self.parliament.parties[own].inside = true;
        self.parliament.parties[own].bond = 950;
        let mut others: Vec<usize> = (0..self.parliament.parties.len()).filter(|&at| at != own).collect();
        others
            .sort_by_key(|&at| std::cmp::Reverse(self.parliament.parties[at].close_to(&self.parliament.parties[own])));
        for at in others {
            let enough = u32::from(self.parliament.inside(0)) * 100 > u32::from(self.parliament.members(0)) * 53;
            let close = self.parliament.parties[at].close_to(&self.parliament.parties[own]);
            self.parliament.parties[at].bond = 200 + close * 5;
            if !enough && close > 58 {
                self.parliament.parties[at].inside = true;
                self.parliament.parties[at].bond += 130;
            }
        }
        let bodies: Vec<u8> = if self.ministries.is_empty() {
            scene.rules.bodies.iter().take(scene.rules.starting).map(|body| body.number).collect()
        } else {
            self.ministries.iter().map(|ministry| ministry.body).collect()
        };
        self.ministries.clear();
        for body in bodies {
            let party = self.next_party(scene, country, body);
            let minister = self.name_minister(scene, country, body, party, cause, first);
            self.ministries.push(minister);
        }
    }

    /// Whose turn it is to name a minister: parties by their seats, and sometimes nobody.
    fn next_party(&self, scene: &Scene<'_>, country: CountryId, body: u8) -> Option<u8> {
        let mut random = scene.random(stream::CABINET, country.0 << 8 | u32::from(body));
        if random.chance(3, 10) {
            return None;
        }
        let posts = self.posts();
        let weights: Vec<u64> = self
            .parliament
            .parties
            .iter()
            .zip(&self.parliament.seats[0])
            .zip(&posts)
            .map(
                |((party, &seats), &posts)| {
                    if party.inside { u64::from(seats) * 1000 / (u64::from(posts) * 3 + 1) + 1 } else { 0 }
                },
            )
            .collect();
        pick(&weights, &mut random).map(|at| at as u8)
    }

    /// Somebody for a ministry. Without a party behind them, they were chosen for what they know (GOV-03).
    pub fn name_minister(
        &self,
        scene: &mut Scene<'_>,
        country: CountryId,
        body: u8,
        party: Option<u8>,
        cause: EventId,
        silent: bool,
    ) -> Ministry {
        let mut random = scene.random(stream::CABINET, country.0 << 8 | u32::from(body) | 1 << 30);
        let person = scene.people.invent(scene.geography, country, (36, 70), scene.day, cause, &mut random);
        self.seat_minister(scene, country, body, person, party, cause, silent)
    }

    #[expect(clippy::too_many_arguments, reason = "an appointment is made of all of it")]
    pub fn seat_minister(
        &self,
        scene: &mut Scene<'_>,
        country: CountryId,
        body: u8,
        person: PersonId,
        party: Option<u8>,
        cause: EventId,
        silent: bool,
    ) -> Ministry {
        let traits = scene.traits(person);
        let skill = skill_for(scene.rules, body, &traits).saturating_add(if party.is_none() { 14 } else { 0 }).min(100);
        let near = party.and_then(|at| self.parliament.parties.get(usize::from(at))).map_or(620, |party| party.bond);
        let loyalty = ((i64::from(traits.nature[5]) * 5 + near / 10 * 5) / 10).clamp(5, 98) as u8;
        let event = if silent {
            cause
        } else {
            let mut news = News::of(EventKind::MinisterNamed, country)
                .because(Because::Event(cause))
                .because(Because::Of(Topic::Government))
                .person(person)
                .with(EffectKind::Body, i64::from(body))
                .with(EffectKind::Share, i64::from(skill) * 10_000);
            if let Some(party) = party.and_then(|at| self.parliament.parties.get(usize::from(at))) {
                news = news.with(EffectKind::Party, i64::from(party.kind));
            }
            scene.write(news)
        };
        Ministry {
            body,
            minister: person,
            party,
            skill,
            loyalty,
            record: 40 + skill / 5,
            power: 50,
            money: 1000,
            since: scene.day,
            event,
        }
    }

    /// Ministers work, get closer or further, and some leave (GOV-08 comes with the people of phase 8).
    fn keep_cabinet(&mut self, scene: &mut Scene<'_>, country: CountryId, mine: bool) {
        let approval = scene.approval(country);
        for at in 0..self.ministries.len() {
            let ministry = &self.ministries[at];
            let mut random = scene.random(stream::CABINET, country.0 << 8 | u32::from(ministry.body) | 1 << 29);
            let luck = i64::from(random.below(7)) - 3;
            let bond = ministry
                .party
                .and_then(|at| self.parliament.parties.get(usize::from(at)))
                .map_or(600, |party| party.bond);
            let skill = i64::from(ministry.skill);
            let work = skill * 6 / 10
                + i64::from(ministry.loyalty) / 10
                + i64::from(ministry.power) / 8
                + (i64::from(ministry.money) - 1000) / 25
                + 12;
            let faithful = bond / 20 + (approval - 400_000) / 12_000 + i64::from(ministry.power) / 5 + 20;
            let (record, loyalty) = (i64::from(ministry.record), i64::from(ministry.loyalty));
            let (person, party, body) = (ministry.minister, ministry.party, ministry.body);
            let ministry = &mut self.ministries[at];
            ministry.record = (toward(record, work, 9) + luck / 2).clamp(1, 99) as u8;
            ministry.loyalty = (toward(loyalty, faithful.clamp(0, 100), 14) + luck / 2).clamp(1, 99) as u8;
            let gone = !scene.people.is_alive(person)
                || party.is_some_and(|at| !self.parliament.parties[usize::from(at)].inside)
                || (ministry.loyalty < 22 && random.chance(1, 9))
                || (!mine && ministry.record < 34 && random.chance(1, 14));
            if gone {
                let event = self.dismiss(scene, country, at);
                let party = self.next_party(scene, country, body);
                self.ministries[at] = self.name_minister(scene, country, body, party, event, false);
            }
        }
        lead_parties(scene, country, &mut self.parliament, scene.memory.of(Some(country), Topic::Government));
    }

    /// Somebody leaves a ministry.
    pub fn dismiss(&mut self, scene: &mut Scene<'_>, country: CountryId, at: usize) -> EventId {
        let ministry = &self.ministries[at];
        let mut news = News::of(EventKind::MinisterLeft, country)
            .because(Because::Event(ministry.event))
            .because(Because::Of(Topic::Mood))
            .person(ministry.minister)
            .about(Topic::Government)
            .with(EffectKind::Body, i64::from(ministry.body))
            .with(EffectKind::Share, i64::from(ministry.record) * 10_000);
        if let Some(party) = ministry.party.map(usize::from).filter(|&at| at < self.parliament.parties.len()) {
            news = news.with(EffectKind::Party, i64::from(self.parliament.parties[party].kind));
        }
        scene.write(news)
    }

    /// A minister leaves because they want to, and says why.
    pub fn resign(&mut self, scene: &mut Scene<'_>, country: CountryId, at: usize, because: EventId) -> EventId {
        let ministry = &self.ministries[at];
        let (minister, body, record) = (ministry.minister, ministry.body, ministry.record);
        let event = scene.write(
            News::of(EventKind::MinisterLeft, country)
                .because(Because::Event(because))
                .because(Because::Of(Topic::Laws))
                .about(Topic::Government)
                .person(minister)
                .with(EffectKind::Body, i64::from(body))
                .with(EffectKind::Share, i64::from(record) * 10_000)
                .with(EffectKind::Worked, 0),
        );
        let party = self.next_party(scene, country, body);
        self.ministries[at] = self.name_minister(scene, country, body, party, event, false);
        event
    }

    /// Who is far from the government leaves it, and a government without a majority calls somebody (GOV-06).
    fn look_for_friends(&mut self, scene: &mut Scene<'_>, country: CountryId, cause: EventId) {
        let mut random = scene.random(stream::CABINET, country.0 | 1 << 28);
        self.lose_friends(scene, country, cause, &mut random);
        let short = u32::from(self.parliament.inside(0)) * 2 <= u32::from(self.parliament.members(0));
        if !short || !random.chance(1, 4) {
            return;
        }
        let best = (0..self.parliament.parties.len())
            .filter(|&at| !self.parliament.parties[at].inside && self.parliament.parties[at].bond > 430)
            .max_by_key(|&at| i64::from(self.parliament.seats[0][at]) * self.parliament.parties[at].bond);
        // The ministry that works the worst is the one that is offered.
        let post = (0..self.ministries.len()).min_by_key(|&at| self.ministries[at].record);
        if let (Some(at), Some(post)) = (best, post) {
            self.join(scene, country, at, Some(post), cause);
        }
    }

    pub fn lose_friends(&mut self, scene: &mut Scene<'_>, country: CountryId, cause: EventId, random: &mut Random) {
        for at in 0..self.parliament.parties.len() {
            let party = &self.parliament.parties[at];
            if Some(at as u8) == self.head || !party.inside || party.bond >= 330 || !random.chance(1, 5) {
                continue;
            }
            self.parliament.parties[at].inside = false;
            scene.write(
                News::of(EventKind::PartyLeft, country)
                    .because(Because::Event(cause))
                    .because(Because::Of(Topic::Mood))
                    .about(Topic::Government)
                    .with(EffectKind::Party, i64::from(self.parliament.parties[at].kind))
                    .with(EffectKind::Offices, i64::from(self.parliament.seats[0][at])),
            );
        }
    }

    /// A party starts to answer for the government, with a ministry when there is one.
    pub fn join(&mut self, scene: &mut Scene<'_>, country: CountryId, at: usize, post: Option<usize>, cause: EventId) {
        self.parliament.parties[at].inside = true;
        self.parliament.parties[at].bond = (self.parliament.parties[at].bond + 160).min(960);
        let event = scene.write(
            News::of(EventKind::PartyJoined, country)
                .because(Because::Event(cause))
                .because(Because::Of(Topic::Government))
                .about(Topic::Government)
                .with(EffectKind::Party, i64::from(self.parliament.parties[at].kind))
                .with(EffectKind::Offices, i64::from(self.parliament.seats[0][at])),
        );
        if let Some(post) = post {
            let body = self.ministries[post].body;
            self.dismiss(scene, country, post);
            self.ministries[post] = self.name_minister(scene, country, body, Some(at as u8), event, false);
        }
    }

    /// What the laws, the ministries and the last decisions change in the economy and in how people live.
    fn apply(&mut self, scene: &mut Scene<'_>, country: CountryId) {
        for line in &mut self.laws {
            if let Some(law) = scene.rules.law(line.law) {
                line.month(law);
            }
        }
        let now = law::effects(scene.rules, &self.laws);
        let nation = &mut scene.economy.nations[country.index()];
        let year = nation.year();
        for &lever in Lever::ALL {
            let new = now[lever as usize] - self.applied[lever as usize];
            if new == 0 {
                continue;
            }
            if let Some(tax) = lever.tax() {
                let rate = &mut nation.taxes[tax.index()];
                *rate = (*rate + new).clamp(0, 650_000);
            } else if let Some(area) = lever.area() {
                let money = &mut nation.areas[area.index()];
                *money = (*money + part(year, new)).max(year / 5_000);
            } else if lever == Lever::Pension {
                nation.pension = (nation.pension + part(nation.pension, new)).max(0);
            } else if lever == Lever::Independence {
                let currency = &mut scene.economy.currencies[usize::from(scene.geography.country(country).currency)];
                if currency.home == Some(country.0) {
                    currency.independence = (currency.independence + new).clamp(50_000, 980_000);
                }
            }
            self.applied[lever as usize] = now[lever as usize];
        }
        let of = |lever: Lever| now[lever as usize];
        let nation = &mut scene.economy.nations[country.index()];
        nation.policy = Policy {
            productivity: of(Lever::Productivity),
            hiring: of(Lever::Hiring),
            wages: of(Lever::Wages),
            confidence: of(Lever::Confidence),
            exports: of(Lever::Exports),
        };
        // Money that was promised for a time ends.
        let today = scene.day;
        for relief in self.relief.iter().filter(|relief| relief.until <= today) {
            let money = &mut nation.areas[Area::Assistance.index()];
            *money = (*money - relief.amount).max(year / 5_000);
        }
        self.relief.retain(|relief| relief.until > today);
        let ministries = self.work_of_ministries(scene.rules);
        scene.society.climates[country.index()].rule = Rule {
            quality: std::array::from_fn(|at| now[Lever::HealthQuality as usize + at] / 1000 + ministries[at]),
            violence: of(Lever::Violence) - self.calm,
            trust: of(Lever::Trust) / 1000 + self.trust,
            inequality: of(Lever::Inequality),
            moods: self.said,
        };
        self.said = self.said.map(|said| toward(said, 0, 11));
        self.trust = toward(self.trust, 0, 24);
        self.calm = toward(self.calm, 0, 7);
    }

    /// Brings a law. Who may do it was already checked.
    #[expect(clippy::too_many_arguments, reason = "a proposal is made of all of it")]
    pub fn propose(
        &mut self,
        scene: &mut Scene<'_>,
        country: CountryId,
        law: &Law,
        kind: &Kind,
        values: Vec<i64>,
        author: PersonId,
        party: Option<u8>,
        cause: Option<EventId>,
    ) -> u32 {
        let before = self.values(law);
        let topic = TOPICS[law.area.min(TOPICS.len() - 1)];
        let mut news = News::of(EventKind::LawProposed, country)
            .because(cause.map_or(Because::Of(topic), Because::Event))
            .because(Because::Of(Topic::Government))
            .person(author)
            .about(Topic::Laws)
            .with(EffectKind::Law, i64::from(law.number))
            .with(EffectKind::Tier, i64::from(kind.number));
        if let Some(party) = party {
            news = news.with(EffectKind::Party, i64::from(party));
        }
        let event = scene.write(news);
        let number = self.next;
        self.next += 1;
        let place = Place::Country(country);
        self.bills.push(Bill::new(number, law, kind, place, before, values, author, party, scene.day, event));
        number
    }

    fn move_bills(&mut self, scene: &mut Scene<'_>, country: CountryId, mine: bool) {
        let due: Vec<u32> = self.bills.iter().filter(|bill| bill.due <= scene.day).map(|bill| bill.number).collect();
        for number in due {
            self.step(scene, country, number, mine);
        }
    }

    /// The next step of a bill.
    pub fn step(&mut self, scene: &mut Scene<'_>, country: CountryId, number: u32, mine: bool) {
        let Some(at) = self.bills.iter().position(|bill| bill.number == number) else { return };
        let mut bill = self.bills.remove(at);
        let Some(kind) = scene.rules.kind(bill.kind) else { return };
        let Some(law) = scene.rules.law(bill.law) else { return };
        let stage = bill.stage;
        if stage == law::NEGOTIATION && !mine && bill.party.is_none() {
            self.negotiate(scene, country, &mut bill);
        }
        let step = {
            let floor = scene.floor(&self.parliament, country);
            bill.advance(&floor)
        };
        match step {
            Step::Moved => {
                if kind.id == "provisional" && stage == law::ANALYSIS {
                    self.hold(scene, country, &bill, law, true);
                }
                self.bills.push(bill);
            }
            Step::Voted { passed: true, .. } => self.bills.push(bill),
            Step::Voted { passed: false, tally, .. } => {
                self.reject(scene, country, &bill, tally);
                if kind.id == "provisional" {
                    self.undo(scene, country, bill.law, bill.before.clone(), Topic::Laws);
                }
            }
            Step::Rejected => {}
            Step::Waits => {
                // Silence is a yes. Who does not play says what they think.
                let refuses = !mine && self.would_veto(scene, country, law, &bill);
                if refuses {
                    self.veto(scene, country, bill);
                } else {
                    bill.sign(kind, scene.day);
                    self.bills.push(bill);
                }
            }
            Step::Holds => {
                self.hold(scene, country, &bill, law, false);
            }
        }
    }

    fn would_veto(&self, scene: &Scene<'_>, country: CountryId, law: &Law, bill: &Bill) -> bool {
        let Some(head) = scene.head(country) else { return false };
        let push = law::push(law, &law::shares(law, &bill.before, &bill.values));
        bill.party.is_some() && wish(law, &scene.traits(head).beliefs) * push.signum() < -22
    }

    /// Who governs says no. More than half of all the members can insist.
    pub fn veto(&mut self, scene: &mut Scene<'_>, country: CountryId, mut bill: Bill) {
        let (yes, all) = bill
            .tallies
            .iter()
            .fold((0, 0), |sum, tally| (sum.0 + i64::from(tally.yes), sum.1 + i64::from(tally.all())));
        let insists = all > 0 && yes * 1000 >= all * 560;
        let event = scene.write(
            News::of(EventKind::LawVetoed, country)
                .because(Because::Event(bill.event))
                .because(Because::Of(Topic::Government))
                .about(Topic::Laws)
                .with(EffectKind::Law, i64::from(bill.law))
                .with(EffectKind::Worked, i64::from(!insists)),
        );
        if let Some(at) = bill.author_at(&self.parliament) {
            let party = &mut self.parliament.parties[at];
            party.bond = (party.bond - 90).max(0);
        }
        if insists && let Some(kind) = scene.rules.kind(bill.kind) {
            bill.event = event;
            bill.sign(kind, scene.day);
            self.bills.push(bill);
        }
    }

    fn reject(&mut self, scene: &mut Scene<'_>, country: CountryId, bill: &Bill, tally: Tally) {
        let mut news = News::of(EventKind::LawRejected, country)
            .because(Because::Event(bill.event))
            .because(Because::Of(Topic::Mood))
            .about(Topic::Laws)
            .with(EffectKind::Law, i64::from(bill.law))
            .with(EffectKind::Yes, i64::from(tally.yes))
            .with(EffectKind::No, i64::from(tally.no));
        if let Some(party) = bill.party {
            news = news.with(EffectKind::Party, i64::from(party));
        }
        scene.write(news);
    }

    /// The law holds from today. A new one takes the place of the one before.
    fn hold(&mut self, scene: &mut Scene<'_>, country: CountryId, bill: &Bill, law: &Law, provisional: bool) {
        let topic = TOPICS[law.area.min(TOPICS.len() - 1)];
        let confirmed = self
            .laws
            .iter_mut()
            .find(|line| line.law == bill.law && line.until.is_some() && line.values == bill.values);
        if let Some(line) = confirmed {
            // The provisional measure becomes a law and nothing changes for anybody.
            line.until = None;
            let event = scene.write(passed(country, bill, topic));
            line.event = event;
            return;
        }
        let event = scene.write(passed(country, bill, topic));
        let mut line = bill.becomes(scene.day, event, provisional);
        if let Some(at) = self.laws.iter().position(|line| line.law == bill.law) {
            line.before = self.laws.remove(at).now();
        }
        let shares = law::shares(law, &line.before, &line.values);
        for (said, new) in self.said.iter_mut().zip(law::moods(law, &shares)) {
            *said = (*said + new).clamp(-150, 150);
        }
        self.laws.push(line);
        if self.laws.len() > ENOUGH_LAWS {
            self.laws.remove(0);
        }
    }

    /// A law stops holding and everything goes back to what it was.
    fn undo(
        &mut self,
        scene: &mut Scene<'_>,
        country: CountryId,
        law: u16,
        values: Vec<i64>,
        why: Topic,
    ) -> Option<EventId> {
        let at = self.laws.iter().position(|line| line.law == law)?;
        let line = &self.laws[at];
        let event = scene.write(
            News::of(EventKind::LawFell, country)
                .because(Because::Event(line.event))
                .because(Because::Of(why))
                .about(Topic::Laws)
                .with(EffectKind::Law, i64::from(law))
                .with(EffectKind::Tier, i64::from(line.kind)),
        );
        let now = line.now();
        let line = &mut self.laws[at];
        *line = InForce { values, before: now, felt: 0, since: scene.day, until: None, event, ..line.clone() };
        Some(event)
    }

    /// The highest court says that a rule never should have been: everything goes back to what it was.
    pub fn strike(&mut self, scene: &mut Scene<'_>, country: CountryId, law: u16) -> Option<EventId> {
        let before = self.laws.iter().find(|line| line.law == law)?.before.clone();
        self.undo(scene, country, law, before, Topic::Justice)
    }

    fn end_provisional(&mut self, scene: &mut Scene<'_>, country: CountryId) {
        let ended: Vec<(u16, Vec<i64>)> = self
            .laws
            .iter()
            .filter(|line| line.until.is_some_and(|until| until <= scene.day))
            .map(|line| (line.law, line.before.clone()))
            .collect();
        for (law, before) in ended {
            self.bills.retain(|bill| bill.law != law || bill.party.is_some());
            self.undo(scene, country, law, before, Topic::Laws);
        }
    }

    /// Promises to the parties that could still say yes.
    fn negotiate(&mut self, scene: &mut Scene<'_>, country: CountryId, bill: &mut Bill) {
        let Some(kind) = scene.rules.kind(bill.kind) else { return };
        let count = {
            let floor = scene.floor(&self.parliament, country);
            bill.count(&floor, 0)
        };
        let all = count.iter().fold(Tally::default(), |a, b| Tally {
            yes: a.yes + b.yes,
            open: a.open + b.open,
            no: a.no + b.no,
        });
        if all.passes(kind.majority) {
            return;
        }
        bill.offers.resize(self.parliament.parties.len(), 0);
        let mut doubting: Vec<usize> = (0..count.len())
            .filter(|&at| count[at].open + count[at].no > 2 && self.parliament.parties[at].bond > 300)
            .collect();
        doubting.sort_by_key(|&at| std::cmp::Reverse(count[at].open * 2 + count[at].no));
        for &at in doubting.iter().take(3) {
            self.promise(scene, country, bill, at, 26);
        }
    }

    /// Amendments: money for the works a party asks for, in exchange for its votes.
    pub fn promise(&mut self, scene: &mut Scene<'_>, country: CountryId, bill: &mut Bill, at: usize, points: i16) {
        bill.offers.resize(self.parliament.parties.len(), 0);
        bill.offers[at] = (bill.offers[at] + points).min(90);
        let nation = &mut scene.economy.nations[country.index()];
        let amount = price_of_votes(nation.year(), self.parliament.seats[0][at], self.parliament.members(0), points);
        nation.areas[Area::Infrastructure.index()] += amount;
        self.relief_from(Area::Infrastructure, amount, scene.day);
        let party = &mut self.parliament.parties[at];
        party.bond = (party.bond + i64::from(points)).min(1000);
    }

    /// Money that leaves the budget in a year. It is counted with the assistance, whatever it was for.
    fn relief_from(&mut self, area: Area, amount: i64, today: Date) {
        if area == Area::Assistance {
            self.relief.push(Relief { until: today.plus_days(365), amount });
        }
    }

    /// Laws a government that nobody plays wants: where it believes the most, or where the country is worst.
    fn plan_laws(&mut self, scene: &mut Scene<'_>, country: CountryId) {
        let mut random = scene.random(stream::LAWS, country.0);
        let waiting = self.bills.iter().filter(|bill| bill.party.is_none()).count();
        if self.parliament.members(0) == 0 || waiting >= 3 || !random.chance(1, 5) {
            return;
        }
        let Some(head) = scene.head(country) else { return };
        let beliefs = scene.traits(head).beliefs;
        if let Some((law, values)) = self.best_law(scene, country, &beliefs, &mut random) {
            // A tenth of the governments prefer not to ask when the law lets them.
            let short = law.kinds.iter().filter_map(|&number| scene.rules.kind(number)).find(|kind| kind.houses == 0);
            let usual = scene.rules.kind(law.kinds[0]);
            let kind = if random.chance(1, 4) { short.or(usual) } else { usual };
            if let Some(kind) = kind.filter(|kind| kind.by.contains("head")) {
                self.propose(scene, country, law, kind, values, head, None, None);
            }
        }
    }

    /// Other parties bring their own laws (SIM-06: by the same code).
    fn parties_propose(&mut self, scene: &mut Scene<'_>, country: CountryId) {
        let mut random = scene.random(stream::LAWS, country.0 | 1 << 26);
        let waiting = self.bills.iter().filter(|bill| bill.party.is_some()).count();
        if self.parliament.members(0) == 0 || waiting >= 2 || !random.chance(1, 14) {
            return;
        }
        let weights: Vec<u64> = self.parliament.seats[0].iter().map(|&seats| u64::from(seats)).collect();
        let Some(at) = pick(&weights, &mut random).filter(|&at| Some(at as u8) != self.head) else { return };
        let party = &self.parliament.parties[at];
        let Some(leader) = party.leader else { return };
        let (beliefs, kind_of) = ([party.economy, party.customs, 50, 50], party.kind);
        if let Some((law, values)) = self.best_law(scene, country, &beliefs, &mut random)
            && let Some(kind) = scene.rules.kind(law.kinds[0]).filter(|kind| kind.by.contains("legislator"))
        {
            self.propose(scene, country, law, kind, values, leader, Some(kind_of), None);
        }
    }

    /// The law somebody would bring today, and how far they would go.
    fn best_law<'r>(
        &self,
        scene: &Scene<'r>,
        country: CountryId,
        beliefs: &[u8; 4],
        random: &mut Random,
    ) -> Option<(&'r Law, Vec<i64>)> {
        let rules = scene.rules;
        let climate = &scene.society.climates[country.index()];
        let offer = climate.average.offer.map(i64::from);
        let mean = offer.iter().sum::<i64>() / offer.len() as i64;
        let need = |law: &Law| -> i64 {
            let behind = |service: Service| (mean - offer[service.index()]) / 5;
            match rules.areas[law.area].id.as_str() {
                "health" => behind(Service::Health) + if climate.epidemic > 0 { 30 } else { 0 },
                "education" => behind(Service::Education),
                "safety" => behind(Service::Safety),
                "infrastructure" => behind(Service::Transport).max(behind(Service::Water)),
                "housing" => behind(Service::Housing),
                "labour" => (450 - climate.mood[0]) / 8,
                _ => 0,
            }
            .clamp(0, 45)
        };
        let recent = |law: &Law| {
            self.bills.iter().any(|bill| bill.law == law.number)
                || self.laws.iter().any(|line| line.law == law.number && scene.day.days() - line.since.days() < 1_100)
        };
        let mut best: Option<(i64, &Law, i64)> = None;
        for law in rules.laws_of(Level::Nation).filter(|law| !recent(law)) {
            let wants = wish(law, beliefs);
            // What is missing asks for more of the law, whatever somebody believes.
            let direction = wants + need(law);
            let score = direction.abs() + i64::from(random.below(45));
            if best.is_none_or(|(top, ..)| score > top) {
                best = Some((score, law, direction));
            }
        }
        let (_, law, direction) = best?;
        let share = direction.signum() * (80 + direction.abs() * 2 + i64::from(random.below(80)));
        let before = self.values(law);
        let values: Vec<i64> = law
            .parameters
            .iter()
            .zip(&before)
            .map(|(parameter, &now)| {
                let moved = (parameter.most - parameter.least) * share / 1000 * if parameter.against { -1 } else { 1 };
                (now + moved).clamp(parameter.least, parameter.most)
            })
            .collect();
        let values = law::check(law, &values).ok()?;
        (values != before).then_some((law, values))
    }

    /// The day came. Who plays and did not decide let it happen; the others choose what they believe will work.
    fn end_crisis(&mut self, scene: &mut Scene<'_>, country: CountryId, mine: bool) {
        let Some(crisis) = self.crisis else { return };
        let Some(kind) = scene.rules.crisis(crisis.kind) else {
            self.crisis = None;
            return;
        };
        if mine {
            self.decide_crisis(scene, country, None);
            return;
        }
        let beliefs = scene.head(country).map_or([50; 4], |head| scene.traits(head).beliefs);
        let poor = scene.economy.nations[country.index()].notch > 13;
        let mut random = scene.random(stream::LAWS, country.0 | 1 << 25);
        let best = (0..kind.options.len()).max_by_key(|&at| {
            let option = &kind.options[at];
            let hard = i64::from(option.power == Power::Decree) * (i64::from(beliefs[1]) - 50) / 2;
            option.chance * (option.mood + 30) / 40 + hard - if poor { option.cost / 200 } else { option.cost / 900 }
                + i64::from(random.below(25))
        });
        self.decide_crisis(scene, country, best);
    }

    /// What was chosen, whether it worked and what it changed. `None` is that nobody decided. Returns the event and whether it worked.
    pub fn decide_crisis(
        &mut self,
        scene: &mut Scene<'_>,
        country: CountryId,
        choice: Option<usize>,
    ) -> Option<(EventId, bool)> {
        let crisis = self.crisis.take()?;
        let kind = scene.rules.crisis(crisis.kind)?;
        let option = choice.and_then(|at| kind.options.get(at));
        let mut random = scene.random(stream::LAWS, country.0 | 1 << 24);
        let worked = option.is_some_and(|option| random.chance(option.chance as u32, 100));
        let (mood, trust, effects) = match option {
            Some(option) if worked => (option.mood, option.trust, &option.effects),
            // It cost the same and changed little.
            Some(option) => (option.mood.min(0) - 12, option.trust.min(0) - 6, &kind.ignore),
            None => (kind.ignore_mood, kind.ignore_trust, &kind.ignore),
        };
        self.said = self.said.map(|said| (said + mood).clamp(-150, 150));
        self.trust = (self.trust + trust).clamp(-150, 150);
        let nation = &mut scene.economy.nations[country.index()];
        let half = if option.is_some() && !worked { 2 } else { 1 };
        for &(lever, amount) in effects {
            let amount = amount / half;
            match lever {
                Lever::Confidence => nation.confidence = (nation.confidence + amount).clamp(600_000, 1_350_000),
                Lever::Prices => nation.pace = (nation.pace + amount).max(-60_000),
                Lever::Wages => nation.wage_share = (nation.wage_share + amount).clamp(200_000, 700_000),
                Lever::Violence => self.calm = (self.calm - amount).clamp(-300_000, 300_000),
                Lever::Severity => {
                    let climate = &mut scene.society.climates[country.index()];
                    if climate.epidemic > 0 {
                        climate.severity = (i64::from(climate.severity) + amount).clamp(30, 1000) as u16;
                    }
                }
                _ => {}
            }
        }
        if let Some(option) = option {
            let amount = part(nation.year(), option.cost);
            let money = &mut nation.areas[Area::Assistance.index()];
            let amount = amount.max(-*money / 2);
            *money += amount;
            self.relief.push(Relief { until: scene.day.plus_days(365), amount });
        }
        let event = scene.write(
            News::of(EventKind::CrisisDecided, country)
                .because(Because::Event(crisis.event))
                .because(Because::Of(Topic::Government))
                .about(Topic::Mood)
                .with(EffectKind::Crisis, i64::from(crisis.kind))
                .with(EffectKind::Choice, choice.map_or(-1, |at| at as i64))
                .with(EffectKind::Worked, i64::from(worked)),
        );
        Some((event, worked))
    }

    /// Some works were already going on when the game began.
    fn begin_works(&mut self, scene: &mut Scene<'_>, country: CountryId, began: EventId) {
        let year = scene.economy.nations[country.index()].year();
        for at in 0..room_for_works(year) {
            let mut random = scene.random(stream::WORKS, country.0 << 4 | at as u32 | 1 << 30);
            if let Some(mut work) = self.plan_work(scene, country, &mut random, began) {
                // In the middle of the way.
                work.stage = 6;
                work.left = 0;
                work.done = i64::from(random.below(850_000));
                work.paid = part(work.cost, work.done);
                work.since = scene.day.plus_days(-(random.below(1_400) as i32) - 300);
                self.works.push(work);
            }
        }
    }

    fn plan_works(&mut self, scene: &mut Scene<'_>, country: CountryId) {
        let mut random = scene.random(stream::WORKS, country.0);
        let year = scene.economy.nations[country.index()].year();
        if self.works.len() >= room_for_works(year) || !random.chance(1, 6) {
            return;
        }
        let cause = scene.memory.of(Some(country), Topic::Budget);
        if let Some(mut work) = self.plan_work(scene, country, &mut random, cause) {
            self.start_work(scene, country, &mut work);
        }
    }

    pub fn start_work(&mut self, scene: &mut Scene<'_>, country: CountryId, work: &mut Work) -> EventId {
        let mut news = News::of(EventKind::WorkBegan, country)
            .because(Because::Event(work.event))
            .because(Because::Of(Topic::Budget))
            .about(Topic::Works)
            .with(EffectKind::Work, i64::from(work.kind))
            .with(EffectKind::Cents, work.cost);
        news.place = Place::Municipality(MunicipalityId(work.town));
        work.event = scene.write(news);
        self.works.push(work.clone());
        work.event
    }

    /// What is missing the most, in a town where many people would use it.
    fn plan_work(
        &mut self,
        scene: &Scene<'_>,
        country: CountryId,
        random: &mut Random,
        cause: EventId,
    ) -> Option<Work> {
        let offer = scene.society.climates[country.index()].average.offer;
        let weights: Vec<u64> = scene
            .rules
            .works
            .iter()
            .map(|kind| {
                let missing = u64::from(1050 - offer[kind.service().index()].min(1000));
                missing * missing / if kind.level() == Level::Town { 260 } else { 100 } + 1
            })
            .collect();
        let kind = &scene.rules.works[pick(&weights, random)?];
        let range = scene.geography.municipalities_of(country);
        let start = range.start;
        let people: Vec<u64> = range
            .map(|town| {
                let count = scene.population.of(MunicipalityId::from_index(town));
                let missing = 1100 - u64::from(scene.society.towns[town].offer[kind.service().index()]);
                count.isqrt() * missing
            })
            .collect();
        let town = (start + pick(&people, random)?) as u32;
        let level = if kind.level() == Level::Town { 2 } else { 0 };
        self.new_work(scene, country, kind.number, town, level, cause, random)
    }

    /// A work as it would begin today: what it costs, who would use it and who would build it.
    #[expect(clippy::too_many_arguments, reason = "a work is planned with all of it")]
    pub fn new_work(
        &mut self,
        scene: &Scene<'_>,
        country: CountryId,
        kind: u8,
        town: u32,
        level: u8,
        cause: EventId,
        random: &mut Random,
    ) -> Option<Work> {
        let kind = scene.rules.work(kind)?;
        let region = scene.geography.municipalities.regions[town as usize];
        let served = if kind.level() == Level::Town {
            scene.population.of(MunicipalityId(town))
        } else {
            scene.population.of_towns(scene.geography.municipalities_of_region(region))
        } as i64;
        // Building costs more where people earn more.
        let each = scene.economy.nations[country.index()].year() / scene.people_of(country).max(1) / 100;
        let price = 350 + (each.clamp(300, 60_000) - 300) * 1_300 / 59_700;
        let cost = ((kind.cost * served).min(kind.least * 100 * 30).max(kind.least * 100)) / 1000 * price;
        let builders: Vec<u32> = scene
            .companies
            .list
            .iter()
            .enumerate()
            .filter(|(_, company)| {
                company.country == country
                    && company.ended.is_none()
                    && usize::from(company.sector) == Sector::Building.index()
            })
            .map(|(at, _)| at as u32)
            .collect();
        let number = self.next;
        self.next += 1;
        Some(Work {
            number,
            kind: kind.number,
            town,
            level,
            stage: 0,
            left: scene.rules.stages[0].months.max(1),
            done: 0,
            cost,
            extra: 0,
            paid: 0,
            late: 0,
            trouble: 0,
            since: scene.day,
            served,
            company: random.pick(&builders).copied(),
            event: cause,
        })
    }

    /// A month of every work. Returns whether one opened or got too old, so towns have to be looked at again.
    fn build(&mut self, scene: &mut Scene<'_>, country: CountryId, mine: bool) -> bool {
        let nation = &scene.economy.nations[country.index()];
        let budget = part(nation.areas[Area::Infrastructure.index()], FOR_WORKS) / 12;
        let slow = law::effects(scene.rules, &self.laws)[Lever::Works as usize];
        let wanted: i64 = self
            .works
            .iter()
            .filter(|work| work.stage == 6 && work.trouble < 2)
            .map(|work| work.cost / i64::from(scene.rules.work(work.kind).map_or(24, |kind| kind.months)))
            .sum::<i64>()
            .max(1);
        let pace = scale(ONE, budget, wanted).clamp(ONE / 6, ONE);
        let mut changed = false;
        let mut done = Vec::new();
        for at in 0..self.works.len() {
            let work = &mut self.works[at];
            let Some(kind) = scene.rules.work(work.kind) else { continue };
            let mut random = Random::new(scene.seed, stream::WORKS, country.0 << 12 | work.number & 0xfff, scene.day);
            if work.stage != 6 {
                work.left = work.left.saturating_sub(1);
                if work.left == 0 {
                    work.stage += 1;
                    let stage = &scene.rules.stages[usize::from(work.stage)];
                    let licence = scale(i64::from(kind.months) / 4 + 2, ONE + slow, ONE).max(1) as u16;
                    work.left = if stage.id == "licence" { licence } else { stage.months.max(1) };
                    if usize::from(work.stage) == scene.rules.stages.len() - 1 {
                        done.push(at);
                    }
                }
                continue;
            }
            if work.trouble >= 2 {
                work.late += 1;
                // Most disputes end by themselves, slowly.
                if random.chance(1, if mine { 14 } else { 7 }) {
                    work.trouble = 0;
                }
                continue;
            }
            let luck = 850 + i64::from(random.below(301));
            let step = part(ONE / i64::from(kind.months), pace) * luck / 1000;
            work.done = (work.done + step).min(ONE);
            work.trouble = u8::from(pace < 600_000);
            work.late += u16::from(pace < 600_000);
            work.paid = part(work.cost + work.extra, work.done);
            if random.chance(1, 28) {
                work.extra += work.cost * i64::from(2 + random.below(6)) / 100;
            }
            if work.done == ONE {
                work.stage = 7;
                work.left = scene.rules.stages[7].months.max(1);
            } else if random.chance(1, 45) {
                work.trouble = 2 + random.below(3) as u8;
                let mut news = News::of(EventKind::WorkStopped, country)
                    .because(Because::Event(work.event))
                    .because(Because::Of(if work.trouble == 2 { Topic::Jobs } else { Topic::Budget }))
                    .about(Topic::Works)
                    .with(EffectKind::Work, i64::from(work.kind))
                    .with(EffectKind::Topic, i64::from(work.trouble))
                    .with(EffectKind::Share, work.done);
                news.place = Place::Municipality(MunicipalityId(work.town));
                scene.write(news);
            }
        }
        for at in done.into_iter().rev() {
            let work = self.works.remove(at);
            let mut news = News::of(EventKind::WorkOpened, country)
                .because(Because::Event(work.event))
                .because(Because::Of(Topic::Works))
                .about(Topic::Works)
                .with(EffectKind::Work, i64::from(work.kind))
                .with(EffectKind::Cents, work.cost + work.extra)
                .with(EffectKind::People, work.served);
            news.place = Place::Municipality(MunicipalityId(work.town));
            scene.write(news);
            self.opened.push(Opened { kind: work.kind, town: work.town, since: scene.day, condition: 100 });
            let glad = (work.served * 40 / scene.people_of(country).max(1)).clamp(0, 12);
            self.said = self.said.map(|said| (said + glad).clamp(-150, 150));
            changed = true;
        }
        // Once a year, what is not taken care of gets worse.
        if scene.day.parts().1 == 1 {
            let cared = scene.economy.nations[country.index()].areas[Area::Infrastructure.index()] * 100
                / scene.economy.nations[country.index()].year().max(1);
            let worn = if cared >= 2 { 1 } else { 3 };
            for work in &mut self.opened {
                work.condition = work.condition.saturating_sub(worn);
            }
            self.opened.retain(|work| work.condition > 8);
            changed = true;
        }
        changed
    }
}

/// How many large works a country can have at the same time.
fn room_for_works(year: i64) -> usize {
    let billions = (year / 100_000_000_000).max(0) as u64;
    (1 + billions.isqrt() / 8).clamp(1, 9) as usize
}

/// What some points cost for a party of some seats, in cents: a small part of the budget for amendments.
pub fn price_of_votes(year: i64, seats: u16, members: u16, points: i16) -> i64 {
    scale(year / 5_000, i64::from(seats) * i64::from(points), i64::from(members.max(1)) * 20)
}

fn passed(country: CountryId, bill: &Bill, topic: Topic) -> News {
    let mut news = News::of(EventKind::LawPassed, country)
        .because(Because::Event(bill.event))
        .because(Because::Of(Topic::Government))
        .about(Topic::Laws)
        .about(topic)
        .person(bill.author)
        .with(EffectKind::Law, i64::from(bill.law))
        .with(EffectKind::Tier, i64::from(bill.kind))
        .with(EffectKind::Yes, i64::from(bill.tallies[0].yes))
        .with(EffectKind::No, i64::from(bill.tallies[0].no));
    if let Some(party) = bill.party {
        news = news.with(EffectKind::Party, i64::from(party));
    }
    news
}

/// A bill that waits for a signature.
pub fn waits(bill: &Bill) -> bool {
    bill.stage == SANCTION
}
