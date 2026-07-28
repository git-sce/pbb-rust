use pbb::PartialByteBuffer;

#[test]
fn ReadInt64_FullInt64_CorrectValueAndCursorPositions() {
    let mut pbb = PartialByteBuffer::from_array(&[0x01, 0x22, 0x33, 0x44, 0x55, 0x66, 0x77, 0x88]);
    let value = pbb.read_int64(64);
    assert_eq!(value, 0x0122_3344_5566_7788i64);
    assert_eq!(pbb.read_pos(), 64);
}

#[test]
fn ReadInt64_MultipleFullInt64s_CorrectValuesAndCursorPositions() {
    let mut pbb = PartialByteBuffer::from_array(&[0x11, 0x22, 0x33, 0x44, 0x55, 0x66, 0x77, 0x88, 0x99, 0xAA, 0xBB, 0xCC, 0xDD, 0xEE, 0xFF, 0x00]);
    let first_value = pbb.read_int64(64);
    assert_eq!(first_value, 0x1122_3344_5566_7788i64);
    assert_eq!(pbb.read_pos(), 64);

    let second_value = pbb.read_int64(64);
    assert_eq!(second_value, 0x99AA_BBCC_DDEE_FF00u64 as i64);
    assert_eq!(pbb.read_pos(), 128);
}

#[test]
fn ReadInt64_PartialInt64_CorrectValuesAndSign() {
    let mut pbb = PartialByteBuffer::from_array(&[0b1110_0000, 0b0000_0000]);
    let value = pbb.read_int64(3);
    assert_eq!(value, -1);
    assert_eq!(pbb.read_pos(), 3);
}

#[test]
fn ReadInt64_MultiplePartialInt64s_CorrectValuesAndCursorPositions() {
    let mut pbb = PartialByteBuffer::from_array(&[0b1011_0101, 0b1100_1100, 0b1010_1010, 0b1111_0000, 0b1100_1100, 0b1010_1010, 0b1111_0000, 0b1011_0101]);
    let first_int = pbb.read_int64(17);
    assert_eq!(first_int, 0xFFFF_FFFF_FFFF_6B99u64 as i64);
    assert_eq!(pbb.read_pos(), 17);

    let second_int = pbb.read_int64(23);
    assert_eq!(second_int, 0x2AF0CCu64 as i64);
    assert_eq!(pbb.read_pos(), 40);

    let third_int = pbb.read_int64(13);
    assert_eq!(third_int, 0xFFFF_FFFF_FFFF_F55Eu64 as i64);
    assert_eq!(pbb.read_pos(), 53);
}

#[test]
fn ReadInt64_ZeroBitLength_ReturnsZero() {
    let mut pbb = PartialByteBuffer::from_array(&[0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF]);
    let value = pbb.read_int64(0);
    assert_eq!(value, 0);
    assert_eq!(pbb.read_pos(), 0);
}

#[test]
fn ReadInt64_ExceedTypeSize_ReturnsZero() {
    let mut pbb = PartialByteBuffer::from_array(&[0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF]);
    let value = pbb.read_int64(65);
    assert_eq!(value, 0);
    assert_eq!(pbb.read_pos(), 0);
}

#[test]
fn ReadInt64_ExceedBufferSize_ReturnsZero() {
    let mut pbb = PartialByteBuffer::from_array(&[0xFF]);
    let value1 = pbb.read_int64(6);
    assert_eq!(pbb.read_pos(), 6);

    let value2 = pbb.read_int64(3);
    assert_eq!(value2, 0);
    assert_eq!(pbb.read_pos(), 6);
}