/* Whole memory cards: what is on them, copying and deleting. Each answer is as in files.c. */
#include "internal.h"
#include <malloc.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

enum { FINE, NO_CARD, MISSING, FAILED };
static u8 areas[2][CARD_WORKAREA] __attribute__((aligned(32)));

static int explain(s32 error) { return error >= 0 ? FINE : error == CARD_ERROR_NOCARD || error == CARD_ERROR_WRONGDEVICE ? NO_CARD : error == CARD_ERROR_NOFILE ? MISSING : FAILED; }
static s32 mount(int slot, s32 *sector)
{
	s32 size = 0, error = CARD_ERROR_BUSY;
	CARD_Init(NULL, NULL);
	for (int i = 0; i < 60 && error == CARD_ERROR_BUSY; i++) if ((error = CARD_ProbeEx(slot, &size, sector)) == CARD_ERROR_BUSY) VIDEO_WaitVSync();
	return error < 0 ? error : CARD_Mount(slot, areas[slot], NULL);
}
static void clean(char *text, int most) { for (int i = 0; i < most && text[i]; i++) if ((u8)text[i] < 32) text[i] = ' '; }

static int list(int slot, u8 **data, u32 *bytes)
{
	s32 sector = 8192, error = mount(slot, &sector);
	if (error < 0) return explain(error);
	size_t used = 0;
	s32 whole = 0;
	CARD_ProbeEx(slot, &whole, NULL);
	card_dir at;
	s32 blocks = whole * 1048576 / 8 / sector - 5, room = blocks;                       /* five are for the card's own notes */
	for (s32 more = CARD_FindFirst(slot, &at, true); more >= 0; more = CARD_FindNext(&at)) room -= (s32)(at.filelen / sector);
	FILE *out = open_memstream((char **)data, &used);
	fprintf(out, "%d\t%d\n", (int)blocks, (int)room);
	u8 *part = memalign(32, 512);
	for (s32 more = CARD_FindFirst(slot, &at, true); more >= 0; more = CARD_FindNext(&at)) {
		card_file file;
		card_stat about;
		char name[33] = "", title[33] = "", comment[33] = "";
		memcpy(name, at.filename, 32);
		if (CARD_OpenEntry(slot, &at, &file) >= 0) {
			if (CARD_GetStatus(slot, file.filenum, &about) >= 0 && about.comment_addr != 0xFFFFFFFF && about.comment_addr + 64 <= about.len) {
				u32 from = about.comment_addr & ~511u, in = about.comment_addr - from;
				if (in <= 448 && CARD_Read(&file, part, 512, from) >= 0) { memcpy(title, part + in, 32); memcpy(comment, part + in + 32, 32); }
			}
			CARD_Close(&file);
		}
		clean(name, 32); clean(title, 32); clean(comment, 32);
		fprintf(out, "%.4s%.2s\t%s\t%u\t%s\t%s\n", at.gamecode, at.company, name, (unsigned)(at.filelen / sector), title, comment);
	}
	free(part);
	fclose(out);
	*bytes = (u32)used;
	CARD_Unmount(slot);
	return FINE;
}
static s32 copy(int from, int to, const char *name)
{
	s32 sector = 8192, other = 8192, error = mount(from, &sector);
	if (error < 0) return error;
	card_file in, out;
	card_stat about;
	if ((error = CARD_Open(from, name, &in)) < 0) { CARD_Unmount(from); return error; }
	if ((error = mount(to, &other)) >= 0) {
		u8 *part = memalign(32, sector);
		if (sector != other) error = CARD_ERROR_BROKEN;
		else if ((error = CARD_Create(to, name, in.len, &out)) >= 0) {
			for (s32 at = 0; at < in.len && error >= 0; at += sector) if ((error = CARD_Read(&in, part, sector, at)) >= 0) error = CARD_Write(&out, part, sector, at);
			if (error >= 0 && (error = CARD_GetStatus(from, in.filenum, &about)) >= 0) error = CARD_SetStatus(to, out.filenum, &about);
			CARD_Close(&out);
			if (error < 0) CARD_Delete(to, name);                                            /* half a copy is worse than none */
		}
		free(part);
		CARD_Unmount(to);
	}
	CARD_Close(&in);
	CARD_Unmount(from);
	return error;
}
/* `what` is the slot, then for one file its game code, company and name */
static int cards_work(int kind, const char *what, u8 **data, u32 *bytes)
{
	int slot = what[0] == 'B';
	if (kind == 10) return list(slot, data, bytes);
	char game[5] = "", company[3] = "";
	memcpy(game, what + 1, 4); memcpy(company, what + 5, 2);
	s32 sector, error;
	CARD_SetGamecode(game); CARD_SetCompany(company);
	if (kind == 11) error = copy(slot, !slot, what + 7);
	else if ((error = mount(slot, &sector)) >= 0) { error = CARD_Delete(slot, what + 7); CARD_Unmount(slot); }
	CARD_SetGamecode("KITG"); CARD_SetCompany("HB");
	return explain(error);
}
Job *eng_card_start(int kind, const char *what) { return start_other(cards_work, kind, what); }
