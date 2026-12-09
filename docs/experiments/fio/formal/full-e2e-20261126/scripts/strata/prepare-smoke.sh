#!/bin/bash
set -euo pipefail

script_dir=$(cd "$(dirname "$0")" && pwd)
work_root=${STRATA_SMOKE_ROOT:-/home/zn/asterinas-build-env/strata-full-e2e-smoke-20261129}
base_root=${STRATA_BASE_ROOT:-/home/zn/asterinas-build-env/strata-nvlog-sustained-20261128}
source_root=$work_root/src
backend_device=${STRATA_BACKEND_DEVICE:-/dev/nvme1n1p2}

mkdir -p "$work_root"
if [[ ! -d $source_root ]]; then
    cp -a "$base_root/src" "$source_root"
fi

python3 - "$source_root" "$backend_device" <<'PY'
from pathlib import Path
import sys

root = Path(sys.argv[1])
backend_device = sys.argv[2]
old_sizes = "\t8589934592UL,\n\t68719476736UL,\n\t0,\n\t1073741824UL,"
intermediate_sizes = "\t67108864UL,\n\t68719476736UL,\n\t0,\n\t67108864UL,"
new_sizes = "\t67108864UL,\n\t4294967296UL,\n\t0,\n\t67108864UL,"

migrate = root / "kernfs/migrate.c"
text = migrate.read_text()
old_threshold = "static int migrate_threshold[g_n_devices + 1] = {0, 91, 95, 100, 0};"
new_threshold = "static int migrate_threshold[g_n_devices + 1] = {0, 60, 95, 100, 0};"
if old_threshold in text:
    migrate.write_text(text.replace(old_threshold, new_threshold))
elif new_threshold not in text:
    raise SystemExit("unexpected Strata migration threshold")

for storage_dir in (root / "libfs/src/storage", root / "kernfs/storage"):
    storage_h = storage_dir / "storage.h"
    text = storage_h.read_text()
    if old_sizes in text:
        storage_h.write_text(text.replace(old_sizes, new_sizes))
    elif intermediate_sizes in text:
        storage_h.write_text(text.replace(intermediate_sizes, new_sizes))
    elif new_sizes not in text:
        raise SystemExit(f"unexpected Strata dev_size layout in {storage_h}")

    storage_c = storage_dir / "storage.c"
    text = storage_c.read_text()
    text = text.replace("/dev/dax0.0", "/dev/shm/strata-shared")
    text = text.replace("/dev/dax1.0", "/dev/shm/strata-log")
    for old_device in ("/dev/vdb", "/dev/nvme1n1p2", "/dev/sda4"):
        text = text.replace(old_device, backend_device)
    storage_c.write_text(text)

iotest = root / "libfs/tests/iotest.cc"
text = iotest.read_text()
old_open = '''#ifdef ODIRECT
\t\tfd = open(test_file.c_str(), O_RDWR | O_CREAT| O_TRUNC | O_DIRECT,
\t\t\t\tS_IRUSR | S_IWUSR | S_IRGRP | S_IROTH);
#else
\t\tfd = open(test_file.c_str(), O_RDWR | O_CREAT| O_TRUNC,
\t\t\t\tS_IRUSR | S_IWUSR | S_IRGRP | S_IROTH);
#endif
'''
new_open = '''#ifdef ODIRECT
\t\tint open_flags = O_RDWR | O_CREAT | O_DIRECT;
#else
\t\tint open_flags = O_RDWR | O_CREAT;
#endif
\t\tif (test_type != RAND_WRITE && test_type != ZIPF_WRITE)
\t\t\topen_flags |= O_TRUNC;

#ifdef ODIRECT
\t\tfd = open(test_file.c_str(), open_flags,
\t\t\t\tS_IRUSR | S_IWUSR | S_IRGRP | S_IROTH);
#else
\t\tfd = open(test_file.c_str(), open_flags,
\t\t\t\tS_IRUSR | S_IWUSR | S_IRGRP | S_IROTH);
#endif
'''
if old_open in text:
    text = text.replace(old_open, new_open, 1)
elif new_open not in text:
    raise SystemExit("unexpected Strata iotest open flags")

random_seed = "\t\tstd::random_device rd;\n\t\tstd::mt19937 mt(rd());"
fixed_seed = "\t\tstd::mt19937 mt(0x5eed);"
if random_seed in text:
    text = text.replace(random_seed, fixed_seed, 1)
elif fixed_seed not in text:
    raise SystemExit("unexpected Strata iotest random seed")

unaligned_offsets = '''\t\tstd::uniform_int_distribution<uint64_t> dist(0, file_size_bytes - 4096);

\t\tfor (uint64_t i = 0; i < file_size_bytes / io_size; i++) {
\t\t\tio_list.push_back(dist(mt));
'''
aligned_offsets = '''\t\tstd::uniform_int_distribution<uint64_t> dist(
\t\t\t\t0, (file_size_bytes / io_size) - 1);

\t\tfor (uint64_t i = 0; i < file_size_bytes / io_size; i++) {
\t\t\tio_list.push_back(dist(mt) * io_size);
'''
if unaligned_offsets in text:
    text = text.replace(unaligned_offsets, aligned_offsets, 1)
elif aligned_offsets not in text:
    raise SystemExit("unexpected Strata iotest random offsets")

random_write = '''\t\tfor (auto it : io_list) {
\t\t\t/*
'''
verified_random_write = '''\t\tfor (auto it : io_list) {
#ifdef VERIFY
\t\t\tfor (unsigned int j = 0; j < _io_size; j++) {
\t\t\t\tcur_offset = it + j;
\t\t\t\tbuf[j] = '0' + (cur_offset % 10);
\t\t\t}
#endif
\t\t\t/*
'''
if random_write in text:
    text = text.replace(random_write, verified_random_write, 1)
elif verified_random_write not in text:
    raise SystemExit("unexpected Strata iotest random-write loop")

iotest.write_text(text)
PY

for source_patch in \
    "$script_dir/strata-overwrite-ring-generation.patch" \
    "$script_dir/strata-log-wrap-drain.patch" \
    "$script_dir/strata-forget-freed-extent-buffer.patch" \
    "$script_dir/strata-logical-lru-owner.patch" \
    "$script_dir/strata-stale-writeback-buffer.patch" \
    "$script_dir/strata-migration-durability.patch"
do
    if patch --dry-run -p1 -d "$source_root" <"$source_patch" >/dev/null; then
        patch -p1 -d "$source_root" <"$source_patch"
    elif patch --dry-run -R -p1 -d "$source_root" <"$source_patch" >/dev/null; then
        : # Already applied.
    else
        echo "cannot apply or recognize Strata patch: $source_patch" >&2
        exit 1
    fi
done

make -C "$source_root/libfs" clean
make -C "$source_root/libfs" -j"$(nproc)"
make -C "$source_root/libfs/tests" clean
make -C "$source_root/libfs/tests" -j"$(nproc)"
make -C "$source_root/kernfs" clean
make -C "$source_root/kernfs" -j"$(nproc)"
make -C "$source_root/kernfs/tests" clean
make -C "$source_root/kernfs/tests" -j"$(nproc)"

sha256sum "$source_root/libfs/build/libmlfs.so" \
    "$source_root/kernfs/tests/kernfs" >"$work_root/artifacts.sha256"
echo "STRATA_SMOKE_PREPARED root=$work_root"

