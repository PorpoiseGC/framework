/* Whole memory cards: list the files, copy and delete them. */
#include "internal.h"
#include <malloc.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#define SYSTEM_BLOCKS 5 /* hold the card's own data */
#define LINE 32
#define SMALLEST_READ 512

static u8 areas[2][CARD_WORKAREA] __attribute__((aligned(32)));

static int explain(s32 error)
{
	if (error >= 0)
		return JOB_FINE;
	if (error == CARD_ERROR_NOCARD || error == CARD_ERROR_WRONGDEVICE)
		return JOB_NO_CARD;
	switch (error) {
		case CARD_ERROR_NOFILE:
			return JOB_NOT_FOUND;
		case CARD_ERROR_EXIST:
			return JOB_ALREADY_EXISTS;
		case CARD_ERROR_INSSPACE:
		case CARD_ERROR_NOENT: /* no room for another name */
			return JOB_STORAGE_FULL;
		default:
			return JOB_FAILED;
	}
}

/* Tabs and line ends separate the parts of the answer, so a name cannot have any. */
static void clean(char *text)
{
	for (; *text; text++)
		if ((u8)*text < ' ')
			*text = ' ';
}

/* The two lines that the console's own menu shows for a file. */
static void read_title(int slot, card_dir *entry, char title[LINE + 1], char comment[LINE + 1])
{
	card_file file;
	card_stat about;
	if (CARD_OpenEntry(slot, entry, &file) < 0)
		return;
	if (CARD_GetStatus(slot, file.filenum, &about) >= 0 && about.comment_addr + 2 * LINE <= about.len &&
	    about.comment_addr < about.len) {
		u32 inside = about.comment_addr % SMALLEST_READ;
		u8 *part = memalign(32, 2 * SMALLEST_READ);
		if (CARD_Read(&file, part, 2 * SMALLEST_READ, about.comment_addr - inside) >= 0) {
			memcpy(title, part + inside, LINE);
			memcpy(comment, part + inside + LINE, LINE);
		}
		free(part);
	}
	CARD_Close(&file);
}

static void list_file(FILE *out, int slot, card_dir *entry, s32 sector)
{
	char name[LINE + 1] = "", title[LINE + 1] = "", comment[LINE + 1] = "";
	memcpy(name, entry->filename, LINE);
	read_title(slot, entry, title, comment);
	clean(name);
	clean(title);
	clean(comment);
	unsigned blocks = entry->filelen / (u32)sector;
	fprintf(out, "%.4s%.2s\t%s\t%u\t%s\t%s\n", entry->gamecode, entry->company, name, blocks, title, comment);
}

/* The first line has the number of blocks and of free blocks. Then each file has a line. */
static int list(Work *work, int slot)
{
	s32 sector = 8192, megabits = 0;
	s32 error = card_mount(slot, areas[slot], &sector);
	if (error < 0)
		return explain(error);
	CARD_ProbeEx(slot, &megabits, NULL);
	s32 blocks = megabits * (1024 * 1024 / 8) / sector - SYSTEM_BLOCKS;
	s32 free_blocks = blocks;
	card_dir entry;
	for (s32 more = CARD_FindFirst(slot, &entry, true); more >= 0; more = CARD_FindNext(&entry))
		free_blocks -= (s32)(entry.filelen / (u32)sector);

	size_t size = 0;
	FILE *out = open_memstream((char **)&work->data, &size);
	fprintf(out, "%d\t%d\n", (int)blocks, (int)free_blocks);
	for (s32 more = CARD_FindFirst(slot, &entry, true); more >= 0; more = CARD_FindNext(&entry))
		list_file(out, slot, &entry, sector);
	fclose(out);
	work->bytes = (u32)size;
	CARD_Unmount(slot);
	return JOB_FINE;
}

static s32 copy_data(card_file *from, card_file *to, s32 sector)
{
	u8 *part = memalign(32, sector);
	s32 error = CARD_ERROR_READY;
	s32 bytes = from->len; /* libogc2 counts `len` down while it reads, so read it only once */
	for (s32 at = 0; at < bytes && error >= 0; at += sector) {
		error = CARD_Read(from, part, sector, at);
		if (error >= 0)
			error = CARD_Write(to, part, sector, at);
	}
	free(part);
	return error;
}

/* Both cards must be open. */
static s32 copy_file(int from, int to, const char *name, s32 sector)
{
	card_file old, new;
	card_stat about;
	s32 error = CARD_Open(from, name, &old);
	if (error < 0)
		return error;
	error = CARD_Create(to, name, old.len, &new);
	if (error >= 0) {
		error = copy_data(&old, &new, sector);
		if (error >= 0)
			error = CARD_GetStatus(from, old.filenum, &about);
		if (error >= 0)
			error = CARD_SetStatus(to, new.filenum, &about);
		CARD_Close(&new);
		if (error < 0)
			CARD_Delete(to, name); /* half a copy would block the next try, because the name exists */
	}
	CARD_Close(&old);
	return error;
}

static s32 copy(int from, int to, const char *name)
{
	s32 sector = 8192, other_sector = 8192;
	s32 error = card_mount(from, areas[from], &sector);
	if (error < 0)
		return error;
	error = card_mount(to, areas[to], &other_sector);
	if (error >= 0) {
		error = sector == other_sector ? copy_file(from, to, name, sector) : CARD_ERROR_BROKEN;
		CARD_Unmount(to);
	}
	CARD_Unmount(from);
	return error;
}

static s32 delete(int slot, const char *name)
{
	s32 sector = 8192;
	s32 error = card_mount(slot, areas[slot], &sector);
	if (error < 0)
		return error;
	error = CARD_Delete(slot, name);
	CARD_Unmount(slot);
	return error;
}

static int work_on(Work *work)
{
	int slot = work->what[0] == 'B' ? CARD_SLOTB : CARD_SLOTA;
	if (work->kind == CARD_WORK_LIST)
		return list(work, slot);

	/* CARD_Open only finds files of the current game code, so set the code of the file first. */
	char game[5] = "", company[3] = "";
	memcpy(game, work->what + 1, 4);
	memcpy(company, work->what + 5, 2);
	const char *name = work->what + 7;
	CARD_SetGamecode(game);
	CARD_SetCompany(company);
	s32 error = work->kind == CARD_WORK_COPY ? copy(slot, !slot, name) : delete(slot, name);
	CARD_SetGamecode("PORP");
	CARD_SetCompany("HB");
	return explain(error);
}

static int card_work(Work *work)
{
	cards_take();
	int answer = work_on(work);
	cards_give_back();
	return answer;
}

Job *eng_card_start(int work, const char *what)
{
	return job_start(card_work, work != CARD_WORK_LIST, work, what, NULL, 0);
}
