/* A small program that stays in memory while others come and go. It reads a program from the disc to its place, and starts it. Meanwhile a block hops along a row of tiles, which light up as the program comes in. Nothing else runs, so it speaks to the drive and the TV picture itself. */
#include "loader.h"

#define CACHE_LINE 32
#define LINES_UP(bytes) (((bytes) + CACHE_LINE - 1) & ~(CACHE_LINE - 1))
#define SECTIONS 18
#define PIECE (128 * 1024)

typedef volatile unsigned Register;
#define DRIVE ((Register *)0xCC006000)

enum { STATUS, COVER, COMMAND, OFFSET, LENGTH, ADDRESS, BYTES, CONTROL };

#define READ 0xA8000000
#define START_READING 3
#define BUSY 1
#define FAILED 4
#define CLEAR_STATUS 0x54

/* How every DOL file begins. */
typedef struct {
	unsigned from[SECTIONS], to[SECTIONS], size[SECTIONS];
	unsigned empty_from, empty_size, entry, unused[7];
} Header;

static Header header __attribute__((aligned(CACHE_LINE)));

/* No interrupts, because they would call the old program while the new one is written over it. And a stack of its own, just below its end, because the old one may be overwritten too. */
__asm__(".section .first,\"ax\"\n"
        "	b 1f\n"
        "	.asciz \"GCKIT\\0\\0\"\n"
        "	.space 12 + 64\n"
        "1:	mfmsr 3\n"
        "	rlwinm 3, 3, 0, 17, 15\n" /* all bits but the one for interrupts */
        "	mtmsr 3\n"
        "	isync\n"
        "	lis 1, 0x8000\n"
        "	ori 1, 1, 0x2FF0\n"
        "	b load\n"
        ".text\n");

/* What the processor remembers of this memory would hide what the drive puts there. */
static void forget(unsigned address, unsigned bytes)
{
	for (unsigned at = address; at < address + bytes; at += CACHE_LINE)
		__asm__ volatile("dcbf 0,%0\n	sync\n	icbi 0,%0" ::"r"(at));
	__asm__ volatile("sync\n	isync");
}

/* ---- the block and its tiles ---- */

#define TILES 16
#define TILE 28 /* from one tile to the next, in dots */
#define TILE_TOP 80 /* everything is counted from the top of the strip that we draw */
#define STRIP_TOP 330
#define STRIP_LINES 92
#define LEFT ((640 - TILES * TILE) / 2)
#define BLOCK 22 /* as wide and as high as it is */
#define HOP 32 /* steps of time */
#define HIGH 44 /* in the middle of a hop */
#define LANDING 5 /* steps in which it is squashed */

/* Two dots side by side, as brightness, blue, brightness, red. */
#define DARK 0x10801080
#define UNLIT 0x38903878
#define LIT 0xD21AD292
#define BODY 0x78B0788C
#define EDGE 0x98A89888

static unsigned done, total; /* bytes */
static unsigned drawn, from, to; /* the last step, and the tiles of this hop */

/* Counts 40.5 million in a second. */
static unsigned clock(void)
{
	unsigned now;
	__asm__ volatile("mftb %0" : "=r"(now));
	return now;
}

static unsigned tiles_lit(void)
{
	unsigned for_each = total / TILES + 1;
	return done / for_each;
}

/* The colour of two dots of the block, `x` and `y` from its top left corner. */
static unsigned colour_in_block(int x, int y, int width, int height)
{
	int in_eyes = y >= height / 4 && y < height / 4 + 6;
	if (in_eyes && ((x >= width / 2 && x < width / 2 + 3) || (x >= width - 6 && x < width - 3)))
		return DARK;
	return y < 3 || x < 2 ? EDGE : BODY;
}

/* Draws the strip once for each step of time. Every dot is written once, so nothing flickers. */
static void draw(unsigned screen)
{
	unsigned step = clock() >> 19; /* about 77 in a second */
	if (step == drawn || !screen || !total)
		return;
	drawn = step;

	int time = step % HOP;
	if (time == 0) {
		from = to;
		to = tiles_lit() < TILES ? tiles_lit() : TILES - 1;
	}
	int middle = LEFT + TILE / 2 + ((int)from * TILE * (HOP - time) + (int)to * TILE * time) / HOP;
	int squash = time < LANDING ? LANDING - time : 0;
	int width = BLOCK + 2 * squash, height = BLOCK - squash;
	int left = middle - width / 2;
	int top = TILE_TOP - height - 4 * HIGH * time * (HOP - time) / (HOP * HOP);

	for (int y = 0; y < STRIP_LINES; y++) {
		volatile unsigned *line = (unsigned *)(screen + (STRIP_TOP + y) * LOADER_LINE);
		for (int x = LEFT - 16; x < 640 - LEFT + 16; x += 2) {
			unsigned colour = DARK;
			int along = x - LEFT;
			if (x >= left && x < left + width && y >= top && y < top + height)
				colour = colour_in_block(x - left, y - top, width, height);
			else if (y >= TILE_TOP && y < TILE_TOP + 8 && along >= 0 && along < TILES * TILE && along % TILE < TILE - 4)
				colour = (unsigned)along / TILE < tiles_lit() ? LIT : UNLIT;
			line[x / 2] = colour;
		}
	}
}

/* ---- the drive ---- */

static void wait_for_drive(unsigned screen)
{
	while (DRIVE[CONTROL] & BUSY)
		draw(screen);
}

static void read_piece(unsigned address, unsigned place, unsigned bytes, unsigned screen)
{
	bytes = LINES_UP(bytes);
	do {
		forget(address, bytes);
		DRIVE[STATUS] = CLEAR_STATUS;
		DRIVE[COMMAND] = READ;
		DRIVE[OFFSET] = place >> 2;
		DRIVE[LENGTH] = bytes;
		DRIVE[ADDRESS] = address & 0x3FFFFFFF;
		DRIVE[BYTES] = bytes;
		DRIVE[CONTROL] = START_READING;
		wait_for_drive(screen);
	} while (DRIVE[STATUS] & FAILED);
	forget(address, bytes);
}

/* In pieces, so that there is something to show in between. */
static void read(unsigned address, unsigned place, unsigned bytes, unsigned screen)
{
	while (bytes) {
		unsigned piece = bytes < PIECE ? bytes : PIECE;
		read_piece(address, place, piece, screen);
		address += piece;
		place += piece;
		bytes -= piece;
		done += piece;
	}
}

__attribute__((noreturn, used)) void load(void)
{
	volatile Loader *told = (Loader *)LOADER_AT;
	unsigned program = told->next ? told->next : told->home;
	unsigned screen = told->screen;
	told->next = 0;
	done = total = from = to = 0; /* this memory was used the last time */
	wait_for_drive(screen); /* the old program may have stopped in the middle of a file */
	read((unsigned)&header, program, sizeof header, screen);
	done = 0;
	for (int i = 0; i < SECTIONS; i++)
		total += header.size[i];
	for (int i = 0; i < SECTIONS; i++)
		read(header.to[i], program + header.from[i], header.size[i], screen);
	((void (*)(void))header.entry)();
	__builtin_unreachable();
}
