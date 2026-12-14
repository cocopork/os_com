/* SPDX-License-Identifier: MPL-2.0 */
/* Build: cc -O2 -static async_latest_check.c -o async_latest_check */
#include <assert.h>
#include <fcntl.h>
#include <errno.h>
#include <stdio.h>
#include <string.h>
#include <unistd.h>

static unsigned char expected[131123], actual[sizeof(expected)];
static void verify(int fd) {
    size_t done = 0;
    while (done < sizeof(actual)) {
        ssize_t count = pread(fd, actual + done, sizeof(actual) - done, done);
        assert(count > 0);
        done += count;
    }
    assert(memcmp(actual, expected, sizeof(actual)) == 0);
}
int main(int argc, char **argv) {
    const char *path = argc > 1 ? argv[1] : "/tmp/async-latest-check";
    int fd = open(path, O_CREAT | O_TRUNC | O_RDWR, 0600);
    assert(fd >= 0);
    for (size_t i = 0; i < sizeof(expected); ++i) expected[i] = (i * 17 + i / 4096) % 251;
    size_t done = 0;
    while (done < sizeof(expected)) {
        ssize_t count = write(fd, expected + done, sizeof(expected) - done);
        assert(count > 0);
        done += count;
    }
    verify(fd);
    for (int iteration = 0; iteration < 100; ++iteration) {
        size_t offset = (iteration * 7919) % (sizeof(expected) - 5003);
        memset(expected + offset, iteration, 5003);
        assert(pwrite(fd, expected + offset, 5003, offset) == 5003);
        verify(fd);
        assert(fdatasync(fd) == 0);
        verify(fd);
    }
    assert(fsync(fd) == 0);
    assert(close(fd) == 0);
    fd = open(path, O_RDONLY);
    assert(fd >= 0);
    verify(fd);
    assert(close(fd) == 0);
    if (unlink(path) != 0) {
        /* rNVPC modes currently reject native persistent-graph unlink. */
        if (errno != EOPNOTSUPP) {
            perror("unlink");
            return 1;
        }
        puts("ASYNC_LATEST_CLEANUP_UNSUPPORTED");
    }
    puts("ASYNC_LATEST_CHECK_PASS");
    return 0;
}
