/* Shared by the files for sound: sound.c, chip.c, tracks.c and stream.c. */
#ifndef SOUND_H
#define SOUND_H
#include <stdbool.h>
#include <stdint.h>
#include "engine.h"
#include <errno.h>
#include <time.h>

/* A block takes 5.3 ms. Allow a quarter second for a delayed thread or another user of the chip. */
#define SOUND_TIMEOUT (&(const struct timespec){.tv_nsec = 250000000})

#define SOUND_RATE 48000 /* samples a second that the console plays */
#define SOUND_BLOCK 256 /* pairs of samples: 5.3 ms */

#define RESTART_PACKS 4 /* one decoder header per 32-byte write unit */

/* A track: tracks.c. `pushed` and `heard` count the samples of one side. */
typedef struct {
	bool open, ending, restarting;
	uint32_t place[2];
	volatile uint32_t pushed, heard;
	uint8_t headers[TRACK_PACKS / RESTART_PACKS][2];
	int16_t guesses[32]; /* a copy, because the caller may move its own */
	uint32_t gaps;
	bool is_low; /* silent until enough samples are pushed */
} Track;
extern Track tracks[TRACKS];
#define TRACK_SAMPLES (TRACK_PACKS * 14)
/* Returns whether a track must be silent, because it has too few samples left. One block uses `count` samples. */
bool track_is_low(Track *track, uint32_t count);

/* The stream, in stream.c. The processor resamples it, and the chip adds it to the mix. */
void stream_add(int32_t *sum, int count);
bool stream_is_heard(void);
void stream_open(int rate);
void stream_close(void);
int stream_free_samples(void);
void stream_push(const int16_t *samples, int count);
void stream_finish(void);
uint32_t stream_samples_played(void);
int stream_waiting(void);
void stream_pause(bool paused);
void stream_volume(int volume);
#endif
