# Blocked indexing and range queries

## Learning objective

Reduce expensive random accesses using high fan-out.

## Concept and reasoning

A B-tree groups many sorted separator keys and child references in a page. With fan-out F, height is about log_F N instead of log_2 N. For range scans, linked leaves in a B+ tree permit streaming rather than repeatedly traversing from the root. Occupancy policies keep updates from degenerating the structure.

## Why this exists, when to use it, and alternatives

Use page-oriented trees for database and filesystem indexes. A balanced binary search tree can have too many dependent page loads. Hashing may be better for equality-only queries but does not maintain ranges.

## Original worked code example

~~~python
import bisect
def child_for(separators,key):
    return bisect.bisect_right(separators,key)
assert child_for([10,20,30],20)==2
assert child_for([10,20,30],9)==0
~~~

Trace the inputs, intermediate states and output by hand. Assertions, where present, describe expected behavior; they are not a report of a completed test run.

## Exam practice

**Question:** What is the advantage of fitting each internal node in one page?

**Answer:** Each search level needs at most one node-page transfer, so higher fan-out reduces random transfers.

## Further reading

[Book reference and table of contents](https://link.springer.com/book/10.1007/3-540-36574-5).
