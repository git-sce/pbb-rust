use pbb::{flr_resize_float_double, flr_resize_float_long};

#[test]
fn ResizeFloat_CompressAndRestore_ReturnSameValue() {
    let original = 3.1415926534682512_f64;
    let resized = flr_resize_float_double(original, 11, 52, 4, 31);
    let restored = flr_resize_float_long(resized, 4, 31, 11, 52);
    assert_eq!(f64::from_bits(restored), original);
}

#[test]
fn ResizeFloat_SmallPositiveValue_ReturnsSameValue() {
    let resized = flr_resize_float_double(0.123456789_f64, 11, 52, 5, 18);
    assert_eq!(resized, 0x2FE6B7);
}

#[test]
fn ResizeFloat_SmallNegativeValue_ReturnsSameValue() {
    let resized = flr_resize_float_double(-12345.6789_f64, 11, 52, 7, 20);
    assert_eq!(resized, 0xCC81CD6);
}

#[test]
fn ResizeFloat_Zero_ReturnsSameValue() {
    let original = 0.0_f64;
    let resized = flr_resize_float_double(original, 11, 52, 4, 10);
    let restored = flr_resize_float_long(resized, 4, 10, 11, 52);
    assert_eq!(f64::from_bits(restored), original);
}

#[test]
fn ResizeFloat_NegativeZero_ReturnsSameValue() {
    let original = -0.0_f64;
    let resized = flr_resize_float_double(original, 11, 52, 4, 10);
    let restored = flr_resize_float_long(resized, 4, 10, 11, 52);
    assert_eq!(f64::from_bits(restored), original);
}

#[test]
fn ResizeFloat_AggressiveCompression_ReturnsSimilarValue() {
    let resized = flr_resize_float_double(42.195_f64, 11, 52, 4, 8);
    assert_eq!(resized, 0xC51);
}

#[test]
fn ResizeFloat_One_ReturnsSameValue() {
    let original = 1.0_f64;
    let resized = flr_resize_float_double(original, 11, 52, 5, 15);
    let restored = flr_resize_float_long(resized, 5, 15, 11, 52);
    println!("Original: {:X}, Resized: {:X}, Restored: {:X}", original.to_bits(), resized, restored);
    assert_eq!(f64::from_bits(restored), original);
}

#[test]
fn ResizeFloat_NegativeOne_ReturnsSameValue() {
    let original = -1.0_f64;
    let resized = flr_resize_float_double(original, 11, 52, 5, 15);
    let restored = flr_resize_float_long(resized, 5, 15, 11, 52);
    assert_eq!(f64::from_bits(restored), original);
}
