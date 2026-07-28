use pbb::{flr_resize_float_long, flr_resize_float_single};

#[test]
fn ResizeFloat_CompressAndRestore_ReturnsSameValue() {
    let original = 3.1415405_f32;
    let resized = flr_resize_float_single(original, 8, 23, 4, 15);
    let restored = flr_resize_float_long(resized as u64, 4, 15, 8, 23);
    assert_eq!(f32::from_bits(restored as u32), original);
}

#[test]
fn ResizeFloat_SmallPositiveValue_ReturnsSameValue() {
    let resized = flr_resize_float_single(0.12345679_f32, 8, 23, 5, 18);
    assert_eq!(resized, 0x2FE6B7);
}

#[test]
fn ResizeFloat_SmallNegativeValue_ReturnsSameValue() {
    let resized = flr_resize_float_single(-12345.6789_f32, 8, 23, 7, 20);
    assert_eq!(resized, 0xCC81CD6);
}

#[test]
fn ResizeFloat_Zero_ReturnsSameValue() {
    let original = 0.0_f32;
    let resized = flr_resize_float_single(original, 8, 23, 4, 10);
    let restored = flr_resize_float_long(resized as u64, 4, 10, 8, 23);
    assert_eq!(f32::from_bits(restored as u32), original);
}

#[test]
fn ResizeFloat_NegativeZero_ReturnsSameValue() {
    let original = -0.0_f32;
    let resized = flr_resize_float_single(original, 8, 23, 4, 10);
    let restored = flr_resize_float_long(resized as u64, 4, 10, 8, 23);
    assert_eq!(f32::from_bits(restored as u32), original);
}

#[test]
fn ResizeFloat_AggressiveCompression_ReturnsSimilarValue() {
    let resized = flr_resize_float_single(2.195_f32, 8, 23, 2, 4);
    assert_eq!(resized, 0x21);
}

#[test]
fn ResizeFloat_One_ReturnsSameValue() {
    let original = 1.0_f32;
    let resized = flr_resize_float_single(original, 8, 23, 5, 15);
    let restored = flr_resize_float_long(resized as u64, 5, 15, 8, 23);
    assert_eq!(f32::from_bits(restored as u32), original);
}

#[test]
fn ResizeFloat_NegativeOne_ReturnsSameValue() {
    let original = -1.0_f32;
    let resized = flr_resize_float_single(original, 8, 23, 5, 15);
    let restored = flr_resize_float_long(resized as u64, 5, 15, 8, 23);
    assert_eq!(f32::from_bits(restored as u32), original);
}

#[test]
fn ResizeFloat_PositiveInfinity_ReturnsSameValue() {
    let original = f32::INFINITY;
    let resized = flr_resize_float_single(original, 8, 23, 5, 15);
    let restored = flr_resize_float_long(resized as u64, 5, 15, 8, 23);
    let value = f32::from_bits(restored as u32);
    assert!(value.is_infinite() && value.is_sign_positive());
}

#[test]
fn ResizeFloat_NegativeInfinity_ReturnsSameValue() {
    let original = f32::NEG_INFINITY;
    let resized = flr_resize_float_single(original, 8, 23, 5, 15);
    let restored = flr_resize_float_long(resized as u64, 5, 15, 8, 23);
    let value = f32::from_bits(restored as u32);
    assert!(value.is_infinite() && value.is_sign_negative());
}

#[test]
fn ResizeFloat_SmallestPositiveSubnormal_ReturnsSimilarValue() {
    let original = 1.401298464324817e-45_f32;
    let resized = flr_resize_float_single(original, 8, 23, 3, 23);
    let restored = flr_resize_float_long(resized as u64, 3, 23, 8, 23);
    assert_eq!(f32::from_bits(restored as u32), original);
}

#[test]
fn ResizeFloat_SmallestSubnormal_ReturnsSimilarValue() {
    let original = -1.401298464324817e-45_f32;
    let resized = flr_resize_float_single(original, 8, 23, 5, 23);
    let restored = flr_resize_float_long(resized as u64, 5, 23, 8, 23);
    assert_eq!(f32::from_bits(restored as u32), original);
}

#[test]
fn ResizeFloat_LargestSubnormal_ReturnsLargestSubnormal() {
    let original = 1.1754942106924411e-38_f32;
    let resized = flr_resize_float_single(original, 8, 23, 3, 23);
    let restored = flr_resize_float_long(resized as u64, 3, 23, 8, 23);
    assert_eq!(f32::from_bits(restored as u32), original);
}
