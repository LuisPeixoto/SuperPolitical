//! The outlines of the regions, for the map. The engine never needs them, so they come in a package of their own.

use std::io::Read;

use sp_core::codec;
use sp_core::codec::{Fingerprint, decode, encode};

use crate::geography::Geography;
use crate::package::PackageError;

const MAGIC: &[u8; 8] = b"SPSHAPES";
const VERSION: u32 = 3;
const LARGEST: u64 = 256 * 1024 * 1024;

/// What a line of the map separates.
pub const COAST: u8 = 0;
pub const COUNTRY_BORDER: u8 = 1;
pub const REGION_BORDER: u8 = 2;
pub const NOBODY: u32 = u32::MAX;

/// Everything is in hundred-thousandths of a degree, longitude first. Neighbours share the same points, so there is never a gap between them.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Shapes {
    /// The closed outlines, one after the other: longitude, latitude, longitude, latitude...
    pub outlines: Vec<i32>,
    /// How many points each outline has, and the region it belongs to. A region can have several: islands and holes.
    pub outline_points: Vec<u32>,
    pub outline_regions: Vec<u32>,
    /// The lines between places, each one once.
    pub lines: Vec<i32>,
    pub line_points: Vec<u32>,
    pub line_kinds: Vec<u8>,
    /// The regions at the two sides of each line. `NOBODY` is the sea.
    pub line_sides: Vec<u32>,
    /// Where to write the name of each region and of each country, and how much room there is, in thousandths of a square degree.
    /// No room means that the region has no outline of its own.
    pub region_labels: Vec<i32>,
    pub region_room: Vec<u32>,
    pub country_labels: Vec<i32>,
    pub country_room: Vec<u32>,
    /// From 1 to 7, so that neighbours never have the same colour. Zero is not known.
    pub country_colors: Vec<u8>,
    /// The short name of each region where the country uses one, such as RJ.
    pub region_codes: Vec<String>,
}

codec!(Shapes {
    outlines,
    outline_points,
    outline_regions,
    lines,
    line_points,
    line_kinds,
    line_sides,
    region_labels,
    region_room,
    country_labels,
    country_room,
    country_colors,
    region_codes
});

impl Shapes {
    /// The lengths match each other and the geography.
    fn fits(&self, geography: &Geography) -> bool {
        let sum = |points: &[u32]| points.iter().map(|&count| count as usize).sum::<usize>() * 2;
        let (regions, countries) = (geography.regions.len(), geography.countries.len());
        self.outline_points.len() == self.outline_regions.len()
            && self.line_points.len() == self.line_kinds.len()
            && sum(&self.outline_points) == self.outlines.len()
            && sum(&self.line_points) == self.lines.len()
            && self.outline_regions.iter().all(|&region| (region as usize) < regions)
            && self.line_sides.len() == self.line_kinds.len() * 2
            && self.line_sides.iter().all(|&region| region == NOBODY || (region as usize) < regions)
            && self.line_kinds.iter().all(|&kind| kind <= REGION_BORDER)
            && self.region_labels.len() == regions * 2
            && self.region_room.len() == regions
            && self.region_codes.len() == regions
            && self.country_labels.len() == countries * 2
            && self.country_room.len() == countries
            && self.country_colors.len() == countries
    }
}

/// `world` is the fingerprint of the package with the places these outlines belong to.
pub fn write(shapes: &Shapes, world: Fingerprint) -> std::io::Result<Vec<u8>> {
    let mut out = MAGIC.to_vec();
    out.extend(VERSION.to_le_bytes());
    out.extend(world.0);
    out.extend(zstd::encode_all(encode(shapes).as_slice(), 19)?);
    Ok(out)
}

pub fn read(bytes: &[u8], geography: &Geography, world: Fingerprint) -> Result<Shapes, PackageError> {
    let rest = bytes.strip_prefix(MAGIC).ok_or(PackageError::NotAPackage)?;
    let (version, rest) = rest.split_first_chunk::<4>().ok_or(PackageError::NotAPackage)?;
    let version = u32::from_le_bytes(*version);
    if version != VERSION {
        return Err(PackageError::OtherVersion(version));
    }
    let (of, rest) = rest.split_first_chunk::<32>().ok_or(PackageError::NotAPackage)?;
    if *of != world.0 {
        return Err(PackageError::Damaged("the outlines belong to another version of the world".into()));
    }
    let broken = |error: std::io::Error| PackageError::Damaged(error.to_string());
    let mut body = Vec::new();
    zstd::Decoder::new(rest).map_err(broken)?.take(LARGEST).read_to_end(&mut body).map_err(broken)?;
    let shapes: Shapes = decode(&body)?;
    if shapes.fits(geography) {
        Ok(shapes)
    } else {
        Err(PackageError::Damaged("the outlines do not fit the world".into()))
    }
}
