/* Files on an SD card, or else on the disc that started the program. Swiss can start a disc image from the SD card, and then that image is the disc. A path starts at the folder of the program. If nothing is there, it starts at the root of the card. The first SD card found is used: serial port 2, then slot B. If the program came from slot B, that is tried first. */
#include "internal.h"
#include "read_retry.h"
#include <dirent.h>
#include <errno.h>
#include <fat.h>
#include <malloc.h>
#include <sdcard/gcsd.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#define AT_ONCE 32768

typedef char Path[600];

static char beside[256]; /* the folder of the program, such as "games/". Empty if the program is at the root, or if the launcher did not say */

/* A loader such as Swiss gives the path of the program, and calls the card in serial port 2 "sd" and the one in slot B "cardb". Returns whether it came from slot B. */
static bool find_program(void)
{
	const char *path = __system_argv->argc > 0 ? __system_argv->argv[0] : "";
	bool slot_b = !strncmp(path, "cardb:/", 7);
	if (!slot_b && strncmp(path, "sd:/", 4))
		return false;
	const char *folder = strchr(path, '/') + 1, *name = strrchr(path, '/') + 1;
	if ((size_t)(name - folder) < sizeof beside)
		memcpy(beside, folder, (size_t)(name - folder));
	return slot_b;
}

/* If the program came from a disc image on this card, its files are read from there. Swiss does not pass the disc reads of homebrew on to the card. */
static void open_image(void)
{
	const char *path = __system_argv->argc > 0 ? strchr(__system_argv->argv[0], '/') : NULL;
	char image[1024];
	if (path && snprintf(image, sizeof image, "sd:%s", path) < (int)sizeof image)
		disc_use_image(image);
}

static bool mount(void)
{
	static bool mounted;
	if (mounted)
		return true;
	DISC_INTERFACE *ports[] = {get_io_gcsd2(), get_io_gcsdb()};
	int first = find_program();
	mounted = fatMountSimple("sd", ports[first]) || fatMountSimple("sd", ports[1 - first]);
	if (mounted)
		open_image();
	return mounted;
}

/* Mounting the card takes time, so this does it only if the program came from a file. */
void find_image(void)
{
	if (__system_argv->argc < 1 || !strchr(__system_argv->argv[0], '/'))
		return;
	cards_take();
	mount();
	cards_give_back();
}

bool read_all(u8 *data, long size, FILE *file)
{
	long start = ftell(file);
	unsigned int failures = 0;
	for (long at = 0; at < size;) {
		size_t want = size - at < AT_ONCE ? (size_t)(size - at) : AT_ONCE;
		size_t got = fread(data + at, 1, want, file);
		if (ferror(file)) {
			if (start < 0 || !retry_read(&failures))
				return false;
			clearerr(file);
			if (fseek(file, start + at, SEEK_SET))
				return false;
			continue;
		}
		if (!got)
			return false;
		failures = 0;
		at += (long)got;
	}
	return true;
}

/* Reads to the end when `most` is negative. */
static int read_file(Work *work, const char *path, long from, long most)
{
	FILE *file = fopen(path, "rb");
	if (!file)
		return errno == ENOENT || errno == ENOTDIR ? JOB_NOT_FOUND : JOB_FAILED;
	fseek(file, 0, SEEK_END);
	long size = ftell(file) - from;
	if (size < 0)
		size = 0;
	if (most >= 0 && size > most)
		size = most;
	fseek(file, from, SEEK_SET);
	work->data = memalign(32, (size + 63) & ~31); /* aligned, so the graphics and sound chips can read it as it is */
	bool good = work->data && read_all(work->data, size, file);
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
		return JOB_NOT_FOUND;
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

/* Writes a new file beside the old one and then renames it, so a power cut never leaves half a file under the right name. */
static int write_file(const Work *work, const char *path)
{
	char new[sizeof(Path) + 8];
	snprintf(new, sizeof new, "%s.new", path);
	FILE *file = fopen(new, "wb");
	if (!file)
		return errno == ENOENT || errno == ENOTDIR ? JOB_NOT_FOUND : JOB_FAILED;
	bool good = fwrite(work->input, 1, work->input_bytes, file) == work->input_bytes;
	bool full = !good && errno == ENOSPC;
	if (fclose(file) != 0) {
		full |= errno == ENOSPC;
		good = false;
	}
	if (!good) {
		remove(new);
		return full ? JOB_STORAGE_FULL : JOB_FAILED;
	}
	remove(path);
	return rename(new, path) == 0 ? JOB_FINE : JOB_FAILED;
}

static int work_in(const char *folder, Work *work)
{
	Path path;
	snprintf(path, sizeof path, "sd:/%s%s", folder, work->what);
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

static int work_on_card(Work *work)
{
	int answer = work_in(beside, work);
	if (answer == JOB_NOT_FOUND && *beside)
		answer = work_in("", work);
	return answer == JOB_NOT_FOUND && work->kind == FILE_WRITE ? JOB_FAILED : answer;
}

static int work_on_disc(Work *work)
{
	const u32 *range = (const u32 *)work->input;
	switch (work->kind) {
		case FILE_LIST:
			return disc_list(work);
		case FILE_READ_PART:
			return disc_read(work, range[0], (s32)range[1]);
		case FILE_READ:
			return disc_read(work, 0, -1);
		default:
			return JOB_NO_CARD; /* a disc cannot be written */
	}
}

static int file_work(Work *work)
{
	cards_take();
	int answer = mount() ? work_on_card(work) : JOB_NO_CARD;
	bool found = answer != JOB_NO_CARD && answer != JOB_NOT_FOUND;
	bool done = found || work->kind == FILE_WRITE;
	bool has_image = disc_is_image();
	if (!done && has_image && disc_open())
		answer = work_on_disc(work);
	cards_give_back();
	if (done || has_image)
		return answer;
	drive_take();
	if (disc_open())
		answer = work_on_disc(work);
	drive_give_back();
	return answer;
}

Job *eng_file_start(int work, const char *path, const void *data, uint32_t bytes)
{
	return job_start(file_work, work == FILE_WRITE, work, path, data, bytes);
}
