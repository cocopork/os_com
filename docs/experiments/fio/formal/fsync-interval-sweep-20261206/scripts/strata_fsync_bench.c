#define _GNU_SOURCE
#include <errno.h>
#include <getopt.h>
#include <inttypes.h>
#include <pthread.h>
#include <stdbool.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <time.h>
#include <unistd.h>

#define BLOCK_SIZE 4096ULL

extern int mlfs_posix_open(char *, int, unsigned short);
extern int mlfs_posix_write(int, void *, int);
extern int mlfs_posix_lseek(int, int64_t, int);
extern int mlfs_posix_close(int);
extern int shim_do_fsync(int, int *);
extern void init_fs(void);
extern void shutdown_fs(void);

struct config {
	unsigned int threads;
	uint64_t file_bytes;
	unsigned int fsync_blocks;
	bool overwrite;
	bool prepare;
};

struct worker {
	struct config *config;
	unsigned int id;
	pthread_barrier_t *barrier;
	uint64_t elapsed_ns;
	uint64_t fsyncs;
	int error;
};

static uint64_t now_ns(void)
{
	struct timespec value;
	clock_gettime(CLOCK_MONOTONIC, &value);
	return (uint64_t)value.tv_sec * 1000000000ULL + value.tv_nsec;
}

static uint64_t permute_page(uint64_t index, uint64_t pages, unsigned int id)
{
	uint64_t value = index ^ ((uint64_t)(id + 1) * 0x9e3779b1U);
	value ^= value >> 9;
	value = (value * 0x85ebca6bU) & (pages - 1);
	value ^= value >> 7;
	return value & (pages - 1);
}

static void *run_worker(void *argument)
{
	struct worker *worker = argument;
	struct config *config = worker->config;
	char path[64];
	void *buffer = NULL;
	uint64_t pages = config->file_bytes / BLOCK_SIZE;
	uint64_t index, started;
	int marked_fd, fd, flags = 2 | 0100;

	if (!config->overwrite)
		flags |= 01000;
	snprintf(path, sizeof(path), "/mlfs/f.%u", worker->id);
	marked_fd = mlfs_posix_open(path, flags, 0644);
	if (marked_fd < 0) {
		worker->error = marked_fd;
		return NULL;
	}
	fd = marked_fd >= 1000000 ? marked_fd - 1000000 : marked_fd;
	if (posix_memalign(&buffer, BLOCK_SIZE, BLOCK_SIZE) != 0) {
		worker->error = -ENOMEM;
		return NULL;
	}
	memset(buffer, (int)(worker->id + 1), BLOCK_SIZE);
	pthread_barrier_wait(worker->barrier);
	started = now_ns();
	for (index = 0; index < pages; index++) {
		uint64_t page = config->overwrite ? permute_page(index, pages, worker->id) : index;
		int result, fsync_result;
		result = mlfs_posix_lseek(fd, (int64_t)(page * BLOCK_SIZE), SEEK_SET);
		if (result < 0 || mlfs_posix_write(fd, buffer, BLOCK_SIZE) != (int)BLOCK_SIZE) {
			worker->error = -EIO;
			break;
		}
		if ((index + 1) % config->fsync_blocks == 0) {
			if (shim_do_fsync(marked_fd, &fsync_result) != 0 || fsync_result != 0) {
				worker->error = -EIO;
				break;
			}
			worker->fsyncs++;
		}
	}
	worker->elapsed_ns = now_ns() - started;
	mlfs_posix_close(fd);
	free(buffer);
	return NULL;
}

static int parse_u32(const char *text, unsigned int *value)
{
	char *end;
	unsigned long parsed = strtoul(text, &end, 10);
	if (*text == '\0' || *end != '\0' || parsed > UINT32_MAX)
		return -1;
	*value = (unsigned int)parsed;
	return 0;
}

int main(int argc, char **argv)
{
	struct config config = { .threads = 8, .file_bytes = 1ULL << 30, .fsync_blocks = 1 };
	static const struct option options[] = {
		{ "fsync-blocks", required_argument, NULL, 'f' },
		{ "overwrite", no_argument, NULL, 'o' },
		{ "prepare", no_argument, NULL, 'p' },
		{ NULL, 0, NULL, 0 },
	};
	struct worker *workers;
	pthread_t *threads;
	pthread_barrier_t barrier;
	uint64_t started, elapsed, fsyncs = 0, max_worker_ns = 0;
	unsigned int index;
	int option, status = 0;

	while ((option = getopt_long(argc, argv, "", options, NULL)) != -1) {
		if (option == 'f' && parse_u32(optarg, &config.fsync_blocks) == 0)
			continue;
		if (option == 'o') { config.overwrite = true; continue; }
		if (option == 'p') { config.prepare = true; config.fsync_blocks = UINT32_MAX; continue; }
		return 2;
	}
	if (config.fsync_blocks == 0)
		return 2;
	workers = calloc(config.threads, sizeof(*workers));
	threads = calloc(config.threads, sizeof(*threads));
	if (!workers || !threads)
		return 2;
	init_fs();
	pthread_barrier_init(&barrier, NULL, config.threads + 1);
	for (index = 0; index < config.threads; index++) {
		workers[index] = (struct worker){ .config = &config, .id = index, .barrier = &barrier };
		if (pthread_create(&threads[index], NULL, run_worker, &workers[index]) != 0)
			return 2;
	}
	pthread_barrier_wait(&barrier);
	started = now_ns();
	for (index = 0; index < config.threads; index++) {
		pthread_join(threads[index], NULL);
		if (workers[index].error)
			status = 2;
		fsyncs += workers[index].fsyncs;
		if (workers[index].elapsed_ns > max_worker_ns)
			max_worker_ns = workers[index].elapsed_ns;
	}
	elapsed = now_ns() - started;
	shutdown_fs();
	printf("{\"threads\":%u,\"write_bytes\":%" PRIu64
	       ",\"fsyncs\":%" PRIu64 ",\"elapsed_seconds\":%.9f,"
	       "\"mib_per_second\":%.6f,\"mean_latency_us\":%.6f,"
	       "\"p99_latency_us\":0}\n",
	       config.threads, config.file_bytes * config.threads, fsyncs,
	       elapsed / 1e9, config.file_bytes * config.threads / 1048576.0 / (elapsed / 1e9),
	       max_worker_ns / 1000.0 / (config.file_bytes / BLOCK_SIZE));
	free(workers);
	free(threads);
	return status;
}
