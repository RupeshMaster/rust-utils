//! Bounded binary reading and byte-size formatting.

use std::fmt;

/// A failed bounded read.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReadError {
    /// The requested number of bytes was not available.
    UnexpectedEof {
        /// Number of bytes requested.
        needed: usize,
        /// Number of bytes remaining.
        remaining: usize,
    },
}

impl fmt::Display for ReadError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnexpectedEof { needed, remaining } => write!(
                formatter,
                "not enough bytes: requested {needed}, only {remaining} remaining"
            ),
        }
    }
}

impl std::error::Error for ReadError {}

/// A cursor over an immutable byte slice.
#[derive(Debug, Clone)]
pub struct ByteReader<'a> {
    bytes: &'a [u8],
    position: usize,
}

impl<'a> ByteReader<'a> {
    /// Create a reader positioned at the start of the input.
    pub const fn new(bytes: &'a [u8]) -> Self {
        Self { bytes, position: 0 }
    }

    /// Return the current cursor position.
    pub const fn position(&self) -> usize {
        self.position
    }

    /// Return the number of unread bytes.
    pub const fn remaining(&self) -> usize {
        self.bytes.len() - self.position
    }

    /// Return whether the input has been consumed.
    pub const fn is_empty(&self) -> bool {
        self.remaining() == 0
    }

    /// Return the next exact number of bytes without advancing the cursor.
    pub fn peek_bytes(&self, length: usize) -> Result<&'a [u8], ReadError> {
        let remaining = self.remaining();
        if length > remaining {
            return Err(ReadError::UnexpectedEof {
                needed: length,
                remaining,
            });
        }

        let end = self.position + length;
        Ok(&self.bytes[self.position..end])
    }

    /// Advance the cursor by an exact number of bytes.
    pub fn skip(&mut self, length: usize) -> Result<(), ReadError> {
        self.read_bytes(length).map(|_| ())
    }

    /// Read an exact number of bytes and advance the cursor.
    ///
    /// On failure, the cursor position is unchanged.
    pub fn read_bytes(&mut self, length: usize) -> Result<&'a [u8], ReadError> {
        let remaining = self.remaining();
        if length > remaining {
            return Err(ReadError::UnexpectedEof {
                needed: length,
                remaining,
            });
        }

        let start = self.position;
        let end = start + length;
        self.position = end;
        Ok(&self.bytes[start..end])
    }

    /// Read an array of exactly N bytes.
    pub fn read_array<const N: usize>(&mut self) -> Result<[u8; N], ReadError> {
        let slice = self.read_bytes(N)?;
        let mut output = [0_u8; N];
        output.copy_from_slice(slice);
        Ok(output)
    }

    /// Read one unsigned byte.
    pub fn read_u8(&mut self) -> Result<u8, ReadError> {
        Ok(self.read_array::<1>()?[0])
    }

    /// Read one signed byte.
    pub fn read_i8(&mut self) -> Result<i8, ReadError> {
        Ok(i8::from_ne_bytes(self.read_array()?))
    }

    /// Read an unsigned 16-bit little-endian integer.
    pub fn read_u16_le(&mut self) -> Result<u16, ReadError> {
        Ok(u16::from_le_bytes(self.read_array()?))
    }

    /// Read an unsigned 16-bit big-endian integer.
    pub fn read_u16_be(&mut self) -> Result<u16, ReadError> {
        Ok(u16::from_be_bytes(self.read_array()?))
    }

    /// Read a signed 16-bit little-endian integer.
    pub fn read_i16_le(&mut self) -> Result<i16, ReadError> {
        Ok(i16::from_le_bytes(self.read_array()?))
    }

    /// Read a signed 16-bit big-endian integer.
    pub fn read_i16_be(&mut self) -> Result<i16, ReadError> {
        Ok(i16::from_be_bytes(self.read_array()?))
    }

    /// Read an unsigned 32-bit little-endian integer.
    pub fn read_u32_le(&mut self) -> Result<u32, ReadError> {
        Ok(u32::from_le_bytes(self.read_array()?))
    }

    /// Read an unsigned 32-bit big-endian integer.
    pub fn read_u32_be(&mut self) -> Result<u32, ReadError> {
        Ok(u32::from_be_bytes(self.read_array()?))
    }

    /// Read a signed 32-bit little-endian integer.
    pub fn read_i32_le(&mut self) -> Result<i32, ReadError> {
        Ok(i32::from_le_bytes(self.read_array()?))
    }

    /// Read a signed 32-bit big-endian integer.
    pub fn read_i32_be(&mut self) -> Result<i32, ReadError> {
        Ok(i32::from_be_bytes(self.read_array()?))
    }

    /// Read an unsigned 64-bit little-endian integer.
    pub fn read_u64_le(&mut self) -> Result<u64, ReadError> {
        Ok(u64::from_le_bytes(self.read_array()?))
    }

    /// Read an unsigned 64-bit big-endian integer.
    pub fn read_u64_be(&mut self) -> Result<u64, ReadError> {
        Ok(u64::from_be_bytes(self.read_array()?))
    }

    /// Read a signed 64-bit little-endian integer.
    pub fn read_i64_le(&mut self) -> Result<i64, ReadError> {
        Ok(i64::from_le_bytes(self.read_array()?))
    }

    /// Read a signed 64-bit big-endian integer.
    pub fn read_i64_be(&mut self) -> Result<i64, ReadError> {
        Ok(i64::from_be_bytes(self.read_array()?))
    }

    /// Read an IEEE-754 32-bit float encoded in little-endian byte order.
    pub fn read_f32_le(&mut self) -> Result<f32, ReadError> {
        Ok(f32::from_le_bytes(self.read_array()?))
    }

    /// Read an IEEE-754 32-bit float encoded in big-endian byte order.
    pub fn read_f32_be(&mut self) -> Result<f32, ReadError> {
        Ok(f32::from_be_bytes(self.read_array()?))
    }

    /// Read an IEEE-754 64-bit float encoded in little-endian byte order.
    pub fn read_f64_le(&mut self) -> Result<f64, ReadError> {
        Ok(f64::from_le_bytes(self.read_array()?))
    }

    /// Read an IEEE-754 64-bit float encoded in big-endian byte order.
    pub fn read_f64_be(&mut self) -> Result<f64, ReadError> {
        Ok(f64::from_be_bytes(self.read_array()?))
    }
}

/// Unit system for human-readable byte counts.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ByteBase {
    /// SI units using powers of 1000 (kB, MB, GB).
    Decimal,
    /// IEC units using powers of 1024 (KiB, MiB, GiB).
    Binary,
}

/// Format a byte count using the selected unit system.
pub fn format_bytes(bytes: u64, base: ByteBase) -> String {
    let (radix, units): (f64, &[&str]) = match base {
        ByteBase::Decimal => (1_000.0, &["B", "kB", "MB", "GB", "TB", "PB", "EB"]),
        ByteBase::Binary => (1_024.0, &["B", "KiB", "MiB", "GiB", "TiB", "PiB", "EiB"]),
    };

    let mut value = bytes as f64;
    let mut unit = 0;
    while value >= radix && unit < units.len() - 1 {
        value /= radix;
        unit += 1;
    }

    if unit == 0 {
        format!("{bytes} B")
    } else {
        format!("{value:.1} {}", units[unit])
    }
}

/// Errors returned when parsing a human-readable byte count.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ParseBytesError {
    /// Input is empty.
    Empty,
    /// Numeric input is malformed or negative.
    InvalidNumber,
    /// Unit is not recognized.
    UnknownUnit,
    /// Unit belongs to the other unit system.
    UnitBaseMismatch,
    /// Value is not a whole number of bytes.
    FractionalByte,
    /// Value exceeds u64.
    Overflow,
}

impl fmt::Display for ParseBytesError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Empty => "byte count is empty",
            Self::InvalidNumber => "byte count has an invalid number",
            Self::UnknownUnit => "byte count has an unknown unit",
            Self::UnitBaseMismatch => "byte unit does not match the selected base",
            Self::FractionalByte => "byte count is not a whole number of bytes",
            Self::Overflow => "byte count exceeds u64",
        })
    }
}
impl std::error::Error for ParseBytesError {}

/// Parse a byte count using the selected SI (decimal) or IEC (binary) units.
///
/// Units are case-sensitive: decimal uses B/kB/MB/GB/TB/PB/EB and binary uses
/// B/KiB/MiB/GiB/TiB/PiB/EiB. Fractions are accepted only when they represent
/// an exact whole number of bytes.
///
/// # Examples
///
/// ```
/// use rsutil_bytes::{ByteBase, parse_bytes};
/// assert_eq!(parse_bytes("64 MiB", ByteBase::Binary), Ok(67_108_864));
/// assert_eq!(parse_bytes("2 GB", ByteBase::Decimal), Ok(2_000_000_000));
/// ```
pub fn parse_bytes(input: &str, base: ByteBase) -> Result<u64, ParseBytesError> {
    let (number, unit) = split_byte_count(input)?;
    let multiplier = byte_unit_multiplier(unit, base)?;
    let (whole, fraction) = parse_byte_number(number)?;
    let whole_bytes = whole
        .checked_mul(multiplier)
        .ok_or(ParseBytesError::Overflow)?;
    let fractional_bytes = fraction
        .map(|digits| parse_byte_fraction(digits, multiplier))
        .transpose()?
        .unwrap_or(0);
    let total = whole_bytes
        .checked_add(fractional_bytes)
        .ok_or(ParseBytesError::Overflow)?;
    u64::try_from(total).map_err(|_| ParseBytesError::Overflow)
}

fn split_byte_count(input: &str) -> Result<(&str, &str), ParseBytesError> {
    let input = input.trim();
    if input.is_empty() {
        return Err(ParseBytesError::Empty);
    }
    let split = input
        .find(|c: char| !c.is_ascii_digit() && c != '.')
        .unwrap_or(input.len());
    let (number, unit) = (&input[..split], input[split..].trim());
    if number.is_empty() || unit.is_empty() {
        return Err(ParseBytesError::InvalidNumber);
    }
    Ok((number, unit))
}

fn byte_unit_multiplier(unit: &str, base: ByteBase) -> Result<u128, ParseBytesError> {
    const DECIMAL: &[(&str, u128)] = &[
        ("B", 1),
        ("kB", 1_000),
        ("MB", 1_000_000),
        ("GB", 1_000_000_000),
        ("TB", 1_000_000_000_000),
        ("PB", 1_000_000_000_000_000),
        ("EB", 1_000_000_000_000_000_000),
    ];
    const BINARY: &[(&str, u128)] = &[
        ("B", 1),
        ("KiB", 1_024),
        ("MiB", 1_048_576),
        ("GiB", 1_073_741_824),
        ("TiB", 1_099_511_627_776),
        ("PiB", 1_125_899_906_842_624),
        ("EiB", 1_152_921_504_606_846_976),
    ];
    let units = match base {
        ByteBase::Decimal => DECIMAL,
        ByteBase::Binary => BINARY,
    };
    if let Some((_, multiplier)) = units.iter().find(|(candidate, _)| *candidate == unit) {
        return Ok(*multiplier);
    }
    let other = match base {
        ByteBase::Decimal => BINARY,
        ByteBase::Binary => DECIMAL,
    };
    if other.iter().any(|(candidate, _)| *candidate == unit) {
        Err(ParseBytesError::UnitBaseMismatch)
    } else {
        Err(ParseBytesError::UnknownUnit)
    }
}

fn parse_byte_number(number: &str) -> Result<(u128, Option<&str>), ParseBytesError> {
    let (whole, fraction) = match number.split_once('.') {
        Some((whole, fraction))
            if !whole.is_empty()
                && !fraction.is_empty()
                && whole.bytes().all(|b| b.is_ascii_digit())
                && fraction.bytes().all(|b| b.is_ascii_digit()) =>
        {
            (whole, Some(fraction))
        }
        Some(_) => return Err(ParseBytesError::InvalidNumber),
        None if number.bytes().all(|b| b.is_ascii_digit()) => (number, None),
        None => return Err(ParseBytesError::InvalidNumber),
    };
    let whole = whole
        .parse::<u128>()
        .map_err(|_| ParseBytesError::Overflow)?;
    Ok((whole, fraction))
}

fn parse_byte_fraction(digits: &str, multiplier: u128) -> Result<u128, ParseBytesError> {
    let exponent = u32::try_from(digits.len()).map_err(|_| ParseBytesError::Overflow)?;
    let denominator = 10_u128
        .checked_pow(exponent)
        .ok_or(ParseBytesError::Overflow)?;
    let numerator = digits
        .parse::<u128>()
        .map_err(|_| ParseBytesError::Overflow)?;
    let scaled = numerator
        .checked_mul(multiplier)
        .ok_or(ParseBytesError::Overflow)?;
    if scaled % denominator != 0 {
        return Err(ParseBytesError::FractionalByte);
    }
    Ok(scaled / denominator)
}

#[cfg(test)]
mod tests {
    use super::{ByteBase, ByteReader, ParseBytesError, ReadError, format_bytes, parse_bytes};

    #[test]
    fn reads_little_and_big_endian_values() {
        let mut reader = ByteReader::new(&[0x34, 0x12, 0x12, 0x34]);
        assert_eq!(reader.read_u16_le(), Ok(0x1234));
        assert_eq!(reader.read_u16_be(), Ok(0x1234));
        assert!(reader.is_empty());
    }

    #[test]
    fn reads_signed_and_floating_point_values() {
        let mut reader = ByteReader::new(&[
            0xff, 0x80, 0x00, 0x3f, 0x80, 0x00, 0x00, 0x3f, 0xf0, 0x00, 0x00, 0x00, 0x00, 0x00,
            0x00,
        ]);

        assert_eq!(reader.read_i8(), Ok(-1));
        assert_eq!(reader.read_i16_be(), Ok(i16::MIN));
        assert_eq!(reader.read_f32_be(), Ok(1.0));
        assert_eq!(reader.read_f64_be(), Ok(1.0));
    }

    #[test]
    fn peek_and_skip_preserve_bounded_cursor_semantics() {
        let mut reader = ByteReader::new(&[1, 2, 3, 4]);
        assert_eq!(reader.peek_bytes(2), Ok(&[1, 2][..]));
        assert_eq!(reader.position(), 0);
        reader.skip(2).expect("skip two bytes");
        assert_eq!(reader.position(), 2);
        assert_eq!(reader.read_u16_be(), Ok(0x0304));
        assert!(reader.is_empty());
        assert!(reader.peek_bytes(1).is_err());
    }

    #[test]
    fn failed_read_does_not_advance_cursor() {
        let mut reader = ByteReader::new(&[1, 2]);
        let result = reader.read_u32_le();
        assert_eq!(
            result,
            Err(ReadError::UnexpectedEof {
                needed: 4,
                remaining: 2,
            })
        );
        assert_eq!(reader.position(), 0);
    }

    #[test]
    fn parses_byte_counts_and_fractional_units_exactly() {
        assert_eq!(parse_bytes("64 MiB", ByteBase::Binary), Ok(67_108_864));
        assert_eq!(parse_bytes("2 GB", ByteBase::Decimal), Ok(2_000_000_000));
        assert_eq!(parse_bytes("1.5 KiB", ByteBase::Binary), Ok(1_536));
        assert_eq!(parse_bytes("0.001 kB", ByteBase::Decimal), Ok(1));
    }

    #[test]
    fn rejects_malformed_mismatched_fractional_and_overflowing_values() {
        assert_eq!(
            parse_bytes("", ByteBase::Binary),
            Err(ParseBytesError::Empty)
        );
        assert_eq!(
            parse_bytes("1 XB", ByteBase::Decimal),
            Err(ParseBytesError::UnknownUnit)
        );
        assert_eq!(
            parse_bytes("1 MiB", ByteBase::Decimal),
            Err(ParseBytesError::UnitBaseMismatch)
        );
        assert_eq!(
            parse_bytes("0.1 B", ByteBase::Decimal),
            Err(ParseBytesError::FractionalByte)
        );
        assert_eq!(
            parse_bytes("-1 B", ByteBase::Decimal),
            Err(ParseBytesError::InvalidNumber)
        );
        assert_eq!(
            parse_bytes("18446744073709551616 B", ByteBase::Decimal),
            Err(ParseBytesError::Overflow)
        );
    }

    #[test]
    fn formats_decimal_and_binary_units() {
        assert_eq!(format_bytes(1_500, ByteBase::Decimal), "1.5 kB");
        assert_eq!(format_bytes(1_536, ByteBase::Binary), "1.5 KiB");
    }
}
