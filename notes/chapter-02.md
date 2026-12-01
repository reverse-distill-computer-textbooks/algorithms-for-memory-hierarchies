# External sorting and streaming

## Learning objective

Build sorted runs that fit in memory and merge them.

## Concept and reasoning

When N exceeds M, sort chunks independently and store each sorted run. A k-way merge reads the next smallest available record from k input streams; use one block buffer per stream and one output buffer. Roughly k <= M/B-1, with overhead for the priority queue. Each full pass reads and writes the data once.

## Why this exists, when to use it, and alternatives

Use external merge sort for huge logs and disk-backed indexes. Unlike in-memory quicksort, sequential transfers dominate and random seeks are avoided. More fan-in reduces passes but divides memory among buffers.

## Original worked code example

~~~python
import heapq
def sorted_runs(data,m):
    return [sorted(data[i:i+m]) for i in range(0,len(data),m)]
assert list(heapq.merge(*sorted_runs([9,2,5,1,8],2)))==[1,2,5,8,9]
~~~

Trace the inputs, intermediate states and output by hand. Assertions, where present, describe expected behavior; they are not a report of a completed test run.

## Exam practice

**Question:** How many runs are created for N=1000 and M=100?

**Answer:** Ten; a merge fan-in of four requires two merge passes.

## Further reading

[Book reference and table of contents](https://link.springer.com/book/10.1007/3-540-36574-5).
