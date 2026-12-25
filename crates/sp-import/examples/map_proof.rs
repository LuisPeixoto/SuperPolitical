//! Writes what the map proof draws: every place of the package and the borders of Natural Earth.
//!
//!     cargo run --release -p sp-import --example map_proof -- <folder of the sources> <folder to write>

use std::fmt::Write as _;
use std::fs;
use std::io::Read;
use std::path::Path;

fn main() {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    let [sources, output] = &arguments[..] else { panic!("say the folder of the sources and the folder to write") };
    let output = Path::new(output);
    fs::create_dir_all(output).unwrap();

    let (world, ..) = sp_geo::package::read(&fs::read("data/world.pack").unwrap()).unwrap();
    let places = &world.localities;
    let mut bytes = Vec::with_capacity(places.names.len() * 12);
    for place in 0..places.names.len() {
        let degrees = |value: i32| value as f32 / 100_000.0;
        for value in
            [degrees(places.longitudes[place]), degrees(places.latitudes[place]), places.populations[place] as f32]
        {
            bytes.extend(value.to_le_bytes());
        }
    }
    fs::write(output.join("places.bin"), bytes).unwrap();

    let file = fs::File::open(Path::new(sources).join("natural-earth-admin0.zip")).unwrap();
    let mut zip = zip::ZipArchive::new(file).unwrap();
    let mut shapes = Vec::new();
    zip.by_name("ne_10m_admin_0_countries.shp").unwrap().read_to_end(&mut shapes).unwrap();
    fs::write(output.join("borders.json"), borders(&shapes)).unwrap();
    println!("{} places and the borders are in {}", places.names.len(), output.display());
}

/// The polygons of a shapefile as GeoJSON, with two digits after the point. Each ring becomes a polygon of its own, which is enough to measure.
fn borders(bytes: &[u8]) -> String {
    let long = |at: usize| u32::from_le_bytes(bytes[at..at + 4].try_into().unwrap()) as usize;
    let real = |at: usize| f64::from_le_bytes(bytes[at..at + 8].try_into().unwrap());
    let mut out = String::from(r#"{"type":"FeatureCollection","features":["#);
    let mut at = 100;
    let mut shape = 0;
    while at < bytes.len() {
        let length = u32::from_be_bytes(bytes[at + 4..at + 8].try_into().unwrap()) as usize * 2;
        let body = at + 8;
        at = body + length;
        let (parts, points) = (long(body + 36), long(body + 40));
        let starts: Vec<usize> = (0..parts).map(|part| long(body + 44 + part * 4)).chain([points]).collect();
        let first = body + 44 + parts * 4;
        for ring in starts.windows(2) {
            let mut line: Vec<(i64, i64)> = (ring[0]..ring[1])
                .map(|point| {
                    (
                        (real(first + point * 16) * 100.0).round() as i64,
                        (real(first + point * 16 + 8) * 100.0).round() as i64,
                    )
                })
                .collect();
            line.dedup();
            if line.len() < 4 {
                continue;
            }
            let points: Vec<String> =
                line.iter().map(|(x, y)| format!("[{},{}]", *x as f64 / 100.0, *y as f64 / 100.0)).collect();
            let comma = if out.ends_with('[') { "" } else { "," };
            write!(
                out,
                r#"{comma}{{"type":"Feature","properties":{{"shape":{shape}}},"geometry":{{"type":"Polygon","coordinates":[[{}]]}}}}"#,
                points.join(",")
            )
            .unwrap();
        }
        shape += 1;
    }
    out.push_str("]}");
    out
}
