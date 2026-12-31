/* What the files for sound share: sound.c, chip.c, tracks.c and stream.c. */
#ifndef SOUND_H
#define SOUND_H
#include <stdbool.h>
#include <stdint.h>
#include "engine.h"

#define SOUND_RATE 48000 /* samples a second that come out */
#define SOUND_BLOCK 256 /* pairs of samples: 5.3 ms */

/* What waits in a track, in samples of one side: tracks.c. */
typedef struct {
	bool open, ending;
	uint32_t place[2];
	volatile uint32_t pushed, heard;
	uint8_t first[2]; /* the first byte of each ring */
	int16_t guesses[32]; /* a copy, because the caller may move its own */
	uint32_t gaps;
} Track;
extern Track tracks[TRACKS];
#define TRACK_SAMPLES (TRACK_PACKS * 14)
/* Whether a track has `count` samples more, or is at its last ones. Counts a gap if not. */
bool track_has(Track *track, uint32_t count);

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
