#!/usr/bin/env python3
"""Parse the SATA one-thread sustained-migration comparison."""

import csv
import json
import re
from pathlib import Path


REPORT_ROOT = Path(__file__).resolve().parent.parent
RAW_ROOT = Path(
    "/home/zn/asterinas-build-env/strata-nvlog-sustained-20261128/"
    "results/sata-one-thread"
)
EXPECTED_BYTES = 16 * 1024**3
SYSTEMS = (
    ("strata", "Strata"),
    ("nvlog", "NVLog"),
    ("linux-writeback", "Linux writeback"),
    ("sata-raw", "SATA raw device"),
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


def parse(system: str) -> tuple[float, float]:
    path = RAW_ROOT / system / "j1.log"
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
        if "FULL_E2E_PASS case=nvlog-j1" not in text:
            raise ValueError(f"failed NVLog point: {path}")
        return fio_result(
            text,
            "FULL_E2E_FIO_START nvlog-j1",
            "FULL_E2E_FIO_END nvlog-j1",
        )
    mode = "writeback" if system == "linux-writeback" else "raw"
    marker = (
        f"THREAD_SWEEP_COMPLETE mode={mode} jobs=1 status=0 "
        "fio_status=0 sync_status=0 umount_status=0"
    )
    if marker not in text:
        raise ValueError(f"failed Linux point: {path}")
    return fio_result(text, "THREAD_SWEEP_FIO_JSON_BEGIN", "THREAD_SWEEP_FIO_JSON_END")


def main() -> None:
    rows = []
    for system, label in SYSTEMS:
        bandwidth, elapsed = parse(system)
        rows.append({
            "system": system,
            "label": label,
            "jobs": 1,
            "bandwidth_mib_s": f"{bandwidth:.3f}",
            "elapsed_s": f"{elapsed:.3f}",
            "io_bytes": EXPECTED_BYTES,
        })

    output = REPORT_ROOT / "sata-one-thread.csv"
    with output.open("w", newline="", encoding="ascii") as destination:
        writer = csv.DictWriter(destination, fieldnames=rows[0].keys())
        writer.writeheader()
        writer.writerows(rows)
    print(output)


if __name__ == "__main__":
    main()
