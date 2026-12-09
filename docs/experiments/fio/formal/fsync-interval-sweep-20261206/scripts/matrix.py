#!/usr/bin/env python3
"""Canonical matrix and result parser for the fsync-interval sweep."""

from __future__ import annotations

import argparse
from dataclasses import asdict, dataclass
import json
from pathlib import Path
import re


MIB = 1024 * 1024
SYSTEMS = ("ext4", "nvlog", "strata", "achilles")
DEVICES = ("nvme", "sata")
WORKLOADS = ("append-write", "overwrite-randwrite")
FSYNC_BLOCKS = (1, 4, 16, 64)
REPEATS = (1, 2, 3)


@dataclass(frozen=True)
class Point:
    system: str
    device: str
    workload: str
    fsync_blocks: int
    repeat: int
    bs: str = "4k"
    jobs: int = 8
    per_file_mib: int = 1024

    @property
    def case(self) -> str:
        return (
            f"fsync-{self.device}-{self.system}-{self.workload}-"
            f"n{self.fsync_blocks}-r{self.repeat}"
        )

    @property
    def expected_bytes(self) -> int:
        return self.jobs * self.per_file_mib * MIB

    @property
    def prepare(self) -> bool:
        return self.workload == "overwrite-randwrite"

    @property
    def fio_rw(self) -> str:
        return "write" if self.workload == "append-write" else "randwrite"

    @property
    def sync_semantics(self) -> str:
        if self.system == "strata":
            return "write-durable-fsync-noop"
        if self.system == "achilles":
            return "write-durable-fsync-api"
        return "fsync-durable"


def formal_matrix(system: str | None = None) -> list[Point]:
    systems = SYSTEMS if system is None else (system,)
    if any(value not in SYSTEMS for value in systems):
        raise ValueError(f"unsupported system: {system}")
    return [
        Point(fs, device, workload, interval, repeat)
        for repeat in REPEATS
        for device in DEVICES
        for workload in WORKLOADS
        for interval in FSYNC_BLOCKS
        for fs in systems
    ]


def point_by_case(case: str) -> Point:
    try:
        return next(point for point in formal_matrix() if point.case == case)
    except StopIteration as error:
        raise ValueError(f"unknown case: {case}") from error


def _fio_payload(raw: str, case: str) -> dict:
    begin = f"FULL_E2E_FIO_START {case}\n"
    end = f"FULL_E2E_FIO_END {case}"
    if begin not in raw or end not in raw:
        raise ValueError(f"{case}: incomplete fio markers")
    payload = raw.split(begin, 1)[1].split(end, 1)[0]
    return json.JSONDecoder().raw_decode(payload[payload.index("{"):])[0]


def parse_result(point_dir: Path, point: Point) -> dict[str, object]:
    raw = point_dir.joinpath("qemu.log").read_bytes().decode(errors="replace")
    raw = re.sub(r"\x1b\[[0-9;]*m", "", raw).replace("\r", "")
    completion = re.search(
        rf"^FULL_E2E_COMPLETE case={re.escape(point.case)} (.*)$", raw, re.MULTILINE
    )
    if completion is None:
        raise ValueError(f"{point.case}: missing completion marker")
    fields = dict(re.findall(r"(\w+)=([^\s]+)", completion.group(1)))
    for field in ("fio_status", "sync_status", "umount_status"):
        if fields.get(field) != "0":
            raise ValueError(f"{point.case}: {field} is not zero")
    fio = _fio_payload(raw, point.case)
    if "threads" in fio and "jobs" not in fio:
        io_bytes = int(fio.get("write_bytes", 0))
        if io_bytes != point.expected_bytes:
            raise ValueError(
                f"{point.case}: wrote {io_bytes} bytes, expected {point.expected_bytes}"
            )
        fsync_calls = int(fio.get("fsyncs", 0))
        return {
            **asdict(point),
            "case": point.case,
            "expected_bytes": point.expected_bytes,
            "sync_semantics": point.sync_semantics,
            "io_bytes": io_bytes,
            "fio_mib_s": float(fio["mib_per_second"]),
            "iops": float(fio["mib_per_second"]) * 256,
            "mean_latency_us": float(fio["mean_latency_us"]),
            "p99_latency_us": float(fio.get("p99_latency_us", 0)),
            "fsync_calls": fsync_calls,
            "expected_periodic_fsync_calls": (
                point.expected_bytes // (4096 * point.fsync_blocks)
            ),
        }
    jobs = fio.get("jobs", [])
    if not jobs or any(job.get("error", 0) != 0 for job in jobs):
        raise ValueError(f"{point.case}: fio failed")
    measured = [job["write"] for job in jobs]
    io_bytes = sum(int(row.get("io_bytes", 0)) for row in measured)
    if io_bytes != point.expected_bytes:
        raise ValueError(
            f"{point.case}: wrote {io_bytes} bytes, expected {point.expected_bytes}"
        )
    if point_dir.joinpath("e2fsck.status").exists():
        if int(point_dir.joinpath("e2fsck.status").read_text()) != 0:
            raise ValueError(f"{point.case}: e2fsck failed")
    total_fsyncs = sum(int(job.get("sync", {}).get("total_ios", 0)) for job in jobs)
    expected_fsyncs = point.expected_bytes // (4096 * point.fsync_blocks)
    return {
        **asdict(point),
        "case": point.case,
        "expected_bytes": point.expected_bytes,
        "sync_semantics": point.sync_semantics,
        "io_bytes": io_bytes,
        "fio_mib_s": sum(int(row["bw_bytes"]) for row in measured) / MIB,
        "iops": sum(float(row["iops"]) for row in measured),
        "mean_latency_us": sum(float(row["lat_ns"]["mean"]) for row in measured)
        / len(measured)
        / 1000,
        "p99_latency_us": max(
            float(row["clat_ns"].get("percentile", {}).get("99.000000", 0))
            for row in measured
        )
        / 1000,
        "fsync_calls": total_fsyncs,
        "expected_periodic_fsync_calls": expected_fsyncs,
    }


def print_row(point: Point, runner: str) -> None:
    common = (
        point.case,
        point.device,
        point.workload,
        "fsync",
        point.bs,
        point.jobs,
        point.per_file_mib,
        point.expected_bytes,
        point.fio_rw,
        int(point.prepare),
        point.repeat,
    )
    if runner == "achilles":
        row = (
            point.case, point.device, "rnvpce", point.workload, "fsync", point.bs,
            point.jobs, point.per_file_mib, point.expected_bytes, "nojournal",
            point.fio_rw, int(point.prepare), point.repeat, 0, point.fsync_blocks,
        )
    elif runner == "linux":
        row = (*common, point.fsync_blocks)
    elif runner == "nvlog":
        row = (*common, 0, point.fsync_blocks)
    else:
        raise ValueError(f"unsupported runner: {runner}")
    print("\t".join(map(str, row)))


def main() -> None:
    parser = argparse.ArgumentParser()
    parser.add_argument("action", choices=("list", "config", "parse", "count"))
    parser.add_argument("value", nargs="?")
    parser.add_argument("case", nargs="?")
    parser.add_argument("--system", choices=SYSTEMS)
    parser.add_argument("--runner", choices=("achilles", "linux", "nvlog"))
    args = parser.parse_args()
    if args.action == "count":
        print(len(formal_matrix(args.system)))
        return
    if args.action == "list":
        for point in formal_matrix(args.system):
            if args.runner:
                print_row(point, args.runner)
            else:
                print(point.case)
        return
    if args.value is None:
        parser.error("config and parse require a case")
    case = args.case if args.action == "parse" else args.value
    if case is None:
        parser.error("missing case")
    point = point_by_case(case)
    if args.action == "config":
        if args.runner is None:
            print(json.dumps({**asdict(point), "case": point.case}))
        else:
            print_row(point, args.runner)
    else:
        print(json.dumps(parse_result(Path(args.value), point), indent=2))


if __name__ == "__main__":
    main()
