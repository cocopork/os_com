# Known Issues

- Completion callbacks must remain short and non-blocking; use explicit
  synchronization to test completion ordering. See the
  [implementation map](../../../../Achilles/IMPLEMENTATION.md).
- Treat dirty marks and re-dirty after writeback as state transitions. Submission
  is not a reclaim boundary; failed completion retains retryable data. See the
  [design](../../../../Achilles/DESIGN.md).
- Keep common extent edits bounded. Whole-tree flatten/rebuild is a rare path
  requiring separate measurement. See [Engineering lessons](../../../../../history/engineering-lessons.md).
- BIO merging must respect segment limits and preserve logical completion for
  every page. See [Engineering lessons](../../../../../history/engineering-lessons.md).
- Backpressure belongs before lower-level write locks; waits must not turn
  completion into a global serialized stage. See the
  [design](../../../../Achilles/DESIGN.md).
- Stale container/build harness state, missing guest completion markers, and
  enabled tracing invalidate a formal result. See the
  [test guide](../../../../test/README.md) and
  [Experiment guide](../../../../../experiments/README.md).
