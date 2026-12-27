//! The permanent record of what happened, and the only way systems talk to each other (SIM-08, SIM-14).
//!
//! Every event says when, where, who, why and what it changed. The causes are other events, so any of them can answer “why did this happen?”.

use crate::codec;
use crate::codec::{Decode, DecodeError, Encode, Reader, Writer};
use crate::date::Date;
use crate::ids::{CountryId, LocalityId, MunicipalityId, PersonId, RegionId};

/// The position of an event in the record. A cause always has a smaller one than its effect.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct EventId(pub u64);

macro_rules! kinds {
    ($($(#[$doc:meta])* $name:ident = $code:literal),* $(,)?) => {
        /// What kind of thing happened. The numbers are saved, so they never change meaning.
        #[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
        #[repr(u16)]
        pub enum EventKind { $($(#[$doc])* $name = $code),* }

        impl EventKind {
            pub const ALL: &'static [Self] = &[$(Self::$name),*];

            fn from_code(code: u16) -> Option<Self> {
                match code { $($code => Some(Self::$name),)* _ => None }
            }
        }
    };
}

kinds! {
    /// The first day. Everything that has no other cause comes from here.
    WorldBegan = 1,
    /// A country, its regions or its municipalities voted.
    ElectionHeld = 2,
    /// Somebody took an office.
    TookOffice = 3,
    /// A person with a name died.
    PersonDied = 4,
    /// A fiscal year began.
    FiscalYearBegan = 5,
    /// The members elected to a parliament began their work.
    LegislatureBegan = 6,
    /// Production fell for half a year.
    RecessionBegan = 7,
    /// Production grew again for half a year.
    RecessionEnded = 8,
    /// Many more people are without work than a year ago.
    UnemploymentSurged = 9,
    /// Prices rise much faster than the central bank wants.
    InflationSurged = 10,
    /// Prices rise as the central bank wants again.
    InflationTamed = 11,
    /// A central bank changed its interest rate.
    RateDecided = 12,
    /// A currency lost a large part of its value in little time.
    CurrencyFell = 13,
    /// A currency lost three zeros.
    CurrencyReformed = 14,
    /// A government decided the budget of a year.
    BudgetApproved = 15,
    /// The parliament refused the changes a government wanted.
    BudgetBlocked = 16,
    /// The bonds of a country are seen as safer or riskier.
    RatingChanged = 17,
    /// A country did not pay a part of its debt.
    DebtDefaulted = 18,
    /// A government saved the banks of its country.
    BanksRescued = 19,
    /// A central bank got somebody new to lead it.
    BankerNamed = 20,
    /// A new company grew large enough to have a name.
    CompanyFounded = 21,
    /// A company with a name closed.
    CompanyFailed = 22,
    /// A company bought another one.
    CompanyMerged = 23,
    /// People went to the streets against their government.
    ProtestsBegan = 24,
    /// The streets are calm again.
    ProtestsEnded = 25,
    /// Workers of a whole country stopped.
    StrikeBegan = 26,
    /// Who governed a country had to leave before the end.
    GovernmentFell = 27,
    /// It rained too little for the crops of a country.
    DroughtBegan = 28,
    /// Fuel became scarce and expensive in the whole world.
    EnergyCrisis = 29,
    /// Food became scarce and expensive in the whole world.
    FoodCrisis = 30,
    /// Large reserves were found under a country.
    MineralsFound = 31,
    /// A disease spreads in a country.
    EpidemicBegan = 32,
    /// A disease was contained.
    EpidemicEnded = 33,
    /// Violence rose much above what it was.
    CrimeSurged = 34,
    /// Violence fell much below what it was.
    CrimeFell = 35,
    /// Many large countries are in recession at the same time.
    WorldCrisis = 36,
    /// A law was brought to a parliament.
    LawProposed = 37,
    /// A law was approved and holds.
    LawPassed = 38,
    /// A parliament said no to a law.
    LawRejected = 39,
    /// Who governs refused a law the parliament had approved.
    LawVetoed = 40,
    /// A law that was not voted in time stopped holding, or a court struck it down.
    LawFell = 41,
    /// Somebody was put in charge of a ministry.
    MinisterNamed = 42,
    /// Somebody left a ministry.
    MinisterLeft = 43,
    /// A ministry was created, joined to another or closed.
    MinistryChanged = 44,
    /// A party began to answer for a government.
    PartyJoined = 45,
    /// A party left a government.
    PartyLeft = 46,
    /// A public work began.
    WorkBegan = 47,
    /// A public work stopped before the end.
    WorkStopped = 48,
    /// A public work opened.
    WorkOpened = 49,
    /// A government had to decide something against the clock.
    CrisisDecided = 50,
    /// Regions and towns changed their own rules for a year.
    LocalLaws = 51,
    /// Two levels of government made a deal.
    LevelsAgreed = 52,
    /// Two levels of government clashed.
    LevelsClashed = 53,
    /// Somebody who plays took a decision of their own.
    PlayerDecided = 54,
    /// Candidates of an office are known.
    CampaignBegan = 55,
    /// An office has a winner.
    RaceDecided = 56,
    /// Nobody had enough votes, and two go on.
    RunoffCalled = 57,
    /// A new party has its papers.
    PartyFounded = 58,
    /// Somebody changed party.
    PartySwitched = 59,
    /// A party has somebody new in charge.
    PartyLed = 60,
    /// Candidates answered in front of everybody.
    DebateHeld = 61,
    /// Somebody said they will run.
    CandidacyDeclared = 62,
    /// The money of a campaign was not right.
    CampaignFined = 63,
    /// People began to organize for a cause.
    MovementBegan = 64,
    /// A movement filled the streets.
    MovementMarched = 65,
    /// A movement lost its people, or got what it wanted.
    MovementFaded = 66,
    /// Who plays is out of an office.
    OfficeLost = 67,
    /// Somebody answered the press.
    PressHeard = 68,
    /// Two countries signed a treaty.
    TreatySigned = 69,
    /// A treaty ended before its time.
    TreatyBroken = 70,
    /// A country buys and sells less with another one, to press it.
    SanctionsImposed = 71,
    /// Sanctions ended.
    SanctionsLifted = 72,
    /// A country sent diplomats home.
    DiplomatsExpelled = 73,
    /// Two countries do not speak any more.
    RelationsBroken = 74,
    /// Two countries speak again.
    RelationsRestored = 75,
    /// An old disagreement became public.
    DisputeBegan = 76,
    /// A disagreement was solved, or forgotten.
    DisputeSettled = 77,
    /// A dispute became a conflict.
    ConflictBegan = 78,
    /// Who fights agreed to stop for a time.
    ConflictTruce = 79,
    /// A conflict ended.
    ConflictEnded = 80,
    /// Somebody took power by force.
    CoupHappened = 81,
    /// A country is governed in another way.
    RegimeChanged = 82,
    /// A region has another government over it.
    BorderChanged = 83,
    /// A region says it is a country.
    StateDeclared = 84,
    /// More countries accept a new one.
    StateRecognized = 85,
    /// An organization decided something.
    ResolutionPassed = 86,
    /// An organization refused something.
    ResolutionRejected = 87,
    /// A country entered an organization.
    BlocJoined = 88,
    /// A country left an organization.
    BlocLeft = 89,
    /// Troops of several countries went to keep the peace.
    MissionBegan = 90,
    /// A peace mission ended.
    MissionEnded = 91,
    /// A country does not have enough power for everybody.
    EnergyShort = 92,
    /// A country helped another one.
    AidSent = 93,
    /// Who governs visited another country.
    VisitMade = 94,
    /// A country called its reserve.
    ForcesMobilized = 95,
    /// A new source of energy began to work.
    PlantOpened = 96,
    /// A minister said in public what they think of a decision.
    MinisterDisagreed = 97,
    /// Something said behind closed doors reached the press.
    SecretLeaked = 98,
    /// Somebody of the record had a child.
    ChildBorn = 99,
    /// Two people got married.
    Married = 100,
    /// The child of somebody known began to lead.
    HeirRose = 101,
    /// The player got a job.
    Hired = 102,
    /// The player left a job, or lost it.
    JobLost = 103,
    /// The player has a better place in the same job.
    Promoted = 104,
    /// The player took a public exam.
    ExamTaken = 105,
    /// The player learned something.
    CourseEnded = 106,
    /// A life ended, and history says what it was.
    LegacyWritten = 107,
    /// The player goes on as somebody else.
    WentOn = 108,
    /// The player of a free world changed it with their hands.
    WorldEdited = 109,
    /// Somebody looked at the life of another one.
    Investigated = 110,
    /// The player opened a company.
    BusinessOpened = 111,
    /// The player asked for a better pay.
    RaiseAsked = 112,
    /// The press told something that somebody wanted to hide.
    ScandalBroke = 113,
    /// Somebody with the duty to look began to look.
    CaseOpened = 114,
    /// A case has something new to show.
    EvidenceFound = 115,
    /// Somebody is accused in a court.
    Charged = 116,
    /// A court decided about somebody.
    CaseDecided = 117,
    /// A parliament looks into a government.
    InquiryOpened = 118,
    /// Members of a parliament asked for the end of a government.
    ImpeachmentAsked = 119,
    /// A parliament voted whether a government goes on.
    ImpeachmentVoted = 120,
    /// The highest court decided whether a rule holds.
    CourtDecided = 121,
    /// Somebody did not accept the count of a vote.
    VoteContested = 122,
    /// Somebody who was spying for another country was found.
    SpyCaught = 123,
    /// Systems of a country were attacked.
    CyberAttack = 124,
    /// Something a service did abroad ended.
    OperationEnded = 125,
    /// Something that is not true goes round.
    RumourSpread = 126,
    /// A rumour was answered.
    RumourAnswered = 127,
    /// A group asked for something and got an answer.
    GroupAnswered = 128,
    /// A judge of the highest court was named.
    JudgeNamed = 129,
    /// Somebody new leads a body linked to a ministry.
    AgencyNamed = 130,
    /// The player said something in a social network.
    PlayerPosted = 131,
    /// Somebody tried to stop a case, and it was found.
    CoverUpFound = 132,
    /// Other countries stopped lending because of a scandal.
    WorldPunished = 133,
    /// A country knows how to make something new.
    TechMastered = 134,
    /// Machines do what people did.
    JobsReplaced = 135,
    /// Water covered a part of a country.
    FloodHit = 136,
    /// A forest burns.
    FireSpread = 137,
    /// A hill fell over houses.
    LandslideHit = 138,
    /// Days of heat that make people ill.
    HeatWave = 139,
    /// Wind and rain that destroy.
    StormHit = 140,
    /// The ground shook.
    EarthquakeHit = 141,
    /// A disease arrived in more regions.
    OutbreakSpread = 142,
    /// A government did something about a disease.
    OutbreakAnswered = 143,
    /// The world is half a degree warmer than the last time this was said.
    WorldWarmed = 144,
    /// The player bought or sold something in a market.
    AssetTraded = 145,
    /// A market fell a lot in little time.
    MarketCrashed = 146,
    /// The company of the player opened a branch, took money or closed.
    FirmChanged = 147,
    /// A diplomat finished something.
    MissionDone = 148,
    /// Something an adviser said was right or wrong.
    AdviceJudged = 149,
    /// A country won the world cup.
    CupWon = 150,
    /// Who governs received the team of the country.
    TeamReceived = 151,
    /// Who governs received the leaders of a faith.
    FaithMet = 152,
    /// Rents grew much more than wages in a year.
    RentsSoared = 153,
    /// The player lived a scene of their days and answered something.
    SceneLived = 154,
    /// Something of every day is not on the shelves of a country, and later it is again.
    ShortageBegan = 155,
    ShortageEnded = 156,
    /// Who governs did something about prices, the machine of the State or what lives outside of it.
    SupplyDecided = 157,
    /// Somebody tried to change the rules of a country, and it worked or it did not.
    CharterDecided = 158,
    /// A region is held by who wants to leave the country.
    RegionRose = 159,
    /// Who has an office moved somebody who holds up a government, or used what the rules give them.
    RegimeOrder = 160,
    /// Who governs decided something about a war.
    WarOrder = 161,
    /// A screen said that missiles were coming.
    ScreenLit = 162,
    /// Nuclear fire fell on two countries.
    FireFell = 163,
    /// A weak sign of something rare was seen.
    SignSeen = 164,
    /// Something rare happened, and there had been a sign.
    SwanCame = 165,
    /// Another country became the one that weighs more.
    OrderShifted = 166,
    /// Half of the world uses something that changes politics.
    ToolSpread = 167,
    /// A project of decades is finished.
    ProjectDone = 168,
    /// A port stopped, and a factory far away too.
    ChainBroke = 169,
    /// Something that only this country has is almost gone.
    OwnTrouble = 170,
    /// A secret operation is not a secret any more.
    SecretFound = 171,
    /// A table of many countries ended with a text.
    SummitSigned = 172,
    /// A table of many countries ended with a photograph.
    SummitFailed = 173,
    /// Who governs decided something that is not for this year.
    PlanetOrder = 174,
    /// A country stopped fighting beside another one.
    AllyLeft = 175,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Place {
    World,
    Country(CountryId),
    Region(RegionId),
    Municipality(MunicipalityId),
    Locality(LocalityId),
}

/// Something that changed because of an event: what, and by how much.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Effect {
    pub what: EffectKind,
    pub amount: i64,
}

macro_rules! effects {
    ($($(#[$doc:meta])* $name:ident = $code:literal),* $(,)?) => {
        /// What changed. The numbers are saved, so they never change meaning.
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
        #[repr(u8)]
        pub enum EffectKind { $($(#[$doc])* $name = $code),* }

        impl Decode for EffectKind {
            fn decode(from: &mut Reader<'_>) -> Result<Self, DecodeError> {
                match u8::decode(from)? { $($code => Ok(Self::$name),)* _ => Err(DecodeError::Invalid("effect")) }
            }
        }
    };
}

effects! {
    /// An office got a new holder; the amount is the number of the person.
    Holder = 1,
    /// An office became empty; the amount is the number of the person who left it.
    Vacancy = 2,
    /// Offices disputed in an election.
    Offices = 3,
    /// Which offices: 0 the head of the country, 1 the parliament, 2 the regions, 3 the municipalities.
    Tier = 4,
    /// How old the person was.
    Age = 5,
    /// A rate after the event, in millionths.
    Rate = 6,
    /// How much something changed, in millionths.
    Change = 7,
    /// Money, in cents of a dollar of the first day of the data.
    Cents = 8,
    /// How many people.
    People = 9,
    /// A share of a whole, in millionths.
    Share = 10,
    /// The number of a company.
    Company = 11,
    /// What the company does.
    Sector = 12,
    /// Steps of a rating, from the safest.
    Notch = 13,
    /// What changed the most, when several things did.
    Topic = 14,
    /// How much more or less a country pays in taxes, in millionths of its production.
    Taxes = 15,
    /// The number of a law.
    Law = 16,
    /// The number of a party in the rules.
    Party = 17,
    /// Votes in favour and against.
    Yes = 18,
    No = 19,
    /// The number of a ministry.
    Body = 20,
    /// The number of a kind of public work.
    Work = 21,
    /// The position of what was chosen among the options of a crisis.
    Choice = 22,
    /// The number of a kind of crisis.
    Crisis = 23,
    /// Whether it worked: one or zero.
    Worked = 24,
    /// The number of a cause.
    Cause = 25,
    /// The share of who came second, in millionths.
    Second = 26,
    /// A position in a list of offices: 0 the head, 2 a region, 3 a town, and from 4 on the seats.
    Seat = 27,
    /// The number of a kind of treaty.
    Treaty = 28,
    /// The number of a kind of conflict.
    Conflict = 29,
    /// Another country.
    Country = 30,
    /// The number of an organization.
    Organization = 31,
    /// The number of a kind of resolution.
    Motion = 32,
    /// The number of a kind of dispute.
    Dispute = 33,
    /// How many died.
    Dead = 34,
    /// How many had to leave.
    Refugees = 35,
    /// The position of a source of energy.
    Source = 36,
    /// A region.
    Region = 37,
    /// The number of a profession.
    Profession = 38,
    /// How high in a profession.
    Level = 39,
    /// Another person.
    About = 40,
    /// From 0 to 100.
    Score = 41,
    /// The number of a tool of a free world.
    Tool = 42,
    /// The number of a form of corruption.
    Practice = 43,
    /// The number of a kind of evidence.
    Evidence = 44,
    /// The number of who looks for illegal acts.
    Watcher = 45,
    /// How long, in years.
    Years = 46,
    /// The number of a name of an outlet.
    Outlet = 47,
    /// The number of a kind of rumour.
    Rumour = 48,
    /// The number of what a service looks for abroad.
    Goal = 49,
    /// The number of a kind of group.
    Group = 50,
    /// The number of a body linked to a ministry.
    Agency = 51,
    /// The number of a technology.
    Technology = 52,
    /// The number of a danger of nature.
    Danger = 53,
    /// The number of a disease.
    Illness = 54,
    /// The kind of something that is bought and sold.
    Asset = 55,
    /// The number of a faith.
    Faith = 56,
}

/// What an event is about. Each country remembers the last one of each topic, so whatever comes next can say what it came from.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum Topic {
    Production,
    Jobs,
    Prices,
    Interest,
    Currency,
    Budget,
    Debt,
    Banks,
    Trade,
    Companies,
    Mood,
    Government,
    Crime,
    Health,
    Nature,
    Laws,
    Works,
    Votes,
    Diplomacy,
    War,
    Energy,
    Justice,
    Press,
    /// Protests and strikes, which the mood of a country forgets sooner than its elections and its parliament.
    Streets,
}

impl Topic {
    pub const COUNT: usize = 24;
}

/// The last event of each topic in each country, and in the world as a whole in the last line.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Memory {
    last: Vec<[EventId; Topic::COUNT]>,
}

impl Memory {
    pub fn new(countries: usize, began: EventId) -> Self {
        Self { last: vec![[began; Topic::COUNT]; countries + 1] }
    }

    fn line(&self, place: Option<CountryId>) -> usize {
        place.map_or(self.last.len() - 1, CountryId::index)
    }

    /// The last event about a topic in a country. Without one, the beginning of the world.
    pub fn of(&self, country: Option<CountryId>, topic: Topic) -> EventId {
        self.last[self.line(country)][topic as usize]
    }

    pub fn note(&mut self, country: Option<CountryId>, topic: Topic, event: EventId) {
        let line = self.line(country);
        self.last[line][topic as usize] = event;
    }

    pub fn fits(&self, countries: usize, next: EventId) -> bool {
        self.last.len() == countries + 1 && self.last.iter().flatten().all(|&event| event < next)
    }
}

/// What a system wants to write down, before its number and its causes are known.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct News {
    pub kind: EventKind,
    /// `None` is the whole world.
    pub country: Option<CountryId>,
    pub place: Place,
    pub people: Vec<PersonId>,
    pub because: Vec<Because>,
    /// What it changes from now on.
    pub about: Vec<Topic>,
    pub effects: Vec<Effect>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Because {
    /// The last event of a topic in the same country.
    Of(Topic),
    /// The same in the world.
    World(Topic),
    /// In another country.
    Abroad(CountryId, Topic),
    Event(EventId),
}

impl News {
    pub fn of(kind: EventKind, country: CountryId) -> Self {
        Self {
            kind,
            country: Some(country),
            place: Place::Country(country),
            people: vec![],
            because: vec![],
            about: vec![],
            effects: vec![],
        }
    }

    pub fn world(kind: EventKind) -> Self {
        Self { country: None, place: Place::World, ..Self::of(kind, CountryId(0)) }
    }

    pub fn because(mut self, why: Because) -> Self {
        self.because.push(why);
        self
    }

    pub fn about(mut self, topic: Topic) -> Self {
        self.about.push(topic);
        self
    }

    pub fn with(mut self, what: EffectKind, amount: i64) -> Self {
        self.effects.push(Effect { what, amount });
        self
    }

    pub fn person(mut self, person: PersonId) -> Self {
        self.people.push(person);
        self
    }

    /// Writes it in the record, with what the country remembers as its causes, and remembers it.
    pub fn write(self, log: &mut EventLog, memory: &mut Memory, day: Date) -> EventId {
        let mut causes: Vec<EventId> = Vec::with_capacity(self.because.len());
        for why in &self.because {
            let cause = match *why {
                Because::Of(topic) => memory.of(self.country, topic),
                Because::World(topic) => memory.of(None, topic),
                Because::Abroad(country, topic) => memory.of(Some(country), topic),
                Because::Event(event) => event,
            };
            if !causes.contains(&cause) {
                causes.push(cause);
            }
        }
        // What came from something that happened matters more than the beginning of everything.
        if causes.len() > 1 {
            causes.retain(|&cause| cause != EventId(0));
        }
        let Self { kind, place, people, effects, .. } = self;
        let event = log.record(Event { day, kind, place, people, causes, effects });
        for topic in self.about {
            memory.note(self.country, topic, event);
        }
        event
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Event {
    pub day: Date,
    pub kind: EventKind,
    pub place: Place,
    pub people: Vec<PersonId>,
    pub causes: Vec<EventId>,
    pub effects: Vec<Effect>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct EventLog {
    events: Vec<Event>,
    /// How many events are already on disk and were dropped from memory.
    first: u64,
}

impl EventLog {
    pub fn new() -> Self {
        Self::default()
    }

    /// A record that goes on from another one, whose events are kept somewhere else.
    pub fn starting_at(next: EventId) -> Self {
        Self { events: Vec::new(), first: next.0 }
    }

    /// The number the next event will have.
    pub fn next(&self) -> EventId {
        EventId(self.first + self.events.len() as u64)
    }

    /// Writes an event and says its number, to be the cause of the next ones.
    ///
    /// # Panics
    ///
    /// When it has no cause or its cause comes later: the system that made it is wrong, and going on would leave a record nobody can trust.
    pub fn record(&mut self, event: Event) -> EventId {
        let id = self.next();
        assert!(
            !event.causes.is_empty() || event.kind == EventKind::WorldBegan,
            "{:?} on {} has no cause",
            event.kind,
            event.day
        );
        assert!(
            event.causes.iter().all(|&cause| cause < id),
            "{:?} on {} was caused by something later",
            event.kind,
            event.day
        );
        self.events.push(event);
        id
    }

    /// Events from one on. Those already dropped from memory are not here.
    pub fn since(&self, id: EventId) -> &[Event] {
        let from = usize::try_from(id.0.saturating_sub(self.first)).unwrap_or(usize::MAX);
        self.events.get(from..).unwrap_or_default()
    }

    /// The events in memory, with their numbers.
    pub fn iter(&self) -> impl Iterator<Item = (EventId, &Event)> {
        self.events.iter().enumerate().map(|(position, event)| (EventId(self.first + position as u64), event))
    }

    pub fn in_memory(&self) -> usize {
        self.events.len()
    }

    /// Forgets the events that are safe on disk.
    pub fn drop_saved(&mut self) {
        self.first += self.events.len() as u64;
        self.events.clear();
    }
}

impl Encode for EventId {
    fn encode(&self, out: &mut Writer) {
        self.0.encode(out);
    }
}

impl Decode for EventId {
    const LEAST: usize = 8;

    fn decode(from: &mut Reader<'_>) -> Result<Self, DecodeError> {
        u64::decode(from).map(Self)
    }
}

impl Encode for EventKind {
    fn encode(&self, out: &mut Writer) {
        (*self as u16).encode(out);
    }
}

impl Decode for EventKind {
    fn decode(from: &mut Reader<'_>) -> Result<Self, DecodeError> {
        Self::from_code(u16::decode(from)?).ok_or(DecodeError::Invalid("kind of event"))
    }
}

impl Encode for Place {
    fn encode(&self, out: &mut Writer) {
        let (level, id) = match *self {
            Self::World => (0u8, 0),
            Self::Country(id) => (1, id.0),
            Self::Region(id) => (2, id.0),
            Self::Municipality(id) => (3, id.0),
            Self::Locality(id) => (4, id.0),
        };
        level.encode(out);
        id.encode(out);
    }
}

impl Decode for Place {
    fn decode(from: &mut Reader<'_>) -> Result<Self, DecodeError> {
        let (level, id) = (u8::decode(from)?, u32::decode(from)?);
        match level {
            0 if id == 0 => Ok(Self::World),
            1 => Ok(Self::Country(CountryId(id))),
            2 => Ok(Self::Region(RegionId(id))),
            3 => Ok(Self::Municipality(MunicipalityId(id))),
            4 => Ok(Self::Locality(LocalityId(id))),
            _ => Err(DecodeError::Invalid("place")),
        }
    }
}

impl Encode for EffectKind {
    fn encode(&self, out: &mut Writer) {
        (*self as u8).encode(out);
    }
}

codec!(Memory { last });
codec!(Effect { what, amount });
codec!(Event { day, kind, place, people, causes, effects });

#[cfg(test)]
mod tests {
    use super::*;
    use crate::codec::{decode, encode};

    fn event(kind: EventKind, causes: &[EventId]) -> Event {
        Event {
            day: "2026-01-01".parse().unwrap(),
            kind,
            place: Place::World,
            people: vec![],
            causes: causes.to_vec(),
            effects: vec![],
        }
    }

    #[test]
    fn a_chain_of_causes_can_be_followed_to_the_beginning() {
        let mut log = EventLog::new();
        let began = log.record(event(EventKind::WorldBegan, &[]));
        let vote = log.record(event(EventKind::ElectionHeld, &[began]));
        log.record(event(EventKind::TookOffice, &[vote]));
        let causes: Vec<&[EventId]> = log.iter().map(|(_, event)| event.causes.as_slice()).collect();
        assert_eq!(causes, [&[][..], &[EventId(0)], &[EventId(1)]]);
    }

    #[test]
    #[should_panic(expected = "no cause")]
    fn an_event_without_a_cause_is_refused() {
        EventLog::new().record(event(EventKind::PersonDied, &[]));
    }

    #[test]
    #[should_panic(expected = "something later")]
    fn an_event_cannot_cause_itself() {
        EventLog::new().record(event(EventKind::PersonDied, &[EventId(0)]));
    }

    #[test]
    fn the_numbers_go_on_after_the_saved_ones_are_dropped() {
        let mut log = EventLog::starting_at(EventId(100));
        log.record(event(EventKind::ElectionHeld, &[EventId(3)]));
        log.record(event(EventKind::TookOffice, &[EventId(100)]));
        assert_eq!(log.since(EventId(101)).len(), 1);
        log.drop_saved();
        assert_eq!((log.next(), log.in_memory(), log.since(EventId(100)).len()), (EventId(102), 0, 0));
    }

    #[test]
    fn every_kind_survives_the_disk() {
        for &kind in EventKind::ALL {
            let mut event = event(kind, &[EventId(4)]);
            event.place = Place::Municipality(MunicipalityId(9));
            event.people = vec![PersonId(1)];
            event.effects = vec![Effect { what: EffectKind::Holder, amount: 1 }];
            assert_eq!(decode::<Event>(&encode(&event)), Ok(event));
        }
        assert!(decode::<EventKind>(&[0xff, 0xff]).is_err());
    }
}
