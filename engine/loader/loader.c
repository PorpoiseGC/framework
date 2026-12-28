/* A small program that stays in memory while others come and go. It reads a program from the disc to its place, and starts it. Nothing else runs meanwhile, so it speaks to the drive itself. */
#include "loader.h"

#define CACHE_LINE 32
#define LINES_UP(bytes) (((bytes) + CACHE_LINE - 1) & ~(CACHE_LINE - 1))
#define SECTIONS 18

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
        "	.space 8 + 64\n"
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

static void wait_for_drive(void)
{
	while (DRIVE[CONTROL] & BUSY)
		;
}

static void read(unsigned address, unsigned from, unsigned bytes)
{
	bytes = LINES_UP(bytes);
	do {
		forget(address, bytes);
		DRIVE[STATUS] = CLEAR_STATUS;
		DRIVE[COMMAND] = READ;
		DRIVE[OFFSET] = from >> 2;
		DRIVE[LENGTH] = bytes;
		DRIVE[ADDRESS] = address & 0x3FFFFFFF;
		DRIVE[BYTES] = bytes;
		DRIVE[CONTROL] = START_READING;
		wait_for_drive();
	} while (DRIVE[STATUS] & FAILED);
	forget(address, bytes);
}

__attribute__((noreturn, used)) void load(void)
{
	volatile Loader *told = (Loader *)LOADER_AT;
	unsigned program = told->next ? told->next : told->home;
	told->next = 0;
	wait_for_drive(); /* the old program may have stopped in the middle of a file */
	read((unsigned)&header, program, sizeof header);
	for (int i = 0; i < SECTIONS; i++)
		if (header.size[i])
			read(header.to[i], program + header.from[i], header.size[i]);
	((void (*)(void))header.entry)();
	__builtin_unreachable();
}
