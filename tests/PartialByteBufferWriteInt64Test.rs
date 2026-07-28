use pbb::PartialByteBuffer;
use rand::Rng;

#[test]
fn WriteInt64_FullInt64_CorrectBufferContent() {
    let mut pbb = PartialByteBuffer::new(8);
    pbb.write_int64(0x1122334455667788, 64);

    assert_eq!(pbb.buffer(), &[0x11, 0x22, 0x33, 0x44, 0x55, 0x66, 0x77, 0x88]);
    assert_eq!(pbb.write_pos(), 64);
    assert_eq!(pbb.capacity(), 8);
}

#[test]
fn WriteInt64_MultipleFullInt64s_CorrectBufferContentAndPositions() {
    let mut pbb = PartialByteBuffer::new(16);

    pbb.write_int64(0x1122334455667788, 64);
    pbb.write_int64(0x00AABBCCDDEEFF00, 64);

    assert_eq!(pbb.buffer(), &[0x11, 0x22, 0x33, 0x44, 0x55, 0x66, 0x77, 0x88, 0x00, 0xAA, 0xBB, 0xCC, 0xDD, 0xEE, 0xFF, 0x00]);
    assert_eq!(pbb.write_pos(), 128);
    assert_eq!(pbb.capacity(), 16);
}

#[test]
fn WriteInt64_PartialInt64_Below32Bits_CorrectBufferContent() {
    let mut pbb = PartialByteBuffer::new(3);
    pbb.write_int64(0x00FF_FFFF_FFAB_CDEF, 23);

    assert_eq!(pbb.buffer(), &[0x57, 0x9B, 0xDE]);
    assert_eq!(pbb.write_pos(), 23);
}

#[test]
fn WriteInt64_PartialInt64_Above32Bits_CorrectBufferContent() {
    let mut pbb = PartialByteBuffer::new(6);
    pbb.write_int64(0x123456789A, 41);

    assert_eq!(pbb.buffer(), &[0x09, 0x1A, 0x2B, 0x3C, 0x4D, 0x00]);
    assert_eq!(pbb.write_pos(), 41);
}

#[test]
fn WriteInt64_TooSmallBitLength_DoNothing() {
    let mut pbb = PartialByteBuffer::new(8);
    pbb.write_int64(0x003456789ABCDEF0, 0);

    assert_eq!(pbb.buffer()[0], 0);
    assert_eq!(pbb.write_pos(), 0);
    assert_eq!(pbb.capacity(), 8);
}

#[test]
fn WriteInt64_TooLargeBitLength_DoNothing() {
    let mut pbb = PartialByteBuffer::new(8);
    pbb.write_int64(0x00123456789ABCDE, 65);

    assert_eq!(pbb.buffer()[0], 0);
    assert_eq!(pbb.write_pos(), 0);
    assert_eq!(pbb.capacity(), 8);
}
