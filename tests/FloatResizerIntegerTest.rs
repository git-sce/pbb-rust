use pbb::flr_resize_integer;

#[test]
fn ResizeInteger_ExtendPositiveByte_ReturnsCorrectValue() {
    assert_eq!(flr_resize_integer(0x7F, 8, 16), 0x7F);
}

#[test]
fn ResizeInteger_TruncatePositiveByte_ReturnsCorrectValue() {
    assert_eq!(flr_resize_integer(0x7F, 8, 4), 0x7);
}

#[test]
fn ResizeInteger_ExtendNegativeByte_ReturnsCorrectValue() {
    assert_eq!(flr_resize_integer(0x1D, 5, 7), 0x7D);
}

#[test]
fn ResizeInteger_TruncateNegativeByte_ReturnsCorrectValue() {
    assert_eq!(flr_resize_integer(0xFF, 8, 4), 0xF);
}

#[test]
fn ResizeInteger_ExtendPositiveInt_ReturnsCorrectValue() {
    assert_eq!(flr_resize_integer(0xEF8D6F, 25, 39), 0xEF8D6F);
}

#[test]
fn ResizeInteger_TruncatePositiveInt_ReturnsCorrectValue() {
    assert_eq!(flr_resize_integer(0x1EF8D6F, 29, 15), 0xD6F);
}

#[test]
fn ResizeInteger_ExtendNegativeInt_ReturnsCorrectValue() {
    assert_eq!(flr_resize_integer(0x1EF8D6F, 25, 31), 0x7FEF8D6F);
}

#[test]
fn ResizeInteger_TruncateNegativeInt_ReturnsCorrectValue() {
    assert_eq!(flr_resize_integer(0xDA89AB, 27, 13), 0x9AB);
}

#[test]
fn ResizeInteger_ExtendPositiveInt64_ReturnsCorrectValue() {
    assert_eq!(flr_resize_integer(0xAE069FD37, 37, 51), 0xAE069FD37);
}

#[test]
fn ResizeInteger_TruncatePositiveInt64_ReturnsCorrectValue() {
    assert_eq!(flr_resize_integer(0x1AB96E1F3002DDA5, 62, 22), 0x2DDA5);
}

#[test]
fn ResizeInteger_ExtendNegativeInt64_ReturnsCorrectValue() {
    assert_eq!(flr_resize_integer(0x2E069F, 22, 51), 0x7FFFFFFEE069F);
}

#[test]
fn ResizeInteger_TruncateNegativeInt64_ReturnsCorrectValue() {
    assert_eq!(flr_resize_integer(0x2E069FD3710E2B9, 58, 21), 0x10E2B9);
}
