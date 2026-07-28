use pbb::PartialByteBuffer;
use rand::Rng;

#[test]
fn WriteByte_FullByte_CorrectValue() {
    let mut pbb = PartialByteBuffer::new(2);
    pbb.write_int8(0x42, 8);
    assert_eq!(pbb.buffer()[0], 0x42);
    assert_eq!(pbb.write_pos(), 8);
}

#[test]
fn WriteByte_MultipleFullBytes_CorrectValues() {
    let mut pbb = PartialByteBuffer::new(2);
    pbb.write_int8(0x11, 8);
    pbb.write_int8(0x22, 8);
    assert_eq!(pbb.buffer()[0], 0x11);
    assert_eq!(pbb.buffer()[1], 0x22);
    assert_eq!(pbb.write_pos(), 16);
}

#[test]
fn WriteByte_PartialByte_CorrectBufferValues() {
    let mut pbb = PartialByteBuffer::new(2);
    pbb.write_int8(0b101, 3);
    assert_eq!(pbb.buffer()[0], 0b1010_0000);
    assert_eq!(pbb.write_pos(), 3);
}

#[test]
fn WriteByte_MultiplePartialBytes_CorrectBufferValues() {
    let mut pbb = PartialByteBuffer::new(2);
    pbb.write_int8(0b101, 3);
    assert_eq!(pbb.buffer()[0], 0b1010_0000);
    assert_eq!(pbb.write_pos(), 3);

    pbb.write_int8(0b010_0110, 7);
    assert_eq!(pbb.buffer()[0], 0b1010_1001);
    assert_eq!(pbb.buffer()[1], 0b1000_0000);
    assert_eq!(pbb.write_pos(), 10);
}

#[test]
fn WriteByte_InvalidBitLength_DoNothing() {
    let mut pbb = PartialByteBuffer::new(2);
    pbb.write_int8(0x7D , 0);
    assert_eq!(pbb.buffer()[0], 0);
    assert_eq!(pbb.write_pos(), 0);
    assert_eq!(pbb.capacity(), 2);

    pbb.write_int8(0x7D, 9);
    assert_eq!(pbb.buffer()[0], 0);
    assert_eq!(pbb.write_pos(), 0);
    assert_eq!(pbb.capacity(), 2);
}
