//! pbb – Partial Byte Buffer.
//!
//! A Rust library for efficient writing and reading on a byte buffer, with support for bit-level length of data.
//! 
//! The library provides methods to write and read integers and floating-point numbers with sub-byte bit lengths, allowing for compact storage of data for only the bits you need.
//! Integers can be written with a specified number of bits (1-64), and floating-point numbers can be written with custom exponent (1-11) and mantissa (1-52) sizes.
//!
//! # Features at compilation
//!
//! - Buffer capacity expansion strategies: choose how the buffer grows when capacity is exceeded.
//!     - `capexp_1_5` (default): grow by 1.5×.
//!     - `capexp_2`: grow by 2× for more aggressive expansion.
//!
//! Example: Enable `capexp_2` in your Cargo.toml:
//!
//! ```toml
//! [dependencies]
//! pbb = { version = "0.1", features = ["capexp_2"] }
//! ```

#[derive(Clone, Debug)]

// When none are enabled the growth strategy defaults to `OneAndHalf`.
// Capacity expansion modes.
enum CapacityExpansionFlag {
    OneAndHalf,
    Double,
}

// Select mode via Cargo features. Default set in Cargo.toml
#[cfg(feature = "capexp_1_5")]
const CAPACITY_EXPANSION_FLAG: CapacityExpansionFlag = CapacityExpansionFlag::OneAndHalf;
#[cfg(feature = "capexp_2")]
const CAPACITY_EXPANSION_FLAG: CapacityExpansionFlag = CapacityExpansionFlag::Double;

/// Resize a floating point number from source format to destination format.
///
/// A format is defined as follows:
///
/// --------------------------------------------------------------------------
/// | Padded zero bits (optional) | Sign bit | Exponent bits | Mantissa bits |
/// --------------------------------------------------------------------------
///
/// The exponent's value will be decoded from the source's exponent and represented by using the bias of destination's exponent.
///
/// The mantissa is truncated at least significant bits, or zero-padded to fit the destination mantissa length.
///
/// The sign bit is preserved as the most significant bit in the destination format.
///
/// # Arguments
///
/// * `src` - Binary presentation of the floating point number given as an 64-bit unsigned integer.
///
/// This number has `src_exp_bits` bits of exponent, `src_mant_bits` bits of mantissa, 1 sign bit, and is padded with zeros for any unused bits.
/// * `src_exp_bits` - Number of exponent bits of the source.
/// * `src_mant_bits` - Number of mantissa bits of the source.
/// * `dst_exp_bits` - Number of exponent bits of the result.
/// * `dst_mant_bits` - Number of mantissa bits of the result.
///
/// # Returns
///
/// The resized floating point number as an 64-bit unsigned integer.
pub fn flr_resize_float_long(
    src: u64,
    src_exp_bits: u8,
    src_mant_bits: u8,
    dst_exp_bits: u8,
    dst_mant_bits: u8,
) -> u64 {
    // println!("Resizing float long: src={:X}, src_exp_bits={}, src_mant_bits={}, dst_exp_bits={}, dst_mant_bits={}", src, src_exp_bits, src_mant_bits, dst_exp_bits, dst_mant_bits);
    if src_exp_bits == 0 || src_mant_bits == 0 || dst_exp_bits == 0 || dst_mant_bits == 0 
        || src_exp_bits + src_mant_bits > 63 || dst_exp_bits + dst_mant_bits > 63 {
        return 0;
    }

    let dst_exp_mask = (1_u64 << dst_exp_bits) - 1;
    let dst_bias = dst_exp_mask >> 1;
    let dst_exponent: u64 = match (dst_exp_bits, src_exp_bits) {
        (0, _) => 0,
        (_, 0) => (1 + dst_bias) & dst_exp_mask,
        (_, s) => {
            let src_exp_mask = (1_u64 << s) - 1;
            let src_exponent = (src >> src_mant_bits) & src_exp_mask;

            match src_exponent {
                0 => 0,
                x if x == src_exp_mask => dst_exp_mask,
                _ => {
                    let src_bias = src_exp_mask >> 1;
                    ((src_exponent as i64 - src_bias as i64 + dst_bias as i64) & (dst_exp_mask as i64)) as u64
                }
            }
        }
    };

    let src_mant_mask = (1_u64 << src_mant_bits) - 1;
    let dst_mant_mask = (1_u64 << dst_mant_bits) - 1;
    let mant_bits_diff: i8 = (dst_mant_bits as i8) - (src_mant_bits as i8);
    let mant_shift_left = if mant_bits_diff > 0 { mant_bits_diff as u8 } else { 0 };
    let mant_shift_right = if mant_bits_diff < 0 { -mant_bits_diff as u8 } else { 0 };

    let dst_shifted_mant = ((src & src_mant_mask) << mant_shift_left) >> mant_shift_right;  // left and right shifts here are mutual exclusive
    
    let dst_mant = dst_shifted_mant & dst_mant_mask;

    let dst_sign = (src >> (src_exp_bits + src_mant_bits)) & 1;
    (((dst_sign << dst_exp_bits) | dst_exponent) << dst_mant_bits) | dst_mant
}

/// A convenience wrapper of flr_resize_float_long that accepts double instead of 64-bit unsigned integer.
pub fn flr_resize_float_double(
    src: f64,
    src_exp_bits: u8,
    src_mant_bits: u8,
    dst_exp_bits: u8,
    dst_mant_bits: u8,
) -> u64 {
    // println!("Resizing float: src={}, src_exp_bits={}, src_mant_bits={}, dst_exp_bits={}, dst_mant_bits={}", src, src_exp_bits, src_mant_bits, dst_exp_bits, dst_mant_bits);
    flr_resize_float_long(src.to_bits(), src_exp_bits, src_mant_bits, dst_exp_bits, dst_mant_bits)
}

/// A convenience wrapper of flr_resize_float_long that accepts float instead of 64-bit unsigned integer.
pub fn flr_resize_float_single(
    src: f32,
    src_exp_bits: u8,
    src_mant_bits: u8,
    dst_exp_bits: u8,
    dst_mant_bits: u8,
) -> u32 {
    flr_resize_float_long(src.to_bits() as u64, src_exp_bits, src_mant_bits, dst_exp_bits, dst_mant_bits) as u32
}

/// Resize an integer from source bit-length to destination bit-length.
/// Sign bit is preserved.
///
/// ----------------------------------------------
/// | Padded zero bits | Sign bit | Integer bits |
/// ----------------------------------------------
///
/// # Arguments
///
/// * `src` - The integer value in its binary representation as a 64-bit unsigned integer.
/// * `src_bits` - Number of bits in the source integer (including sign bit).
/// * `dst_bits` - Number of bits in the destination integer (including sign bit).
///
/// # Returns
///
/// The resized integer as a 64-bit unsigned integer.
pub fn flr_resize_integer(src: u64, src_bits: u8, dst_bits: u8) -> u64 {
    if src_bits == 0 || dst_bits == 0 || src_bits > 64 || dst_bits > 64 {
        return 0;
    }
    if src_bits == dst_bits { return src; }

    // Bit count for the integer part, excluding sign bit
    let src_int_bits = src_bits - 1;
    let dst_int_bits = dst_bits - 1;
    let min_int_bits = if src_int_bits < dst_int_bits { src_int_bits } else { dst_int_bits };

    let dst_mask = match dst_bits {
        64 => u64::MAX,
        b => (1_u64 << b) - 1,
    };
    let min_int_mask = (1_u64 << min_int_bits) - 1;

    let sign = src & (1_u64 << src_int_bits);
    let sign_extended = match sign {
        0 => 0,
        _ => u64::MAX << min_int_bits,
    };
    
    ((src & min_int_mask) | sign_extended) & dst_mask
}

fn next_capacity(current: usize) -> usize {
    if current == 0 { return 16; }
    let next_capacity = match CAPACITY_EXPANSION_FLAG {
        CapacityExpansionFlag::OneAndHalf => current + (current >> 1),
        CapacityExpansionFlag::Double => current << 1,
    };
    if next_capacity <= current {
        usize::MAX
    } else {
        next_capacity
    }
}

/// The main struct representing data and current read/write status.
pub struct PartialByteBuffer {
    /// Vector of bytes to store the buffer data. It has resizable length to accommodate the written data.
    buffer: Vec<u8>,

    /// Current write position in bits. It indicates the bit index where the next write will start.
    write_pos: usize,

    /// Current read position in bits. It indicates the bit index where the next read will start.
    read_pos: usize,
}

impl PartialByteBuffer {
    /// Create a PartialByteBuffer with given capacity.
    /// Initial values of allocated bytes in the buffer are all zeros. This is required for data appending.
    ///
    /// # Arguments
    ///
    /// * `initial_capacity` - Initial size of the buffer in bytes.
    ///
    /// # Returns
    ///
    /// The created PartialByteBuffer.
    pub fn new(initial_capacity: usize) -> Self {
        Self {
            buffer: vec![0; initial_capacity], // zero-fills are required for data appending.
            write_pos: 0,
            read_pos: 0,
        }
    }

    /// Create a PartialByteBuffer from a byte array with fixed size.
    ///
    /// The data will be copied from the provided byte array to the created buffer.
    ///
    /// # Arguments
    ///
    /// * `array` - The byte array to copy data from.
    /// * `size` - The size of the byte array in bytes.
    ///
    /// # Returns
    ///
    /// The created PartialByteBuffer with the data copied from the provided byte array.
    pub fn from_array(array: &[u8]) -> Self {
        Self {
            buffer: array.to_vec(),
            write_pos: array.len() << 3,
            read_pos: 0,
        }
    }

    /// Get the length of data of a PartialByteBuffer.
    ///
    /// # Returns
    ///
    /// The number of bytes that have been written to the buffer.
    pub fn get_length(&self) -> usize { (self.write_pos + 7) >> 3 }

    /// Extracted function to append data at the current write position of PartialByteBuffer.
    /// This function exists to be called multiple times for writing maximum 8 bits (one byte) at a time.
    ///
    /// # Arguments
    ///
    /// * `data` - The data to write. Use 64-bit to accommodate all supported types.
    /// * `data_bits` - Number of leftover bits of the data to be written, will be reduced by the number of bits written after each succeeded write.
    fn write_byte(&mut self, data: u64, data_bits: &mut u8) {
        let byte_pos = self.write_pos >> 3;
        let available_bits = 8 - (self.write_pos as u8 & 7); // free bits remaining in the current byte
        let write_bits = if available_bits < *data_bits { available_bits } else { *data_bits }; // number of bits allowed to write to the current byte
        
        self.buffer[byte_pos] |= ((data << (64 - *data_bits)) >> (64 - write_bits) << (available_bits - write_bits)) as u8;

        self.write_pos += write_bits as usize;
        *data_bits -= write_bits;
    }

    /// Extracted utility of `write_` functions that has `bit_size` for checking the valid range of `bits`.
    fn write_data(&mut self, data: u64, bits: u8, bit_size: u8) {
        if bits == 0 || bits > bit_size { return; }

        let required_bytes = (self.write_pos + bits as usize + 7) >> 3;
        if required_bytes > self.buffer.len() {
            let mut capacity = next_capacity(self.buffer.len());
            if capacity < required_bytes {
                capacity = next_capacity(required_bytes);
            }
            self.buffer.resize(capacity, 0); // zero-fills are required for data appending
        }

        let mut remaining_bits = bits;
        while remaining_bits > 0 {
            self.write_byte(data, &mut remaining_bits);
        }
    }

    /// Write the least-significant `bits` bits (1-8) of `byte` to the buffer.
    /// The order of bits is kept unchanged from source to the buffer.
    /// The byte is treated as a signed value, and the sign bit is preserved as the most significant bit in the written bits.
    ///
    /// # Arguments
    ///
    /// * `byte` - The source signed byte value.
    /// * `bits` - Number of least-significant bits to write (1-8).
    pub fn write_int8(&mut self, byte: i8, bits: u8) {
        self.write_data(byte as u64, bits, 8);
    }

    /// Write the least-significant `bits` bits (1-32) of `value` to the buffer.
    /// The order of bits is kept unchanged from source to the buffer.
    /// The value is treated as a signed 32-bit integer, and the sign bit is preserved as the most significant bit of the data bits.
    ///
    /// # Arguments
    ///
    /// * `value` - The source signed 32-bit integer value.
    /// * `bits` - Number of least-significant bits to write (1-32).
    pub fn write_int32(&mut self, value: i32, bits: u8) {
        self.write_data(value as u64, bits, 32);
    }

    /// Write the least-significant `bits` bits (1-64) of `value` to the buffer.
    /// The order of bits is kept unchanged from source to the buffer.
    /// The value is treated as a signed 64-bit integer, and the sign bit is preserved as the most significant bit of the data bits.
    ///
    /// # Arguments
    ///
    /// * `value` - The source signed 64-bit integer value.
    /// * `bits` - Number of least-significant bits to write (1-64).
    pub fn write_int64(&mut self, value: i64, bits: u8) {
        self.write_data(value as u64, bits, 64);
    }

    /// Write a float value to the buffer with specified numbers of bits for exponent and mantissa.
    /// Total bits written = 1 (sign) + exp_bits + mant_bits.
    ///
    /// # Arguments
    ///
    /// * `exp_bits` - Number of exponent bits (0-8).
    /// * `mant_bits` - Number of mantissa bits (0-23).
    pub fn write_float(&mut self, value: f32, exp_bits: u8, mant_bits: u8) {
        let total_bits = 1 + exp_bits + mant_bits;
        if total_bits > 32 || total_bits == 1 { return; }

        let resized = flr_resize_float_single(value, 8, 23, exp_bits, mant_bits);
        self.write_data(resized as u64, total_bits, 32);
    }

    /// Extracted function to read a number of bits from the current read position of the buffer into a number.
    /// This function exists to be called multiple times by a higher-level read method until all bits are read.
    /// After each call, the reading result should be concatenated to the accumulator `acc` from the least significant bit to the most.
    ///
    /// # Arguments
    ///
    /// * `acc` - Accumulator to store the read value. Use 64-bit to accommodate supported types.
    /// * `bits` - Number of bits remaining to read; will be updated after each successful read.
    fn read_byte(&mut self, acc: &mut u64, bits: &mut u8) -> u8 {
        let available_bits = 8 - (self.read_pos as u8 & 7);
        let bits_to_read = if available_bits < *bits { available_bits } else { *bits };

        let byte_pos = self.read_pos >> 3;
        let bit_pos = self.read_pos as u8 & 7;

        let read = ((self.buffer[byte_pos] << bit_pos) >> (8 - bits_to_read)) as u8;
        *acc = (*acc << bits_to_read) | (read as u64);

        self.read_pos += bits_to_read as usize;
        *bits -= bits_to_read;
        
        read
    }

    /// Extracted utility of pbb_read_ functions
    fn read_data(&mut self, bits: u8) -> u64 {
        if self.read_pos + bits as usize > self.write_pos {
            return 0;
        }

        let mut result: u64 = 0;
        let mut remaining_bit_len = bits;
        while remaining_bit_len > 0 {
            self.read_byte(&mut result, &mut remaining_bit_len);
        }

        result
    }

    /// Extend the sign bit of a 64-bit value from `bits` bits to a full 64-bit integer.
    fn extend_sign(value: &mut u64, bits: u8) {
        if bits == 0 || bits >= 64 { return; }

        if (*value & (1_u64 << (bits - 1))) != 0 {
            *value |= u64::MAX << bits;
        }
    }

    /// Read a signed byte of `bits` bits from the current read position of the buffer.
    /// Read bits are placed at the least significant end of the result.
    /// Sign extension is applied.
    ///
    /// # Arguments
    ///
    /// * `bits` - Number of bits to read (1-8).
    ///
    /// # Returns
    ///
    /// The signed integer value read from the buffer.
    pub fn read_int8(&mut self, bits: u8) -> i8 {
        if bits == 0 || bits > 8 { return 0; }

        let mut result = self.read_data(bits);
        Self::extend_sign(&mut result, bits);
        result as i8
    }

    /// Read `bits` bits from the buffer and return them as an unsigned 8-bit integer.
    /// Read bits are placed at the least significant end of the result.
    /// Sign extension is NOT applied.
    ///
    /// # Arguments
    /// * `bits` - Number of bits to read (1-8).
    ///
    /// # Returns
    ///
    /// The unsigned integer value read from the buffer.
    pub fn read_uint8(&mut self, bits: u8) -> u8 {
        if bits == 0 || bits > 8 { return 0; }
        self.read_data(bits) as u8
    }

    /// Read `bits` bits from the buffer and return them as an unsigned 32-bit integer.
    /// Read bits are placed at the least significant end of the result.
    /// Sign extension is NOT applied.
    ///
    /// # Arguments
    ///
    /// * `bits` - Number of bits to read (1-32).
    ///
    /// # Returns
    ///
    /// The unsigned 32-bit integer value read from the buffer.
    pub fn read_uint32(&mut self, bits: u8) -> u32 {
        if bits == 0 || bits > 32 { return 0; }
        self.read_data(bits) as u32
    }

    /// Read `bits` bits from the buffer and return them as an unsigned 64-bit integer.
    /// Read bits are placed at the least significant end of the result.
    /// Sign extension is NOT applied.
    ///
    /// # Arguments
    ///
    /// * `bits` - Number of bits to read (1-64).
    ///
    /// # Returns
    ///
    /// The unsigned 64-bit integer value read from the buffer.
    pub fn read_uint64(&mut self, bits: u8) -> u64 {
        if bits == 0 || bits > 64 { return 0; }
        self.read_data(bits)
    }

    /// Read a signed 32-bit integer of `bits` bits from the current read position of the buffer.
    /// The order of bits is kept unchanged from the buffer and are presented in the result from the least to the most significant bit.
    ///
    /// # Arguments
    ///
    /// * `bits` - Number of bits to read (1-32).
    ///
    /// # Returns
    ///
    /// The signed 32-bit integer value read from the buffer.
    pub fn read_int32(&mut self, bits: u8) -> i32 {
        if bits == 0 || bits > 32 { return 0; }

        let mut result = self.read_data(bits);
        Self::extend_sign(&mut result, bits);
        result as i32
    }

    /// Read a signed 64-bit integer of `bits` bits from the current read position of the buffer.
    /// The order of bits is kept unchanged from the buffer and are presented in the result from the least to the most significant bit.
    ///
    /// # Arguments
    ///
    /// * `bits` - Number of bits to read (1-64).
    ///
    /// # Returns
    ///
    /// The signed 64-bit integer value read from the buffer.
    pub fn read_int64(&mut self, bits: u8) -> i64 {
        if bits == 0 || bits > 64 { return 0; }

        let mut result = self.read_data(bits);
        Self::extend_sign(&mut result, bits);
        result as i64
    }

    /// Read a float value from the buffer with specified numbers of bits for exponent and mantissa.
    /// The value is resized from the specified format to 32-bit float (1 sign, 8 exponent, 23 mantissa) after reading.
    /// Total bits read = 1 (sign) + `exp_bits` + `mant_bits`.
    ///
    /// # Arguments
    ///
    /// * `exp_bits` - Number of exponent bits (0-8).
    /// * `mant_bits` - Number of mantissa bits (0-23).
    pub fn read_float(&mut self, exp_bits: u8, mant_bits: u8) -> f32 {
        let total_bits = 1 + exp_bits + mant_bits;
        if total_bits > 32 || total_bits == 1 { return 0.0; }

        let resized = self.read_data(total_bits);
        let restored = flr_resize_float_long(resized, exp_bits, mant_bits, 8, 23);
        f32::from_bits(restored as u32)
    }

    /// Return the current buffer capacity in bytes.
    pub fn capacity(&self) -> usize { self.buffer.len() }

    /// Return the current write cursor in bits.
    pub fn write_pos(&self) -> usize { self.write_pos }

    /// Return the current read cursor in bits.
    pub fn read_pos(&self) -> usize { self.read_pos }

    /// Return the buffer contents.
    pub fn buffer(&self) -> &[u8] { &self.buffer }
}
