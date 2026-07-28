use rand::Rng;
use pbb::PartialByteBuffer;

#[test]
fn Create_CorrectAllocationAndCursors() {
    let pbb = PartialByteBuffer::new(10);
    assert_eq!(pbb.capacity(), 10);
    assert_eq!(pbb.write_pos(), 0);
    assert_eq!(pbb.read_pos(), 0);
}

#[test]
fn Create_ZeroCapacity_NothingAllocated() {
    let pbb = PartialByteBuffer::new(0);
    assert_eq!(pbb.capacity(), 0);
}

#[test]
fn FromArray_FewElements_CorrectAllocationAndCursors() {
    let pbb = PartialByteBuffer::from_array(&[0x12, 0x34, 0x56, 0x78]);
    
    assert_eq!(pbb.capacity(), 4);
    assert_eq!(pbb.write_pos(), 32);
    assert_eq!(pbb.read_pos(), 0);
    assert_eq!(pbb.buffer(), &[0x12, 0x34, 0x56, 0x78]);
}

#[test]
fn FromArray_EmptyArray_NothingAllocated() {
    let pbb = PartialByteBuffer::from_array(&[]);
    assert_eq!(pbb.capacity(), 0);
    assert_eq!(pbb.write_pos(), 0);
    assert_eq!(pbb.read_pos(), 0);
}
