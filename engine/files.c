/* Files on an SD card, read and written beside the game. The first card found is used: serial port 2, then slot B. */
#include "internal.h"
#include <dirent.h>
#include <errno.h>
#include <fat.h>
#include <malloc.h>
#include <sdcard/gcsd.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

enum { FINE, NO_CARD, MISSING, FAILED, BUSY };
struct Job { lwp_t thread; volatile int state; int kind; char path[256]; u8 *data; u32 bytes; };
static mutex_t one_at_a_time = LWP_MUTEX_NULL;

static bool ready(void)
{
	static bool mounted;
	if (!mounted) mounted = fatMountSimple("sd", get_io_gcsd2()) || fatMountSimple("sd", get_io_gcsdb());
	return mounted;
}
static int read_file(Job *job)
{
	FILE *file = fopen(job->path, "rb");
	if (!file) return errno == ENOENT || errno == ENOTDIR ? MISSING : FAILED;
	fseek(file, 0, SEEK_END);
	long size = ftell(file);
	fseek(file, 0, SEEK_SET);
	job->data = memalign(32, (size + 63) & ~31);                                           /* so it can go to the graphics or sound chip as it is */
	bool good = job->data != NULL;
	for (long at = 0; good && at < size; ) {
		size_t n = fread(job->data + at, 1, size - at < 32768 ? size - at : 32768, file);
		good = n > 0; at += (long)n;
	}
	fclose(file);
	if (!good) { free(job->data); job->data = NULL; return FAILED; }
	job->bytes = (u32)size;
	return FINE;
}
static int list_folder(Job *job)
{
	DIR *folder = opendir(job->path);
	if (!folder) return MISSING;
	size_t room = 0;
	FILE *out = open_memstream((char **)&job->data, &room);
	for (struct dirent *entry; (entry = readdir(folder)); ) if (entry->d_name[0] != '.') fprintf(out, "%s%s\n", entry->d_name, entry->d_type == DT_DIR ? "/" : "");
	fclose(out);
	closedir(folder);
	job->bytes = (u32)room;
	return FINE;
}
/* Writes beside the old file first, so that a power cut never leaves half a file under the right name */
static int write_file(Job *job)
{
	char beside[260];
	snprintf(beside, sizeof beside, "%s.new", job->path);
	FILE *file = fopen(beside, "wb");
	if (!file) return FAILED;
	bool good = fwrite(job->data, 1, job->bytes, file) == job->bytes;
	if (fclose(file) != 0) good = false;
	if (!good) { remove(beside); return FAILED; }
	remove(job->path);
	return rename(beside, job->path) == 0 ? FINE : FAILED;
}
static void *work(void *with)
{
	Job *job = with;
	LWP_MutexLock(one_at_a_time);
	cards_in_use++;
	int result = !ready() ? NO_CARD : job->kind == 0 ? read_file(job) : job->kind == 1 ? list_folder(job) : write_file(job);
	cards_in_use--;
	LWP_MutexUnlock(one_at_a_time);
	job->state = result;
	return NULL;
}

Job *eng_file_start(int kind, const char *path, const void *data, uint32_t bytes)
{
	if (one_at_a_time == LWP_MUTEX_NULL) LWP_MutexInit(&one_at_a_time, false);
	Job *job = calloc(1, sizeof *job);
	job->kind = kind; job->state = BUSY; job->bytes = bytes;
	snprintf(job->path, sizeof job->path, "sd:/%s", path);
	if (kind == 2) { job->data = malloc(bytes + 1); memcpy(job->data, data, bytes); }
	if (LWP_CreateThread(&job->thread, work, job, NULL, 64 * 1024, 40) != 0) { job->thread = LWP_THREAD_NULL; work(job); }
	return job;
}
int eng_file_state(Job *job, const void **data, uint32_t *bytes) { *data = job->data; *bytes = job->bytes; return job->state; }
void eng_file_end(Job *job)
{
	if (job->thread != LWP_THREAD_NULL) LWP_JoinThread(job->thread, NULL);
	free(job->data);
	free(job);
}
