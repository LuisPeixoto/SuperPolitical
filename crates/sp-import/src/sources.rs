//! Reads the files of the sources, each one checked against `data/sources.json`.

use std::collections::{BTreeMap, HashMap};
use std::fs;
use std::io::{Cursor, Read};
use std::path::Path;

use serde::Deserialize;
use serde_json::value::RawValue;
use sha2::{Digest, Sha256};
use sp_geo::geography::UNKNOWN_HEIGHT;
use sp_geo::{Provenance, SourceNote};

use crate::decimal::decimal;

pub type Result<T> = std::result::Result<T, String>;

#[derive(Deserialize)]
struct Manifest {
    version: String,
    sources: Vec<Source>,
}

#[derive(Deserialize)]
struct Source {
    name: String,
    address: String,
    licence: String,
    credit: String,
    files: Vec<PinnedFile>,
}

#[derive(Deserialize)]
struct PinnedFile {
    file: String,
    bytes: u64,
    sha256: String,
}

/// The files, by name, already checked.
pub struct Files {
    contents: HashMap<String, Vec<u8>>,
    pub provenance: Provenance,
}

impl Files {
    pub fn open(manifest: &Path, folder: &Path) -> Result<Self> {
        let manifest: Manifest =
            json(&fs::read(manifest).map_err(|e| format!("{}: {e}", manifest.display()))?, "sources.json")?;
        let mut contents = HashMap::new();
        let mut notes = Vec::new();
        for source in manifest.sources {
            for pinned in source.files {
                let path = folder.join(&pinned.file);
                let bytes =
                    fs::read(&path).map_err(|e| format!("{}: {e}. Run tools/fetch-data.mjs first.", path.display()))?;
                let sha256: String = Sha256::digest(&bytes).iter().map(|byte| format!("{byte:02x}")).collect();
                if bytes.len() as u64 != pinned.bytes || sha256 != pinned.sha256 {
                    return Err(format!("{} is not the file in data/sources.json", path.display()));
                }
                notes.push(SourceNote {
                    name: format!("{} ({})", source.name, pinned.file),
                    address: source.address.clone(),
                    licence: source.licence.clone(),
                    credit: source.credit.clone(),
                    sha256,
                });
                contents.insert(pinned.file, bytes);
            }
        }
        Ok(Self { contents, provenance: Provenance { version: manifest.version, sources: notes } })
    }

    fn get(&self, name: &str) -> Result<&[u8]> {
        self.contents.get(name).map(Vec::as_slice).ok_or_else(|| format!("{name} is not in data/sources.json"))
    }

    fn text(&self, name: &str) -> Result<&str> {
        std::str::from_utf8(self.get(name)?).map_err(|e| format!("{name}: {e}"))
    }

    /// The only file of a zip whose name ends in `ending`.
    fn unzip(&self, name: &str, ending: &str) -> Result<Vec<u8>> {
        let fail = |e: &dyn std::fmt::Display| format!("{name}: {e}");
        let mut zip = zip::ZipArchive::new(Cursor::new(self.get(name)?)).map_err(|e| fail(&e))?;
        let inside = zip
            .file_names()
            .filter_map(std::result::Result::ok)
            .find(|file| file.ends_with(ending))
            .map(String::from)
            .ok_or_else(|| fail(&"the file inside is missing"))?;
        let mut bytes = Vec::new();
        zip.by_name(&inside).map_err(|e| fail(&e))?.read_to_end(&mut bytes).map_err(|e| fail(&e))?;
        Ok(bytes)
    }
}

pub fn json<T: for<'a> Deserialize<'a>>(bytes: &[u8], name: &str) -> Result<T> {
    serde_json::from_slice(bytes).map_err(|e| format!("{name}: {e}"))
}

pub struct CountryRow {
    pub code: String,
    pub name: String,
    pub hectares: i64,
    pub population: i64,
    pub continent: String,
    /// Three letters. Antarctica has none.
    pub currency: String,
}

pub struct PlaceRow {
    pub name: String,
    pub latitude: i32,
    pub longitude: i32,
    pub kind: String,
    pub country: String,
    /// Codes of the four levels of division. Empty when the source does not say.
    pub levels: [String; 4],
    pub population: u32,
    /// Metres above the sea.
    pub height: i16,
}

/// Countries that no longer exist and are still in the list.
const GONE: [&str; 2] = ["AN", "CS"];
/// Places nobody lives in any more.
const EMPTY_KINDS: [&str; 4] = ["PPLH", "PPLQ", "PPLW", "PPLCH"];

pub fn countries(files: &Files) -> Result<Vec<CountryRow>> {
    let name = "geonames-countryInfo.txt";
    let mut rows = Vec::new();
    for line in files.text(name)?.lines().filter(|line| !line.starts_with('#') && !line.is_empty()) {
        let fields: Vec<&str> = line.split('\t').collect();
        let [code, _, _, _, title, _, area, population, continent, _, currency, ..] = fields[..] else {
            return Err(format!("{name}: short line: {line}"));
        };
        if GONE.contains(&code) {
            continue;
        }
        rows.push(CountryRow {
            code: code.into(),
            name: title.trim().into(),
            hectares: decimal(area, 2).unwrap_or(0),
            population: decimal(population, 0).unwrap_or(0),
            continent: continent.into(),
            currency: currency.into(),
        });
    }
    rows.sort_by(|a, b| a.code.cmp(&b.code));
    Ok(rows)
}

/// Names of the divisions of a level, by code, such as `BR.21` or `BR.21.3301009`.
pub fn divisions(files: &Files, level: u8) -> Result<BTreeMap<String, String>> {
    let name = if level == 1 { "geonames-admin1CodesASCII.txt" } else { "geonames-admin2Codes.txt" };
    let row = |line: &str| {
        line.split_once('\t')
            .map(|(code, rest)| (code.into(), rest.split('\t').next().unwrap_or_default().trim().into()))
    };
    files.text(name)?.lines().map(|line| row(line).ok_or_else(|| format!("{name}: short line: {line}"))).collect()
}

pub fn places(files: &Files) -> Result<Vec<PlaceRow>> {
    let name = "geonames-cities500.zip";
    let text = String::from_utf8(files.unzip(name, ".txt")?).map_err(|e| format!("{name}: {e}"))?;
    let mut rows = Vec::new();
    for line in text.lines() {
        let fields: Vec<&str> = line.split('\t').collect();
        let short = || format!("{name}: wrong line: {line}");
        if fields.len() < 15 {
            return Err(short());
        }
        if EMPTY_KINDS.contains(&fields[7]) || GONE.contains(&fields[8]) {
            continue;
        }
        let degree = |text, limit: i64| {
            decimal(text, 5).filter(|d| d.abs() <= limit * 100_000).map(|d| d as i32).ok_or_else(short)
        };
        // `00` is how the source writes “not known”.
        let code = |text: &str| if text == "00" { String::new() } else { text.to_string() };
        rows.push(PlaceRow {
            name: fields[1].trim().into(),
            latitude: degree(fields[4], 90)?,
            longitude: degree(fields[5], 180)?,
            kind: fields[7].into(),
            country: fields[8].into(),
            levels: [code(fields[10]), code(fields[11]), code(fields[12]), code(fields[13])],
            population: decimal(fields[14], 0).and_then(|p| u32::try_from(p).ok()).ok_or_else(short)?,
            height: decimal(fields[16], 0).and_then(|height| i16::try_from(height).ok()).unwrap_or(UNKNOWN_HEIGHT),
        });
    }
    Ok(rows)
}

/// A value of an indicator in each country, with its year.
pub type Indicator = HashMap<String, (i64, u16)>;

/// The latest value of an indicator in each country, scaled to `places` digits after the point.
pub fn indicator(files: &Files, code: &str, places: i32) -> Result<Indicator> {
    let newest = |mut years: Vec<(u16, i64)>| {
        years.sort_unstable();
        years.last().map(|&(year, value)| (value, year))
    };
    Ok(published(files, code, places)?.into_iter().filter_map(|(id, years)| Some((id, newest(years)?))).collect())
}

/// The value in the middle of all the published years, with the last of them. For what one war or one crisis makes unlike any other year.
pub fn usual(files: &Files, code: &str, places: i32) -> Result<Indicator> {
    let middle = |years: Vec<(u16, i64)>| {
        let last = years.iter().map(|known| known.0).max()?;
        let mut values: Vec<i64> = years.into_iter().map(|known| known.1).collect();
        values.sort_unstable();
        Some((values[values.len() / 2], last))
    };
    Ok(published(files, code, places)?.into_iter().filter_map(|(id, years)| Some((id, middle(years)?))).collect())
}

/// Every value of an indicator, by country.
fn published(files: &Files, code: &str, places: i32) -> Result<BTreeMap<String, Vec<(u16, i64)>>> {
    #[derive(Deserialize)]
    struct Row<'a> {
        country: Id,
        date: String,
        #[serde(borrow)]
        value: Option<&'a RawValue>,
    }
    #[derive(Deserialize)]
    struct Id {
        id: String,
    }
    let name = format!("worldbank-{code}.json");
    let (_, rows): (serde::de::IgnoredAny, Vec<Row<'_>>) =
        serde_json::from_slice(files.get(&name)?).map_err(|e| format!("{name}: {e}"))?;
    let mut all: BTreeMap<String, Vec<(u16, i64)>> = BTreeMap::new();
    for row in rows {
        let Some(value) = row.value.filter(|value| value.get() != "null") else { continue };
        let value = decimal(value.get(), places).ok_or_else(|| format!("{name}: {} is not a number", value.get()))?;
        let year: u16 = row.date.parse().map_err(|_| format!("{name}: {} is not a year", row.date))?;
        all.entry(row.country.id).or_default().push((year, value));
    }
    Ok(all)
}

pub struct BrazilRow {
    pub code: String,
    pub name: String,
    pub state: String,
    pub population: i64,
    pub hectares: i64,
    /// In thousands of reais, as published.
    pub product: i64,
}

/// The municipalities of Brazil, with what IBGE publishes about each one.
pub fn brazil(files: &Files) -> Result<Vec<BrazilRow>> {
    #[derive(Deserialize)]
    struct Town {
        #[serde(rename = "municipio-id")]
        id: u32,
        #[serde(rename = "municipio-nome")]
        name: String,
        #[serde(rename = "UF-nome")]
        state: String,
    }
    #[derive(Deserialize)]
    struct Table {
        id: String,
        #[serde(rename = "resultados")]
        results: Vec<TableResult>,
    }
    #[derive(Deserialize)]
    struct TableResult {
        series: Vec<Series>,
    }
    #[derive(Deserialize)]
    struct Series {
        #[serde(rename = "localidade")]
        place: PlaceId,
        #[serde(rename = "serie")]
        values: BTreeMap<String, String>,
    }
    #[derive(Deserialize)]
    struct PlaceId {
        id: String,
    }
    let column = |tables: &[Table], id: &str, places| -> HashMap<String, i64> {
        let series = tables
            .iter()
            .filter(|table| table.id == id)
            .flat_map(|table| &table.results)
            .flat_map(|result| &result.series);
        series.filter_map(|s| Some((s.place.id.clone(), decimal(s.values.values().next_back()?, places)?))).collect()
    };
    let census: Vec<Table> = json(files.get("ibge-populacao-area-2022.json")?, "ibge-populacao-area-2022.json")?;
    let accounts: Vec<Table> = json(files.get("ibge-pib.json")?, "ibge-pib.json")?;
    let (population, area, product) =
        (column(&census, "93", 0), column(&census, "6318", 2), column(&accounts, "37", 0));
    let towns: Vec<Town> = json(files.get("ibge-municipios.json")?, "ibge-municipios.json")?;
    Ok(towns
        .into_iter()
        .map(|town| {
            let code = town.id.to_string();
            let of = |column: &HashMap<String, i64>| column.get(&code).copied().unwrap_or(0);
            BrazilRow {
                population: of(&population),
                hectares: of(&area),
                product: of(&product),
                name: town.name,
                state: town.state,
                code,
            }
        })
        .collect())
}

/// A row of a dBASE table, by column name.
pub type Row = HashMap<String, String>;

/// The table of countries and special areas of Natural Earth.
pub fn natural_earth(files: &Files) -> Result<Vec<Row>> {
    let name = "natural-earth-admin0.zip";
    dbase(&files.unzip(name, ".dbf")?).ok_or_else(|| format!("{name}: the table is damaged"))
}

impl Files {
    /// The first divisions of every country in Natural Earth: the table and the file of the shapes.
    pub fn divisions(&self) -> Result<(Vec<Row>, Vec<u8>)> {
        let name = "natural-earth-admin1.zip";
        let table = dbase(&self.unzip(name, ".dbf")?).ok_or_else(|| format!("{name}: the table is damaged"))?;
        Ok((table, self.unzip(name, ".shp")?))
    }
}

fn dbase(bytes: &[u8]) -> Option<Vec<Row>> {
    let short = |at: usize| Some(usize::from(u16::from_le_bytes([*bytes.get(at)?, *bytes.get(at + 1)?])));
    let count = u32::from_le_bytes(bytes.get(4..8)?.try_into().ok()?);
    let (header, width) = (short(8)?, short(10)?);
    let mut columns = Vec::new();
    let mut at = 32;
    while *bytes.get(at)? != 0x0d {
        let title = bytes.get(at..at + 11)?.split(|&byte| byte == 0).next()?;
        columns.push((String::from_utf8_lossy(title).into_owned(), usize::from(*bytes.get(at + 16)?)));
        at += 32;
    }
    let row = |index: usize| {
        let mut at = header + index * width + 1;
        let mut row = Row::new();
        for (title, width) in &columns {
            let value = String::from_utf8_lossy(bytes.get(at..at + width)?);
            row.insert(title.clone(), value.trim_matches(|c: char| c.is_whitespace() || c == '\0').to_string());
            at += width;
        }
        Some(row)
    };
    (0..count as usize).map(row).collect()
}
