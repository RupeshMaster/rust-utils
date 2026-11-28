# byte-tools

Small primitives for reading binary data with explicit bounds and formatting byte counts.

## Usage

~~~rust
use byte_tools::{ByteBase, ByteReader, format_bytes};

let bytes = [0x34, 0x12, 0x12, 0x34];
let mut reader = ByteReader::new(&bytes);
let first = reader.read_u16_le()?;
let second = reader.read_u16_be()?;

assert_eq!(first, 0x1234);
assert_eq!(second, 0x1234);
assert_eq!(format_bytes(1_536, ByteBase::Binary), "1.5 KiB");
# Ok::<(), byte_tools::ReadError>(())
~~~

The reader does not advance when a requested read would exceed the available input.

MSRV: Rust 1.95. Version: 0.1.0. License: Apache-2.0.
