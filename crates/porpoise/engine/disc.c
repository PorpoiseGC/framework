/* Files on the disc that started the program, and starting another program from there. */
#include "internal.h"
#include "loader/loader.h"
#include <malloc.h>
#include <ogc/lwp_threads.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#define DISC_MARK 0xC2339F3D /* the console leaves this in memory when it started from a disc */
#define DISC_MARK_AT 0x1C
#define DISC_OFFSETS 0x420 /* on the disc: where the program and the list of files are */
#define DISC_UNIT 32 /* the drive reads multiples of 32 bytes, to an address that is a multiple of 32 */
#define FIRST_TRY_PRIORITY 2
#define PORT_SEEN 0x80A /* the three interrupt flags of an EXI port. Writing 1 clears a flag */

/* A file or folder in the disc's own list. The first entry is the root folder. */
typedef struct {
	u32 name; /* where the name starts, in the last three bytes. The first byte is 1 for a folder */
	u32 start; /* where a file starts on the disc */
	u32 size; /* bytes of a file, or the number of the entry after a folder */
} Entry;

static Entry *entries;
static const char *names;
static FILE *image; /* the disc image on the SD card that started the program, or NULL for a disc in the drive */
static u32 launcher_offset; /* of the program that the disc starts with */

static bool is_folder(const Entry *entry)
{
	return entry->name >> 24;
}

static const char *name_of(const Entry *entry)
{
	return names + (entry->name & 0xFFFFFF);
}

static bool read_disc(void *to, u32 bytes, u32 from)
{
	static dvdcmdblk command;
	bytes = (bytes + DISC_UNIT - 1) & ~(u32)(DISC_UNIT - 1);
	if (image)
		return !fseek(image, (long)from, SEEK_SET) && read_all(to, (long)bytes, image);
	DCInvalidateRange(to, bytes);
	return DVD_ReadAbsPrio(&command, to, bytes, from, FIRST_TRY_PRIORITY) > 0;
}

int eng_disc_trouble(void)
{
	switch (DVD_GetDriveStatus()) {
		case DVD_STATE_COVER_OPEN:
			return DISC_LID_OPEN;
		case DVD_STATE_NO_DISK:
			return DISC_MISSING;
		case DVD_STATE_WRONG_DISK:
			return DISC_WRONG;
		case DVD_STATE_RETRY:
			return DISC_UNREADABLE;
		default:
			return DISC_FINE;
	}
}

static bool started_from_disc(void)
{
	return *(const u32 *)(0x80000000 + DISC_MARK_AT) == DISC_MARK;
}

/* Does nothing if the file is not a disc image, such as a program that was started on its own. */
void disc_use_image(const char *path)
{
	u32 mark = 0;
	image = fopen(path, "rb");
	if (image && (fseek(image, DISC_MARK_AT, SEEK_SET) || fread(&mark, sizeof mark, 1, image) != 1 || mark != DISC_MARK)) {
		fclose(image);
		image = NULL;
	}
}

bool disc_is_image(void)
{
	return image != NULL;
}

bool disc_open(void)
{
	static u32 places[8] ATTRIBUTE_ALIGN(DISC_UNIT);
	if (entries)
		return true;
	if (!image) {
		if (!started_from_disc())
			return false;
		DVD_Init();
	}
	if (!read_disc(places, sizeof places, DISC_OFFSETS))
		return false;
	launcher_offset = places[0];
	entries = memalign(DISC_UNIT, places[2] + DISC_UNIT);
	if (!read_disc(entries, places[2], places[1])) {
		free(entries);
		entries = NULL;
		return false;
	}
	names = (const char *)(entries + entries[0].size);
	return true;
}

/* The next entry in the same folder. */
static const Entry *after(const Entry *entry)
{
	return is_folder(entry) ? entries + entry->size : entry + 1;
}

/* Follows a path such as "music/one.wav", with or without a slash at its end. */
static const Entry *find(const char *path)
{
	const Entry *here = entries;
	while (*path) {
		size_t length = strcspn(path, "/");
		const Entry *end = is_folder(here) ? after(here) : here, *entry = here + 1;
		while (entry < end && (strlen(name_of(entry)) != length || strncasecmp(name_of(entry), path, length)))
			entry = after(entry);
		if (entry >= end)
			return NULL;
		here = entry;
		path += length;
		path += strspn(path, "/");
	}
	return here;
}

int disc_read(Work *work, u32 from, s32 most)
{
	const Entry *file = find(work->what);
	if (!file || is_folder(file))
		return JOB_NOT_FOUND;
	u32 bytes = from < file->size ? file->size - from : 0;
	if (most >= 0 && bytes > (u32)most)
		bytes = (u32)most;
	u32 extra = from & 3; /* the drive takes offsets in units of 4 bytes */
	work->data = memalign(DISC_UNIT, bytes + extra + 2 * DISC_UNIT);
	if (!work->data || (bytes && !read_disc(work->data, bytes + extra, file->start + from - extra)))
		return JOB_FAILED;
	if (extra)
		memmove(work->data, work->data + extra, bytes);
	work->bytes = bytes;
	return JOB_FINE;
}

int disc_list(Work *work)
{
	const Entry *folder = find(work->what);
	if (!folder || !is_folder(folder))
		return JOB_NOT_FOUND;
	size_t size = 0;
	FILE *out = open_memstream((char **)&work->data, &size);
	for (const Entry *entry = folder + 1; entry < after(folder); entry = after(entry))
		fprintf(out, "%s%s\n", name_of(entry), is_folder(entry) ? "/" : "");
	fclose(out);
	work->bytes = (u32)size;
	return JOB_FINE;
}

/* ---- starting another program ---- */

extern const u8 loader_begin[], loader_end[];
static Loader *const loader = (Loader *)LOADER_AT;

static void put_loader_in_place(void)
{
	u32 bytes = (u32)(loader_end - loader_begin);
	memcpy(loader, loader_begin, bytes);
	loader->home = launcher_offset;
	DCFlushRange(loader, bytes);
	ICInvalidateRange(loader, bytes);
}

int eng_start_program(const char *path, int back_buttons)
{
	find_image(); /* the game may not have read a file yet */
	const Entry *file = !image && disc_open() ? find(path) : NULL; /* the loader reads only the drive */
	if (!file || is_folder(file))
		return 0;
	put_loader_in_place();
	loader->next = file->start;
	loader->back_buttons = back_buttons != 0;
	snprintf(loader->last, sizeof loader->last, "%s", path);
	eng_quit();
}

const char *eng_last_program(void)
{
	return is_loader_there() ? loader->last : "";
}

bool is_loader_there(void)
{
	return started_from_disc() && !strncmp(loader->mark, LOADER_MARK, sizeof loader->mark);
}

bool has_back_buttons(void)
{
	return is_loader_there() && loader->back_buttons;
}

void (*end_network)(void);

/* Turns all interrupts off. One that arrives before the next program has its handlers hangs that program. The network adapter sends one for each packet. The next program turns on what it needs. */
static void silence_chips(void)
{
	vu32 *const wanted = (vu32 *)0xCC003004; /* the interrupt mask: one bit for each chip */
	/* the three EXI ports, for memory cards and adapters. The first of five registers is the state */
	vu32(*const ports)[5] = (vu32(*)[5])0xCC006800;
	*wanted = 0;
	if (end_network)
		end_network();
	for (int port = 0; port < 3; port++)
		ports[port][0] = PORT_SEEN; /* clears the flags, and turns the interrupts off */
}

/* While the next program is written over this one, the TV shows a copy of the last frame, and the loader draws in that copy. On the way back to the launcher, the copy is black. */
void jump_to_loader(void)
{
	u32 level;
	u8 *screen = MEM_K0_TO_K1(LOADER_SCREEN);
	SYS_ResetSystem(SYS_SHUTDOWN, 0, FALSE); /* stops what the chips are doing, and does not turn them off */
	_CPU_ISR_Disable(level); /* nothing else may run from here on, because its memory may be under the copied frame */
	(void)level;
	silence_chips();
	video_keep(screen, LOADER_LINE * LOADER_LINES, loader->next != 0);
	loader->screen = (u32)screen;
	if (!loader->next)
		loader->back_buttons = 0; /* the launcher runs next, and there the buttons do nothing */
	DCFlushRange(loader, sizeof *loader);
	__lwp_thread_stopmultitasking((void (*)(void))LOADER_AT);
}
