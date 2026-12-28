/* Where the loader is in memory, and what it is told. Most homebrew keeps a loader at 0x80001800, but Dolphin puts something of its own there that closes the window, so ours is after it. */
#ifndef LOADER_H
#define LOADER_H

#define LOADER_AT 0x80001900 /* also in loader.lds */
#define LOADER_MARK "GCKIT"
#define LOADER_PATH 64
#define LOADER_LINE 1280 /* bytes in one line of the picture */
#define LOADER_LINES 576 /* the most that a TV shows */
#define LOADER_SCREEN (0x81780000 - LOADER_LINE * LOADER_LINES) /* near the end of the memory, where no program reaches. tool/samples.py checks that */

typedef struct {
	unsigned jump; /* the first instruction */
	char mark[8];
	unsigned home; /* where on the disc the program is that everything returns to */
	unsigned next; /* and the one to start now, or 0 for `home` */
	unsigned screen; /* the picture that the TV shows meanwhile, at an address without a cache */
	char last[LOADER_PATH]; /* the name of the one that was started */
} Loader;
#endif
