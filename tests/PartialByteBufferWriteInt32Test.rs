use pbb::PartialByteBuffer;
use rand::Rng;

#[test]
fn WriteInt32_FullInt32_CorrectBufferContent() {
    let mut pbb = PartialByteBuffer::new(4);
    pbb.write_int32(0x11223344, 32);

    assert_eq!(pbb.buffer(), &[0x11, 0x22, 0x33, 0x44]);
    assert_eq!(pbb.write_pos(), 32);
    assert_eq!(pbb.capacity(), 4);
}

#[test]
fn WriteInt32_MultipleFullInt32s_CorrectBufferContentAndPositions() {
    let mut pbb = PartialByteBuffer::new(8);

    pbb.write_int32(0x11223344, 32);
    pbb.write_int32(0x55667788, 32);

    assert_eq!(pbb.buffer(), &[0x11, 0x22, 0x33, 0x44, 0x55, 0x66, 0x77, 0x88]);
    assert_eq!(pbb.write_pos(), 64);
    assert_eq!(pbb.capacity(), 8);
}

#[test]
fn WriteInt32_PartialInt32_CorrectBufferContent() {
    let mut pbb = PartialByteBuffer::new(4);
    pbb.write_int32(0xABC, 12);

    assert_eq!(pbb.buffer()[0], 0xAB);
    assert_eq!(pbb.buffer()[1], 0xC0);
    assert_eq!(pbb.write_pos(), 12);
}

#[test]
fn WriteInt32_MultiplePartialInt32s_CorrectBufferContent() {
    let mut pbb = PartialByteBuffer::new(2);
    pbb.write_int32(0xABC, 11);
    pbb.write_int32(0xABC, 3);

    assert_eq!(pbb.buffer(), &[0x57, 0x90]);
    assert_eq!(pbb.write_pos(), 14);
}

#[test]
fn WriteInt32_InvalidBitLength_DoNothing() {
    let mut pbb = PartialByteBuffer::new(2);

    pbb.write_int32(0x12345678, 0);
    assert_eq!(pbb.buffer()[0], 0);
    assert_eq!(pbb.write_pos(), 0);
    assert_eq!(pbb.capacity(), 2);

    pbb.write_int32(0x12345678, 33);
    assert_eq!(pbb.buffer()[0], 0);
    assert_eq!(pbb.write_pos(), 0);
    assert_eq!(pbb.capacity(), 2);
}
