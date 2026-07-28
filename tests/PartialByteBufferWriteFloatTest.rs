use pbb::{flr_resize_float_single, PartialByteBuffer};
use rand::Rng;

#[test]
fn WriteFloat_FullFloat_CorrectBufferContent() {
    let mut pbb = PartialByteBuffer::new(4);
    pbb.write_float(3.14159_f32, 8, 23);

    assert_eq!(pbb.buffer(), &[0x40, 0x49, 0x0F, 0xD0]);
    assert_eq!(pbb.write_pos(), 32);
}

#[test]
fn WriteFloat_MultipleFloats_CorrectBufferContentAndPositions() {
    let mut pbb = PartialByteBuffer::new(8);

    pbb.write_float(1.0_f32, 8, 23); // 0x3F800000
    assert_eq!(pbb.buffer()[..4], [0x3F, 0x80, 0x00, 0x00]);
    assert_eq!(pbb.write_pos(), 32);

    pbb.write_float(-1.0_f32, 8, 23); // 0xBF800000
    assert_eq!(pbb.buffer(), &[0x3F, 0x80, 0x00, 0x00, 0xBF, 0x80, 0x00, 0x00]);
    assert_eq!(pbb.write_pos(), 64);
}

#[test]
fn WriteFloat_PartialFloat_CorrectBufferContent() {
    let mut pbb = PartialByteBuffer::new(2);
    pbb.write_float(1.5_f32, 4, 10);

    assert_eq!(pbb.buffer(), &[0x3C, 0x00]);
    assert_eq!(pbb.write_pos(), 15);
}

#[test]
fn WriteFloat_MultiplePartialFloats_CorrectBufferContent() {
    let mut pbb = PartialByteBuffer::new(5);
    pbb.write_float(1.5_f32, 4, 10);
    assert_eq!(pbb.buffer(), &[0x3C, 0x00, 0x00, 0x00, 0x00]);
    assert_eq!(pbb.write_pos(), 15);

    pbb.write_float(-1.5_f32, 3, 21);
    assert_eq!(pbb.buffer(), &[0x3C, 0x01, 0x70, 0x00, 0x00]);
    assert_eq!(pbb.write_pos(), 40);
}
