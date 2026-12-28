/* Where the loader is in memory, and what it is told. Most homebrew keeps a loader at 0x80001800, but Dolphin puts something of its own there that closes the window, so ours is after it. */
#ifndef LOADER_H
#define LOADER_H

#define LOADER_AT 0x80001900 /* also in loader.lds */
#define LOADER_MARK "GCKIT"
#define LOADER_PATH 64

typedef struct {
	unsigned jump; /* the first instruction */
	char mark[8];
	unsigned home; /* where on the disc the program is that everything returns to */
	unsigned next; /* and the one to start now, or 0 for `home` */
	char last[LOADER_PATH]; /* the name of the one that was started */
} Loader;
#endif
