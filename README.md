# Partial Byte Buffer

Partial Byte Buffer is a Rust library that provides a way to read and write primitive values at bit-level precision rather than as whole values over a byte buffer. It enables efficient storage of data that do not require the full size of their conventional types using simple and fast operations.

## Why

The storage efficiency from bit-level compression are meaningful when a large number of elements are stored in sequence. When the compression is applied across thousands or millions of elements packed contiguously in a buffer, the cumulative reduction becomes significant. The more elements in the sequence, the greater the total space saved.

## Design
### 1. Functions
The library is built around two core ideas: encoding values into compact bit representations and organizing those representations inside a buffer. It allows values to be written and read efficiently, reducing space usage without being constrained by byte boundaries.

### 2. Complexity
Bit extraction and packing rely solely on bit-wise operators applied directly to the original data — no external compression algorithms and no per-value iteration. As a result, compression/decompression runs in constant time, O(1), per element, regardless of the buffer's size.

Buffer operations, however, loop over k bytes that the compressed bit sequence spans, therefore, have the cost of O(k). These operations remain effectively constant time relative to the overall buffer, and only grow with the (typically small, fixed) bit-width of the value being packed.

### 3. Buffer Capacity
The buffer can be constructed with an initial capacity and has the ability to grow its size when the data to write exceeds the current space.