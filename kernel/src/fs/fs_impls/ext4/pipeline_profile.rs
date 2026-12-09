// SPDX-License-Identifier: MPL-2.0

//! Optional cross-mode write-pipeline profiling for controlled experiments.

use core::{
    fmt::Write,
    sync::atomic::{AtomicU64, Ordering},
};

use ostd::{cpu::CpuId, util::id_set::Id};

use crate::prelude::*;

pub(crate) const ENABLED: bool = false;
const RTIO_DIAGNOSTICS_ENABLED: bool = false;
const HISTOGRAM_BINS: usize = 48;
const METRIC_SHARDS: usize = 64;

pub(crate) struct Metric {
    shards: [MetricShard; METRIC_SHARDS],
}

struct MetricShard {
    count: AtomicU64,
    total_ns: AtomicU64,
    max_ns: AtomicU64,
    units: AtomicU64,
    histogram: [AtomicU64; HISTOGRAM_BINS],
}

impl Metric {
    const fn new() -> Self {
        Self {
            shards: [const { MetricShard::new() }; METRIC_SHARDS],
        }
    }

    fn count(&self) -> u64 {
        self.shards
            .iter()
            .map(|shard| shard.count.load(Ordering::Relaxed))
            .sum()
    }

    fn total_ns(&self) -> u64 {
        self.shards
            .iter()
            .map(|shard| shard.total_ns.load(Ordering::Relaxed))
            .sum()
    }

    fn max_ns(&self) -> u64 {
        self.shards
            .iter()
            .map(|shard| shard.max_ns.load(Ordering::Relaxed))
            .max()
            .unwrap_or(0)
    }

    fn units(&self) -> u64 {
        self.shards
            .iter()
            .map(|shard| shard.units.load(Ordering::Relaxed))
            .sum()
    }

    fn histogram_bucket_count(&self, bucket: usize) -> u64 {
        self.shards
            .iter()
            .map(|shard| shard.histogram[bucket].load(Ordering::Relaxed))
            .sum()
    }

    pub(crate) fn record_since(&self, started_ns: u64, units: usize) {
        if !ENABLED {
            return;
        }
        self.record(now().saturating_sub(started_ns), units);
    }

    pub(crate) fn record_units(&self, units: usize) {
        if ENABLED {
            self.record(0, units);
        }
    }

    fn record(&self, elapsed_ns: u64, units: usize) {
        let shard = &self.shards[CpuId::current_racy().as_usize() % METRIC_SHARDS];
        shard.record(elapsed_ns, units);
    }
}

impl MetricShard {
    const fn new() -> Self {
        Self {
            count: AtomicU64::new(0),
            total_ns: AtomicU64::new(0),
            max_ns: AtomicU64::new(0),
            units: AtomicU64::new(0),
            histogram: [const { AtomicU64::new(0) }; HISTOGRAM_BINS],
        }
    }

    fn record(&self, elapsed_ns: u64, units: usize) {
        let bucket = histogram_bucket(elapsed_ns);
        self.count.fetch_add(1, Ordering::Relaxed);
        self.total_ns.fetch_add(elapsed_ns, Ordering::Relaxed);
        self.max_ns.fetch_max(elapsed_ns, Ordering::Relaxed);
        self.units.fetch_add(units as u64, Ordering::Relaxed);
        self.histogram[bucket].fetch_add(1, Ordering::Relaxed);
    }
}

#[inline]
pub(crate) fn now() -> u64 {
    if rtio_metrics_enabled() {
        aster_time::read_monotonic_time().as_nanos() as u64
    } else {
        0
    }
}

const fn histogram_bucket(elapsed_ns: u64) -> usize {
    let bucket = 64 - elapsed_ns.saturating_sub(1).leading_zeros() as usize;
    if bucket < HISTOGRAM_BINS {
        bucket
    } else {
        HISTOGRAM_BINS - 1
    }
}

pub(crate) static NATIVE_FOREGROUND_TOTAL: Metric = Metric::new();
pub(crate) static NATIVE_FOREGROUND_BODY: Metric = Metric::new();
pub(crate) static NATIVE_PRESSURE_WAIT: Metric = Metric::new();
pub(crate) static NATIVE_FLUSH_TOTAL: Metric = Metric::new();
pub(crate) static NATIVE_DELALLOC: Metric = Metric::new();
pub(crate) static NATIVE_DIRTY_SCAN: Metric = Metric::new();
pub(crate) static NATIVE_DATA_SUBMIT: Metric = Metric::new();
pub(crate) static NATIVE_COMPLETION_WAIT: Metric = Metric::new();
pub(crate) static NATIVE_METADATA_FINISH: Metric = Metric::new();
pub(crate) static NATIVE_READ_TOTAL: Metric = Metric::new();
pub(crate) static NATIVE_READ_RESERVE: Metric = Metric::new();
pub(crate) static NATIVE_READ_PREFETCH: Metric = Metric::new();
pub(crate) static NATIVE_READ_BODY: Metric = Metric::new();
pub(crate) static NATIVE_READ_DEVICE_IO: Metric = Metric::new();
pub(crate) static NATIVE_READ_VMO_COMMIT: Metric = Metric::new();
pub(crate) static NATIVE_READ_VMO_ALLOCATE: Metric = Metric::new();
pub(crate) static NATIVE_READ_VMO_BACKEND: Metric = Metric::new();
pub(crate) static NATIVE_READ_VMO_SUBMIT: Metric = Metric::new();
pub(crate) static NATIVE_READ_VMO_WAIT: Metric = Metric::new();
pub(crate) static NATIVE_READ_VMO_COPY: Metric = Metric::new();
pub(crate) static NATIVE_READ_STAGING_ALLOC: Metric = Metric::new();
pub(crate) static NATIVE_READ_STAGING_COPY: Metric = Metric::new();
pub(crate) static NATIVE_READ_STAGING_DROP: Metric = Metric::new();
pub(crate) static NATIVE_DIRECT_READ_PLAN: Metric = Metric::new();
pub(crate) static NATIVE_DIRECT_READ_WAIT: Metric = Metric::new();
pub(crate) static NATIVE_DIRECT_READ_COPY: Metric = Metric::new();

pub(crate) static NV_FOREGROUND_TOTAL: Metric = Metric::new();
pub(crate) static NV_FOREGROUND_WRITE_STEP_1: Metric = Metric::new();
pub(crate) static NV_FOREGROUND_WRITE_STEP_2: Metric = Metric::new();
pub(crate) static NV_FOREGROUND_WRITE_STEP_3: Metric = Metric::new();
pub(crate) static NV_FOREGROUND_WRITE_STEP_4: Metric = Metric::new();
pub(crate) static NV_FOREGROUND_WRITE_COMMIT: Metric = Metric::new();
pub(crate) static NV_FOREGROUND_SSD_ALLOCATE: Metric = Metric::new();
pub(crate) static NV_FOREGROUND_GROUP_RESERVE: Metric = Metric::new();
pub(crate) static NV_FOREGROUND_BLOCK_ALLOCATE: Metric = Metric::new();
pub(crate) static NV_FOREGROUND_ALLOCATION_METADATA: Metric = Metric::new();
pub(crate) static NV_FOREGROUND_ALLOCATION_RECORD_PUBLISH: Metric = Metric::new();
pub(crate) static NV_FOREGROUND_ALLOCATION_RECORD_RECLAIM: Metric = Metric::new();
pub(crate) static NV_FOREGROUND_PRE_GUARD: Metric = Metric::new();
pub(crate) static NV_FOREGROUND_PUBLICATION_ACQUIRE: Metric = Metric::new();
pub(crate) static NV_FOREGROUND_GUARDED_LATEST_COPY: Metric = Metric::new();
pub(crate) static NV_FOREGROUND_PLAN: Metric = Metric::new();
pub(crate) static NV_FOREGROUND_PLAN_INODE: Metric = Metric::new();
pub(crate) static NV_FOREGROUND_PLAN_REDIRECT: Metric = Metric::new();
pub(crate) static NV_FOREGROUND_PLAN_TREE: Metric = Metric::new();
pub(crate) static NV_FOREGROUND_PLAN_TREE_READ: Metric = Metric::new();
pub(crate) static NV_FOREGROUND_PLAN_BUILD: Metric = Metric::new();
pub(crate) static NV_FOREGROUND_SPAN_PREPARE: Metric = Metric::new();
pub(crate) static NV_FOREGROUND_DATA_RESERVE: Metric = Metric::new();
pub(crate) static NV_FOREGROUND_ALLOCATION_GOAL: Metric = Metric::new();
pub(crate) static NV_FOREGROUND_REQUEST_BUILD: Metric = Metric::new();
pub(crate) static NV_FOREGROUND_POST_COMMIT: Metric = Metric::new();
pub(crate) static NV_FOREGROUND_PERSIST: Metric = Metric::new();
pub(crate) static NV_COMMIT_PREPARE: Metric = Metric::new();
pub(crate) static NV_COMMIT_ADMISSION: Metric = Metric::new();
pub(crate) static NV_COMMIT_REDIRECT: Metric = Metric::new();
pub(crate) static NV_COMMIT_REDIRECT_TRANSACTION: Metric = Metric::new();
pub(crate) static NV_COMMIT_REDIRECT_ACTIVATE: Metric = Metric::new();
pub(crate) static NV_COMMIT_ADMISSION_TRANSFER: Metric = Metric::new();
pub(crate) static NV_COMMIT_INODE_SLOT: Metric = Metric::new();
pub(crate) static NV_COMMIT_NATIVE_RESIDENCY_INIT: Metric = Metric::new();
pub(crate) static NV_COMMIT_NATIVE_SHARED_GATE: Metric = Metric::new();
pub(crate) static NV_COMMIT_NATIVE_SLOT_LOCK: Metric = Metric::new();
pub(crate) static NV_COMMIT_NATIVE_SLOT_LOAD: Metric = Metric::new();
pub(crate) static NV_COMMIT_NATIVE_SLOT_PATCH: Metric = Metric::new();
pub(crate) static NV_COMMIT_NATIVE_SLOT_PERSIST: Metric = Metric::new();
pub(crate) static NV_COMMIT_NATIVE_SLOT_RECLAIM: Metric = Metric::new();
pub(crate) static NV_COMMIT_POST_STATE: Metric = Metric::new();
pub(crate) static NV_COMMIT_VOLATILE_INODE: Metric = Metric::new();
pub(crate) static NV_COMMIT_CACHE_INVALIDATE: Metric = Metric::new();
pub(crate) static NV_COMMIT_MIGRATION_NOTIFY: Metric = Metric::new();
pub(crate) static NV_CAPACITY_WAIT: Metric = Metric::new();
pub(crate) static NV_FLUSH_TOTAL: Metric = Metric::new();
pub(crate) static NV_CANDIDATE_SELECT: Metric = Metric::new();
pub(crate) static NV_TARGET_PREPARE: Metric = Metric::new();
pub(crate) static NV_DATA_SUBMIT: Metric = Metric::new();
pub(crate) static NV_METADATA_SUBMIT: Metric = Metric::new();
pub(crate) static NV_METADATA_BATCH_BUILD: Metric = Metric::new();
pub(crate) static NV_METADATA_ALLOCATION_PUBLISH: Metric = Metric::new();
pub(crate) static NV_METADATA_EXTENT_INSTALL: Metric = Metric::new();
pub(crate) static NV_METADATA_REDIRECT_COMMIT: Metric = Metric::new();
pub(crate) static NV_MAPPING_FREE_PAGES: Metric = Metric::new();
pub(crate) static NV_ADMISSION_CREDITS: Metric = Metric::new();
pub(crate) static NV_MIGRATION_PHYSICAL_RUNS: Metric = Metric::new();
pub(crate) static NV_MIGRATION_BIOS: Metric = Metric::new();
pub(crate) static NV_MIGRATION_REDIRTIED: Metric = Metric::new();
pub(crate) static NV_MAPPING_REUSE: Metric = Metric::new();
pub(crate) static NV_RESIDENCY_REMOVALS: Metric = Metric::new();
pub(crate) static NV_QUARANTINED_TARGETS: Metric = Metric::new();
pub(crate) static NV_ASYNC_READY_WAIT: Metric = Metric::new();
pub(crate) static NV_COMPLETION_QUEUE_WAIT: Metric = Metric::new();
pub(crate) static NV_COMPLETION_TOTAL: Metric = Metric::new();
pub(crate) static NV_DEVICE_FLUSH: Metric = Metric::new();
pub(crate) static NV_EXTENT_PUBLISH: Metric = Metric::new();
pub(crate) static NV_EXTENT_GROUP: Metric = Metric::new();
pub(crate) static NV_EXTENT_PREPARE: Metric = Metric::new();
pub(crate) static NV_EXTENT_PUBLICATION_LOCK: Metric = Metric::new();
pub(crate) static NV_EXTENT_MEMBER_VALIDATE: Metric = Metric::new();
pub(crate) static NV_EXTENT_REVERSE_LOOKUP: Metric = Metric::new();
pub(crate) static NV_EXTENT_LEAF_LOCK: Metric = Metric::new();
pub(crate) static NV_EXTENT_LEAF_READ: Metric = Metric::new();
pub(crate) static NV_EXTENT_LEAF_VALIDATE: Metric = Metric::new();
pub(crate) static NV_EXTENT_TARGET_PERSIST: Metric = Metric::new();
pub(crate) static NV_EXTENT_CREDIT_SCAN: Metric = Metric::new();
pub(crate) static NV_EXTENT_CREDIT_PERSIST: Metric = Metric::new();
pub(crate) static NV_EXTENT_OUTCOME_BUILD: Metric = Metric::new();
pub(crate) static NV_EXTENT_LEDGER: Metric = Metric::new();
pub(crate) static NV_EXTENT_RESULT: Metric = Metric::new();
pub(crate) static NV_RECLAIM: Metric = Metric::new();
pub(crate) static NV_RECLAIM_READY_WAIT: Metric = Metric::new();
pub(crate) static NV_RECLAIM_HELP: Metric = Metric::new();
pub(crate) static NV_READ_TOTAL: Metric = Metric::new();
pub(crate) static NV_READ_CACHE_LOOKUP: Metric = Metric::new();
pub(crate) static NV_READ_WINDOW_TOTAL: Metric = Metric::new();
pub(crate) static NV_READ_WINDOW_ROUTE: Metric = Metric::new();
pub(crate) static NV_READ_WINDOW_IO: Metric = Metric::new();
pub(crate) static NV_READ_WINDOW_PUBLISH: Metric = Metric::new();
pub(crate) static NV_READ_DEVICE_IO: Metric = Metric::new();

const MAX_PROFILED_RTIO_WORKERS: usize = 16;
const MAX_PROFILED_CPUS: usize = 128;

#[derive(Clone, Copy)]
pub(crate) enum RtioWakeSource {
    Directed,
    DataComplete,
    DurableResult,
    Durability,
}

struct RtioWorkerScheduleMetrics {
    wake_requests: AtomicU64,
    wake_signals: AtomicU64,
    wake_coalesced: AtomicU64,
    directed_requests: AtomicU64,
    data_complete_requests: AtomicU64,
    durable_result_requests: AtomicU64,
    durability_requests: AtomicU64,
    service_rounds: AtomicU64,
    serviced_wakes: AtomicU64,
    wake_to_service_total_ns: AtomicU64,
    wake_to_service_max_ns: AtomicU64,
    pending_since_ns: AtomicU64,
    cpu_rounds: [AtomicU64; MAX_PROFILED_CPUS],
}

impl RtioWorkerScheduleMetrics {
    const fn new() -> Self {
        Self {
            wake_requests: AtomicU64::new(0),
            wake_signals: AtomicU64::new(0),
            wake_coalesced: AtomicU64::new(0),
            directed_requests: AtomicU64::new(0),
            data_complete_requests: AtomicU64::new(0),
            durable_result_requests: AtomicU64::new(0),
            durability_requests: AtomicU64::new(0),
            service_rounds: AtomicU64::new(0),
            serviced_wakes: AtomicU64::new(0),
            wake_to_service_total_ns: AtomicU64::new(0),
            wake_to_service_max_ns: AtomicU64::new(0),
            pending_since_ns: AtomicU64::new(0),
            cpu_rounds: [const { AtomicU64::new(0) }; MAX_PROFILED_CPUS],
        }
    }
}

static RTIO_WORKER_SCHEDULE: [RtioWorkerScheduleMetrics; MAX_PROFILED_RTIO_WORKERS] =
    [const { RtioWorkerScheduleMetrics::new() }; MAX_PROFILED_RTIO_WORKERS];

pub(crate) struct RtioWorkerScheduleSnapshot<'a> {
    pub(crate) wake_requests: u64,
    pub(crate) wake_signals: u64,
    pub(crate) wake_coalesced: u64,
    pub(crate) directed_requests: u64,
    pub(crate) data_complete_requests: u64,
    pub(crate) durable_result_requests: u64,
    pub(crate) durability_requests: u64,
    pub(crate) service_rounds: u64,
    pub(crate) serviced_wakes: u64,
    pub(crate) wake_to_service_total_ns: u64,
    pub(crate) wake_to_service_max_ns: u64,
    metrics: &'a RtioWorkerScheduleMetrics,
}

impl RtioWorkerScheduleSnapshot<'_> {
    pub(crate) fn cpu_rounds(&self, cpu: usize) -> u64 {
        self.metrics
            .cpu_rounds
            .get(cpu)
            .map_or(0, |rounds| rounds.load(Ordering::Relaxed))
    }
}

fn record_rtio_worker_wake_at(
    worker_id: usize,
    source: RtioWakeSource,
    signaled: bool,
    at_ns: u64,
) {
    let Some(worker) = RTIO_WORKER_SCHEDULE.get(worker_id) else {
        return;
    };
    worker.wake_requests.fetch_add(1, Ordering::Relaxed);
    match source {
        RtioWakeSource::Directed => &worker.directed_requests,
        RtioWakeSource::DataComplete => &worker.data_complete_requests,
        RtioWakeSource::DurableResult => &worker.durable_result_requests,
        RtioWakeSource::Durability => &worker.durability_requests,
    }
    .fetch_add(1, Ordering::Relaxed);
    if signaled {
        worker.wake_signals.fetch_add(1, Ordering::Relaxed);
        let _ = worker.pending_since_ns.compare_exchange(
            0,
            at_ns,
            Ordering::Relaxed,
            Ordering::Relaxed,
        );
    } else {
        worker.wake_coalesced.fetch_add(1, Ordering::Relaxed);
    }
}

pub(crate) fn record_rtio_worker_wake(worker_id: usize, source: RtioWakeSource, signaled: bool) {
    if rtio_metrics_enabled() {
        record_rtio_worker_wake_at(worker_id, source, signaled, now());
    }
}

fn record_rtio_worker_service_at(worker_id: usize, cpu: usize, at_ns: u64) {
    let Some(worker) = RTIO_WORKER_SCHEDULE.get(worker_id) else {
        return;
    };
    worker.service_rounds.fetch_add(1, Ordering::Relaxed);
    if let Some(rounds) = worker.cpu_rounds.get(cpu) {
        rounds.fetch_add(1, Ordering::Relaxed);
    }
    let pending_since = worker.pending_since_ns.swap(0, Ordering::Relaxed);
    if pending_since != 0 {
        let elapsed = at_ns.saturating_sub(pending_since);
        worker.serviced_wakes.fetch_add(1, Ordering::Relaxed);
        worker
            .wake_to_service_total_ns
            .fetch_add(elapsed, Ordering::Relaxed);
        worker
            .wake_to_service_max_ns
            .fetch_max(elapsed, Ordering::Relaxed);
    }
}

pub(crate) fn record_rtio_worker_service(worker_id: usize) {
    if rtio_metrics_enabled() {
        record_rtio_worker_service_at(worker_id, CpuId::current_racy().as_usize(), now());
    }
}

fn rtio_worker_schedule_snapshot(worker_id: usize) -> Option<RtioWorkerScheduleSnapshot<'static>> {
    let worker = RTIO_WORKER_SCHEDULE.get(worker_id)?;
    Some(RtioWorkerScheduleSnapshot {
        wake_requests: worker.wake_requests.load(Ordering::Relaxed),
        wake_signals: worker.wake_signals.load(Ordering::Relaxed),
        wake_coalesced: worker.wake_coalesced.load(Ordering::Relaxed),
        directed_requests: worker.directed_requests.load(Ordering::Relaxed),
        data_complete_requests: worker.data_complete_requests.load(Ordering::Relaxed),
        durable_result_requests: worker.durable_result_requests.load(Ordering::Relaxed),
        durability_requests: worker.durability_requests.load(Ordering::Relaxed),
        service_rounds: worker.service_rounds.load(Ordering::Relaxed),
        serviced_wakes: worker.serviced_wakes.load(Ordering::Relaxed),
        wake_to_service_total_ns: worker.wake_to_service_total_ns.load(Ordering::Relaxed),
        wake_to_service_max_ns: worker.wake_to_service_max_ns.load(Ordering::Relaxed),
        metrics: worker,
    })
}

#[cfg(ktest)]
fn reset_rtio_worker_schedule_for_test() {
    for worker in &RTIO_WORKER_SCHEDULE {
        for counter in [
            &worker.wake_requests,
            &worker.wake_signals,
            &worker.wake_coalesced,
            &worker.directed_requests,
            &worker.data_complete_requests,
            &worker.durable_result_requests,
            &worker.durability_requests,
            &worker.service_rounds,
            &worker.serviced_wakes,
            &worker.wake_to_service_total_ns,
            &worker.wake_to_service_max_ns,
            &worker.pending_since_ns,
        ] {
            counter.store(0, Ordering::Relaxed);
        }
        for rounds in &worker.cpu_rounds {
            rounds.store(0, Ordering::Relaxed);
        }
    }
}

struct RtioMultiWorkerMetrics {
    configured_workers: AtomicU64,
    active_workers: AtomicU64,
    peak_workers: AtomicU64,
    epochs: AtomicU64,
    epoch_batches: AtomicU64,
    epoch_pages: AtomicU64,
    device_flushes: AtomicU64,
    submitted_pages: AtomicU64,
    submitted_bios: AtomicU64,
    max_in_flight_pages: AtomicU64,
    current_in_flight_bios: AtomicU64,
    max_in_flight_bios: AtomicU64,
    in_flight_bios_sample_total: AtomicU64,
    in_flight_bios_samples: AtomicU64,
    completed_pages: AtomicU64,
    page_migration_latency_ns: AtomicU64,
    first_submission_ns: AtomicU64,
    last_completion_ns: AtomicU64,
    candidate_rounds: AtomicU64,
    candidate_pages: AtomicU64,
    candidate_queued_pages_sampled: AtomicU64,
    candidate_in_flight_pages_sampled: AtomicU64,
    candidate_completion_pages_sampled: AtomicU64,
    candidate_reclaim_pages_sampled: AtomicU64,
    candidate_pressure_rounds: AtomicU64,
}

impl RtioMultiWorkerMetrics {
    const fn new() -> Self {
        Self {
            configured_workers: AtomicU64::new(0),
            active_workers: AtomicU64::new(0),
            peak_workers: AtomicU64::new(0),
            epochs: AtomicU64::new(0),
            epoch_batches: AtomicU64::new(0),
            epoch_pages: AtomicU64::new(0),
            device_flushes: AtomicU64::new(0),
            submitted_pages: AtomicU64::new(0),
            submitted_bios: AtomicU64::new(0),
            max_in_flight_pages: AtomicU64::new(0),
            current_in_flight_bios: AtomicU64::new(0),
            max_in_flight_bios: AtomicU64::new(0),
            in_flight_bios_sample_total: AtomicU64::new(0),
            in_flight_bios_samples: AtomicU64::new(0),
            completed_pages: AtomicU64::new(0),
            page_migration_latency_ns: AtomicU64::new(0),
            first_submission_ns: AtomicU64::new(0),
            last_completion_ns: AtomicU64::new(0),
            candidate_rounds: AtomicU64::new(0),
            candidate_pages: AtomicU64::new(0),
            candidate_queued_pages_sampled: AtomicU64::new(0),
            candidate_in_flight_pages_sampled: AtomicU64::new(0),
            candidate_completion_pages_sampled: AtomicU64::new(0),
            candidate_reclaim_pages_sampled: AtomicU64::new(0),
            candidate_pressure_rounds: AtomicU64::new(0),
        }
    }
}

static RTIO_MULTI_WORKER: RtioMultiWorkerMetrics = RtioMultiWorkerMetrics::new();

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct RtioMultiWorkerSnapshot {
    pub(crate) configured_workers: u64,
    pub(crate) active_workers: u64,
    pub(crate) peak_workers: u64,
    pub(crate) epochs: u64,
    pub(crate) epoch_batches: u64,
    pub(crate) epoch_pages: u64,
    pub(crate) device_flushes: u64,
    pub(crate) submitted_pages: u64,
    pub(crate) submitted_bios: u64,
    pub(crate) max_in_flight_pages: u64,
    pub(crate) current_in_flight_bios: u64,
    pub(crate) max_in_flight_bios: u64,
    pub(crate) in_flight_bios_sample_total: u64,
    pub(crate) in_flight_bios_samples: u64,
    pub(crate) completed_pages: u64,
    pub(crate) page_migration_latency_ns: u64,
    pub(crate) first_submission_ns: u64,
    pub(crate) last_completion_ns: u64,
    pub(crate) candidate_rounds: u64,
    pub(crate) candidate_pages: u64,
    pub(crate) candidate_queued_pages_sampled: u64,
    pub(crate) candidate_in_flight_pages_sampled: u64,
    pub(crate) candidate_completion_pages_sampled: u64,
    pub(crate) candidate_reclaim_pages_sampled: u64,
    pub(crate) candidate_pressure_rounds: u64,
}

const fn rtio_metrics_enabled() -> bool {
    ENABLED || RTIO_DIAGNOSTICS_ENABLED || cfg!(ktest)
}

pub(crate) fn configure_rtio_workers(workers: usize) {
    if rtio_metrics_enabled() {
        RTIO_MULTI_WORKER
            .configured_workers
            .store(workers as u64, Ordering::Relaxed);
    }
}

pub(crate) struct RtioWorkerRound {
    recorded: bool,
}

pub(crate) fn enter_rtio_worker_round() -> RtioWorkerRound {
    let recorded = rtio_metrics_enabled();
    if recorded {
        let active = RTIO_MULTI_WORKER
            .active_workers
            .fetch_add(1, Ordering::Relaxed)
            + 1;
        RTIO_MULTI_WORKER
            .peak_workers
            .fetch_max(active, Ordering::Relaxed);
    }
    RtioWorkerRound { recorded }
}

impl Drop for RtioWorkerRound {
    fn drop(&mut self) {
        if self.recorded {
            RTIO_MULTI_WORKER
                .active_workers
                .fetch_sub(1, Ordering::Relaxed);
        }
    }
}

pub(crate) fn record_rtio_submission(pages: usize, bios: usize, in_flight_pages: usize) {
    if !rtio_metrics_enabled() {
        return;
    }
    RTIO_MULTI_WORKER
        .submitted_pages
        .fetch_add(pages as u64, Ordering::Relaxed);
    RTIO_MULTI_WORKER
        .submitted_bios
        .fetch_add(bios as u64, Ordering::Relaxed);
    RTIO_MULTI_WORKER
        .max_in_flight_pages
        .fetch_max(in_flight_pages as u64, Ordering::Relaxed);
    let now = now();
    let _ = RTIO_MULTI_WORKER.first_submission_ns.compare_exchange(
        0,
        now,
        Ordering::Relaxed,
        Ordering::Relaxed,
    );
}

pub(crate) fn record_rtio_bio_submission() {
    if !rtio_metrics_enabled() {
        return;
    }
    let current = RTIO_MULTI_WORKER
        .current_in_flight_bios
        .fetch_add(1, Ordering::Relaxed)
        + 1;
    RTIO_MULTI_WORKER
        .max_in_flight_bios
        .fetch_max(current, Ordering::Relaxed);
    RTIO_MULTI_WORKER
        .in_flight_bios_sample_total
        .fetch_add(current, Ordering::Relaxed);
    RTIO_MULTI_WORKER
        .in_flight_bios_samples
        .fetch_add(1, Ordering::Relaxed);
}

pub(crate) fn record_rtio_bio_completion() {
    if !rtio_metrics_enabled() {
        return;
    }
    let current = RTIO_MULTI_WORKER
        .current_in_flight_bios
        .fetch_sub(1, Ordering::Relaxed)
        .saturating_sub(1);
    RTIO_MULTI_WORKER
        .in_flight_bios_sample_total
        .fetch_add(current, Ordering::Relaxed);
    RTIO_MULTI_WORKER
        .in_flight_bios_samples
        .fetch_add(1, Ordering::Relaxed);
}

pub(crate) fn record_rtio_batch_completion(pages: usize, created_at_ns: u64, completed_at_ns: u64) {
    if !rtio_metrics_enabled() {
        return;
    }
    RTIO_MULTI_WORKER
        .completed_pages
        .fetch_add(pages as u64, Ordering::Relaxed);
    RTIO_MULTI_WORKER.page_migration_latency_ns.fetch_add(
        completed_at_ns
            .saturating_sub(created_at_ns)
            .saturating_mul(pages as u64),
        Ordering::Relaxed,
    );
    RTIO_MULTI_WORKER
        .last_completion_ns
        .store(completed_at_ns, Ordering::Relaxed);
}

pub(crate) fn record_rtio_candidate_round(
    pages: usize,
    queued_pages: usize,
    in_flight_pages: usize,
    completion_pages: usize,
    reclaim_pending_pages: usize,
    pressure: bool,
) {
    if !rtio_metrics_enabled() {
        return;
    }
    RTIO_MULTI_WORKER
        .candidate_rounds
        .fetch_add(1, Ordering::Relaxed);
    RTIO_MULTI_WORKER
        .candidate_pages
        .fetch_add(pages as u64, Ordering::Relaxed);
    RTIO_MULTI_WORKER
        .candidate_queued_pages_sampled
        .fetch_add(queued_pages as u64, Ordering::Relaxed);
    RTIO_MULTI_WORKER
        .candidate_in_flight_pages_sampled
        .fetch_add(in_flight_pages as u64, Ordering::Relaxed);
    RTIO_MULTI_WORKER
        .candidate_completion_pages_sampled
        .fetch_add(completion_pages as u64, Ordering::Relaxed);
    RTIO_MULTI_WORKER
        .candidate_reclaim_pages_sampled
        .fetch_add(reclaim_pending_pages as u64, Ordering::Relaxed);
    if pressure {
        RTIO_MULTI_WORKER
            .candidate_pressure_rounds
            .fetch_add(1, Ordering::Relaxed);
    }
}

pub(crate) fn record_rtio_epoch(batches: usize, pages: usize, device_flush: bool) {
    if !rtio_metrics_enabled() {
        return;
    }
    RTIO_MULTI_WORKER.epochs.fetch_add(1, Ordering::Relaxed);
    RTIO_MULTI_WORKER
        .epoch_batches
        .fetch_add(batches as u64, Ordering::Relaxed);
    RTIO_MULTI_WORKER
        .epoch_pages
        .fetch_add(pages as u64, Ordering::Relaxed);
    if device_flush {
        RTIO_MULTI_WORKER
            .device_flushes
            .fetch_add(1, Ordering::Relaxed);
    }
}

pub(crate) fn rtio_multi_worker_snapshot() -> RtioMultiWorkerSnapshot {
    RtioMultiWorkerSnapshot {
        configured_workers: RTIO_MULTI_WORKER.configured_workers.load(Ordering::Relaxed),
        active_workers: RTIO_MULTI_WORKER.active_workers.load(Ordering::Relaxed),
        peak_workers: RTIO_MULTI_WORKER.peak_workers.load(Ordering::Relaxed),
        epochs: RTIO_MULTI_WORKER.epochs.load(Ordering::Relaxed),
        epoch_batches: RTIO_MULTI_WORKER.epoch_batches.load(Ordering::Relaxed),
        epoch_pages: RTIO_MULTI_WORKER.epoch_pages.load(Ordering::Relaxed),
        device_flushes: RTIO_MULTI_WORKER.device_flushes.load(Ordering::Relaxed),
        submitted_pages: RTIO_MULTI_WORKER.submitted_pages.load(Ordering::Relaxed),
        submitted_bios: RTIO_MULTI_WORKER.submitted_bios.load(Ordering::Relaxed),
        max_in_flight_pages: RTIO_MULTI_WORKER
            .max_in_flight_pages
            .load(Ordering::Relaxed),
        current_in_flight_bios: RTIO_MULTI_WORKER
            .current_in_flight_bios
            .load(Ordering::Relaxed),
        max_in_flight_bios: RTIO_MULTI_WORKER.max_in_flight_bios.load(Ordering::Relaxed),
        in_flight_bios_sample_total: RTIO_MULTI_WORKER
            .in_flight_bios_sample_total
            .load(Ordering::Relaxed),
        in_flight_bios_samples: RTIO_MULTI_WORKER
            .in_flight_bios_samples
            .load(Ordering::Relaxed),
        completed_pages: RTIO_MULTI_WORKER.completed_pages.load(Ordering::Relaxed),
        page_migration_latency_ns: RTIO_MULTI_WORKER
            .page_migration_latency_ns
            .load(Ordering::Relaxed),
        first_submission_ns: RTIO_MULTI_WORKER
            .first_submission_ns
            .load(Ordering::Relaxed),
        last_completion_ns: RTIO_MULTI_WORKER.last_completion_ns.load(Ordering::Relaxed),
        candidate_rounds: RTIO_MULTI_WORKER.candidate_rounds.load(Ordering::Relaxed),
        candidate_pages: RTIO_MULTI_WORKER.candidate_pages.load(Ordering::Relaxed),
        candidate_queued_pages_sampled: RTIO_MULTI_WORKER
            .candidate_queued_pages_sampled
            .load(Ordering::Relaxed),
        candidate_in_flight_pages_sampled: RTIO_MULTI_WORKER
            .candidate_in_flight_pages_sampled
            .load(Ordering::Relaxed),
        candidate_completion_pages_sampled: RTIO_MULTI_WORKER
            .candidate_completion_pages_sampled
            .load(Ordering::Relaxed),
        candidate_reclaim_pages_sampled: RTIO_MULTI_WORKER
            .candidate_reclaim_pages_sampled
            .load(Ordering::Relaxed),
        candidate_pressure_rounds: RTIO_MULTI_WORKER
            .candidate_pressure_rounds
            .load(Ordering::Relaxed),
    }
}

#[cfg(ktest)]
fn reset_rtio_multi_worker_for_test() {
    for counter in [
        &RTIO_MULTI_WORKER.configured_workers,
        &RTIO_MULTI_WORKER.active_workers,
        &RTIO_MULTI_WORKER.peak_workers,
        &RTIO_MULTI_WORKER.epochs,
        &RTIO_MULTI_WORKER.epoch_batches,
        &RTIO_MULTI_WORKER.epoch_pages,
        &RTIO_MULTI_WORKER.device_flushes,
        &RTIO_MULTI_WORKER.submitted_pages,
        &RTIO_MULTI_WORKER.submitted_bios,
        &RTIO_MULTI_WORKER.max_in_flight_pages,
        &RTIO_MULTI_WORKER.current_in_flight_bios,
        &RTIO_MULTI_WORKER.max_in_flight_bios,
        &RTIO_MULTI_WORKER.in_flight_bios_sample_total,
        &RTIO_MULTI_WORKER.in_flight_bios_samples,
        &RTIO_MULTI_WORKER.completed_pages,
        &RTIO_MULTI_WORKER.page_migration_latency_ns,
        &RTIO_MULTI_WORKER.first_submission_ns,
        &RTIO_MULTI_WORKER.last_completion_ns,
        &RTIO_MULTI_WORKER.candidate_rounds,
        &RTIO_MULTI_WORKER.candidate_pages,
        &RTIO_MULTI_WORKER.candidate_queued_pages_sampled,
        &RTIO_MULTI_WORKER.candidate_in_flight_pages_sampled,
        &RTIO_MULTI_WORKER.candidate_completion_pages_sampled,
        &RTIO_MULTI_WORKER.candidate_reclaim_pages_sampled,
        &RTIO_MULTI_WORKER.candidate_pressure_rounds,
    ] {
        counter.store(0, Ordering::Relaxed);
    }
}

/// Mount-local worker bindings and accepted migration data submissions.
pub(super) struct RtioQueueProfile {
    workers: usize,
    submissions: Vec<RtioQueueSubmissions>,
}

struct RtioQueueSubmissions {
    pages: AtomicU64,
    bios: AtomicU64,
    leader_attempts: AtomicU64,
    leader_wins: AtomicU64,
    completion_batches: AtomicU64,
    completion_pages: AtomicU64,
    max_data_complete_depth: AtomicU64,
    max_durable_result_depth: AtomicU64,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) struct RtioQueueSubmissionSnapshot {
    pub(super) pages: u64,
    pub(super) bios: u64,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) struct RtioOwnerSnapshot {
    pub(super) leader_attempts: u64,
    pub(super) leader_wins: u64,
    pub(super) completion_batches: u64,
    pub(super) completion_pages: u64,
    pub(super) max_data_complete_depth: u64,
    pub(super) max_durable_result_depth: u64,
}

impl RtioQueueProfile {
    pub(super) fn new(workers: usize, submission_queues: u16) -> Self {
        Self {
            workers,
            submissions: (0..submission_queues)
                .map(|_| RtioQueueSubmissions {
                    pages: AtomicU64::new(0),
                    bios: AtomicU64::new(0),
                    leader_attempts: AtomicU64::new(0),
                    leader_wins: AtomicU64::new(0),
                    completion_batches: AtomicU64::new(0),
                    completion_pages: AtomicU64::new(0),
                    max_data_complete_depth: AtomicU64::new(0),
                    max_durable_result_depth: AtomicU64::new(0),
                })
                .collect(),
        }
    }

    pub(super) fn worker_count(&self) -> usize {
        self.workers
    }

    pub(super) fn record_worker_mapping(
        &self,
        device: &dyn aster_block::BlockDevice,
        worker_id: usize,
    ) {
        if ENABLED {
            ostd::error!(
                "[PIPELINE] name=rtio_worker_mapping device={} worker={} queue={}",
                device.name(),
                worker_id,
                worker_id
            );
        }
    }

    pub(super) fn record_submission(&self, queue_id: u16, pages: usize, bios: usize) {
        if !rtio_metrics_enabled() {
            return;
        }
        let submission = &self.submissions[usize::from(queue_id)];
        submission.pages.fetch_add(pages as u64, Ordering::Relaxed);
        submission.bios.fetch_add(bios as u64, Ordering::Relaxed);
    }

    pub(super) fn submission_snapshot(&self, queue_id: u16) -> Option<RtioQueueSubmissionSnapshot> {
        let submission = self.submissions.get(usize::from(queue_id))?;
        Some(RtioQueueSubmissionSnapshot {
            pages: submission.pages.load(Ordering::Relaxed),
            bios: submission.bios.load(Ordering::Relaxed),
        })
    }

    pub(super) fn record_leader_attempt(&self, worker_id: usize, won: bool) {
        if !rtio_metrics_enabled() {
            return;
        }
        let Some(worker) = self.submissions.get(worker_id) else {
            return;
        };
        worker.leader_attempts.fetch_add(1, Ordering::Relaxed);
        if won {
            worker.leader_wins.fetch_add(1, Ordering::Relaxed);
        }
    }

    pub(super) fn record_owner_completion(
        &self,
        worker_id: usize,
        pages: usize,
        batches: usize,
        data_complete_depth: usize,
        durable_result_depth: usize,
    ) {
        if !rtio_metrics_enabled() {
            return;
        }
        let Some(worker) = self.submissions.get(worker_id) else {
            return;
        };
        worker
            .completion_batches
            .fetch_add(batches as u64, Ordering::Relaxed);
        worker
            .completion_pages
            .fetch_add(pages as u64, Ordering::Relaxed);
        worker
            .max_data_complete_depth
            .fetch_max(data_complete_depth as u64, Ordering::Relaxed);
        worker
            .max_durable_result_depth
            .fetch_max(durable_result_depth as u64, Ordering::Relaxed);
    }

    pub(super) fn owner_snapshot(&self, worker_id: usize) -> Option<RtioOwnerSnapshot> {
        let worker = self.submissions.get(worker_id)?;
        Some(RtioOwnerSnapshot {
            leader_attempts: worker.leader_attempts.load(Ordering::Relaxed),
            leader_wins: worker.leader_wins.load(Ordering::Relaxed),
            completion_batches: worker.completion_batches.load(Ordering::Relaxed),
            completion_pages: worker.completion_pages.load(Ordering::Relaxed),
            max_data_complete_depth: worker.max_data_complete_depth.load(Ordering::Relaxed),
            max_durable_result_depth: worker.max_durable_result_depth.load(Ordering::Relaxed),
        })
    }

    fn dump_snapshot(
        &self,
        device: &dyn aster_block::BlockDevice,
        fs_id: u64,
        runtimes: &[Arc<super::migration::worker::RtioWorkerRuntime>],
    ) {
        for worker_id in 0..self.workers {
            let submission = self.submission_snapshot(worker_id as u16).unwrap();
            let owner = self.owner_snapshot(worker_id).unwrap();
            let load = crate::fs::rnvpc::pool()
                .and_then(|pool| pool.migration_worker_load_snapshot(fs_id, worker_id))
                .unwrap_or_default();
            let (data_complete_depth, durable_result_depth) = runtimes
                .get(worker_id)
                .map(|runtime| {
                    (
                        runtime.data_complete_depth(),
                        runtime.durable_result_depth(),
                    )
                })
                .unwrap_or_default();
            let schedule = rtio_worker_schedule_snapshot(worker_id).unwrap();
            let mut cpu_rounds = String::new();
            for cpu in 0..MAX_PROFILED_CPUS {
                let rounds = schedule.cpu_rounds(cpu);
                if rounds != 0 {
                    if !cpu_rounds.is_empty() {
                        cpu_rounds.push(',');
                    }
                    let _ = write!(cpu_rounds, "{}:{}", cpu, rounds);
                }
            }
            ostd::error!(
                "[PIPELINE] name=rtio_worker device={} worker={} queue={} submitted_pages={} submitted_bios={} leader_attempts={} leader_wins={} completion_batches={} completion_pages={} max_data_complete_depth={} max_durable_result_depth={} data_complete_depth={} durable_result_depth={} owned_inodes={} queued_dirty_pages={} in_flight_pages={} completion_pending_pages={} ready_inode_dequeues={} ready_inode_empty={} ready_inode_invalid={} entry_state_conflicts={} wake_requests={} wake_signals={} wake_coalesced={} directed_wakes={} data_complete_wakes={} durable_result_wakes={} durability_wakes={} service_rounds={} serviced_wakes={} wake_to_service_total_ns={} wake_to_service_max_ns={} cpu_rounds={}",
                device.name(),
                worker_id,
                worker_id,
                submission.pages,
                submission.bios,
                owner.leader_attempts,
                owner.leader_wins,
                owner.completion_batches,
                owner.completion_pages,
                owner.max_data_complete_depth,
                owner.max_durable_result_depth,
                data_complete_depth,
                durable_result_depth,
                load.owned_inodes,
                load.queued_dirty_pages,
                load.in_flight_pages,
                load.completion_pending_pages,
                load.ready_inode_dequeues,
                load.ready_inode_empty,
                load.ready_inode_invalid,
                load.entry_state_conflicts,
                schedule.wake_requests,
                schedule.wake_signals,
                schedule.wake_coalesced,
                schedule.directed_requests,
                schedule.data_complete_requests,
                schedule.durable_result_requests,
                schedule.durability_requests,
                schedule.service_rounds,
                schedule.serviced_wakes,
                schedule.wake_to_service_total_ns,
                schedule.wake_to_service_max_ns,
                cpu_rounds,
            );
        }
        // Queue snapshots are taken only at the existing report boundary.
        for queue_id in 0..device.metadata().nr_submission_queues {
            let Some(queue) = device.queue_diagnostics(queue_id) else {
                ostd::error!(
                    "[PIPELINE] name=block_submission_queue device={} queue={} supported=false",
                    device.name(),
                    queue_id
                );
                continue;
            };
            ostd::error!(
                "[PIPELINE] name=block_submission_queue device={} queue={} supported=true queued_bios={} queued_pages={} submitted_bios={} submitted_pages={} staging_depth={} max_sampled_staging_depth={} descriptor_wait_count={} descriptor_wait_ticks={} active_forwarders={} peak_forwarders={} irq_completions={} in_flight_requests={} max_in_flight_requests={}",
                device.name(),
                queue_id,
                queue.queued_bios,
                queue.queued_pages,
                queue.submitted_bios,
                queue.submitted_pages,
                queue.staging_depth,
                queue.max_sampled_staging_depth,
                queue.descriptor_wait_count,
                queue.descriptor_wait_ticks,
                queue.active_forwarders,
                queue.peak_forwarders,
                queue.irq_completions,
                queue.in_flight_requests,
                queue.max_in_flight_requests,
            );
        }
    }
}

pub(super) fn dump_snapshot(
    device: &dyn aster_block::BlockDevice,
    queues: &RtioQueueProfile,
    fs_id: u64,
    runtimes: &[Arc<super::migration::worker::RtioWorkerRuntime>],
) {
    if !rtio_metrics_enabled() {
        return;
    }
    queues.dump_snapshot(device, fs_id, runtimes);
    if ENABLED
        && NATIVE_FOREGROUND_TOTAL.count() == 0
        && NV_FOREGROUND_TOTAL.count() == 0
        && NATIVE_READ_TOTAL.count() == 0
        && NATIVE_DIRECT_READ_PLAN.count() == 0
        && NV_READ_TOTAL.count() == 0
    {
        return;
    }
    for (name, metric) in [
        ("native_foreground_total", &NATIVE_FOREGROUND_TOTAL),
        ("native_foreground_body", &NATIVE_FOREGROUND_BODY),
        ("native_pressure_wait", &NATIVE_PRESSURE_WAIT),
        ("native_flush_total", &NATIVE_FLUSH_TOTAL),
        ("native_delalloc", &NATIVE_DELALLOC),
        ("native_dirty_scan", &NATIVE_DIRTY_SCAN),
        ("native_data_submit", &NATIVE_DATA_SUBMIT),
        ("native_completion_wait", &NATIVE_COMPLETION_WAIT),
        ("native_metadata_finish", &NATIVE_METADATA_FINISH),
        ("native_read_total", &NATIVE_READ_TOTAL),
        ("native_read_reserve", &NATIVE_READ_RESERVE),
        ("native_read_prefetch", &NATIVE_READ_PREFETCH),
        ("native_read_body", &NATIVE_READ_BODY),
        ("native_read_device_io", &NATIVE_READ_DEVICE_IO),
        ("native_read_vmo_commit", &NATIVE_READ_VMO_COMMIT),
        ("native_read_vmo_allocate", &NATIVE_READ_VMO_ALLOCATE),
        ("native_read_vmo_backend", &NATIVE_READ_VMO_BACKEND),
        ("native_read_vmo_submit", &NATIVE_READ_VMO_SUBMIT),
        ("native_read_vmo_wait", &NATIVE_READ_VMO_WAIT),
        ("native_read_vmo_copy", &NATIVE_READ_VMO_COPY),
        ("native_read_staging_alloc", &NATIVE_READ_STAGING_ALLOC),
        ("native_read_staging_copy", &NATIVE_READ_STAGING_COPY),
        ("native_read_staging_drop", &NATIVE_READ_STAGING_DROP),
        ("native_direct_read_plan", &NATIVE_DIRECT_READ_PLAN),
        ("native_direct_read_wait", &NATIVE_DIRECT_READ_WAIT),
        ("native_direct_read_copy", &NATIVE_DIRECT_READ_COPY),
        ("nv_foreground_total", &NV_FOREGROUND_TOTAL),
        ("nv_foreground_write_step_1", &NV_FOREGROUND_WRITE_STEP_1),
        ("nv_foreground_write_step_2", &NV_FOREGROUND_WRITE_STEP_2),
        ("nv_foreground_write_step_3", &NV_FOREGROUND_WRITE_STEP_3),
        ("nv_foreground_write_step_4", &NV_FOREGROUND_WRITE_STEP_4),
        ("nv_foreground_write_commit", &NV_FOREGROUND_WRITE_COMMIT),
        ("nv_foreground_ssd_allocate", &NV_FOREGROUND_SSD_ALLOCATE),
        ("nv_foreground_group_reserve", &NV_FOREGROUND_GROUP_RESERVE),
        (
            "nv_foreground_block_allocate",
            &NV_FOREGROUND_BLOCK_ALLOCATE,
        ),
        (
            "nv_foreground_allocation_metadata",
            &NV_FOREGROUND_ALLOCATION_METADATA,
        ),
        (
            "nv_foreground_allocation_record_publish",
            &NV_FOREGROUND_ALLOCATION_RECORD_PUBLISH,
        ),
        (
            "nv_foreground_allocation_record_reclaim",
            &NV_FOREGROUND_ALLOCATION_RECORD_RECLAIM,
        ),
        ("nv_foreground_pre_guard", &NV_FOREGROUND_PRE_GUARD),
        (
            "nv_foreground_publication_acquire",
            &NV_FOREGROUND_PUBLICATION_ACQUIRE,
        ),
        (
            "nv_foreground_guarded_latest_copy",
            &NV_FOREGROUND_GUARDED_LATEST_COPY,
        ),
        ("nv_foreground_plan", &NV_FOREGROUND_PLAN),
        ("nv_foreground_plan_inode", &NV_FOREGROUND_PLAN_INODE),
        ("nv_foreground_plan_redirect", &NV_FOREGROUND_PLAN_REDIRECT),
        ("nv_foreground_plan_tree", &NV_FOREGROUND_PLAN_TREE),
        (
            "nv_foreground_plan_tree_read",
            &NV_FOREGROUND_PLAN_TREE_READ,
        ),
        ("nv_foreground_plan_build", &NV_FOREGROUND_PLAN_BUILD),
        ("nv_foreground_span_prepare", &NV_FOREGROUND_SPAN_PREPARE),
        ("nv_foreground_data_reserve", &NV_FOREGROUND_DATA_RESERVE),
        (
            "nv_foreground_allocation_goal",
            &NV_FOREGROUND_ALLOCATION_GOAL,
        ),
        ("nv_foreground_request_build", &NV_FOREGROUND_REQUEST_BUILD),
        ("nv_foreground_post_commit", &NV_FOREGROUND_POST_COMMIT),
        ("nv_foreground_persist", &NV_FOREGROUND_PERSIST),
        ("nv_commit_prepare", &NV_COMMIT_PREPARE),
        ("nv_commit_admission", &NV_COMMIT_ADMISSION),
        ("nv_commit_redirect", &NV_COMMIT_REDIRECT),
        (
            "nv_commit_redirect_transaction",
            &NV_COMMIT_REDIRECT_TRANSACTION,
        ),
        ("nv_commit_redirect_activate", &NV_COMMIT_REDIRECT_ACTIVATE),
        (
            "nv_commit_admission_transfer",
            &NV_COMMIT_ADMISSION_TRANSFER,
        ),
        ("nv_commit_inode_slot", &NV_COMMIT_INODE_SLOT),
        (
            "nv_commit_native_residency_init",
            &NV_COMMIT_NATIVE_RESIDENCY_INIT,
        ),
        (
            "nv_commit_native_shared_gate",
            &NV_COMMIT_NATIVE_SHARED_GATE,
        ),
        ("nv_commit_native_slot_lock", &NV_COMMIT_NATIVE_SLOT_LOCK),
        ("nv_commit_native_slot_load", &NV_COMMIT_NATIVE_SLOT_LOAD),
        ("nv_commit_native_slot_patch", &NV_COMMIT_NATIVE_SLOT_PATCH),
        (
            "nv_commit_native_slot_persist",
            &NV_COMMIT_NATIVE_SLOT_PERSIST,
        ),
        (
            "nv_commit_native_slot_reclaim",
            &NV_COMMIT_NATIVE_SLOT_RECLAIM,
        ),
        ("nv_commit_post_state", &NV_COMMIT_POST_STATE),
        ("nv_commit_volatile_inode", &NV_COMMIT_VOLATILE_INODE),
        ("nv_commit_cache_invalidate", &NV_COMMIT_CACHE_INVALIDATE),
        ("nv_commit_migration_notify", &NV_COMMIT_MIGRATION_NOTIFY),
        ("nv_capacity_wait", &NV_CAPACITY_WAIT),
        ("nv_flush_total", &NV_FLUSH_TOTAL),
        ("nv_candidate_select", &NV_CANDIDATE_SELECT),
        ("nv_target_prepare", &NV_TARGET_PREPARE),
        ("nv_data_submit", &NV_DATA_SUBMIT),
        ("nv_metadata_submit", &NV_METADATA_SUBMIT),
        ("nv_metadata_batch_build", &NV_METADATA_BATCH_BUILD),
        (
            "nv_metadata_allocation_publish",
            &NV_METADATA_ALLOCATION_PUBLISH,
        ),
        ("nv_metadata_extent_install", &NV_METADATA_EXTENT_INSTALL),
        ("nv_metadata_redirect_commit", &NV_METADATA_REDIRECT_COMMIT),
        ("nv_mapping_free_pages", &NV_MAPPING_FREE_PAGES),
        ("nv_admission_credits", &NV_ADMISSION_CREDITS),
        ("nv_migration_physical_runs", &NV_MIGRATION_PHYSICAL_RUNS),
        ("nv_migration_bios", &NV_MIGRATION_BIOS),
        ("nv_migration_redirtied", &NV_MIGRATION_REDIRTIED),
        ("nv_mapping_reuse", &NV_MAPPING_REUSE),
        ("nv_residency_removals", &NV_RESIDENCY_REMOVALS),
        ("nv_quarantined_targets", &NV_QUARANTINED_TARGETS),
        ("nv_async_ready_wait", &NV_ASYNC_READY_WAIT),
        ("nv_completion_queue_wait", &NV_COMPLETION_QUEUE_WAIT),
        ("nv_completion_total", &NV_COMPLETION_TOTAL),
        ("nv_device_flush", &NV_DEVICE_FLUSH),
        ("nv_extent_publish", &NV_EXTENT_PUBLISH),
        ("nv_extent_group", &NV_EXTENT_GROUP),
        ("nv_extent_prepare", &NV_EXTENT_PREPARE),
        ("nv_extent_publication_lock", &NV_EXTENT_PUBLICATION_LOCK),
        ("nv_extent_member_validate", &NV_EXTENT_MEMBER_VALIDATE),
        ("nv_extent_reverse_lookup", &NV_EXTENT_REVERSE_LOOKUP),
        ("nv_extent_leaf_lock", &NV_EXTENT_LEAF_LOCK),
        ("nv_extent_leaf_read", &NV_EXTENT_LEAF_READ),
        ("nv_extent_leaf_validate", &NV_EXTENT_LEAF_VALIDATE),
        ("nv_extent_target_persist", &NV_EXTENT_TARGET_PERSIST),
        ("nv_extent_credit_scan", &NV_EXTENT_CREDIT_SCAN),
        ("nv_extent_credit_persist", &NV_EXTENT_CREDIT_PERSIST),
        ("nv_extent_outcome_build", &NV_EXTENT_OUTCOME_BUILD),
        ("nv_extent_ledger", &NV_EXTENT_LEDGER),
        ("nv_extent_result", &NV_EXTENT_RESULT),
        ("nv_reclaim", &NV_RECLAIM),
        ("nv_reclaim_ready_wait", &NV_RECLAIM_READY_WAIT),
        ("nv_reclaim_help", &NV_RECLAIM_HELP),
        ("nv_read_total", &NV_READ_TOTAL),
        ("nv_read_cache_lookup", &NV_READ_CACHE_LOOKUP),
        ("nv_read_window_total", &NV_READ_WINDOW_TOTAL),
        ("nv_read_window_route", &NV_READ_WINDOW_ROUTE),
        ("nv_read_window_io", &NV_READ_WINDOW_IO),
        ("nv_read_window_publish", &NV_READ_WINDOW_PUBLISH),
        ("nv_read_device_io", &NV_READ_DEVICE_IO),
    ] {
        let mut histogram = String::new();
        histogram.push('[');
        for index in 0..HISTOGRAM_BINS {
            if index != 0 {
                histogram.push(',');
            }
            let _ = write!(histogram, "{}", metric.histogram_bucket_count(index));
        }
        histogram.push(']');
        ostd::error!(
            "[PIPELINE] name={} count={} total_ns={} max_ns={} units={} bins={}",
            name,
            metric.count(),
            metric.total_ns(),
            metric.max_ns(),
            metric.units(),
            histogram
        );
    }
    let rtio = rtio_multi_worker_snapshot();
    ostd::error!(
        "[PIPELINE] name=rtio_multi_worker configured={} active={} peak={} epochs={} epoch_batches={} epoch_pages={} device_flushes={} submitted_pages={} submitted_bios={} max_in_flight_pages={} current_in_flight_bios={} max_in_flight_bios={} in_flight_bios_sample_total={} in_flight_bios_samples={} completed_pages={} page_migration_latency_ns={} first_submission_ns={} last_completion_ns={} candidate_rounds={} candidate_pages={} candidate_queued_pages_sampled={} candidate_in_flight_pages_sampled={} candidate_completion_pages_sampled={} candidate_reclaim_pages_sampled={} candidate_pressure_rounds={}",
        rtio.configured_workers,
        rtio.active_workers,
        rtio.peak_workers,
        rtio.epochs,
        rtio.epoch_batches,
        rtio.epoch_pages,
        rtio.device_flushes,
        rtio.submitted_pages,
        rtio.submitted_bios,
        rtio.max_in_flight_pages,
        rtio.current_in_flight_bios,
        rtio.max_in_flight_bios,
        rtio.in_flight_bios_sample_total,
        rtio.in_flight_bios_samples,
        rtio.completed_pages,
        rtio.page_migration_latency_ns,
        rtio.first_submission_ns,
        rtio.last_completion_ns,
        rtio.candidate_rounds,
        rtio.candidate_pages,
        rtio.candidate_queued_pages_sampled,
        rtio.candidate_in_flight_pages_sampled,
        rtio.candidate_completion_pages_sampled,
        rtio.candidate_reclaim_pages_sampled,
        rtio.candidate_pressure_rounds,
    );
}

#[cfg(ktest)]
mod tests {
    use ostd::prelude::ktest;

    use super::*;

    #[ktest]
    fn pipeline_histogram_uses_power_of_two_upper_bounds() {
        assert_eq!(histogram_bucket(0), 0);
        assert_eq!(histogram_bucket(1), 0);
        assert_eq!(histogram_bucket(2), 1);
        assert_eq!(histogram_bucket(3), 2);
        assert_eq!(histogram_bucket(4), 2);
        assert_eq!(histogram_bucket(u64::MAX), HISTOGRAM_BINS - 1);
    }

    #[ktest]
    fn rtio_queue_profiles_are_mount_scoped() {
        let first = RtioQueueProfile::new(2, 4);
        let second = RtioQueueProfile::new(1, 1);
        first.record_submission(0, 4, 2);
        first.record_submission(1, 8, 3);
        first.record_submission(0, 2, 1);
        assert_eq!(first.worker_count(), 2);
        assert_eq!(
            first.submission_snapshot(0).unwrap(),
            RtioQueueSubmissionSnapshot { pages: 6, bios: 3 }
        );
        assert_eq!(
            first.submission_snapshot(1).unwrap(),
            RtioQueueSubmissionSnapshot { pages: 8, bios: 3 }
        );
        assert_eq!(
            first.submission_snapshot(2).unwrap(),
            RtioQueueSubmissionSnapshot { pages: 0, bios: 0 }
        );
        assert_eq!(first.submission_snapshot(4), None);
        assert_eq!(second.worker_count(), 1);
        assert_eq!(
            second.submission_snapshot(0).unwrap(),
            RtioQueueSubmissionSnapshot { pages: 0, bios: 0 }
        );
    }

    #[ktest]
    fn rtio_multi_worker_counter_accounting() {
        reset_rtio_multi_worker_for_test();
        configure_rtio_workers(4);
        let first = enter_rtio_worker_round();
        let second = enter_rtio_worker_round();
        record_rtio_submission(32, 1, 32);
        record_rtio_submission(64, 2, 96);
        record_rtio_candidate_round(12, 20, 3, 0, 4, true);
        record_rtio_candidate_round(1024, 18, 7, 0, 2, false);
        record_rtio_epoch(2, 96, true);
        drop(second);
        drop(first);

        let snapshot = rtio_multi_worker_snapshot();
        assert_eq!(snapshot.configured_workers, 4);
        assert_eq!(snapshot.active_workers, 0);
        assert_eq!(snapshot.peak_workers, 2);
        assert_eq!(snapshot.epochs, 1);
        assert_eq!(snapshot.epoch_batches, 2);
        assert_eq!(snapshot.epoch_pages, 96);
        assert_eq!(snapshot.device_flushes, 1);
        assert_eq!(snapshot.submitted_pages, 96);
        assert_eq!(snapshot.submitted_bios, 3);
        assert_eq!(snapshot.max_in_flight_pages, 96);
        assert_eq!(snapshot.candidate_rounds, 2);
        assert_eq!(snapshot.candidate_pages, 1036);
        assert_eq!(snapshot.candidate_queued_pages_sampled, 38);
        assert_eq!(snapshot.candidate_in_flight_pages_sampled, 10);
        assert_eq!(snapshot.candidate_completion_pages_sampled, 0);
        assert_eq!(snapshot.candidate_reclaim_pages_sampled, 6);
        assert_eq!(snapshot.candidate_pressure_rounds, 1);
    }

    #[ktest]
    fn rtio_owner_diagnostics_are_mount_scoped() {
        let profile = RtioQueueProfile::new(2, 4);
        profile.record_leader_attempt(0, true);
        profile.record_leader_attempt(1, false);
        profile.record_owner_completion(0, 32, 2, 3, 1);
        let first = profile.owner_snapshot(0).unwrap();
        let second = profile.owner_snapshot(1).unwrap();
        assert_eq!(first.leader_attempts, 1);
        assert_eq!(first.leader_wins, 1);
        assert_eq!(first.completion_batches, 2);
        assert_eq!(first.completion_pages, 32);
        assert_eq!(first.max_data_complete_depth, 3);
        assert_eq!(first.max_durable_result_depth, 1);
        assert_eq!(second.leader_attempts, 1);
        assert_eq!(second.leader_wins, 0);
        assert_eq!(second.completion_pages, 0);
    }

    #[ktest]
    fn rtio_worker_wake_diagnostics_account_for_coalescing_delay_and_cpu() {
        reset_rtio_worker_schedule_for_test();
        record_rtio_worker_wake_at(2, RtioWakeSource::Directed, true, 100);
        record_rtio_worker_wake_at(2, RtioWakeSource::Directed, false, 110);
        record_rtio_worker_wake_at(2, RtioWakeSource::DataComplete, true, 120);
        record_rtio_worker_service_at(2, 7, 180);

        let snapshot = rtio_worker_schedule_snapshot(2).unwrap();
        assert_eq!(snapshot.wake_requests, 3);
        assert_eq!(snapshot.wake_signals, 2);
        assert_eq!(snapshot.wake_coalesced, 1);
        assert_eq!(snapshot.directed_requests, 2);
        assert_eq!(snapshot.data_complete_requests, 1);
        assert_eq!(snapshot.service_rounds, 1);
        assert_eq!(snapshot.serviced_wakes, 1);
        assert_eq!(snapshot.wake_to_service_total_ns, 80);
        assert_eq!(snapshot.wake_to_service_max_ns, 80);
        assert_eq!(snapshot.cpu_rounds(7), 1);
        assert_eq!(snapshot.cpu_rounds(6), 0);
    }
}
