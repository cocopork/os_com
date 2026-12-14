#!/usr/bin/env python3
"""Parse NVLog sequential overwrites of preallocated files."""

import csv
import json
import re
from pathlib import Path


REPORT_ROOT = Path(__file__).resolve().parent.parent
RAW_ROOT = Path(
    "/home/zn/asterinas-build-env/strata-nvlog-sustained-20261128/"
    "results/nvlog-overwrite-preallocated"
)
EXPECTED_BYTES = 16 * 1024**3


def parse(round_id: int) -> dict[str, str | int]:
    path = RAW_ROOT / f"r{round_id}" / "nvlog" / "j1.log"
    text = path.read_text(errors="replace")
    if "FULL_E2E_PASS case=nvlog-overwrite-j1" not in text:
        raise ValueError(f"failed NVLog point: {path}")
    match = re.search(
        r"FULL_E2E_FIO_START nvlog-overwrite-j1\n(.*?)\n"
        r"FULL_E2E_FIO_END nvlog-overwrite-j1",
        text,
        re.S,
    )
    if match is None:
        raise ValueError(f"missing fio JSON: {path}")
    payload = json.loads(match.group(1))
    job = payload["jobs"][0]
    write = job["write"]
    if write["io_bytes"] != EXPECTED_BYTES:
        raise ValueError(f"unexpected io_bytes: {path}")
    disk = payload["disk_util"][0]
    return {
        "round": round_id,
        "bandwidth_mib_s": f"{write['bw_bytes'] / 1024**2:.3f}",
        "mean_latency_us": f"{write['clat_ns']['mean'] / 1000:.3f}",
        "p99_latency_us": f"{write['clat_ns']['percentile']['99.000000'] / 1000:.3f}",
        "system_cpu_pct": f"{job['sys_cpu']:.3f}",
        "context_switches": job["ctx"],
        "device_write_mib": f"{disk['write_sectors'] / 2048:.3f}",
        "device_util_pct": f"{disk['util']:.3f}",
    }


def main() -> None:
    rows = [parse(round_id) for round_id in (1, 2, 3)]
    output = REPORT_ROOT / "nvlog-preallocated-overwrite.csv"
    with output.open("w", newline="", encoding="ascii") as destination:
        writer = csv.DictWriter(destination, fieldnames=rows[0].keys())
        writer.writeheader()
        writer.writerows(rows)
    print(output)


if __name__ == "__main__":
    main()
