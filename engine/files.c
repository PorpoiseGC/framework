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
struct Job { lwp_t thread; Worker *other; bool dropped; u32 from, most; volatile int state; int kind; char path[256]; u8 *data; u32 bytes; };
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
	if (job->kind == 3) { size -= (long)job->from; if (size < 0) size = 0; if (size > (long)job->most) size = (long)job->most; }
	fseek(file, (long)job->from, SEEK_SET);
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
	bool alone = job->kind < 20;                                                             /* the network has wires of its own */
	if (alone) { LWP_MutexLock(one_at_a_time); cards_in_use++; }
	int result;
	if (job->other) result = job->other(job->kind, job->path, &job->data, &job->bytes);
	else if (!ready()) result = NO_CARD;
	else if (job->kind == 1) result = list_folder(job);
	else if (job->kind == 2) result = write_file(job);
	else result = read_file(job);
	if (alone) { cards_in_use--; LWP_MutexUnlock(one_at_a_time); }
	u32 level = IRQ_Disable();
	bool dropped = job->dropped;
	job->state = result;
	IRQ_Restore(level);
	if (dropped) { free(job->data); free(job); }
	return NULL;
}

/* Work of another kind on the same terms. The caller names the function, so a program without network or card tools does not carry them. */
Job *start_other(Worker *other, int kind, const char *what)
{
	if (one_at_a_time == LWP_MUTEX_NULL) LWP_MutexInit(&one_at_a_time, false);
	Job *job = calloc(1, sizeof *job);
	job->other = other; job->kind = kind; job->state = BUSY;
	snprintf(job->path, sizeof job->path, "%s", what);
	if (LWP_CreateThread(&job->thread, work, job, NULL, 64 * 1024, 40) != 0) { job->thread = LWP_THREAD_NULL; work(job); }
	return job;
}
Job *eng_file_start(int kind, const char *path, const void *data, uint32_t bytes)
{
	if (one_at_a_time == LWP_MUTEX_NULL) LWP_MutexInit(&one_at_a_time, false);
	Job *job = calloc(1, sizeof *job);
	job->kind = kind; job->state = BUSY; job->bytes = bytes;
	snprintf(job->path, sizeof job->path, "sd:/%s", path);
	if (kind == 3) { const u32 *two = data; job->from = two[0]; job->most = two[1]; job->bytes = 0; }
	if (kind == 2) { job->data = malloc(bytes + 1); memcpy(job->data, data, bytes); }
	if (LWP_CreateThread(&job->thread, work, job, NULL, 64 * 1024, 40) != 0) { job->thread = LWP_THREAD_NULL; work(job); }
	return job;
}
int eng_file_state(Job *job, const void **data, uint32_t *bytes) { *data = job->data; *bytes = job->bytes; return job->state; }
void eng_file_end(Job *job)
{
	u32 level = IRQ_Disable();
	bool busy = job->state == BUSY;
	if (busy) job->dropped = true;                                                           /* it frees itself when it is done, and nobody waits for a slow network */
	if (busy) LWP_DetachThread(job->thread);
	IRQ_Restore(level);
	if (busy) return;
	if (job->thread != LWP_THREAD_NULL) LWP_JoinThread(job->thread, NULL);
	free(job->data);
	free(job);
}
