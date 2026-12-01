# Recursive tiling and locality

## Learning objective

Compare explicit blocking with recursive locality.

## Concept and reasoning

Matrix transposition visits one matrix row contiguously but writes columns in a naive implementation. Divide the index rectangle into smaller rectangles until they fit in cache. A cache-oblivious algorithm does not tune to a specific B or M; recursive decomposition naturally produces small working sets. Actual recursion and cache associativity can still affect performance.

## Why this exists, when to use it, and alternatives

Use tiling for dense matrix and grid algorithms. Explicit tiles are straightforward when hardware is known; recursive blocking can adapt across several cache levels without a tuned block size.

## Original worked code example

~~~python
def transpose(a,tile=2):
    n=len(a); m=len(a[0]); b=[[0]*n for _ in range(m)]
    for i in range(0,n,tile):
        for j in range(0,m,tile):
            for x in range(i,min(i+tile,n)):
                for y in range(j,min(j+tile,m)):
                    b[y][x]=a[x][y]
    return b
assert transpose([[1,2,3],[4,5,6]])==[[1,4],[2,5],[3,6]]
~~~

Trace the inputs, intermediate states and output by hand. Assertions, where present, describe expected behavior; they are not a report of a completed test run.

## Exam practice

**Question:** Does Python timing establish a hardware tiling benefit?

**Answer:** No; interpreter and object overhead can dominate. Use contiguous native arrays and hardware counters for measurement.

## Further reading

[Book reference and table of contents](https://link.springer.com/book/10.1007/3-540-36574-5).
