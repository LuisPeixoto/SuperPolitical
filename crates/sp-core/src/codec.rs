//! How the state becomes bytes: little endian, fixed widths, in a fixed order. The same bytes are saved and fingerprinted.
//!
//! Reading treats the bytes as hostile: every length is checked against what is left before anything is reserved.

use std::fmt;

use sha2::{Digest, Sha256};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DecodeError {
    /// The data ended before what it promised.
    Short,
    /// A value that cannot be: what was being read.
    Invalid(&'static str),
    /// There is more data than expected.
    Leftover(usize),
}

impl fmt::Display for DecodeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Short => write!(f, "the data ends too early"),
            Self::Invalid(what) => write!(f, "the data has an invalid {what}"),
            Self::Leftover(bytes) => write!(f, "the data has {bytes} bytes too many"),
        }
    }
}

impl std::error::Error for DecodeError {}

#[derive(Default)]
pub struct Writer(Vec<u8>);

impl Writer {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn bytes(&mut self, bytes: &[u8]) {
        self.0.extend_from_slice(bytes);
    }

    pub fn finish(self) -> Vec<u8> {
        self.0
    }
}

pub struct Reader<'a>(&'a [u8]);

impl<'a> Reader<'a> {
    pub fn new(bytes: &'a [u8]) -> Self {
        Self(bytes)
    }

    pub fn take(&mut self, count: usize) -> Result<&'a [u8], DecodeError> {
        let (taken, rest) = self.0.split_at_checked(count).ok_or(DecodeError::Short)?;
        self.0 = rest;
        Ok(taken)
    }

    pub fn left(&self) -> usize {
        self.0.len()
    }

    /// Everything was understood and nothing is left.
    pub fn end(self) -> Result<(), DecodeError> {
        if self.0.is_empty() { Ok(()) } else { Err(DecodeError::Leftover(self.0.len())) }
    }
}

pub trait Encode {
    fn encode(&self, out: &mut Writer);
}

pub trait Decode: Sized {
    /// The fewest bytes one value can take, to refuse a list that promises more than there is.
    const LEAST: usize = 1;

    fn decode(from: &mut Reader<'_>) -> Result<Self, DecodeError>;
}

macro_rules! number {
    ($($type:ty),*) => {$(
        impl Encode for $type {
            fn encode(&self, out: &mut Writer) {
                out.bytes(&self.to_le_bytes());
            }
        }

        impl Decode for $type {
            const LEAST: usize = size_of::<$type>();

            fn decode(from: &mut Reader<'_>) -> Result<Self, DecodeError> {
                let bytes = from.take(size_of::<$type>())?;
                Ok(<$type>::from_le_bytes(bytes.try_into().map_err(|_| DecodeError::Short)?))
            }
        }
    )*};
}
number!(u8, u16, u32, u64, i16, i32);

/// No amount of the game gets near it: it is more than a hundred times what the largest country makes in a year. A damaged or a dishonest file
/// can say more, and the rules, which add and multiply these numbers, would not hold it.
const FARTHEST: i64 = 1 << 58;

impl Encode for i64 {
    fn encode(&self, out: &mut Writer) {
        debug_assert!(self.unsigned_abs() <= FARTHEST.unsigned_abs(), "{self} is too much for a file");
        out.bytes(&self.to_le_bytes());
    }
}

impl Decode for i64 {
    const LEAST: usize = 8;

    fn decode(from: &mut Reader<'_>) -> Result<Self, DecodeError> {
        let value = u64::decode(from)?.cast_signed();
        if value.unsigned_abs() <= FARTHEST.unsigned_abs() { Ok(value) } else { Err(DecodeError::Invalid("amount")) }
    }
}

impl Encode for bool {
    fn encode(&self, out: &mut Writer) {
        u8::from(*self).encode(out);
    }
}

impl Decode for bool {
    fn decode(from: &mut Reader<'_>) -> Result<Self, DecodeError> {
        match u8::decode(from)? {
            0 => Ok(false),
            1 => Ok(true),
            _ => Err(DecodeError::Invalid("yes or no")),
        }
    }
}

impl<T: Encode> Encode for [T] {
    fn encode(&self, out: &mut Writer) {
        (self.len() as u64).encode(out);
        for item in self {
            item.encode(out);
        }
    }
}

impl<T: Encode> Encode for Vec<T> {
    fn encode(&self, out: &mut Writer) {
        self.as_slice().encode(out);
    }
}

impl<T: Decode> Decode for Vec<T> {
    const LEAST: usize = 8;

    fn decode(from: &mut Reader<'_>) -> Result<Self, DecodeError> {
        let count = usize::try_from(u64::decode(from)?).map_err(|_| DecodeError::Invalid("length"))?;
        if count > from.left() / T::LEAST.max(1) {
            return Err(DecodeError::Short);
        }
        (0..count).map(|_| T::decode(from)).collect()
    }
}

impl<T: Encode> Encode for Option<T> {
    fn encode(&self, out: &mut Writer) {
        self.is_some().encode(out);
        if let Some(value) = self {
            value.encode(out);
        }
    }
}

impl<T: Decode> Decode for Option<T> {
    fn decode(from: &mut Reader<'_>) -> Result<Self, DecodeError> {
        if bool::decode(from)? { T::decode(from).map(Some) } else { Ok(None) }
    }
}

impl Encode for str {
    fn encode(&self, out: &mut Writer) {
        self.as_bytes().encode(out);
    }
}

impl Encode for String {
    fn encode(&self, out: &mut Writer) {
        self.as_str().encode(out);
    }
}

/// A list whose length never changes, so it is not written.
impl<T: Encode, const N: usize> Encode for [T; N] {
    fn encode(&self, out: &mut Writer) {
        self.iter().for_each(|item| item.encode(out));
    }
}

impl<T: Decode, const N: usize> Decode for [T; N] {
    const LEAST: usize = T::LEAST * N;

    fn decode(from: &mut Reader<'_>) -> Result<Self, DecodeError> {
        let items = (0..N).map(|_| T::decode(from)).collect::<Result<Vec<_>, _>>()?;
        items.try_into().map_err(|_| DecodeError::Short)
    }
}

impl<A: Encode, B: Encode> Encode for (A, B) {
    fn encode(&self, out: &mut Writer) {
        self.0.encode(out);
        self.1.encode(out);
    }
}

impl<A: Decode, B: Decode> Decode for (A, B) {
    const LEAST: usize = A::LEAST + B::LEAST;

    fn decode(from: &mut Reader<'_>) -> Result<Self, DecodeError> {
        Ok((A::decode(from)?, B::decode(from)?))
    }
}

impl Decode for String {
    const LEAST: usize = 8;

    fn decode(from: &mut Reader<'_>) -> Result<Self, DecodeError> {
        let count = usize::try_from(u64::decode(from)?).map_err(|_| DecodeError::Invalid("length"))?;
        String::from_utf8(from.take(count)?.to_vec()).map_err(|_| DecodeError::Invalid("text"))
    }
}

/// Encodes and decodes a struct field by field, in the order written.
#[macro_export]
macro_rules! codec {
    ($name:ident { $($field:ident),* $(,)? }) => {
        impl $crate::codec::Encode for $name {
            fn encode(&self, out: &mut $crate::codec::Writer) {
                $($crate::codec::Encode::encode(&self.$field, out);)*
            }
        }

        impl $crate::codec::Decode for $name {
            fn decode(from: &mut $crate::codec::Reader<'_>) -> ::std::result::Result<Self, $crate::codec::DecodeError> {
                Ok(Self { $($field: $crate::codec::Decode::decode(from)?),* })
            }
        }
    };
}

pub fn encode<T: Encode + ?Sized>(value: &T) -> Vec<u8> {
    let mut out = Writer::new();
    value.encode(&mut out);
    out.finish()
}

pub fn decode<T: Decode>(bytes: &[u8]) -> Result<T, DecodeError> {
    let mut from = Reader::new(bytes);
    let value = T::decode(&mut from)?;
    from.end()?;
    Ok(value)
}

/// SHA-256 of some bytes. Two worlds with the same fingerprint are the same world.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct Fingerprint(pub [u8; 32]);

impl Fingerprint {
    pub fn of(bytes: &[u8]) -> Self {
        Self(Sha256::digest(bytes).into())
    }
}

impl fmt::Display for Fingerprint {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.iter().try_for_each(|byte| write!(f, "{byte:02x}"))
    }
}

impl fmt::Debug for Fingerprint {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(self, f)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Debug, PartialEq)]
    struct Sample {
        name: String,
        numbers: Vec<i64>,
        maybe: Option<u16>,
        yes: bool,
    }
    codec!(Sample { name, numbers, maybe, yes });

    fn sample() -> Sample {
        Sample { name: "Zabelê".into(), numbers: vec![-1, 0, FARTHEST], maybe: Some(7), yes: true }
    }

    #[test]
    fn what_is_written_is_read_back() {
        assert_eq!(decode::<Sample>(&encode(&sample())), Ok(sample()));
    }

    #[test]
    fn the_bytes_do_not_depend_on_the_machine() {
        assert_eq!(encode(&0x0102_0304_u32), [4, 3, 2, 1]);
        assert_eq!(encode("é"), [2, 0, 0, 0, 0, 0, 0, 0, 0xc3, 0xa9]);
    }

    #[test]
    fn damaged_data_is_an_error_and_never_a_panic() {
        let good = encode(&sample());
        for cut in 0..good.len() {
            assert!(decode::<Sample>(&good[..cut]).is_err(), "cut at {cut}");
        }
        for at in 0..good.len() {
            for bit in 0..8 {
                let mut bad = good.clone();
                bad[at] ^= 1 << bit;
                let _ = decode::<Sample>(&bad);
            }
        }
        let mut long = good;
        long.push(0);
        assert_eq!(decode::<Sample>(&long), Err(DecodeError::Leftover(1)));
    }

    #[test]
    fn a_list_cannot_promise_more_than_there_is() {
        assert_eq!(decode::<Vec<u64>>(&encode(&u64::MAX)), Err(DecodeError::Short));
        assert_eq!(decode::<Vec<u64>>(&encode(&(1u64 << 40))), Err(DecodeError::Short));
    }
}
