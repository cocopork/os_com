#!/usr/bin/env python3
"""Define and validate Linux EXT4-sync full-e2e fio points."""

from __future__ import annotations

import argparse
import json
from pathlib import Path
import re
from typing import NamedTuple


MIB = 1024 * 1024
DEVICES = ("nvme", "sata")
WORKLOADS = ("overwrite-randwrite", "append-write", "cold-randread")
THREADS = (1, 4, 8, 12, 16, 20, 24, 28, 32)
BLOCK_KIB = (4, 8, 16, 32, 64, 128, 256, 512, 1024)
REPEATS = (1, 2, 3)


class Point(NamedTuple):
    device: str
    workload: str
    axis: str
    jobs: int
    bs_kib: int
    repeat: int
    total_mib: int = 2048
    file_mib: int = 0

    @property
    def per_job_mib(self) -> int:
        if self.file_mib:
            return self.file_mib
        if self.axis == "threads-reconfigured":
            return (self.total_mib + self.jobs - 1) // self.jobs
        return self.total_mib // self.jobs

    @property
    def expected_bytes(self) -> int:
        return self.per_job_mib * self.jobs * MIB

    @property
    def bs(self) -> str:
        return f"{self.bs_kib}k"

    @property
    def value(self) -> str:
        return str(self.jobs) if self.axis.startswith("threads") else self.bs

    @property
    def case(self) -> str:
        return (
            f"e2e-{self.device}-linux-ext4-sync-{self.workload}-"
            f"{self.axis}-{self.value}-r{self.repeat}"
        )

    @property
    def fio_rw(self) -> str:
        return {
            "overwrite-randwrite": "randwrite",
            "append-write": "write",
            "cold-randread": "randread",
        }[self.workload]

    @property
    def fsync_blocks(self) -> int:
        return 0 if self.workload == "cold-randread" else 1

    @property
    def prepare(self) -> bool:
        return self.workload != "append-write"


def bs_matrix() -> list[Point]:
    return [
        Point(device, workload, "bs", 1, bs_kib, repeat)
        for repeat in REPEATS
        for device in DEVICES
        for workload in WORKLOADS
        for bs_kib in BLOCK_KIB
    ]


def reconfigured_thread_matrix() -> list[Point]:
    points = []
    for repeat in REPEATS:
        for device in DEVICES:
            for jobs in THREADS:
                points.append(Point(
                    device, "append-write", "threads-reconfigured", jobs, 4,
                    repeat, total_mib=0, file_mib=1024,
                ))
                points.append(Point(
                    device, "overwrite-randwrite", "threads-reconfigured", jobs, 4,
                    repeat, total_mib=0, file_mib=1024,
                ))
                points.append(Point(
                    device, "cold-randread", "threads-reconfigured", jobs, 4,
                    repeat, total_mib=2560,
                ))
    return points


def point_by_case(case: str) -> Point:
    try:
        return next(
            point for point in (*bs_matrix(), *reconfigured_thread_matrix())
            if point.case == case
        )
    except StopIteration as error:
        raise ValueError(f"unknown case: {case}") from error


def parse_result(point_dir: Path, point: Point) -> dict:
    raw = (point_dir / "qemu.log").read_text(errors="replace").replace("\r", "")
    completion = re.search(
        rf"^FULL_E2E_COMPLETE case={re.escape(point.case)} (.*)$", raw, re.M
    )
    if not completion:
        raise ValueError(f"{point.case}: missing completion marker")
    fields = dict(re.findall(r"(\w+)=([^\s]+)", completion.group(1)))
    for name in ("fio_status", "sync_status", "umount_status"):
        if fields.get(name) != "0":
            raise ValueError(f"{point.case}: {name} is not zero")

    begin = f"FULL_E2E_FIO_START {point.case}\n"
    end = f"FULL_E2E_FIO_END {point.case}"
    if begin not in raw or end not in raw:
        raise ValueError(f"{point.case}: incomplete fio markers")
    payload = raw.split(begin, 1)[1].split(end, 1)[0]
    fio, _ = json.JSONDecoder().raw_decode(payload[payload.index("{"):])
    if len(fio.get("jobs", [])) != 1 or fio["jobs"][0].get("error") != 0:
        raise ValueError(f"{point.case}: fio failed")
    operation = "read" if point.fio_rw == "randread" else "write"
    measured = fio["jobs"][0][operation]
    measured_bytes = int(measured.get("io_bytes", -1))
    if measured_bytes != point.expected_bytes:
        raise ValueError(f"{point.case}: fio byte count is incomplete")
    if int((point_dir / "e2fsck.status").read_text()) != 0:
        raise ValueError(f"{point.case}: e2fsck failed")

    start_ns = int(fields["start_ns"])
    fio_end_ns = int(fields["fio_end_ns"])
    sync_end_ns = int(fields["sync_end_ns"])
    if not start_ns < fio_end_ns <= sync_end_ns:
        raise ValueError(f"{point.case}: invalid timing order")
    elapsed = (sync_end_ns - start_ns) / 1e9
    return {
        "case": point.case,
        "device": point.device,
        "mode": "linux-ext4-sync",
        "workload": point.workload,
        "axis": point.axis,
        "value": point.value,
        "bs_kib": point.bs_kib,
        "jobs": point.jobs,
        "repeat": point.repeat,
        "actual_mib": measured_bytes / MIB,
        "fio_fsync_blocks": point.fsync_blocks,
        "fio_mib_s": int(measured["bw_bytes"]) / MIB,
        "including_sync_mib_s": None if operation == "read" else measured_bytes / MIB / elapsed,
        "iops": float(measured["iops"]),
        "mean_latency_us": float(measured["lat_ns"]["mean"]) / 1000,
        "p99_latency_us": float(
            measured["clat_ns"].get("percentile", {}).get("99.000000", 0)
        ) / 1000,
    }


def print_point(point: Point) -> None:
    print("\t".join(map(str, (
        point.case, point.device, point.workload, point.axis, point.bs,
        point.jobs, point.per_job_mib, point.expected_bytes, point.fio_rw,
        int(point.prepare), point.repeat, point.fsync_blocks,
    ))))


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    commands = parser.add_subparsers(dest="command", required=True)
    commands.add_parser("bs-list")
    commands.add_parser("reconfigured-thread-list")
    config = commands.add_parser("config")
    config.add_argument("case")
    parse = commands.add_parser("parse")
    parse.add_argument("point_dir", type=Path)
    parse.add_argument("case")
    args = parser.parse_args()
    if args.command == "bs-list":
        points = bs_matrix()
    elif args.command == "reconfigured-thread-list":
        points = reconfigured_thread_matrix()
    elif args.command == "config":
        points = [point_by_case(args.case)]
    else:
        print(json.dumps(parse_result(args.point_dir, point_by_case(args.case)), indent=2))
        return
    for point in points:
        print_point(point)


if __name__ == "__main__":
    main()
