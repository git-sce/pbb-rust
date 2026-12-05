# Partial Byte Buffer

Partial Byte Buffer is a Rust library that provides a way to store numbers at bit-level precision rather than as whole values in a byte buffer. It enables efficient storage of data without keeping all bytes of their conventional types using simple and fast operations.

## Why

The compression is meaningful when a large number of elements are stored in sequence. When there are thousands or millions of elements packed contiguously in a buffer, the cumulative reduction becomes significant.

## Design
### 1. Functions
The library is built around two core ideas: encoding values into compact bit representations and organizing those representations inside a buffer. It writes and reads data without being constrained by byte boundaries.

### 2. Complexity
Bit reformation rely solely on bit-wise operators applied on the input — no external compression algorithms. Therefore compression/decompression runs in constant time, O(1).

Buffer operations have the cost of O(k) where k is bytes the compressed bit sequence spans. These operations remain effectively constant time since k is typically small.

### 3. Buffer Capacity
The buffer can be constructed with an initial capacity and has the ability to grow its size when the data to write exceeds the current space.