use pbb::PartialByteBuffer;

#[test]
fn GetLength_EmptyBuffer_ZeroLength() {
    let pbb = PartialByteBuffer::new(4);
    assert_eq!(pbb.get_length(), 0);
}

#[test]
fn GetLength_BufferChangedWithoutExceedingCapacity_CorrectLength() {
    let mut pbb = PartialByteBuffer::new(4);
    pbb.write_int8(0x11, 8);
    pbb.write_int8(0x22, 8);
    assert_eq!(pbb.capacity(), 4);
    assert_eq!(pbb.get_length(), 2);
}

#[test]
fn GetLength_BufferChangedExceedingCapacity_CorrectLength() {
    let mut pbb = PartialByteBuffer::new(2);
    pbb.write_int8(0x11, 8);
    pbb.write_int32(0x22334455, 32);
    assert_eq!(pbb.get_length(), 5);
}

#[test]
fn GetLength_WritePartialBytes_CorrectLength() {
    let mut pbb = PartialByteBuffer::new(2);
    pbb.write_int8(0b101, 3);
    assert_eq!(pbb.get_length(), 1);
}
