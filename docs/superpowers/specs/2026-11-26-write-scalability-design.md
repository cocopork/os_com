# Achilles write scalability design

## Intent

The optimization removes cross-inode shared metadata coordination from the
4 KiB Achilles write hot path without weakening rNVPCe soft-update ordering.
Append and overwrite are treated as separate evidence-driven tracks because
the baseline proves they have different bottlenecks.

## Baseline evidence

At 32 jobs, append metadata allocation consumes 278.12 us/page. Of this,
allocation-record publication and immediate reclaim consume 163.17 and 105.23
us/page, while SSD block/bitmap allocation itself remains 9.48 us/page. The
allocation record currently enters and leaves the global metadata index and
metadata-frame allocator for each 4 KiB transaction.

The exact current lifecycle is `alloc_frame -> write one 4 KiB frame ->
begin_commit -> PoolState.metadata_index.insert -> clear_frame ->
PoolState.metadata_index.remove -> free_frame`. Both index operations take the
single `Rnvpc::state` lock. Slot selection itself is already split into
CPU-selected allocation domains, so adding another per-CPU hint to the existing
slot allocator would not remove the measured serialization. The remaining
targets are the global metadata index and the create/clear/free lifecycle.

Overwrite allocates zero SSD blocks. Its 32-job growth is instead concentrated
in write plan (24.06 us/page), span prepare (25.98 us/page), and foreground
publication/latest-copy state coordination (about 12 us/page). rTIO software remains
about 3.2 us/page and is not the first target.

Existing sub-probes also show broad inflation in small local sections: data
reserve grows from 1.24 to 4.56 us/call, request build from 0.26 to 3.26,
pre-guard from 0.61 to 3.73, and post-commit from 0.62 to 4.31 between 4 and 32
jobs. This is not evidence that every section owns a contended global lock. The
first overwrite experiment must therefore remove capacity pressure and report
CPU scheduling/attempt counts before selecting a production change.

The capacity-isolated experiment completed with a 640 MiB data limit and only
256 MiB of aggregate overwrite data. Capacity wait was zero at 4/16/32 jobs and
bandwidth was 610.98/1000.00/1036.44 MiB/s. Persist grew only 1.49x, while
request build grew 10.28x and plan build grew 9.82x. Thus capacity-sufficient
overwrite already preserves aggregate scaling; its remaining wall-time growth
must be split into allocator CPU time, scheduler delay, and actual lock wait.
It is not valid to attribute the full plan/span number to the global metadata
index. The evidence is recorded in
`docs/experiments/fio/temporary/write-scalability-goal-20261126`.

## Track A: append allocation metadata

The first diagnostic separates metadata-index lookup, frame reservation,
record persistence, index publication, durable clear/index removal, and frame
return. The retained design is selected from measured evidence:

1. If frame reservation/return dominates, add CPU-local metadata-frame caches
   backed by batched transfers to the global allocator.
2. If metadata-index publication/removal dominates, split the metadata index
   into independently locked ownership partitions selected by `(fs_id,
   inode)`, while preserving atomic replacement within one partition.
3. If the lifecycle itself dominates after sharding, retain two reusable
   inode-local allocation-intent frames. A write prepares the older inactive
   frame, publishes its complete payload with one aligned 8-byte commit word,
   and marks it inactive only after the redirect and SSD baseline are durable.
   Both frames remain registered for the inode lifetime instead of being
   inserted into and removed from the metadata index on every 4 KiB write.

The measurements selected (3), making hot-path index sharding unnecessary:
two stable allocation-intent
frames are owned by one inode and cached by the inode runtime object. Each
frame has room for all allocation ranges in one maximum 128-page write chunk.
Updating one does not perform a global key lookup, global index
insertion/removal, or physical slot allocation/free. The inode publication
guard serializes allocation transactions for that inode. Cold initialization
looks up or creates the two fixed logical keys once; the hot path carries the
two persistent references directly.

Each frame has an aligned 8-byte commit word. Its high bit is ACTIVE and its
remaining bits are the transaction generation. The update protocol is:

1. choose the generation-parity frame and verify its aligned commit word is
   inactive;
2. write and persist the used payload prefix (generation, range count, ranges, and
   checksum), then fence;
3. publish `ACTIVE | generation` with one aligned 8-byte persist and fence;
4. persist the allocation bitmap and then publish the NV redirect and SSD
   baseline following the existing soft-update dependencies;
5. durably replace the commit word with `generation` (inactive).

The foreground path reads only the aligned commit word. It does not decode the
roughly 2 KiB record before publication or deactivation. The record header is
immutable after the stable frame is initialized, and recovery still decodes
and validates the complete record. Allocation ranges use a fixed 128-element
stack buffer; normal writes no longer allocate temporary vectors or reserve
legacy ownership vectors from the shared heap.

Recovery accepts a frame only when ACTIVE is set, the commit generation equals
the payload generation, the checksum is valid, and every range validates. If
both frames appear active after a crash, the highest complete generation is
the current transaction and the older one is stale cleanup state. An inactive
frame owns no blocks and can be overwritten after step 1. The double version
prevents a torn payload rewrite from destroying the only interpretable active
intent.

The stable intent frames do not select the latest data copy. They describe SSD
resource ownership during allocation. Publishing an SSD baseline does not move
data latest-copy state away from NVM: the NV redirect remains current until rTIO
has made data and mapping durable and conditionally publishes the latest-copy state
transition. This keeps the optimization compatible with the Achilles
cross-media latest-copy model.

The third mechanism must preserve these crash states:

- active intent, bitmap not allocated: recovery validates the intent and closes
  the interrupted transaction;
- active intent and bitmap allocated, mapping absent: the bitmap remains
  allocated as a safe leak; current recovery does not return this orphan until
  allocator reconciliation gains an explicit ownership-release operation;
- mapping published, intent still active: mapping wins and recovery deactivates
  the stale ownership record;
- inactive intent: it carries no allocation ownership and may be reused.

The old one-frame-per-range `AllocationRecord` remains readable only for
backward recovery. New foreground writes do not create it.

The DRAM NVM simulator previously updated one global `persist_calls` and one
global `fence_calls` atomic on every foreground persistence operation. Those
statistics are consumed only by kernel tests and are now compiled only for
`ktest`; normal images retain the byte writes and compiler fences without the
shared diagnostic cache-line traffic.

## Track B: capacity-isolated overwrite

The overwrite experiment uses enough NVPage capacity to remove migration
pressure from the measured interval. It separately measures:

- per-inode ESTree route lookup;
- per-inode redirect lookup/range mutation;
- CPU-local NVPage reservation;
- inode-local publication guard;
- persistent latest-copy state read;
- redirect publication/activation.

Existing inode-local ESTree and redirect structures remain the current
runtime indexes. No duplicate global route cache is introduced. The likely
changes, applied only after the probe identifies the source, are:

- cache immutable latest-copy state fields/ref under the held inode publication epoch
  so a hot overwrite does not re-enter the global metadata index;
- pass the already located redirect entry/range through plan and span prepare
  rather than performing a second lookup;
- make new redirect descriptors and NVPage slots come from CPU-local batches,
  with per-inode publication into the existing redirect map;
- keep publication exclusion inode-local and avoid global pool-state access
  while it is held.

## Non-goals

- Changing rTIO worker count, virtqueue count, fio semantics, or persistence
  fences to hide the software bottleneck.
- Replacing the ESTree or the inode-local redirect map with another global
  cache.
- Weakening crash recovery or treating DRAM state as persistent latest-copy state.

## Verification

The validator and exact matrix are defined in
`.omx/specs/autoresearch-write-scalability/mission.md`. Each implementation
step requires a targeted ktest that fails before the change, a minimal 4/32-job
A/B experiment, and then the final 4/16/32 matrix.
