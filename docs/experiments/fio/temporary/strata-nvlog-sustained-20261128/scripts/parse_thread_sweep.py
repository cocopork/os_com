#!/usr/bin/env python3
"""Parse the fixed-total-size sustained-migration thread sweep."""

import csv
import json
import re
from pathlib import Path


REPORT_ROOT = Path(__file__).resolve().parent.parent
RAW_ROOT = Path("/home/zn/asterinas-build-env/strata-nvlog-sustained-20261128/results/thread-sweep")
JOBS = (1, 2, 4, 8, 16, 32)
EXPECTED_BYTES = 16 * 1024**3
SYSTEMS = (
    ("strata", "Strata"),
    ("nvlog", "NVLog"),
    ("linux-writeback", "Linux writeback"),
    ("nvme-raw", "NVMe raw device"),
)


def fio_result(text: str, begin: str, end: str) -> tuple[float, float]:
    match = re.search(re.escape(begin) + r"\n(.*?)\n" + re.escape(end), text, re.S)
    if match is None:
        raise ValueError(f"missing JSON markers: {begin}")
    payload = json.loads(match.group(1))
    write = payload["jobs"][0]["write"]
    if write["io_bytes"] != EXPECTED_BYTES:
        raise ValueError(f"unexpected io_bytes: {write['io_bytes']}")
    return write["bw_bytes"] / 1024**2, write["runtime"] / 1000


def parse(system: str, jobs: int) -> tuple[float, float]:
    path = RAW_ROOT / system / f"j{jobs}.log"
    text = path.read_text(errors="replace")
    if system == "strata":
        if "STRATA_GUEST_COMPLETE status=0" not in text:
            raise ValueError(f"failed Strata point: {path}")
        match = re.search(r"Aggregated throughput:\s+([0-9.]+) MB", text)
        if match is None:
            raise ValueError(f"missing Strata throughput: {path}")
        bandwidth = float(match.group(1))
        return bandwidth, 16384 / bandwidth
    if system == "nvlog":
        if f"FULL_E2E_PASS case=nvlog-j{jobs}" not in text:
            raise ValueError(f"failed NVLog point: {path}")
        return fio_result(
            text,
            f"FULL_E2E_FIO_START nvlog-j{jobs}",
            f"FULL_E2E_FIO_END nvlog-j{jobs}",
        )
    mode = "writeback" if system == "linux-writeback" else "raw"
    marker = (
        f"THREAD_SWEEP_COMPLETE mode={mode} jobs={jobs} status=0 "
        "fio_status=0 sync_status=0 umount_status=0"
    )
    if marker not in text:
        raise ValueError(f"failed Linux point: {path}")
    return fio_result(text, "THREAD_SWEEP_FIO_JSON_BEGIN", "THREAD_SWEEP_FIO_JSON_END")


def main() -> None:
    rows = []
    for system, label in SYSTEMS:
        for jobs in JOBS:
            bandwidth, elapsed = parse(system, jobs)
            rows.append({
                "system": system,
                "label": label,
                "jobs": jobs,
                "bandwidth_mib_s": f"{bandwidth:.3f}",
                "elapsed_s": f"{elapsed:.3f}",
                "io_bytes": EXPECTED_BYTES,
            })

    output = REPORT_ROOT / "thread-sweep.csv"
    with output.open("w", newline="", encoding="ascii") as destination:
        writer = csv.DictWriter(destination, fieldnames=rows[0].keys())
        writer.writeheader()
        writer.writerows(rows)
    print(output)


if __name__ == "__main__":
    main()
