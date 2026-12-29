/* Shared between the engine's own files. */
#ifndef INTERNAL_H
#define INTERNAL_H
#include <gccore.h>
#include "engine.h"
#include "gcdev.h"

GXColor colour_of(uint32_t rgba);

void gfx_start(void);
/* Sends every setting again, for example after somebody else drew. */
void gfx_forget(void);
void gfx_before_copy(void);
/* What softens the picture on its way to the TV. */
void video_filter(bool on);
void video_keep(void *to, u32 bytes, bool copy);
void sound_start(void);
void sound_stop(void);

/* Threads that talk to a card. The log goes over the same wires and is lost meanwhile, so its lines wait. */
extern volatile int cards_in_use;
void cards_init(void);
void cards_take(void);
void cards_give_back(void);
/* The same for the disc drive. It has wires of its own, and may wait for a lid that nobody closes, so no card should wait with it. */
void drive_take(void);
void drive_give_back(void);
void say_waiting(void);
void fill_memory_with_junk(void);

/* Below the game's own 64, so drawing goes first. */
#define BESIDE_THE_GAME 40

/* Finds the card, also one that was just put in, and opens it. */
s32 card_mount(int slot, void *area, s32 *sector);

/* Work for a thread of its own. It gives a JOB_ answer, and data that are freed with the job. The caller names the function, so a program that never uses the network does not carry it. */
typedef struct {
	int kind;
	char what[256];
	const u8 *input;
	u32 input_bytes;
	u8 *data;
	u32 bytes;
} Work;

typedef int Worker(Work *work);

/* Files on the disc: disc.c. The first one says whether there is a disc, and must come before the others. */
bool disc_open(void);
int disc_read(Work *work, u32 from, s32 most);
int disc_list(Work *work);
bool is_loader_there(void); /* so a launcher started this program */
void jump_to_loader(void);
extern void (*end_network)(
    void); /* set by the network when it starts, so that a program without one does not carry it */

/* Work that writes must finish before the program ends. */
Job *job_start(Worker *worker, bool writes, int kind, const char *what, const void *input, u32 bytes);
void jobs_finish_writing(void);

/* Listens to the controllers and to the Reset button. */
void pads_start(void);
#endif
