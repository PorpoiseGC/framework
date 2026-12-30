/* The save on the memory card. The file starts with a label: its title and icon for the console's memory card screen. Then come two places for the data. A save goes into the older place, so a power cut leaves the other one whole. libogc2 cannot rename a file, so a save that outgrows its file goes into a new file with a second name, and only then is the old one deleted. Nothing else is ever erased.

   A player can change the card at any time. So before each write, this file checks that the newest save on the card is one that this program read or wrote. */
#include "internal.h"
#include <malloc.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#define MARK 0x4B495401u
#define NAME 32
#define ICON 2048

/* In front of the data in each place. The save with the highest `turn` is the newest. */
typedef struct {
	u32 mark, turn, bytes, check;
} Head;

/* A save file that is open. */
typedef struct {
	card_file file;
	char name[NAME];
	int place_bytes;
	int newest; /* 0 or 1, or -1 when both places are damaged */
	u32 turn, check;
} Save;

/* The saves that this program knows: the one that it read or wrote last, and the one that it tried to write after that. A write that failed may be on the card all the same. The check value is there because two cards can have the same turn. */
static struct {
	bool any, rejected;
	u32 turn[2], check[2];
} known;

typedef struct {
	char file[NAME], title[NAME], comment[NAME];
	const void *icon;
	u8 *data;
	u32 bytes;
	bool anyway;
} Order;

/* What the thread writes now, and what it writes after that. The thread takes `next` by itself, so that it reaches the card even when the game is frozen. */
static Order job, next; /* `next` without data is no order */

static u8 area[CARD_WORKAREA] __attribute__((aligned(32)));
static s32 sector = 8192;
static lwp_t thread = LWP_THREAD_NULL;
static volatile int state = SAVE_NONE_YET;

static int explain(s32 error)
{
	switch (error) {
		case CARD_ERROR_READY:
			return SAVE_READY;
		case CARD_ERROR_NOCARD:
			return SAVE_NO_CARD;
		case CARD_ERROR_WRONGDEVICE:
			return SAVE_WRONG_DEVICE;
		case CARD_ERROR_NOFILE:
			return SAVE_NONE_YET;
		case CARD_ERROR_NOENT: /* no room for another name */
		case CARD_ERROR_INSSPACE:
			return SAVE_FULL;
		case CARD_ERROR_BROKEN:
		case CARD_ERROR_ENCODING:
			return SAVE_DAMAGED;
		default:
			return SAVE_FAILED;
	}
}

/* CRC-32 of the data, mixed with `turn` so that a head never fits the data of another save. */
static u32 check_of(const u8 *data, u32 bytes, u32 turn)
{
	u32 sum = ~0u;
	for (u32 i = 0; i < bytes; i++) {
		sum ^= data[i];
		for (int bit = 0; bit < 8; bit++)
			sum = (sum >> 1) ^ (0xEDB88320u & (0u - (sum & 1)));
	}
	return ~sum ^ turn;
}

static bool is_good(const u8 *place, int place_bytes)
{
	const Head *head = (const Head *)place;
	return head->mark == MARK && head->bytes <= place_bytes - sizeof *head &&
	       head->check == check_of(place + sizeof *head, head->bytes, head->turn);
}

static bool is_newer(u32 turn, u32 than)
{
	return (s32)(turn - than) > 0;
}

static s32 read_place(Save *save, int place, u8 *into)
{
	return CARD_Read(&save->file, into, save->place_bytes, sector + place * save->place_bytes);
}

static void know(u32 turn, u32 check)
{
	known.any = true;
	known.rejected = false;
	known.turn[0] = known.turn[1] = turn;
	known.check[0] = known.check[1] = check;
}

static bool is_known(const Save *save)
{
	for (int i = 0; i < 2; i++) {
		if (known.any && known.turn[i] == save->turn && known.check[i] == save->check)
			return true;
	}
	return false;
}

/* Opens one file and looks at both places. */
static s32 open_save(Save *save, const char *name)
{
	s32 error = CARD_Open(CARD_SLOTA, name, &save->file);
	if (error < 0)
		return error;
	strcpy(save->name, name);
	save->place_bytes = (save->file.len - sector) / 2;
	save->newest = -1;
	save->turn = save->check = 0;
	u8 *place = memalign(32, save->place_bytes);
	for (int i = 0; i < 2; i++) {
		if (read_place(save, i, place) < 0 || !is_good(place, save->place_bytes))
			continue;
		u32 turn = ((const Head *)place)->turn;
		if (save->newest >= 0 && !is_newer(turn, save->turn))
			continue;
		save->newest = i;
		save->turn = turn;
		save->check = ((const Head *)place)->check;
	}
	free(place);
	return CARD_ERROR_READY;
}

static void name_of(char out[NAME], const char *name, bool second)
{
	snprintf(out, NAME, second ? "%.29s 2" : "%.31s", name);
}

static bool is_better(const Save *a, const Save *b)
{
	return a->newest >= 0 && (b->newest < 0 || is_newer(a->turn, b->turn));
}

/* Opens the file with the newer save, under its first or its second name. A power cut during the move to a larger file can leave both. */
static s32 find_save(Save *save, const char *name)
{
	char first[NAME], second[NAME];
	name_of(first, name, false);
	name_of(second, name, true);
	Save other;
	s32 error = open_save(save, first);
	if (error < 0 && error != CARD_ERROR_NOFILE)
		return error;
	if (error == CARD_ERROR_NOFILE)
		return open_save(save, second);
	s32 other_error = open_save(&other, second);
	if (other_error == CARD_ERROR_NOFILE)
		return CARD_ERROR_READY;
	if (other_error < 0 || !is_better(&other, save)) {
		if (other_error >= 0)
			CARD_Close(&other.file);
		return other_error < 0 ? other_error : CARD_ERROR_READY;
	}
	CARD_Close(&save->file);
	*save = other;
	return CARD_ERROR_READY;
}

/* ---- reading ---- */

static int read_newest(Save *save, void **out, uint32_t *bytes)
{
	if (save->newest < 0)
		return SAVE_DAMAGED;
	u8 *place = memalign(32, save->place_bytes);
	if (read_place(save, save->newest, place) < 0) {
		free(place);
		return SAVE_FAILED;
	}
	*bytes = ((const Head *)place)->bytes;
	memmove(place, place + sizeof(Head), *bytes);
	*out = place;
	know(save->turn, save->check);
	return SAVE_READY;
}

int eng_card_read(const char *name, void **out, uint32_t *bytes)
{
	*out = NULL;
	s32 error = card_mount(CARD_SLOTA, area, &sector);
	if (error < 0)
		return explain(error);
	Save save;
	error = find_save(&save, name);
	int answer = explain(error);
	if (error >= 0) {
		answer = read_newest(&save, out, bytes);
		CARD_Close(&save.file);
	}
	CARD_Unmount(CARD_SLOTA);
	return answer;
}

void eng_card_reject(void)
{
	known.rejected = true;
}

/* ---- writing ---- */

/* Writes the label: two lines of text and an icon of 32×32 pixels. */
static s32 write_label(card_file *file)
{
	u8 *label = memalign(32, sector);
	memset(label, 0, sector);
	memcpy(label, job.title, NAME);
	memcpy(label + NAME, job.comment, NAME);
	if (job.icon)
		memcpy(label + 2 * NAME, job.icon, ICON);
	s32 error = CARD_Write(file, label, sector, 0);
	free(label);
	if (error < 0)
		return error;

	card_stat about;
	error = CARD_GetStatus(CARD_SLOTA, file->filenum, &about);
	if (error < 0)
		return error;
	CARD_SetCommentAddr(&about, 0);
	if (job.icon) {
		CARD_SetIconAddr(&about, 2 * NAME);
		CARD_SetIconFmt(&about, 0, CARD_ICON_RGB);
		CARD_SetIconSpeed(&about, 0, CARD_SPEED_SLOW);
	}
	return CARD_SetStatus(CARD_SLOTA, file->filenum, &about);
}

static s32 write_place(card_file *file, int place, int place_bytes, u32 turn)
{
	u8 *all = memalign(32, place_bytes);
	Head head = {MARK, turn, job.bytes, check_of(job.data, job.bytes, turn)};
	memset(all, 0, place_bytes);
	memcpy(all, &head, sizeof head);
	memcpy(all + sizeof head, job.data, job.bytes);
	known.turn[1] = turn;
	known.check[1] = head.check;
	s32 error = CARD_Write(file, all, place_bytes, sector + place * place_bytes);
	if (error >= 0)
		know(turn, head.check);
	free(all);
	return error;
}

static s32 make_file(const char *name, int place_bytes, u32 turn)
{
	card_file file;
	s32 error = CARD_Create(CARD_SLOTA, name, sector + 2 * place_bytes, &file);
	if (error < 0)
		return error;
	error = write_label(&file);
	if (error >= 0)
		error = write_place(&file, 0, place_bytes, turn);
	CARD_Close(&file);
	return error;
}

/* Moves a save that has outgrown its file. The new file gets the other name. */
static s32 move_to_larger_file(const Save *old, int place_bytes)
{
	char other[NAME];
	name_of(other, job.file, strcmp(old->name, job.file) == 0);
	CARD_Delete(CARD_SLOTA, other); /* only a half-written file, or an older copy of this save */
	s32 error = make_file(other, place_bytes, old->turn + 1);
	return error < 0 ? error : CARD_Delete(CARD_SLOTA, old->name);
}

static int write_save(void)
{
	Save save;
	int need = (int)((job.bytes + sizeof(Head) + sector - 1) / sector * sector);
	s32 error = find_save(&save, job.file);
	if (error == CARD_ERROR_NOFILE)
		return explain(make_file(job.file, need, 1));
	if (error < 0)
		return explain(error);

	bool mine = is_known(&save);
	bool damaged = save.newest < 0 || (mine && known.rejected);
	if (!job.anyway && (damaged || !mine)) {
		CARD_Close(&save.file);
		return damaged ? SAVE_DAMAGED : SAVE_UNREAD;
	}
	bool fits = need <= save.place_bytes;
	if (fits)
		error = write_place(&save.file, save.newest == 0, save.place_bytes, save.turn + 1);
	CARD_Close(&save.file);
	return explain(fits ? error : move_to_larger_file(&save, need));
}

static int write_job(void)
{
	cards_take();
	s32 error = card_mount(CARD_SLOTA, area, &sector);
	int answer = explain(error);
	if (error >= 0) {
		answer = write_save();
		CARD_Unmount(CARD_SLOTA);
	}
	cards_give_back();
	return answer;
}

/* Starts with the next order. Without one, the thread is done. When the card has a save that the game has not read, the player must decide first. */
static bool take_next(int answer)
{
	u32 level = IRQ_Disable();
	bool more = next.data && (answer != SAVE_UNREAD || next.anyway);
	u8 *old = more ? job.data : next.data;
	if (more)
		job = next;
	else
		state = answer;
	next.data = NULL;
	IRQ_Restore(level);
	free(old);
	return more;
}

static void *writer(void *unused)
{
	(void)unused;
	while (take_next(write_job()))
		;
	return NULL;
}

/* Leaves the order to the thread if it is still writing. */
static bool put_next(Order *order)
{
	u32 level = IRQ_Disable();
	bool is_writing = state == SAVE_BUSY;
	u8 *old = NULL;
	if (is_writing) {
		old = next.data;
		order->anyway |= old && next.anyway;
		next = *order;
	}
	IRQ_Restore(level);
	free(old);
	return is_writing;
}

void eng_card_finish(void)
{
	if (thread != LWP_THREAD_NULL)
		LWP_JoinThread(thread, NULL);
	thread = LWP_THREAD_NULL;
}

/* Copies the data and returns at once. A thread writes the copy to the card. */
void eng_card_write(const char *file, const char *title, const void *icon, const void *data, uint32_t bytes, int anyway)
{
	Order order = {.comment = "Saved game", .icon = icon, .bytes = bytes, .anyway = anyway};
	strncpy(order.file, file, NAME - 1);
	strncpy(order.title, title, NAME - 1);
	order.data = malloc(bytes ? bytes : 1);
	memcpy(order.data, data, bytes);
	if (put_next(&order))
		return;
	eng_card_finish();
	free(job.data);
	job = order;
	state = SAVE_BUSY;
	if (LWP_CreateThread(&thread, writer, NULL, NULL, 32 * 1024, BACKGROUND_PRIORITY) != 0) {
		thread = LWP_THREAD_NULL;
		writer(NULL);
	}
}

int eng_card_state(void)
{
	return state;
}
