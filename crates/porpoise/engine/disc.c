/* Files on the disc that the program was started from, and starting another program from there. */
#include "internal.h"
#include "loader/loader.h"
#include <malloc.h>
#include <ogc/lwp_threads.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#define DISC_MARK 0xC2339F3D /* the console leaves this in memory when it started from a disc */
#define PLACES 0x420 /* of the program and the list of files, on the disc */
#define SMALLEST 32 /* the drive reads so many bytes at a time, to an address that is a multiple of it */
#define FIRST_TRY_PRIORITY 2
#define PORT_SEEN 0x80A /* the three things a port can interrupt for. Writing them says that they were seen */

/* A file or a folder in the disc's list, as the disc has it. The first one is the folder around everything. */
typedef struct {
	u32 name; /* in its last three bytes; the first one is 1 for a folder */
	u32 start; /* where a file begins on the disc */
	u32 size; /* of a file, or the number of the entry after a folder */
} Entry;

static Entry *entries;
static const char *names;
static u32 home; /* where the disc's own program is */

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
	bytes = (bytes + SMALLEST - 1) & ~(u32)(SMALLEST - 1);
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
	return *(const u32 *)0x8000001C == DISC_MARK;
}

bool disc_open(void)
{
	static u32 places[8] ATTRIBUTE_ALIGN(SMALLEST);
	if (entries)
		return true;
	if (!started_from_disc())
		return false;
	DVD_Init();
	if (!read_disc(places, sizeof places, PLACES))
		return false;
	home = places[0];
	entries = memalign(SMALLEST, places[2] + SMALLEST);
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
	u32 extra = from & 3; /* the drive counts in fours */
	work->data = memalign(SMALLEST, bytes + extra + 2 * SMALLEST);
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
	loader->home = home;
	DCFlushRange(loader, bytes);
	ICInvalidateRange(loader, bytes);
}

int eng_start_program(const char *path)
{
	const Entry *file = disc_open() ? find(path) : NULL;
	if (!file || is_folder(file))
		return 0;
	put_loader_in_place();
	loader->next = file->start;
	snprintf(loader->last, sizeof loader->last, "%s", path);
	eng_quit();
	return 1;
}

const char *eng_last_program(void)
{
	return is_loader_there() ? loader->last : "";
}

bool is_loader_there(void)
{
	return started_from_disc() && !strncmp(loader->mark, LOADER_MARK, sizeof loader->mark);
}

void (*end_network)(void);

/* A chip that still wants something, such as the network adapter when a visitor comes, would interrupt the next program before it can answer, and it would stand still for ever. The next program asks for its interrupts itself. */
static void silence_chips(void)
{
	vu32 *const wanted = (vu32 *)0xCC003004; /* one bit for each chip that may interrupt */
	vu32(*const ports)[5] =
	    (vu32(*)[5])0xCC006800; /* memory cards, adapters and the network; the first of five numbers is their state */
	*wanted = 0;
	if (end_network)
		end_network();
	for (int port = 0; port < 3; port++)
		ports[port][0] = PORT_SEEN; /* lets go of what is there, and wants no more */
}

/* The TV shows a copy of our last picture while the next program is written over this one, and the loader draws in it. A program that goes home leaves nothing to look at, so then it starts out black. */
void jump_to_loader(void)
{
	u32 level;
	u8 *screen = MEM_K0_TO_K1(LOADER_SCREEN);
	SYS_ResetSystem(SYS_SHUTDOWN, 0, FALSE); /* ends what the chips are doing, and switches nothing off */
	_CPU_ISR_Disable(level); /* from here on nothing else may run, because its memory may be under the picture */
	(void)level;
	silence_chips();
	video_keep(screen, LOADER_LINE * LOADER_LINES, loader->next != 0);
	loader->screen = (u32)screen;
	DCFlushRange(loader, sizeof *loader);
	__lwp_thread_stopmultitasking((void (*)(void))LOADER_AT);
}
