/* Where the loader is in memory, and what it is told. Most homebrew uses 0x80001800 for a loader. Dolphin has code of its own there that closes the window, so this one starts at 0x80001900. */
#ifndef LOADER_H
#define LOADER_H

#define LOADER_AT 0x80001900 /* also in loader.lds */
#define LOADER_MARK "PORPS"
#define LOADER_PATH 64
#define LOADER_LINE 1280 /* bytes in one line of the screen */
#define LOADER_LINES 576 /* the most that a TV shows */
/* Near the end of the memory, above every program. tool/samples.py checks that. */
#define LOADER_SCREEN (0x81780000 - LOADER_LINE * LOADER_LINES)

typedef struct {
	unsigned jump; /* the first instruction */
	char mark[8];
	unsigned home; /* offset on the disc of the program that others return to */
	unsigned next; /* offset of the program to start now, or 0 for `home` */
	unsigned screen; /* the frame that the TV shows meanwhile, at an uncached address */
	char last[LOADER_PATH]; /* path of the program that was started */
	unsigned back_buttons; /* 1 when holding START and Z ends the program that was started */
} Loader;
#endif
