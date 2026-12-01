# Database joins and partitioning

## Learning objective

Use data movement to design joins.

## Concept and reasoning

A nested loop join compares every pair. A hash join builds an index of one input and probes it with the other. If the build side exceeds memory, partition both inputs by the same hash so corresponding partitions can be processed independently. Skew can make a single partition too large.

## Why this exists, when to use it, and alternatives

Use hash joins for equality and sort-merge joins when inputs are already sorted or ordering is useful. A naive nested loop is suitable for tiny inputs or selective indexed probes. Partitioning trades extra sequential passes for fewer random transfers.

## Original worked code example

~~~python
def join(a,b):
    index={}
    for k,v in a: index.setdefault(k,[]).append(v)
    return [(k,x,y) for k,y in b for x in index.get(k,[])]
assert join([(1,'a'),(1,'b')],[(1,'c')])==[(1,'a','c'),(1,'b','c')]
~~~

Trace the inputs, intermediate states and output by hand. Assertions, where present, describe expected behavior; they are not a report of a completed test run.

## Exam practice

**Question:** Why does a join require lists in each hash entry?

**Answer:** Duplicate keys can produce multiple matching pairs; a single value would lose valid results.

## Further reading

[Book reference and table of contents](https://link.springer.com/book/10.1007/3-540-36574-5).
