/* Files on an SD card. The first card found is used: serial port 2, then slot B. */
#include "internal.h"
#include <dirent.h>
#include <errno.h>
#include <fat.h>
#include <malloc.h>
#include <sdcard/gcsd.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#define AT_ONCE 32768

typedef char Path[300];

static bool mount(void)
{
	static bool mounted;
	if (!mounted)
		mounted = fatMountSimple("sd", get_io_gcsd2()) || fatMountSimple("sd", get_io_gcsdb());
	return mounted;
}

static bool fill(u8 *data, long size, FILE *file)
{
	for (long at = 0; at < size;) {
		size_t want = size - at < AT_ONCE ? (size_t)(size - at) : AT_ONCE;
		size_t got = fread(data + at, 1, want, file);
		if (got == 0)
			return false;
		at += (long)got;
	}
	return true;
}

/* `most` below zero means: up to the end. */
static int read_file(Work *work, const char *path, long from, long most)
{
	FILE *file = fopen(path, "rb");
	if (!file)
		return errno == ENOENT || errno == ENOTDIR ? JOB_MISSING : JOB_FAILED;
	fseek(file, 0, SEEK_END);
	long size = ftell(file) - from;
	if (size < 0)
		size = 0;
	if (most >= 0 && size > most)
		size = most;
	fseek(file, from, SEEK_SET);
	work->data = memalign(32, (size + 63) & ~31); /* so it can go to the graphics or sound chip as it is */
	bool good = work->data && fill(work->data, size, file);
	fclose(file);
	if (!good)
		return JOB_FAILED;
	work->bytes = (u32)size;
	return JOB_FINE;
}

static int list_folder(Work *work, const char *path)
{
	DIR *folder = opendir(path);
	if (!folder)
		return JOB_MISSING;
	size_t size = 0;
	FILE *out = open_memstream((char **)&work->data, &size);
	for (struct dirent *entry; (entry = readdir(folder));) {
		if (entry->d_name[0] == '.')
			continue;
		fprintf(out, "%s%s\n", entry->d_name, entry->d_type == DT_DIR ? "/" : "");
	}
	fclose(out);
	closedir(folder);
	work->bytes = (u32)size;
	return JOB_FINE;
}

/* Writes beside the old file first, so that a power cut never leaves half a file under the right name. */
static int write_file(const Work *work, const char *path)
{
	char beside[sizeof(Path) + 8];
	snprintf(beside, sizeof beside, "%s.new", path);
	FILE *file = fopen(beside, "wb");
	if (!file)
		return JOB_FAILED;
	bool good = fwrite(work->input, 1, work->input_bytes, file) == work->input_bytes;
	if (fclose(file) != 0)
		good = false;
	if (!good) {
		remove(beside);
		return JOB_FAILED;
	}
	remove(path);
	return rename(beside, path) == 0 ? JOB_FINE : JOB_FAILED;
}

static int file_work(Work *work)
{
	if (!mount())
		return JOB_NO_CARD;
	Path path;
	snprintf(path, sizeof path, "sd:/%s", work->what);
	switch (work->kind) {
		case FILE_LIST:
			return list_folder(work, path);
		case FILE_WRITE:
			return write_file(work, path);
		case FILE_READ_PART: {
			const u32 *range = (const u32 *)work->input;
			return read_file(work, path, (long)range[0], (long)range[1]);
		}
		default:
			return read_file(work, path, 0, -1);
	}
}

Job *eng_file_start(int work, const char *path, const void *data, uint32_t bytes)
{
	return job_start(file_work, USES_CARDS, work, path, data, bytes);
}
