use rsutil_bytes::{ByteBase, ByteReader, format_bytes};

#[test]
fn zero_length_reads_and_peeks_do_not_advance_the_cursor() {
    let mut reader = ByteReader::new(&[1, 2, 3]);
    assert_eq!(reader.peek_bytes(0), Ok(&[][..]));
    assert_eq!(reader.read_bytes(0), Ok(&[][..]));
    assert_eq!(reader.position(), 0);
    assert_eq!(reader.remaining(), 3);
}

#[test]
fn formats_large_counts_without_panicking() {
    assert_eq!(format_bytes(u64::MAX, ByteBase::Decimal), "18.4 EB");
    assert_eq!(format_bytes(u64::MAX, ByteBase::Binary), "16.0 EiB");
}
