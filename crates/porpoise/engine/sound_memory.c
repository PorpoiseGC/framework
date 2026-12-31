/* Sound memory (ARAM): 16 MB beside main memory. The sound chip reads samples from it. The processor can only copy blocks to and from it. */
#include "internal.h"
#include "sound.h"
#include <string.h>

#define PIECES 512
#define BLOCKS_UNTIL_FREE 4 /* blocks to wait, because the sound chip may still read the memory */

/* A part of sound memory, free or taken. The pieces are in the order of their addresses and have no gaps between them. */
typedef struct {
	uint32_t place, bytes;
	bool taken;
	uint32_t free_from; /* the number of the block of sound after which the memory can be reused */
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
