#!/usr/bin/env python3
"""Parse the paired NVLog journal/no-journal experiment."""

import csv
import json
import re
from pathlib import Path


REPORT_ROOT = Path(__file__).resolve().parent.parent
RAW_ROOT = Path(
    "/home/zn/asterinas-build-env/strata-nvlog-sustained-20261128/"
    "results/nvlog-journal-ab"
)


def parse(mode: str, round_id: int) -> dict[str, str | int]:
    path = RAW_ROOT / f"{mode}-r{round_id}" / "nvlog" / "j1.log"
    text = path.read_text(errors="replace")
    if "FULL_E2E_PASS case=nvlog-j1" not in text:
        raise ValueError(f"failed NVLog point: {path}")
    expected_mount = "without journal" if mode == "nojournal" else "ordered data mode"
    if expected_mount not in text:
        raise ValueError(f"unexpected EXT4 mode: {path}")
    match = re.search(
        r"FULL_E2E_FIO_START nvlog-j1\n(.*?)\nFULL_E2E_FIO_END nvlog-j1",
        text,
        re.S,
    )
    if match is None:
        raise ValueError(f"missing fio JSON: {path}")
    job = json.loads(match.group(1))["jobs"][0]
    write = job["write"]
    if write["io_bytes"] != 16 * 1024**3:
        raise ValueError(f"unexpected io_bytes: {path}")
    return {
        "mode": mode,
        "round": round_id,
        "bandwidth_mib_s": f"{write['bw_bytes'] / 1024**2:.3f}",
        "mean_latency_us": f"{write['clat_ns']['mean'] / 1000:.3f}",
        "p99_latency_us": f"{write['clat_ns']['percentile']['99.000000'] / 1000:.3f}",
        "user_cpu_pct": f"{job['usr_cpu']:.3f}",
        "system_cpu_pct": f"{job['sys_cpu']:.3f}",
        "context_switches": job["ctx"],
    }


def main() -> None:
    rows = [parse(mode, round_id) for round_id in (1, 2, 3) for mode in ("journal", "nojournal")]
    output = REPORT_ROOT / "nvlog-journal-ab.csv"
    with output.open("w", newline="", encoding="ascii") as destination:
        writer = csv.DictWriter(destination, fieldnames=rows[0].keys())
        writer.writeheader()
        writer.writerows(rows)
    print(output)


if __name__ == "__main__":
    main()
