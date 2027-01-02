/* Shared between the engine's own files. */
#ifndef INTERNAL_H
#define INTERNAL_H
#include <gccore.h>
#include <stdio.h>
#include "engine.h"
#include "gcdev.h"

GXColor color_of(uint32_t rgba);

void gfx_start(void);
/* Sends every setting again with the next draw. Call it after other code changed the graphics chip. */
void gfx_forget(void);
void gfx_before_copy(void);
/* The filter that softens the frame on its way to the TV. */
void video_filter(bool on);
/* Draws to the whole screen again. */
void video_view(void);
/* A frame was sent to the chip, and is not on the TV yet. */
bool video_is_drawing(void);
void video_keep(void *to, u32 bytes, bool copy);
void sound_start(void);
void sound_stop(void);
/* Returns the number of the block of sound that is mixed now. */
u32 sound_block(void);
/* Stops the voices that play the samples at this address in sound memory. */
void sound_stop_place(uint32_t place);
void sound_memory_start(void);

/* The mixer on the sound chip: chip.c. */
void chip_start(void);
void chip_connect(void);
/* Mixes one block and waits until the chip has finished. In `out`, the right side of each pair is first. */
void chip_mix(s16 *out);
void chip_play(const Start *start);
void chip_change(const VoiceChange *change);
void chip_all_sounds(int volume, int low_pass);
void chip_stop(int voice);
void chip_pause(int voice, bool paused);
void chip_stop_place(uint32_t place);
bool chip_busy(int voice);
int chip_load(void);
int chip_room(void);
int chip_without_room(void);

/* The log uses the same wires as a memory card or SD card, and a line sent meanwhile is lost. So lines wait while this is not 0. */
extern volatile int cards_in_use;
void cards_init(void);
void cards_take(void);
void cards_give_back(void);
/* The disc drive has a lock of its own. A read waits for as long as the lid is open, and a memory card must work meanwhile. */
void drive_take(void);
void drive_give_back(void);
void say_waiting(void);
void fill_memory_with_junk(void);

/* A thread priority. The game's thread has 64, so it comes first. */
#define BACKGROUND_PRIORITY 40
/* Reads and writes mostly wait for a card, a disc or the network. They come before calculations, or else each short wait would cost them a whole turn, and a track would run out of music. */
#define FILE_PRIORITY 50

/* Opens a memory card. One that was just put in gets a second to answer. */
s32 card_mount(int slot, void *area, s32 *sector);

/* Work for a background thread. It returns a JOB_ value, and `data` is freed with the job. The caller passes the function, so the linker leaves out the network in a program that does not use it. */
typedef struct {
	int kind;
	char what[256];
	const u8 *input;
	u32 input_bytes;
	u8 *data;
	u32 bytes;
} Work;

typedef int Worker(Work *work);

/* Files on the disc: disc.c. Call disc_open first. It returns false when there is no disc. */
bool disc_open(void);
int disc_read(Work *work, u32 from, s32 most);
int disc_list(Work *work);
void disc_use_image(const char *path); /* of a disc image on the mounted SD card. Take the cards, not the drive, to read from it */
bool disc_is_image(void);
void find_image(void); /* files.c: calls disc_use_image if the program came from an image, also before the game reads a file */
bool read_all(u8 *data, long size, FILE *file); /* files.c */
bool is_loader_there(void); /* true when a launcher started this program */
bool has_back_buttons(void); /* true when that launcher also asked for START and Z */
void jump_to_loader(void);
/* The network sets this when it starts. A program without a network has no such code. */
extern void (*end_network)(void);

/* Set `writes` for work that must finish before the program ends. */
Job *job_start(Worker *worker, bool writes, int kind, const char *what, const void *input, u32 bytes);
bool jobs_are_writing(void);
void jobs_finish_writing(void);

void pads_start(void);
extern volatile u32 pads_seen; /* the controllers that have answered since the start, one bit for each */
/* Starts the thread that watches the Reset button. Call it from the game's thread. */
void reset_start(void);
#endif
