"""List by default. Only the run subcommand launches a guest."""
import argparse
import datetime
import itertools
import os
from pathlib import Path
import shutil
import subprocess

HERE = Path(__file__).resolve().parent
MODES = ("linux-ext4", "nvlog", "rnvpce")
POINTS = {
    f"mixed-{device}-{mode}-read{read}-sync{sync}-r{rep}": (device, mode, read, sync, rep)
    for device, mode, read, sync, rep in itertools.product(
        ("nvme", "sata"), MODES, (0, 30, 50, 70), range(0, 101, 20), (1, 2, 3))
}


def runner_for_mode(mode):
    if mode in ("linux-ext4", "nvlog"):
        return "run-linux.sh"
    if mode == "rnvpce":
        return "run-asterinas.sh"
    raise ValueError(f"unsupported mode: {mode}")


def archive_failed_point(raw, case, attempt):
    point = raw / case
    if not point.exists():
        return
    failed = raw / "failed"
    failed.mkdir(exist_ok=True)
    stamp = datetime.datetime.now(datetime.timezone.utc).strftime("%Y%m%dT%H%M%SZ")
    shutil.move(point, failed / f"{case}-attempt{attempt}-{stamp}")

def main():
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("action", choices=["list", "run"], nargs="?", default="list")
    p.add_argument("--case", choices=POINTS, metavar="CASE")
    args = p.parse_args()
    cases = [args.case] if args.case else POINTS
    if args.action == "list":
        print("\n".join(cases))
        return
    raw = HERE.parent / "raw"
    raw.mkdir(exist_ok=True)
    bench = raw / "mixed_sync_bench"
    subprocess.run(["cc", "-static", "-std=c11", "-D_GNU_SOURCE", "-O2", "-Wall",
                    "-Wextra", "-Werror", "-pthread", str(HERE/"mixed_sync_bench.c"),
                    "-o", str(bench)], check=True)
    failed_cases = []
    for case in cases:
        device, mode, read, sync, rep = POINTS[case]
        env = dict(os.environ, CASE=case, DEVICE=device, MODE=mode,
                   READ_PERCENT=str(read), SYNC_PERCENT=str(sync), REPEAT=str(rep),
                   SOURCE_ART=os.environ.get(
                       "SOURCE_ART",
                       "/home/zn/asterinas-build-env/full-e2e-formal-20261127/source"),
                   BENCH_BINARY=str(bench), ROOT_ART=str(raw), RESULT_ROOT=str(raw),
                   QUEUE_PROFILE="device-aligned", PAGECACHE_CAPACITY_MB="128",
                   DIRECT_IO="0", QEMU_SMP="64")
        runner = runner_for_mode(mode)
        for attempt in (1, 2):
            completed = subprocess.run(["bash", str(HERE/runner)], env=env)
            if completed.returncode == 0:
                break
            archive_failed_point(raw, case, attempt)
            if attempt == 1:
                print(f"RETRY {case} after failed attempt", flush=True)
        else:
            failed_cases.append(case)
    if failed_cases:
        raise SystemExit("failed cases after retry: " + ", ".join(failed_cases))

if __name__ == "__main__":
    main()
