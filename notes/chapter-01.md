# Block-transfer cost models

## Learning objective

Count movement as well as computation.

## Concept and reasoning

Let M be the fast-memory capacity and B the number of records per transfer. A sequential scan of N contiguous records takes ceil(N/B) block reads with an initially cold cache. Random accesses can approach one transfer per record. The external-memory model isolates I/O costs and assumes computation on loaded data is inexpensive relative to transfer.

## Why this exists, when to use it, and alternatives

Use I/O complexity for datasets larger than RAM or when movement dominates. Unlike a unit-cost RAM model, this distinguishes two algorithms with identical operation counts but different access order.

## Original worked code example

~~~python
def blocks(addresses,B):
    return len({a//B for a in addresses})
assert blocks(range(64),8)==8
assert blocks(range(0,512,8),8)==64
~~~

Trace the inputs, intermediate states and output by hand. Assertions, where present, describe expected behavior; they are not a report of a completed test run.

## Exam practice

**Question:** Does the number of distinct blocks equal actual cache misses?

**Answer:** Not always: evicted blocks may be loaded again. It is a cold compulsory-transfer lower bound.

## Further reading

[Book reference and table of contents](https://link.springer.com/book/10.1007/3-540-36574-5).
