use pbb::{flr_resize_float_long, PartialByteBuffer};

#[test]
fn ReadFloat_FullFloat_CorrectValue() {
    let mut pbb = PartialByteBuffer::from_array(&[0x40, 0x49, 0x0F, 0xD0]);
    let value = pbb.read_float(8, 23);

    assert_eq!(value, 3.14159_f32);
    assert_eq!(pbb.read_pos(), 32);
}

#[test]
fn ReadFloat_MultipleFullFloats_CorrectValuesAndPositions() {
    let mut pbb = PartialByteBuffer::from_array(&[0x3F, 0x80, 0x00, 0x00, 0xBF, 0x80, 0x00, 0x00]);

    let first = pbb.read_float(8, 23);
    assert_eq!(first, 1.0_f32);
    assert_eq!(pbb.read_pos(), 32);

    let second = pbb.read_float(8, 23);
    assert_eq!(second, -1.0_f32);
    assert_eq!(pbb.read_pos(), 64);
}

#[test]
fn ReadFloat_PartialFloat_CorrectValue() {
    let mut pbb = PartialByteBuffer::from_array(&[0x3C, 0x00]);
    let value = pbb.read_float(4, 10);

    assert_eq!(value, 1.5_f32);
    assert_eq!(pbb.read_pos(), 15);
}

#[test]
fn ReadFloat_MultiplePartialFloats_CorrectValues() {
    let mut pbb = PartialByteBuffer::from_array(&[0x3C, 0x01, 0x70, 0x00, 0x00]);

    let first = pbb.read_float(4, 10);
    assert_eq!(first, 1.5_f32);
    assert_eq!(pbb.read_pos(), 15);

    let second = pbb.read_float(3, 21);
    assert_eq!(second, -1.5_f32);
    assert_eq!(pbb.read_pos(), 40);
}

#[test]
fn ReadFloat_ZeroBits_ReturnZero() {
    let mut pbb = PartialByteBuffer::new(2);
    let value = pbb.read_float(0, 0);
    assert_eq!(value, 0.0_f32);
    assert_eq!(pbb.read_pos(), 0);
}

#[test]
fn ReadFloat_ExceedBufferSize_ReturnZero() {
    let mut pbb = PartialByteBuffer::from_array(&[0x40, 0x49]);
    let value = pbb.read_float(8, 23);
    assert_eq!(value, 0.0_f32);
    assert_eq!(pbb.read_pos(), 0);
}

#[test]
fn ReadFloat_ExceedTypeSize_ReturnZero() {
    let mut pbb = PartialByteBuffer::from_array(&[0x40, 0x49, 0x0F, 0xD0]);
    let value = pbb.read_float(9, 24);
    assert_eq!(value, 0.0_f32);
    assert_eq!(pbb.read_pos(), 0);
}