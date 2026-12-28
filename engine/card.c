/* The save on the memory card. The file has a first part with a name and a picture for the console's own menu, and then two places for the data. A save goes into the older place, so a power cut at any moment leaves the other one whole. A save that outgrows its file goes into a new one with a second name, and only then is the old one dropped. Nothing else is ever erased. */
#include "internal.h"
#include <malloc.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

enum { FINE, NONE_YET, NO_CARD, FULL, DAMAGED, NOT_A_CARD, FAILED, BUSY };
#define MARK 0x4B495401u
typedef struct { u32 mark, turn, bytes, check; } Head;

static u8 work[CARD_WORKAREA] __attribute__((aligned(32)));
static lwp_t thread = LWP_THREAD_NULL;
static volatile int state = NONE_YET;
static struct { char file[32], title[32], comment[32]; const void *icon; u8 *data; u32 bytes; int anyway; } job;
static s32 sector = 8192;

static u32 check_of(const u8 *data, u32 bytes)
{
	u32 sum = ~0u;
	for (u32 i = 0; i < bytes; i++) { sum ^= data[i]; for (int k = 0; k < 8; k++) sum = (sum >> 1) ^ (0xEDB88320u & (0u - (sum & 1))); }
	return ~sum;
}
static int explain(s32 error)
{
	switch (error) {
	case CARD_ERROR_READY: return FINE;
	case CARD_ERROR_NOCARD: return NO_CARD;
	case CARD_ERROR_WRONGDEVICE: return NOT_A_CARD;
	case CARD_ERROR_NOFILE: return NONE_YET;
	case CARD_ERROR_NOENT: case CARD_ERROR_INSSPACE: return FULL;          /* the first one means: no room for another name */
	case CARD_ERROR_BROKEN: case CARD_ERROR_ENCODING: return DAMAGED;
	default: return FAILED;
	}
}
static s32 mount(void)
{
	static int ready;
	if (!ready) { ready = 1; CARD_Init("KITG", "HB"); }
	s32 size = 0, error = CARD_ERROR_BUSY;
	for (int i = 0; i < 60 && error == CARD_ERROR_BUSY; i++) if ((error = CARD_ProbeEx(CARD_SLOTA, &size, &sector)) == CARD_ERROR_BUSY) VIDEO_WaitVSync();   /* a card that was just put in needs a moment */
	return error < 0 ? error : CARD_Mount(CARD_SLOTA, work, NULL);
}

/* Looks at both places. Gives the newest good one, or -1. */
static s32 newest(card_file *file, u8 *part, u32 *turn, int *places)
{
	s32 best = -1;
	*turn = 0;
	*places = (file->len - sector) / 2;
	for (int i = 0; i < 2; i++) {
		if (CARD_Read(file, part, *places, sector + i * *places) < 0) continue;
		Head h;
		memcpy(&h, part, sizeof h);
		if (h.mark != MARK || h.bytes > *places - sizeof h || h.check != (check_of(part + sizeof h, h.bytes) ^ h.turn)) continue;
		if (best < 0 || (s32)(h.turn - *turn) > 0) { best = i; *turn = h.turn; }
	}
	return best;
}

/* The file under its first or its second name, whichever is the newer: a power cut while it grew can leave both. */
static s32 find(const char *name, card_file *file, char found[32], u8 **part, u32 *turn, int *places, s32 *best)
{
	s32 result = CARD_ERROR_NOFILE;
	*best = -1; *turn = 0; *part = NULL;
	for (int i = 0; i < 2; i++) {
		card_file one;
		u32 when;
		int size;
		char called[32];
		snprintf(called, sizeof called, i ? "%.29s 2" : "%.31s", name);
		s32 error = CARD_Open(CARD_SLOTA, called, &one);
		if (error == CARD_ERROR_NOFILE) continue;
		if (error < 0) return error;
		u8 *room = memalign(32, (one.len - sector) / 2);
		s32 good = newest(&one, room, &when, &size);
		if (result < 0 || (good >= 0 && (*best < 0 || (s32)(when - *turn) > 0))) {
			if (result >= 0) { CARD_Close(file); free(*part); }
			*file = one; *part = room; *turn = when; *places = size; *best = good; strcpy(found, called); result = 0;
		} else { CARD_Close(&one); free(room); }
	}
	return result;
}

int eng_card_read(const char *name, void **out, uint32_t *bytes)
{
	card_file file;
	u32 turn;
	int places;
	*out = NULL;
	s32 error = mount();
	if (error < 0) return explain(error);
	char found[32];
	u8 *part;
	s32 best;
	error = find(name, &file, found, &part, &turn, &places, &best);
	int result = explain(error);
	if (error >= 0) {
		result = DAMAGED;
		if (best >= 0 && CARD_Read(&file, part, places, sector + best * places) >= 0) {
			Head h;
			memcpy(&h, part, sizeof h);
			memmove(part, part + sizeof h, h.bytes);
			*out = part; *bytes = h.bytes;
			result = FINE;
		} else free(part);
		CARD_Close(&file);
	}
	CARD_Unmount(CARD_SLOTA);
	return result;
}

/* The first part: two lines of text and a picture of 32 by 32, for the memory card screen */
static s32 write_label(card_file *file)
{
	u8 *part = memalign(32, sector);
	card_stat about;
	memset(part, 0, sector);
	memcpy(part, job.title, 32);
	memcpy(part + 32, job.comment, 32);
	if (job.icon) memcpy(part + 64, job.icon, 2048);
	s32 error = CARD_Write(file, part, sector, 0);
	free(part);
	if (error < 0 || (error = CARD_GetStatus(CARD_SLOTA, file->filenum, &about)) < 0) return error;
	CARD_SetCommentAddr(&about, 0);
	if (job.icon) { CARD_SetIconAddr(&about, 64); CARD_SetIconFmt(&about, 0, CARD_ICON_RGB); CARD_SetIconSpeed(&about, 0, CARD_SPEED_SLOW); }
	return CARD_SetStatus(CARD_SLOTA, file->filenum, &about);
}
static s32 write_place(card_file *file, int place, int places, u32 turn)
{
	u8 *part = memalign(32, places);
	Head h = {MARK, turn, job.bytes, check_of(job.data, job.bytes) ^ turn};
	memset(part, 0, places);
	memcpy(part, &h, sizeof h);
	memcpy(part + sizeof h, job.data, job.bytes);
	s32 error = CARD_Write(file, part, places, sector + place * places);
	free(part);
	return error;
}
static s32 make(const char *name, int places, card_file *file, u32 turn)
{
	s32 error = CARD_Create(CARD_SLOTA, name, sector + 2 * places, file);
	if (error < 0) return error;
	if ((error = write_label(file)) >= 0) error = write_place(file, 0, places, turn);
	return error;
}
static int write_all(void)
{
	card_file file;
	u32 turn = 0;
	int places = 0, need = (int)((job.bytes + sizeof(Head) + sector - 1) / sector * sector);
	char found[32], other[32];
	u8 *part;
	s32 best;
	s32 error = find(job.file, &file, found, &part, &turn, &places, &best);
	if (error == CARD_ERROR_NOFILE) { error = make(job.file, need, &file, 1); if (error >= 0) CARD_Close(&file); return explain(error); }
	if (error < 0) return explain(error);
	free(part);
	if (best < 0 && !job.anyway) { CARD_Close(&file); return DAMAGED; }
	if (need <= places) { error = write_place(&file, best == 0, places, turn + 1); CARD_Close(&file); return explain(error); }
	CARD_Close(&file);
	snprintf(other, sizeof other, strcmp(found, job.file) ? "%.31s" : "%.29s 2", job.file);
	CARD_Delete(CARD_SLOTA, other);                                                    /* only ever a half-written one, or an older copy of this save */
	if ((error = make(other, need, &file, turn + 1)) < 0) return explain(error);
	CARD_Close(&file);
	return explain(CARD_Delete(CARD_SLOTA, found));
}
static void *writer(void *unused)
{
	(void)unused;
	cards_in_use++;
	s32 error = mount();
	int result = explain(error);
	if (error >= 0) { result = write_all(); CARD_Unmount(CARD_SLOTA); }
	cards_in_use--;
	state = result;
	return NULL;
}

/* Takes a copy and comes back at once. The writing goes on beside the game. */
void eng_card_write(const char *file, const char *title, const void *icon, const void *data, uint32_t bytes, int anyway)
{
	if (thread != LWP_THREAD_NULL) LWP_JoinThread(thread, NULL);
	free(job.data);
	memset(&job, 0, sizeof job);
	strncpy(job.file, file, 31);
	strncpy(job.title, title, 31);
	strcpy(job.comment, "Saved game");
	job.icon = icon; job.bytes = bytes; job.anyway = anyway;
	job.data = malloc(bytes ? bytes : 1);
	memcpy(job.data, data, bytes);
	state = BUSY;
	if (LWP_CreateThread(&thread, writer, NULL, NULL, 32 * 1024, 40) != 0) { thread = LWP_THREAD_NULL; writer(NULL); }     /* 40 is below the game's 64, so drawing goes first */
}
int eng_card_state(void) { return state; }
