"""Validate one archived result, reading the guest and host evidence."""
import json
from pathlib import Path
import re
import sys
from matrix import POINTS

def require(condition, message):
    if not condition:
        raise ValueError(message)

def strip_kernel_console_injection(log):
    log = re.sub(r"\[\s*\d+\.\d+\].*?\n", "", log)
    return re.sub(r"^.*\[CPU-ISOLATION\][^\n]*\n", "", log, flags=re.MULTILINE)

def extract_guest_result(log, case):
    match = re.search(
        r"FULL_E2E_FIO_START " + re.escape(case)
        + r"\s*(\{[^\n]+\})\s*FULL_E2E_FIO_END " + re.escape(case),
        log,
    )
    require(match, "missing guest result")
    return json.loads(match[1])

def parse(point, case):
    device, mode, read, sync, rep = POINTS[case]
    log = strip_kernel_console_injection(
        (point / "qemu.log").read_text(errors="replace").replace("\r", ""))
    require((point / "e2fsck.status").read_text().strip() == "0", "e2fsck failed")
    status = (point / "qemu-exit.txt").read_text().strip()
    require(status in (("0", "33") if mode in ("ext4","rnvpce") else ("0",)), "guest exit")
    row = extract_guest_result(log, case)
    require(f"FULL_E2E_COMPLETE case={case} fio_status=0 sync_status=0 umount_status=0" in log, "lifecycle failed")
    require((row["seed"],row["threads"],row["files_opened"],row["file_bytes"],row["warmup_seconds"],row["runtime_seconds"]) == (20261117,8,8,2**30,0,0), "workload configuration")
    require((row["read_percent"],row["sync_percent"]) == (read,sync), "coordinate")
    require(row["operations"] == row["reads"]+row["writes"] == 8*2**18, "operation count")
    require(row["read_bytes"] == 4096*row["reads"] and row["write_bytes"] == 4096*row["writes"], "byte count")
    require(abs(100*row["reads"]/row["operations"]-read)<0.5 and abs(100*row["fsyncs"]/row["writes"]-sync)<0.5, "observed mix")
    if sync in (0,100):
        require(row["fsyncs"] == (row["writes"] if sync else 0), "sync endpoint")
    if mode == "nvlog":
        require("NVLOG_GUEST_PASS" in log, "NVLog initialization or teardown failed")
        usage = re.findall(r"nvpcctl: used\s+(\d+) pages", log)
        if sync:
            require(any(int(v) for v in usage), "no observed NVLog page use")
    if mode == "strata":
        require("fsync_semantics=no-op" in log, "missing Strata fsync semantics")
        migrations = re.search(r"STRATA_MIGRATIONS=(\d+)", log)
        require(migrations and int(migrations.group(1)) > 0,
                "Strata did not migrate data")
    return dict(row, case=case, mode=mode, device=device, repeat=rep)

if __name__ == "__main__":
    command, point, case = sys.argv[1:]
    if command != "parse":
        raise SystemExit("expected parse DIR CASE")
    print(json.dumps(parse(Path(point),case), indent=2))
