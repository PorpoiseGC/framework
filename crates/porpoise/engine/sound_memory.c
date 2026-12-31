/* Sound memory (ARAM): 16 MB beside main memory. The sound chip reads samples from it. The processor can only copy blocks to and from it. */
#include "internal.h"
#include "mixer.h"
#include <string.h>

#define PIECES 512
#define WINDOW 1024 /* bytes that the processor's mixer copies at a time */
#define BLOCKS_UNTIL_FREE 4 /* the sound chip may still be reading */

/* The pieces lie behind one another, without holes. */
typedef struct {
	uint32_t place, bytes;
	bool taken;
	uint32_t free_from; /* the number of a block of sound */
} Piece;

static Piece pieces[PIECES];
static int count;

void sound_memory_start(void)
{
	static u32 unused[1];
	AR_Init(unused, 1);
	ARQ_Init();
	pieces[0] = (Piece){AR_GetBaseAddress(), AR_GetSize() - AR_GetBaseAddress(), false, 0};
	count = 1;
}

static bool is_free(const Piece *piece)
{
	return !piece->taken && (int32_t)(sound_block() - piece->free_from) >= 0;
}

static void join_free_pieces(void)
{
	int last = 0;
	for (int i = 1; i < count; i++)
		if (is_free(&pieces[last]) && is_free(&pieces[i]))
			pieces[last].bytes += pieces[i].bytes;
		else
			pieces[++last] = pieces[i];
	count = last + 1;
}

uint32_t eng_sound_memory_take(uint32_t bytes)
{
	bytes = (bytes + 31) & ~31u;
	uint32_t place = 0;
	u32 level = IRQ_Disable();
	join_free_pieces();
	for (int i = 0; i < count && !place; i++) {
		Piece *piece = &pieces[i];
		if (!is_free(piece) || piece->bytes < bytes || (piece->bytes > bytes && count == PIECES))
			continue;
		if (piece->bytes > bytes) {
			memmove(piece + 1, piece, (size_t)(count - i) * sizeof *piece);
			count++;
			piece[1].place += bytes;
			piece[1].bytes -= bytes;
			piece->bytes = bytes;
		}
		piece->taken = true;
		place = piece->place;
	}
	IRQ_Restore(level);
	return place;
}

void eng_sound_memory_give(uint32_t place)
{
	u32 level = IRQ_Disable();
	sound_stop_place(place);
	for (int i = 0; i < count; i++)
		if (pieces[i].place == place) {
			pieces[i].taken = false;
			pieces[i].free_from = sound_block() + BLOCKS_UNTIL_FREE;
		}
	IRQ_Restore(level);
}

uint32_t eng_sound_memory_left(void)
{
	uint32_t left = 0;
	u32 level = IRQ_Disable();
	for (int i = 0; i < count; i++)
		left += pieces[i].taken ? 0 : pieces[i].bytes;
	IRQ_Restore(level);
	return left;
}

void eng_sound_memory_write(uint32_t place, const void *data, uint32_t bytes)
{
	ARQRequest request;
	DCStoreRange((void *)data, bytes);
	ARQ_PostRequest(&request, 0, ARQ_MRAMTOARAM, ARQ_PRIO_LO, place, MEM_VIRTUAL_TO_PHYSICAL(data), bytes);
}

const void *sound_memory_read(int side, uint32_t place, int bytes)
{
	static uint8_t windows[2][WINDOW + 32] ATTRIBUTE_ALIGN(32);
	static struct { uint32_t place, block; } holds[2];
	uint32_t from = place & ~31u;
	if (holds[side].block != sound_block() || place < holds[side].place || place + (uint32_t)bytes > holds[side].place + sizeof windows[0]) {
		ARQRequest request;
		DCInvalidateRange(windows[side], sizeof windows[side]);
		ARQ_PostRequest(&request, 0, ARQ_ARAMTOMRAM, ARQ_PRIO_HI, from, MEM_VIRTUAL_TO_PHYSICAL(windows[side]), sizeof windows[side]);
		holds[side].place = from;
		holds[side].block = sound_block();
	}
	return windows[side] + (place - holds[side].place);
}
