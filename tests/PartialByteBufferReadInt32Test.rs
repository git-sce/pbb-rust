use pbb::PartialByteBuffer;

#[test]
fn ReadInt32_FullInt32_CorrectValueAndCursorPositions() {
    let mut pbb = PartialByteBuffer::from_array(&[0x7F, 0x34, 0x56, 0x78]);
    let value = pbb.read_int32(32);
    assert_eq!(value, 0x7F34_5678u32 as i32);
    assert_eq!(pbb.read_pos(), 32);
}

#[test]
fn ReadInt32_MultipleFullInt32s_CorrectValuesAndCursorPositions() {
    let mut pbb = PartialByteBuffer::from_array(&[0x12, 0x34, 0x56, 0x78, 0x9A, 0xBC, 0xDE, 0xF0]);
    let first_value = pbb.read_int32(32);
    assert_eq!(first_value, 0x1234_5678i32);
    assert_eq!(pbb.read_pos(), 32);

    let second_value = pbb.read_int32(32);
    assert_eq!(second_value, 0x9ABC_DEF0u32 as i32);
    assert_eq!(pbb.read_pos(), 64);
}

#[test]
fn ReadInt32_PartialInt32_CorrectValuesAndSign() {
    let mut pbb = PartialByteBuffer::from_array(&[0b1011_0000, 0b0000_0000]);
    let value = pbb.read_int32(3);
    assert_eq!(value, -3);
    assert_eq!(pbb.read_pos(), 3);
}

#[test]
fn ReadInt32_MultiplePartialInt32s_CorrectValuesAndCursorPositions() {
    let mut pbb = PartialByteBuffer::from_array(&[0b1011_0101, 0b1100_1100, 0b1010_1010, 0b1111_0000]);
    let first_int32 = pbb.read_int32(9);
    assert_eq!(first_int32, 0xFFFF_FF6B_u32 as i32);
    assert_eq!(pbb.read_pos(), 9);

    let second_int32 = pbb.read_int32(13);
    assert_eq!(second_int32, 0xFFFF_F32A_u32 as i32);
    assert_eq!(pbb.read_pos(), 22);

    let third_int32 = pbb.read_int32(3);
    assert_eq!(third_int32, 0xFFFF_FFFD_u32 as i32);
    assert_eq!(pbb.read_pos(), 25);
}

#[test]
fn ReadInt32_ZeroBits_ReturnsZero() {
    let mut pbb = PartialByteBuffer::from_array(&[0xFF]);
    let value = pbb.read_int32(0);
    assert_eq!(value, 0);
    assert_eq!(pbb.read_pos(), 0);
}

#[test]
fn ReadInt32_ExceedTypeSize_ReturnsZero() {
    let mut pbb = PartialByteBuffer::from_array(&[0xFF]);
    let value = pbb.read_int32(33);
    assert_eq!(value, 0);
    assert_eq!(pbb.read_pos(), 0);
}

#[test]
fn ReadInt32_ExceedBufferSize_ReturnsZero() {
    let mut pbb = PartialByteBuffer::from_array(&[0xFF]);
    let value1 = pbb.read_int32(6);
    assert_eq!(pbb.read_pos(), 6);

    let value2 = pbb.read_int32(3);
    assert_eq!(value2, 0);
    assert_eq!(pbb.read_pos(), 6);
}