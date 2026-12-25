//! The data package: a small header, the notes about its sources, and the geography, compressed.

use std::fmt;
use std::io::Read;

use sp_core::codec;
use sp_core::codec::{DecodeError, Fingerprint, decode, encode};

use crate::geography::Geography;

const MAGIC: &[u8; 8] = b"SPWORLD\n";
const VERSION: u32 = 5;
/// The real package has about 40 MB inside. More than this is a damaged or hostile file.
const LARGEST: u64 = 512 * 1024 * 1024;

/// A source, with its licence and the exact file that was read.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SourceNote {
    pub name: String,
    pub address: String,
    pub licence: String,
    pub credit: String,
    pub sha256: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Provenance {
    /// The day the sources were collected, which names the version of the data.
    pub version: String,
    pub sources: Vec<SourceNote>,
}

struct Package {
    provenance: Provenance,
    geography: Geography,
}

codec!(SourceNote { name, address, licence, credit, sha256 });
codec!(Provenance { version, sources });
codec!(Package { provenance, geography });

#[derive(Debug, PartialEq, Eq)]
pub enum PackageError {
    NotAPackage,
    OtherVersion(u32),
    Damaged(String),
}

impl fmt::Display for PackageError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotAPackage => write!(f, "This file is not a Superpolitical data package."),
            Self::OtherVersion(version) => {
                write!(f, "This data package has format {version} and this program reads format {VERSION}.")
            }
            Self::Damaged(why) => write!(f, "The data package is damaged: {why}."),
        }
    }
}

impl std::error::Error for PackageError {}

impl From<DecodeError> for PackageError {
    fn from(error: DecodeError) -> Self {
        Self::Damaged(error.to_string())
    }
}

/// Writes the package. The same geography gives the same bytes.
pub fn write(geography: Geography, provenance: Provenance) -> std::io::Result<Vec<u8>> {
    let body = encode(&Package { provenance, geography });
    let mut out = MAGIC.to_vec();
    out.extend(VERSION.to_le_bytes());
    out.extend(Fingerprint::of(&body).0);
    out.extend(zstd::encode_all(body.as_slice(), 19)?);
    Ok(out)
}

/// Reads the package and says its fingerprint, which each game remembers.
pub fn read(bytes: &[u8]) -> Result<(Geography, Provenance, Fingerprint), PackageError> {
    let rest = bytes.strip_prefix(MAGIC).ok_or(PackageError::NotAPackage)?;
    let (version, rest) = rest.split_first_chunk::<4>().ok_or(PackageError::NotAPackage)?;
    let version = u32::from_le_bytes(*version);
    if version != VERSION {
        return Err(PackageError::OtherVersion(version));
    }
    let (promised, rest) = rest.split_first_chunk::<32>().ok_or(PackageError::NotAPackage)?;
    let mut body = Vec::new();
    let broken = |error: std::io::Error| PackageError::Damaged(error.to_string());
    zstd::Decoder::new(rest).map_err(broken)?.take(LARGEST).read_to_end(&mut body).map_err(broken)?;
    let fingerprint = Fingerprint::of(&body);
    if fingerprint.0 != *promised {
        return Err(PackageError::Damaged("its contents are not the ones it was made with".into()));
    }
    let package: Package = decode(&body)?;
    package.geography.check().map_err(|what| PackageError::Damaged(format!("wrong {what}")))?;
    Ok((package.geography, package.provenance, fingerprint))
}
