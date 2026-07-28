use pbb::PartialByteBuffer;

#[test]
fn ReadByte_FullInt8_CorrectValueAndCursorPositions() {
    let mut pbb = PartialByteBuffer::from_array(&[0xAB]);
    let byte = pbb.read_int8(8);
    assert_eq!(byte, 0xABu8 as i8);
    assert_eq!(pbb.read_pos(), 8);
}

#[test]
fn ReadByte_MultipleFullInt8s_CorrectValueAndCursorPositions() {
    let mut pbb = PartialByteBuffer::from_array(&[0xAB, 0xCD]);
    let byte1 = pbb.read_int8(8);
    assert_eq!(byte1, 0xABu8 as i8);
    assert_eq!(pbb.read_pos(), 8);
    let byte2 = pbb.read_int8(8);
    assert_eq!(byte2, 0xCDu8 as i8);
    assert_eq!(pbb.read_pos(), 16);
}

#[test]
fn ReadByte_PartialInt8_CorrectValuesAndSign() {
    let mut pbb = PartialByteBuffer::from_array(&[0b1010_0000]);
    let byte = pbb.read_int8(3);
    assert_eq!(byte, 0xFDu8 as i8);
    assert_eq!(pbb.read_pos(), 3);
}

#[test]
fn ReadByte_MultiplePartialInt8s_CorrectValuesAndCursorPositions() {
    let mut pbb = PartialByteBuffer::from_array(&[0b1011_0101, 0b0111_1000]);
    let value1 = pbb.read_int8(3);
    assert_eq!(value1, 0xFDu8 as i8);
    assert_eq!(pbb.read_pos(), 3);

    let value2 = pbb.read_int8(6);
    assert_eq!(value2, 0xEAu8 as i8);
    assert_eq!(pbb.read_pos(), 9);

    let value3 = pbb.read_int8(6);
    assert_eq!(value3, 0xFCu8 as i8);
    assert_eq!(pbb.read_pos(), 15);
}

#[test]
fn ReadByte_ZeroBits_ReturnZero() {
    let mut pbb = PartialByteBuffer::from_array(&[0xFF]);
    let value1 = pbb.read_int8(0);
    assert_eq!(value1, 0);
    assert_eq!(pbb.read_pos(), 0);
}

#[test]
fn ReadByte_ExceedTypeSize_ReturnZero() {
    let mut pbb = PartialByteBuffer::from_array(&[0xFF]);
    let value = pbb.read_int8(9);
    assert_eq!(value, 0);
    assert_eq!(pbb.read_pos(), 0);
}

#[test]
fn ReadByte_ExceedBufferSize_ReturnZero() {
    let mut pbb = PartialByteBuffer::from_array(&[0xFF]);
    let value1 = pbb.read_int8(6);
    assert_eq!(pbb.read_pos(), 6);

    let value2 = pbb.read_int8(3);
    assert_eq!(value2, 0);
    assert_eq!(pbb.read_pos(), 6);
}
