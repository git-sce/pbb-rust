#![cfg(feature = "capexp_2")]

use pbb::PartialByteBuffer;

#[test]
fn WriteByte_ExceedCapacityOnce_BufferGrowsCorrectly() {
    let mut pbb = PartialByteBuffer::new(2);
    pbb.write_int8(0x11, 8);
    pbb.write_int8(0x22, 8);
    pbb.write_int8(0x33, 8);

    assert_eq!(pbb.buffer()[0], 0x11);
    assert_eq!(pbb.buffer()[1], 0x22);
    assert_eq!(pbb.buffer()[2], 0x33);
    assert_eq!(pbb.write_pos(), 24);
    assert_eq!(pbb.capacity(), 4);
}

#[test]
fn WriteByte_ExceedCapacityTwice_BufferGrowsCorrectly() {
    let mut pbb = PartialByteBuffer::new(2);
    pbb.write_int8(0x11, 8);
    pbb.write_int8(0x22, 8);
    pbb.write_int8(0x33, 8);
    pbb.write_int8(0x44, 8);
    pbb.write_int8(0x55, 8);

    assert_eq!(pbb.buffer()[3], 0x44);
    assert_eq!(pbb.buffer()[4], 0x55);
    assert_eq!(pbb.write_pos(), 40);
    assert_eq!(pbb.capacity(), 8);
}

#[test]
fn WriteInt_ExceedCapacityOnce_BufferGrowsCorrectly() {
    let mut pbb = PartialByteBuffer::new(2);
    pbb.write_int32(0x11223344, 32);

    assert_eq!(pbb.buffer()[0], 0x11);
    assert_eq!(pbb.buffer()[1], 0x22);
    assert_eq!(pbb.buffer()[2], 0x33);
    assert_eq!(pbb.buffer()[3], 0x44);
    assert_eq!(pbb.capacity(), 4);
    assert_eq!(pbb.write_pos(), 32);
}

#[test]
fn PutPartialByteThenPartialInt_ExceedCapacity_CorrectBufferValuesAndCapacity() {
    let mut pbb = PartialByteBuffer::new(2);
    pbb.write_int8(0b10100, 5);
    pbb.write_int32(0b101010111101, 12);

    assert_eq!(pbb.buffer()[0], 0b1010_0101);
    assert_eq!(pbb.buffer()[1], 0b0101_1110);
    assert_eq!(pbb.buffer()[2], 0b1000_0000);
    assert_eq!(pbb.write_pos(), 17);
    assert_eq!(pbb.capacity(), 4);
}

#[test]
fn WriteByteThenInt_ExceedCapacityTwiceAtOnce_CorrectBufferCapacity() {
    let mut pbb = PartialByteBuffer::new(2);
    pbb.write_int8(0x11, 8);
    pbb.write_int32(0x22334455, 32);
    assert_eq!(pbb.capacity(), 10);
}

#[test]
fn WriteByte_ExactlyAtCapacity_NoGrowthYet() {
    let mut pbb = PartialByteBuffer::new(2);
    pbb.write_int8(0xAAu8 as i8, 8);
    pbb.write_int8(0xBBu8 as i8, 8);

    assert_eq!(pbb.buffer()[0], 0xAA);
    assert_eq!(pbb.buffer()[1], 0xBB);
    assert_eq!(pbb.write_pos(), 16);
    assert_eq!(pbb.capacity(), 2);
}

#[test]
fn WritePartialByte_AtMaxCap_GrowsAndPreservesData() {
    let mut pbb = PartialByteBuffer::new(2);
    pbb.write_int8(0xFFu8 as i8, 8);
    pbb.write_int8(0xF0u8 as i8, 8);
    pbb.write_int8(0b1010, 4);

    assert_eq!(pbb.buffer()[0], 0xFF);
    assert_eq!(pbb.buffer()[1], 0xF0);
    assert_eq!(pbb.buffer()[2], 0xA0);
    assert_eq!(pbb.write_pos(), 20);
    assert_eq!(pbb.capacity(), 4);
}

#[test]
fn WriteInt_PartialBytesWithinCap_CapMaintained() {
    let mut pbb = PartialByteBuffer::new(4);
    pbb.write_int8(0b10101, 5);
    pbb.write_int32(0xABCDEF, 24);

    assert_eq!(pbb.buffer(), &[0b1010_1101, 0b0101_1110, 0b0110_1111, 0b0111_1000]);
    assert_eq!(pbb.write_pos(), 29);
    assert_eq!(pbb.capacity(), 4);
}

#[test]
fn WriteFullBytes_WriteMultipleTimes_CorrectFinalCapacity() {
    let mut pbb = PartialByteBuffer::new(2);
    for i in 0..16u8 {
        pbb.write_int8((i + 1) as i8, 8);
    }

    for i in 0..16u8 {
        assert_eq!(pbb.buffer()[i as usize], i + 1);
    }
    assert_eq!(pbb.write_pos(), 128);
    assert_eq!(pbb.capacity(), 16);
}

#[test]
fn WritePartialBytes_WriteMultipleTimes_CorrectFinalCapacity() {
    let mut pbb = PartialByteBuffer::new(2);
    let mut cap = 2usize;
    let mut sum = 0usize;
    let bits = [1usize, 2, 3, 4, 5, 6, 7, 8, 1, 2, 3, 4, 5, 6, 7, 8];

    for (i, bit_count) in bits.iter().copied().enumerate() {
        sum += bit_count;
        if sum > cap * 8 {
            cap *= 2;
        }
        pbb.write_int8((i + 1) as i8, bit_count as u8);
    }

    assert_eq!(pbb.capacity(), cap);
}

#[test]
fn AlternatingBytesAndInts_MultipleGrowths_DataIntegrity() {
    let mut pbb = PartialByteBuffer::new(2);
    pbb.write_int8(0xAAu8 as i8, 8);
    pbb.write_int32(0xBBCC, 16);
    pbb.write_int8(0xDDu8 as i8, 8);
    pbb.write_int32(0xEEFF1122u32 as i32, 32);

    assert_eq!(pbb.buffer()[0], 0xAA);
    assert_eq!(pbb.buffer()[1], 0xBB);
    assert_eq!(pbb.buffer()[2], 0xCC);
    assert_eq!(pbb.buffer()[3], 0xDD);
    assert_eq!(pbb.buffer()[4], 0xEE);
    assert_eq!(pbb.buffer()[5], 0xFF);
    assert_eq!(pbb.buffer()[6], 0x11);
    assert_eq!(pbb.buffer()[7], 0x22);
    assert_eq!(pbb.write_pos(), 64);
    assert_eq!(pbb.capacity(), 8);
}
