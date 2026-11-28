# rsutil-bytes

Small primitives for reading binary data with explicit bounds, converting integer and floating-point values in either byte order, and formatting byte counts.

## Install

~~~toml
[dependencies]
rsutil-bytes = "0.1.0"
~~~

## Usage

~~~rust
use rsutil_bytes::{ByteBase, ByteReader, format_bytes};

let bytes = [0x34, 0x12, 0x12, 0x34];
let mut reader = ByteReader::new(&bytes);
let first = reader.read_u16_le()?;
let second = reader.read_u16_be()?;

assert_eq!(first, 0x1234);
assert_eq!(second, 0x1234);
assert_eq!(format_bytes(1_536, ByteBase::Binary), "1.5 KiB");
# Ok::<(), rsutil_bytes::ReadError>(())
~~~

The reader also supports signed integers, IEEE-754 floats, peeking without advancing, and skipping a bounded number of bytes. A failed operation never advances the cursor.

MSRV: Rust 1.95. Version: 0.1.0. License: Apache-2.0.
