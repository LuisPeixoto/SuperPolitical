//! The places of the world in columns, sorted so that everything inside a place is a continuous range.

use std::ops::Range;

use sp_core::codec;
use sp_core::codec::{Decode, DecodeError, Encode, Reader, Writer};
use sp_core::{CountryId, LocalityId, Moment, MunicipalityId, OfficeRule, Rate, RegionId};

use crate::fact::{Confidence, Fact, Facts, Field, Measure, Method};

/// How a country stands in the world.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Standing {
    Sovereign,
    /// It has a government of its own and belongs to another country.
    Dependent,
    /// Part of the world recognizes it and part does not.
    Disputed,
}

/// Rates of the population at the start, for one day. They stay until the society of phase 4 makes them move.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Vital {
    /// Births a day for each person between 15 and 44.
    pub births: Rate,
    /// Deaths a day in each age group.
    pub deaths: Vec<Rate>,
    /// Share of each age group in the population.
    pub ages: Vec<u32>,
    /// Out of 1000 adults, how many finished high school.
    pub schooled: u32,
    /// Out of 1000 people between 15 and 64, how many have work.
    pub working: u32,
}

/// Where a rule of the calendar came from. *Official* was confirmed in the page of `source`: a law, an electoral
/// authority or, for announced days, the news. *Estimated* was not confirmed, and *generated* is the default rule.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RuleOrigin {
    pub confidence: Confidence,
    pub source: String,
    pub note: String,
}

/// Who governs, for how long, and when the fiscal year starts.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Offices {
    pub head: OfficeRule,
    pub legislature: OfficeRule,
    pub region: OfficeRule,
    pub municipality: OfficeRule,
    pub fiscal: Moment,
    /// Where each rule came from, in the order of the fields above.
    pub origins: Vec<RuleOrigin>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Country {
    /// Two letters (ISO 3166-1).
    pub code: String,
    pub name: String,
    pub name_pt: String,
    pub continent: String,
    pub standing: Standing,
    pub capital: Option<LocalityId>,
    /// What the first division and the local government are called there.
    pub region_word: String,
    pub municipality_word: String,
    pub offices: Offices,
    pub vital: Vital,
    pub culture: u16,
    /// Its position in the list of currencies. Several countries can share one.
    pub currency: u16,
    /// One value for each `Measure`, in its order.
    pub measures: Vec<Fact>,
    first_region: u32,
}

/// Money of one or more countries.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Currency {
    /// Three letters (ISO 4217).
    pub code: String,
    /// How much of it buys a dollar, with six digits after the point.
    pub rate: Fact,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Region {
    pub name: String,
    pub country: CountryId,
    first_municipality: u32,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Municipalities {
    pub names: Vec<String>,
    pub regions: Vec<RegionId>,
    /// The official code of the country, when there is one (IBGE in Brazil).
    pub codes: Vec<String>,
    first_locality: Vec<u32>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Localities {
    pub names: Vec<String>,
    pub municipalities: Vec<MunicipalityId>,
    /// In hundred-thousandths of a degree, about one metre.
    pub latitudes: Vec<i32>,
    pub longitudes: Vec<i32>,
    pub populations: Vec<u32>,
    /// Metres above the sea, or `UNKNOWN_HEIGHT`.
    pub heights: Vec<i16>,
    /// A part of a larger place: a district or a neighbourhood of a city.
    pub parts: Vec<bool>,
}

/// What the source writes where it has no height.
pub const UNKNOWN_HEIGHT: i16 = -9_999;

/// Land with a status of its own that is not a country of the list: claimed by several, leased, a military base or an island nobody lives on.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SpecialArea {
    pub name: String,
    pub name_pt: String,
    pub note: String,
    pub latitude: i32,
    pub longitude: i32,
}

/// Names to invent people from.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Culture {
    pub name: String,
    pub female: Vec<String>,
    pub male: Vec<String>,
    pub family: Vec<String>,
    pub family_first: bool,
    /// How common each tone of skin and each colour of hair of the portraits is.
    pub skin: Vec<u32>,
    pub hair: Vec<u32>,
    /// How many women in a hundred cover their hair.
    pub scarf: u32,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Geography {
    pub countries: Vec<Country>,
    pub regions: Vec<Region>,
    pub municipalities: Municipalities,
    pub localities: Localities,
    pub facts: Facts,
    pub methods: Vec<Method>,
    pub areas: Vec<SpecialArea>,
    pub cultures: Vec<Culture>,
    pub currencies: Vec<Currency>,
}

/// What the importer hands over, place by place. `Geography::build` sorts out the ranges.
pub struct NewCountry {
    pub country: Country,
    pub regions: Vec<NewRegion>,
}

pub struct NewRegion {
    pub name: String,
    pub municipalities: Vec<NewMunicipality>,
}

pub struct NewMunicipality {
    pub name: String,
    pub code: String,
    pub localities: Vec<NewLocality>,
}

pub struct NewLocality {
    pub name: String,
    pub latitude: i32,
    pub longitude: i32,
    pub population: u32,
    pub height: i16,
    pub part: bool,
    pub capital: bool,
}

impl Country {
    pub fn measure(&self, measure: Measure) -> i64 {
        self.measures[measure.index()].value
    }

    /// A country whose divisions are still to be added by `Geography::build`.
    #[expect(clippy::too_many_arguments, reason = "each one is a column of the source and has a name of its own")]
    pub fn new(
        code: String,
        name: String,
        name_pt: String,
        continent: String,
        standing: Standing,
        words: (String, String),
        offices: Offices,
        vital: Vital,
        culture: u16,
    ) -> Self {
        let (region_word, municipality_word) = words;
        Self {
            code,
            name,
            name_pt,
            continent,
            standing,
            capital: None,
            region_word,
            municipality_word,
            offices,
            vital,
            culture,
            currency: 0,
            measures: Vec::new(),
            first_region: 0,
        }
    }
}

impl Geography {
    pub fn build(
        countries: Vec<NewCountry>,
        areas: Vec<SpecialArea>,
        cultures: Vec<Culture>,
        currencies: Vec<Currency>,
    ) -> Self {
        let mut world = Self {
            countries: Vec::with_capacity(countries.len()),
            regions: Vec::new(),
            municipalities: Municipalities::default(),
            localities: Localities::default(),
            facts: Facts::default(),
            methods: Vec::new(),
            areas,
            cultures,
            currencies,
        };
        for NewCountry { mut country, regions } in countries {
            country.capital = None;
            let id = CountryId::from_index(world.countries.len());
            country.first_region = world.regions.len() as u32;
            for region in regions {
                let region_id = RegionId::from_index(world.regions.len());
                world.regions.push(Region {
                    name: region.name,
                    country: id,
                    first_municipality: world.municipalities.names.len() as u32,
                });
                for municipality in region.municipalities {
                    let municipality_id = MunicipalityId::from_index(world.municipalities.names.len());
                    world.municipalities.names.push(municipality.name);
                    world.municipalities.codes.push(municipality.code);
                    world.municipalities.regions.push(region_id);
                    world.municipalities.first_locality.push(world.localities.names.len() as u32);
                    for locality in municipality.localities {
                        if locality.capital && country.capital.is_none() {
                            country.capital = Some(LocalityId::from_index(world.localities.names.len()));
                        }
                        world.localities.names.push(locality.name);
                        world.localities.municipalities.push(municipality_id);
                        world.localities.latitudes.push(locality.latitude);
                        world.localities.longitudes.push(locality.longitude);
                        world.localities.populations.push(locality.population);
                        world.localities.heights.push(locality.height);
                        world.localities.parts.push(locality.part);
                    }
                }
            }
            world.countries.push(country);
        }
        world.facts = Facts::new(world.municipalities.names.len());
        world
    }

    /// The same world with only some countries, for tests and experiments. The values and their origins stay the same.
    pub fn keep(&self, codes: &[&str]) -> Self {
        let kept: Vec<CountryId> =
            self.country_ids().filter(|&id| codes.contains(&self.country(id).code.as_str())).collect();
        let municipality = |id: usize| {
            let places = self.localities_of(MunicipalityId::from_index(id));
            NewMunicipality {
                name: self.municipalities.names[id].clone(),
                code: self.municipalities.codes[id].clone(),
                localities: places
                    .map(|place| NewLocality {
                        name: self.localities.names[place].clone(),
                        latitude: self.localities.latitudes[place],
                        longitude: self.localities.longitudes[place],
                        population: self.localities.populations[place],
                        height: self.localities.heights[place],
                        part: self.localities.parts[place],
                        capital: self
                            .countries
                            .iter()
                            .any(|country| country.capital == Some(LocalityId::from_index(place))),
                    })
                    .collect(),
            }
        };
        let region = |id: usize| NewRegion {
            name: self.regions[id].name.clone(),
            municipalities: self.municipalities_of_region(RegionId::from_index(id)).map(municipality).collect(),
        };
        let countries = kept
            .iter()
            .map(|&id| NewCountry {
                country: self.country(id).clone(),
                regions: self.regions_of(id).map(region).collect(),
            })
            .collect();
        let mut world = Self::build(countries, self.areas.clone(), self.cultures.clone(), self.currencies.clone());
        world.methods.clone_from(&self.methods);
        for (new, old) in kept.iter().flat_map(|&id| self.municipalities_of(id)).enumerate() {
            for &field in Field::ALL {
                world.facts.set(new, field, self.facts.get(old, field));
            }
        }
        world
    }

    pub fn country(&self, id: CountryId) -> &Country {
        &self.countries[id.index()]
    }

    pub fn country_ids(&self) -> impl Iterator<Item = CountryId> + use<> {
        (0..self.countries.len() as u32).map(CountryId)
    }

    pub fn country_by_code(&self, code: &str) -> Option<CountryId> {
        self.countries.iter().position(|country| country.code.eq_ignore_ascii_case(code)).map(CountryId::from_index)
    }

    pub fn country_of(&self, municipality: MunicipalityId) -> CountryId {
        self.regions[self.municipalities.regions[municipality.index()].index()].country
    }

    pub fn regions_of(&self, country: CountryId) -> Range<usize> {
        let end = self.countries.get(country.index() + 1).map_or(self.regions.len(), |next| next.first_region as usize);
        self.countries[country.index()].first_region as usize..end
    }

    pub fn municipalities_of_region(&self, region: RegionId) -> Range<usize> {
        let end = self
            .regions
            .get(region.index() + 1)
            .map_or(self.municipalities.names.len(), |next| next.first_municipality as usize);
        self.regions[region.index()].first_municipality as usize..end
    }

    pub fn municipalities_of(&self, country: CountryId) -> Range<usize> {
        let regions = self.regions_of(country);
        let first = |region: usize| {
            self.regions.get(region).map_or(self.municipalities.names.len(), |r| r.first_municipality as usize)
        };
        first(regions.start)..first(regions.end)
    }

    pub fn localities_of(&self, municipality: MunicipalityId) -> Range<usize> {
        let first = &self.municipalities.first_locality;
        let end = first.get(municipality.index() + 1).map_or(self.localities.names.len(), |&next| next as usize);
        first[municipality.index()] as usize..end
    }

    /// The sum of a field over a range of municipalities. An index is averaged by population.
    pub fn total(&self, municipalities: Range<usize>, field: Field) -> i64 {
        let column = &self.facts.column(field)[municipalities.clone()];
        if field.adds_up() {
            return column.iter().sum();
        }
        let people = &self.facts.column(Field::Population)[municipalities];
        let weight: i128 = people.iter().map(|&p| i128::from(p)).sum();
        let sum: i128 = column.iter().zip(people).map(|(&value, &p)| i128::from(value) * i128::from(p)).sum();
        if weight == 0 { 0 } else { (sum / weight) as i64 }
    }

    /// Finds places by name: `Brazil`, `BR/Rio de Janeiro` or `Brasil/Rio de Janeiro/Campos dos Goytacazes`. Case and accents do not matter.
    pub fn find(&self, path: &str) -> Result<Found, String> {
        let mut names = path.split('/').map(plain).filter(|name| !name.is_empty());
        let wanted = names.next().ok_or("Say the name of a country, such as “Brazil/Rio de Janeiro”.")?;
        let country = self
            .countries
            .iter()
            .position(|c| plain(&c.code) == wanted || plain(&c.name) == wanted || plain(&c.name_pt) == wanted)
            .map(CountryId::from_index)
            .ok_or_else(|| {
                format!("There is no country called “{}”.", path.split('/').next().unwrap_or_default().trim())
            })?;
        let Some(wanted) = names.next() else { return Ok(Found::Country(country)) };
        let region =
            self.regions_of(country).find(|&r| plain(&self.regions[r].name) == wanted).map(RegionId::from_index);
        let inside = match (region, names.next()) {
            (Some(region), None) => return Ok(Found::Region(region)),
            (Some(region), Some(name)) => (self.municipalities_of_region(region), name),
            (None, None) => (self.municipalities_of(country), wanted),
            (None, Some(_)) => return Err(format!("There is no such region in {}.", self.country(country).name)),
        };
        let mut found =
            inside.0.filter(|&m| plain(&self.municipalities.names[m]) == inside.1).map(MunicipalityId::from_index);
        match (found.next(), found.next()) {
            (Some(one), None) => Ok(Found::Municipality(one)),
            (Some(_), Some(_)) => {
                Err("More than one municipality has this name. Say the region too, as in “Brazil/São Paulo/Bom Jesus”."
                    .into())
            }
            (None, _) => Err(format!("There is no such municipality in {}.", self.country(country).name)),
        }
    }

    /// The structure makes sense: ranges in order, identifiers that exist, one method for each value. Data from outside passes here first.
    pub fn check(&self) -> Result<(), &'static str> {
        let towns = &self.municipalities;
        let places = &self.localities;
        let (municipalities, localities) = (towns.names.len(), places.names.len());
        if !ordered(self.countries.iter().map(|c| c.first_region), self.regions.len()) {
            return Err("order of the regions");
        }
        if !ordered(self.regions.iter().map(|r| r.first_municipality), municipalities) {
            return Err("order of the municipalities");
        }
        if !ordered(towns.first_locality.iter().copied(), localities) {
            return Err("order of the localities");
        }
        let same =
            [towns.regions.len(), towns.codes.len(), towns.first_locality.len()].iter().all(|&n| n == municipalities)
                && [
                    places.municipalities.len(),
                    places.latitudes.len(),
                    places.longitudes.len(),
                    places.populations.len(),
                    places.heights.len(),
                    places.parts.len(),
                ]
                .iter()
                .all(|&n| n == localities);
        if !same {
            return Err("length of a column");
        }
        let owned = self.country_ids().all(|id| self.regions_of(id).all(|r| self.regions[r].country == id))
            && (0..self.regions.len() as u32)
                .map(RegionId)
                .all(|id| self.municipalities_of_region(id).all(|m| towns.regions[m] == id))
            && (0..municipalities as u32)
                .map(MunicipalityId)
                .all(|id| self.localities_of(id).all(|l| places.municipalities[l] == id));
        if !owned {
            return Err("owner of a place");
        }
        if !self.facts.fits(municipalities, self.methods.len()) {
            return Err("table of values");
        }
        let known = |fact: &Fact| usize::from(fact.method.0) < self.methods.len();
        if !self.currencies.iter().all(|currency| currency.rate.value > 0 && known(&currency.rate)) {
            return Err("currency");
        }
        let countries = self.countries.iter().all(|c| {
            usize::from(c.culture) < self.cultures.len()
                && c.capital.is_none_or(|id| id.index() < localities)
                && c.vital.deaths.len() == c.vital.ages.len()
                && !c.vital.ages.is_empty()
                && c.offices.origins.len() == 5
                && usize::from(c.currency) < self.currencies.len()
                && c.measures.len() == Measure::COUNT
                && c.measures.iter().all(known)
        });
        let names = self.cultures.iter().all(|c| {
            let looks = c.skin.len() == 7
                && c.hair.len() == 5
                && c.skin.iter().any(|&w| w > 0)
                && c.hair.iter().any(|&w| w > 0);
            !c.female.is_empty() && !c.male.is_empty() && !c.family.is_empty() && looks
        });
        if countries && names { Ok(()) } else { Err("country") }
    }
}

/// Starts at zero, never goes back and never passes the end.
fn ordered(firsts: impl Iterator<Item = u32>, end: usize) -> bool {
    let mut last = 0;
    firsts.enumerate().all(|(position, first)| {
        let fits = (last..=end as u32).contains(&first) && (position > 0 || first == 0);
        last = first;
        fits
    })
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Found {
    Country(CountryId),
    Region(RegionId),
    Municipality(MunicipalityId),
}

/// Lower case and without the accents of the Latin alphabet, to compare names.
pub fn plain(text: &str) -> String {
    text.trim()
        .chars()
        .flat_map(char::to_lowercase)
        .map(|c| match c {
            'á' | 'à' | 'â' | 'ã' | 'ä' | 'å' | 'ā' | 'ă' | 'ą' => 'a',
            'é' | 'è' | 'ê' | 'ë' | 'ē' | 'ė' | 'ę' | 'ě' => 'e',
            'í' | 'ì' | 'î' | 'ï' | 'ī' | 'ı' => 'i',
            'ó' | 'ò' | 'ô' | 'õ' | 'ö' | 'ō' | 'ő' | 'ø' => 'o',
            'ú' | 'ù' | 'û' | 'ü' | 'ū' | 'ů' | 'ű' => 'u',
            'ç' | 'ć' | 'č' => 'c',
            'ñ' | 'ń' | 'ň' => 'n',
            'š' | 'ś' | 'ş' | 'ș' => 's',
            'ž' | 'ź' | 'ż' => 'z',
            'ý' | 'ÿ' => 'y',
            'ğ' => 'g',
            'ł' => 'l',
            'ț' | 'ţ' | 'ť' => 't',
            'ř' => 'r',
            'ď' | 'đ' => 'd',
            '’' | '‘' | '`' => '\'',
            other => other,
        })
        .collect()
}

impl Encode for Standing {
    fn encode(&self, out: &mut Writer) {
        (*self as u8).encode(out);
    }
}

impl Decode for Standing {
    fn decode(from: &mut Reader<'_>) -> Result<Self, DecodeError> {
        match u8::decode(from)? {
            0 => Ok(Self::Sovereign),
            1 => Ok(Self::Dependent),
            2 => Ok(Self::Disputed),
            _ => Err(DecodeError::Invalid("standing")),
        }
    }
}

codec!(Vital { births, deaths, ages, schooled, working });
codec!(RuleOrigin { confidence, source, note });
codec!(Offices { head, legislature, region, municipality, fiscal, origins });
codec!(Country {
    code,
    name,
    name_pt,
    continent,
    standing,
    capital,
    region_word,
    municipality_word,
    offices,
    vital,
    culture,
    currency,
    measures,
    first_region
});
codec!(Currency { code, rate });
codec!(Region { name, country, first_municipality });
codec!(Municipalities { names, regions, codes, first_locality });
codec!(Localities { names, municipalities, latitudes, longitudes, populations, heights, parts });
codec!(SpecialArea { name, name_pt, note, latitude, longitude });
codec!(Culture { name, female, male, family, family_first, skin, hair, scarf });
codec!(Geography { countries, regions, municipalities, localities, facts, methods, areas, cultures, currencies });
