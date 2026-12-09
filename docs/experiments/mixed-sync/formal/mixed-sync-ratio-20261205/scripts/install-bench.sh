install_bench() {
    local image=$1 path=$2
    debugfs -w -R "write $BENCH_BINARY $path" "$image" >/dev/null
    debugfs -w -R "set_inode_field $path mode 0100755" "$image" >/dev/null
    debugfs -R "stat $path" "$image" 2>/dev/null | grep -q 'Type: regular'
}
