#!/usr/bin/env python3

"""Strata points and result validation for the full-e2e fio harness."""

from __future__ import annotations

import argparse
import csv
import json
import re
import statistics
from dataclasses import asdict, dataclass
from pathlib import Path


MIB = 1024 * 1024
BLOCK_KIB = (4, 8, 16, 32, 64, 128, 256, 512, 1024)
THREADS = (1, 4, 8, 12, 16, 20, 24, 28, 32)
REPEATS = (1, 2, 3)


@dataclass(frozen=True)
class Point:
    case: str
    device: str
    workload: str
    axis: str
    value: str
    bs_kib: int
    jobs: int
    actual_mib: int
    shared_nvm_mib: int
    log_nvm_mib: int
    migration_threshold_percent: int
    fsync_blocks: int
    tool: str
    iotest_mode: str
    repeat: int = 1
    per_job_mib: int = 768


def smoke_point() -> Point:
    return Point(
        case="strata-nvme-append-write-bs-128k-smoke",
        device="nvme",
        workload="append-write",
        axis="bs",
        value="128k",
        bs_kib=128,
        jobs=1,
        actual_mib=768,
        shared_nvm_mib=64,
        log_nvm_mib=64,
        migration_threshold_percent=60,
        fsync_blocks=1,
        tool="iotest",
        iotest_mode="sw",
    )


def overwrite_smoke_point(jobs: int = 1, device: str = "nvme") -> Point:
    if jobs not in (1, 4, 16):
        raise ValueError(f"unsupported overwrite smoke jobs: {jobs}")
    if device not in ("nvme", "sata"):
        raise ValueError(f"unsupported overwrite smoke device: {device}")
    case = f"strata-{device}-overwrite-randwrite-bs-4k-smoke"
    if jobs != 1:
        case = f"strata-{device}-overwrite-randwrite-bs-4k-jobs-{jobs}-smoke"
    return Point(
        case=case,
        device=device, workload="overwrite-randwrite", axis="bs",
        value="4k", bs_kib=4, jobs=jobs, actual_mib=192,
        shared_nvm_mib=64, log_nvm_mib=64,
        migration_threshold_percent=60, fsync_blocks=1,
        tool="iotest", iotest_mode="rw", per_job_mib=192 // jobs,
    )


def _validate_device(device: str) -> None:
    if device not in ("nvme", "sata"):
        raise ValueError(f"unsupported Strata device: {device}")


def matrix(device: str = "nvme") -> list[Point]:
    _validate_device(device)
    points = []
    for repeat in REPEATS:
        points.extend(
            Point(
                case=f"strata-{device}-append-write-bs-{bs_kib}k-r{repeat}",
                device=device, workload="append-write", axis="bs",
                value=f"{bs_kib}k", bs_kib=bs_kib, jobs=1,
                actual_mib=768, shared_nvm_mib=64, log_nvm_mib=64,
                migration_threshold_percent=60, fsync_blocks=1,
                tool="iotest", iotest_mode="sw", repeat=repeat,
                per_job_mib=768,
            )
            for bs_kib in BLOCK_KIB
        )
        points.extend(
            Point(
                case=f"strata-{device}-append-write-threads-{jobs}-r{repeat}",
                device=device, workload="append-write", axis="threads",
                value=str(jobs), bs_kib=4, jobs=jobs,
                actual_mib=(768 // jobs) * jobs, shared_nvm_mib=64,
                log_nvm_mib=64, migration_threshold_percent=60,
                fsync_blocks=1, tool="iotest", iotest_mode="sw",
                repeat=repeat, per_job_mib=768 // jobs,
            )
            for jobs in THREADS
        )
    return points


def overwrite_matrix(device: str = "nvme") -> list[Point]:
    _validate_device(device)
    points = []
    for repeat in REPEATS:
        points.extend(
            Point(
                case=f"strata-{device}-overwrite-randwrite-bs-{bs_kib}k-r{repeat}",
                device=device, workload="overwrite-randwrite", axis="bs",
                value=f"{bs_kib}k", bs_kib=bs_kib, jobs=1,
                actual_mib=192, shared_nvm_mib=64, log_nvm_mib=64,
                migration_threshold_percent=60, fsync_blocks=1,
                tool="iotest", iotest_mode="rw", repeat=repeat,
                per_job_mib=192,
            )
            for bs_kib in BLOCK_KIB
        )
        points.extend(
            Point(
                case=f"strata-{device}-overwrite-randwrite-threads-{jobs}-r{repeat}",
                device=device, workload="overwrite-randwrite", axis="threads",
                value=str(jobs), bs_kib=4, jobs=jobs,
                actual_mib=(192 // jobs) * jobs, shared_nvm_mib=64,
                log_nvm_mib=64, migration_threshold_percent=60,
                fsync_blocks=1, tool="iotest", iotest_mode="rw",
                repeat=repeat, per_job_mib=192 // jobs,
            )
            for jobs in THREADS
        )
    return points


def point_by_case(case: str) -> Point:
    if case == smoke_point().case:
        return smoke_point()
    for jobs in (1, 4, 16):
        point = overwrite_smoke_point(jobs)
        if case == point.case:
            return point
    sata_smoke = overwrite_smoke_point(device="sata")
    if case == sata_smoke.case:
        return sata_smoke
    try:
        return next(
            point for point in (
                *matrix(), *overwrite_matrix(),
                *matrix("sata"), *overwrite_matrix("sata"),
            )
            if point.case == case
        )
    except StopIteration as error:
        raise ValueError(f"unknown Strata case: {case}") from error


def _marker(serial: str, name: str) -> int:
    match = re.search(rf"^{re.escape(name)}=(\d+)$", serial, re.MULTILINE)
    if match is None:
        raise ValueError(f"missing {name} marker")
    return int(match.group(1))


def parse_result(root: Path, point: Point) -> dict[str, object]:
    serial = root.joinpath("serial.log").read_text()
    expected_config = (
        f"STRATA_CONFIG shared_nvm_mib={point.shared_nvm_mib} "
        f"log_nvm_mib={point.log_nvm_mib} "
        f"migration_threshold_percent={point.migration_threshold_percent}"
    )
    if expected_config not in serial:
        raise ValueError("Strata NVM configuration marker does not match the point")
    if "STRATA_GUEST_COMPLETE status=0" not in serial:
        raise ValueError("guest did not complete successfully")
    if _marker(serial, "STRATA_KERNFS_ALIVE_AFTER") != 1:
        raise ValueError("kernfs exited during the fio point")
    migrations = _marker(serial, "STRATA_MIGRATIONS")
    if migrations <= 0:
        raise ValueError("no migration observed after exceeding NVM capacity")

    iotest_path = root.joinpath("iotest.log")
    if iotest_path.exists():
        iotest = iotest_path.read_text()
        size_match = re.search(r"^Total file size: (\d+)B$", iotest, re.MULTILINE)
        bw_match = re.search(
            r"^Aggregated throughput: ([0-9.]+) MB$", iotest, re.MULTILINE
        )
        if size_match is None or bw_match is None:
            raise ValueError("incomplete iotest output")
        per_job_bytes = int(size_match.group(1))
        if per_job_bytes != point.per_job_mib * MIB:
            raise ValueError(
                f"iotest per-job size is {per_job_bytes}, "
                f"expected {point.per_job_mib * MIB}"
            )
        io_bytes = per_job_bytes * point.jobs
        if io_bytes != point.actual_mib * MIB:
            raise ValueError(f"iotest wrote {io_bytes} bytes, expected {point.actual_mib * MIB}")
        return {
            **asdict(point),
            "mode": "strata",
            "configured_nvm_mib": point.shared_nvm_mib + point.log_nvm_mib,
            "strata_migrations": migrations,
            "fio_io_bytes": io_bytes,
            "fio_mib_s": float(bw_match.group(1)),
            "fio_iops": None,
            "fio_mean_lat_us": None,
            "fio_p99_clat_us": None,
        }

    fio = json.loads(root.joinpath("fio.json").read_text())
    jobs = fio.get("jobs", [])
    if len(jobs) != point.jobs:
        raise ValueError(f"expected {point.jobs} fio jobs, found {len(jobs)}")
    if any(job.get("error", 0) != 0 for job in jobs):
        raise ValueError("fio reported an error")

    io_bytes = sum(int(job["write"]["io_bytes"]) for job in jobs)
    if io_bytes != point.actual_mib * MIB:
        raise ValueError(f"fio wrote {io_bytes} bytes, expected {point.actual_mib * MIB}")
    bw_bytes = sum(int(job["write"]["bw_bytes"]) for job in jobs)
    iops = sum(float(job["write"]["iops"]) for job in jobs)
    mean_lat_ns = sum(float(job["write"]["lat_ns"]["mean"]) for job in jobs) / len(jobs)
    p99_ns = max(
        float(job["write"]["clat_ns"]["percentile"]["99.000000"])
        for job in jobs
    )

    return {
        **asdict(point),
        "mode": "strata",
        "tool": "fio",
        "configured_nvm_mib": point.shared_nvm_mib + point.log_nvm_mib,
        "strata_migrations": migrations,
        "fio_io_bytes": io_bytes,
        "fio_mib_s": bw_bytes / MIB,
        "fio_iops": iops,
        "fio_mean_lat_us": mean_lat_ns / 1000,
        "fio_p99_clat_us": p99_ns / 1000,
    }


def summarize_results(results_root: Path, output_dir: Path) -> tuple[int, int]:
    rows = []
    missing = []
    for point in matrix():
        result_path = results_root / point.case / "result.json"
        if not result_path.exists():
            missing.append(point.case)
            continue
        row = json.loads(result_path.read_text())
        for field, expected in (
            ("case", point.case),
            ("actual_mib", point.actual_mib),
            ("configured_nvm_mib", point.shared_nvm_mib + point.log_nvm_mib),
            ("fsync_blocks", 1),
            ("tool", "iotest"),
        ):
            if row.get(field) != expected:
                raise ValueError(
                    f"{point.case}: {field}={row.get(field)!r}, expected {expected!r}"
                )
        if int(row.get("strata_migrations", 0)) <= 0:
            raise ValueError(f"{point.case}: no NVM migration was observed")
        rows.append(row)
    if missing:
        raise ValueError(f"incomplete Strata matrix; missing={missing[:3]}")

    output_dir.mkdir(parents=True, exist_ok=True)
    fields = (
        "case", "device", "mode", "workload", "axis", "value", "bs_kib",
        "jobs", "repeat", "actual_mib", "configured_nvm_mib",
        "shared_nvm_mib", "log_nvm_mib", "migration_threshold_percent",
        "fsync_blocks", "tool", "strata_migrations", "fio_io_bytes",
        "fio_mib_s", "iotest_mode",
    )
    with (output_dir / "strata-results.csv").open("w", newline="") as target:
        writer = csv.DictWriter(target, fieldnames=fields, extrasaction="ignore")
        writer.writeheader()
        writer.writerows(sorted(rows, key=lambda row: row["case"]))

    groups: dict[tuple[str, str, str], list[dict[str, object]]] = {}
    for row in rows:
        groups.setdefault(
            (str(row["workload"]), str(row["axis"]), str(row["value"])), []
        ).append(row)
    aggregates = []
    for (workload, axis, value), group in sorted(groups.items()):
        bandwidth = [float(row["fio_mib_s"]) for row in group]
        migrations = [int(row["strata_migrations"]) for row in group]
        first = group[0]
        aggregates.append({
            "workload": workload,
            "axis": axis,
            "value": value,
            "bs_kib": first["bs_kib"],
            "jobs": first["jobs"],
            "samples": len(group),
            "fio_mib_s_mean": statistics.mean(bandwidth),
            "fio_mib_s_stddev": statistics.stdev(bandwidth),
            "fio_mib_s_min": min(bandwidth),
            "fio_mib_s_max": max(bandwidth),
            "strata_migrations_mean": statistics.mean(migrations),
        })
    with (output_dir / "strata-aggregate.csv").open("w", newline="") as target:
        writer = csv.DictWriter(target, fieldnames=tuple(aggregates[0]))
        writer.writeheader()
        writer.writerows(aggregates)
    return len(rows), len(aggregates)


def summarize_available_results(
    results_roots: list[Path], output_dir: Path
) -> tuple[int, int]:
    """Merge validated append/overwrite points; later roots replace older runs."""
    points = {
        point.case: point
        for point in (
            *matrix(), *overwrite_matrix(),
            *matrix("sata"), *overwrite_matrix("sata"),
        )
    }
    rows_by_case: dict[str, dict[str, object]] = {}
    for results_root in results_roots:
        for case, point in points.items():
            result_path = results_root / case / "result.json"
            if not result_path.exists():
                continue
            row = json.loads(result_path.read_text())
            for field, expected in (
                ("case", point.case),
                ("actual_mib", point.actual_mib),
                ("configured_nvm_mib", point.shared_nvm_mib + point.log_nvm_mib),
                ("fsync_blocks", 1),
                ("tool", "iotest"),
            ):
                if row.get(field) != expected:
                    raise ValueError(
                        f"{point.case}: {field}={row.get(field)!r}, "
                        f"expected {expected!r}"
                    )
            if int(row.get("strata_migrations", 0)) <= 0:
                raise ValueError(f"{point.case}: no NVM migration was observed")
            rows_by_case[case] = row

    rows = sorted(rows_by_case.values(), key=lambda row: str(row["case"]))
    if not rows:
        raise ValueError("no validated Strata results found")
    output_dir.mkdir(parents=True, exist_ok=True)
    fields = (
        "case", "device", "mode", "workload", "axis", "value", "bs_kib",
        "jobs", "repeat", "actual_mib", "configured_nvm_mib",
        "shared_nvm_mib", "log_nvm_mib", "migration_threshold_percent",
        "fsync_blocks", "tool", "strata_migrations", "fio_io_bytes",
        "fio_mib_s", "iotest_mode",
    )
    with (output_dir / "strata-results.csv").open("w", newline="") as target:
        writer = csv.DictWriter(target, fieldnames=fields, extrasaction="ignore")
        writer.writeheader()
        writer.writerows(rows)

    grouped: dict[tuple[str, str, str, str], list[dict[str, object]]] = {}
    for row in rows:
        grouped.setdefault(
            (
                str(row["device"]), str(row["workload"]),
                str(row["axis"]), str(row["value"]),
            ), []
        ).append(row)
    aggregates = []
    for (device, workload, axis, value), group in sorted(grouped.items()):
        bandwidth = [float(row["fio_mib_s"]) for row in group]
        migrations = [int(row["strata_migrations"]) for row in group]
        first = group[0]
        aggregates.append({
            "device": device,
            "workload": workload,
            "axis": axis,
            "value": value,
            "bs_kib": first["bs_kib"],
            "jobs": first["jobs"],
            "samples": len(group),
            "fio_mib_s_mean": statistics.mean(bandwidth),
            "fio_mib_s_stddev": (
                statistics.stdev(bandwidth) if len(bandwidth) > 1 else 0.0
            ),
            "fio_mib_s_min": min(bandwidth),
            "fio_mib_s_max": max(bandwidth),
            "strata_migrations_mean": statistics.mean(migrations),
        })
    with (output_dir / "strata-aggregate.csv").open("w", newline="") as target:
        writer = csv.DictWriter(target, fieldnames=tuple(aggregates[0]))
        writer.writeheader()
        writer.writerows(aggregates)
    return len(rows), len(aggregates)


def main() -> None:
    parser = argparse.ArgumentParser()
    subparsers = parser.add_subparsers(dest="command", required=True)
    subparsers.add_parser("smoke-config")
    list_append = subparsers.add_parser("list")
    list_append.add_argument("--device", choices=("nvme", "sata"), default="nvme")
    list_append.add_argument("--axis", choices=("bs", "threads"))
    list_overwrite = subparsers.add_parser("list-overwrite")
    list_overwrite.add_argument("--device", choices=("nvme", "sata"), default="nvme")
    list_overwrite.add_argument("--axis", choices=("bs", "threads"))
    config = subparsers.add_parser("config")
    config.add_argument("case")
    parse = subparsers.add_parser("parse")
    parse.add_argument("root", type=Path)
    parse.add_argument("case", nargs="?")
    summarize = subparsers.add_parser("summarize")
    summarize.add_argument("results_root", type=Path)
    summarize.add_argument("output_dir", type=Path)
    summarize_available = subparsers.add_parser("summarize-available")
    summarize_available.add_argument("output_dir", type=Path)
    summarize_available.add_argument("results_roots", type=Path, nargs="+")
    args = parser.parse_args()

    if args.command == "smoke-config":
        print(json.dumps(asdict(smoke_point()), sort_keys=True))
    elif args.command == "list":
        for point in matrix(args.device):
            if args.axis is not None and point.axis != args.axis:
                continue
            print("\t".join(map(str, (
                point.case, point.bs_kib, point.jobs, point.per_job_mib,
                point.actual_mib, point.repeat,
            ))))
    elif args.command == "list-overwrite":
        for point in overwrite_matrix(args.device):
            if args.axis is not None and point.axis != args.axis:
                continue
            print("\t".join(map(str, (
                point.case, point.bs_kib, point.jobs, point.per_job_mib,
                point.actual_mib, point.repeat,
            ))))
    elif args.command == "config":
        print(json.dumps(asdict(point_by_case(args.case)), sort_keys=True))
    elif args.command == "parse":
        point = point_by_case(args.case) if args.case else smoke_point()
        print(json.dumps(parse_result(args.root, point), indent=2, sort_keys=True))
    elif args.command == "summarize":
        runs, points = summarize_results(args.results_root, args.output_dir)
        print(f"summarized {runs} runs into {points} points")
    else:
        runs, points = summarize_available_results(
            args.results_roots, args.output_dir
        )
        print(f"summarized {runs} available runs into {points} points")


if __name__ == "__main__":
    main()
