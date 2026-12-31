/* Mixes sounds into stereo with the processor, for Dolphin's fast sound mode, which cannot run the program of chip.c. It uses nothing of the console, so `tool/check_mixer.py` can run it on the Mac. */
#ifndef MIXER_H
#define MIXER_H
#include <stdbool.h>
#include <stdint.h>
#include "engine.h"

#define MIXER_RATE 48000 /* samples a second that come out */
#define MIXER_BLOCK 256 /* pairs of samples: 5.3 ms */
#define MIXER_MOST 1024 /* pairs of samples in one go */

void mixer_play(const Start *start);
/* Goes on in the middle, at a pack. The first samples can be a little wrong. */
void mixer_play_from(const Start *start, int at);
void mixer_change(const VoiceChange *change);
void mixer_all_sounds(int volume, int low_pass);
void mixer_volume(int voice, int left, int right);
/* It fades within one block, because a cut would click. */
void mixer_stop(int voice);
void mixer_stop_place(uint32_t place);
bool mixer_busy(int voice);
/* `count` pairs, left and right in turn. */
void mixer_mix(int16_t *out, int count);

/* How many samples were cut off because the mix was too loud. */
extern uint32_t mixer_cut;
/* Turns everything down together when it gets too loud, so that nothing is cut off. */
extern bool mixer_limits;

/* The share of each new sample that a low-pass lets through, of 32767. 0 is no filter. */
int low_pass_share(int hertz);
/* The volume of the limiter, of 32767, may rise to this in `count` samples. */
int limiter_rise(int held, int count);
#define LIMIT 27000

/* The echo: two crossed delays that lose their highs. chip.c has the same. */
typedef struct {
	int back[4]; /* samples: left, right, and a second time */
	int keep, near, cross; /* the filter of each delay */
	int feed, again; /* what goes in: the sounds, and the other side */
	int wet, wet_again; /* what is heard */
} Echo;
#define ECHO_LINE 8192 /* samples, a power of two */
#define ECHO_LASTS 5 /* seconds after the last sound that echoes */
Echo make_echo(void);

/* Some bytes of sound memory. They stay there until the next call for the same side. */
const void *sound_memory_read(int side, uint32_t place, int bytes);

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

/* The stream, in stream.c. It adds itself to the mix. */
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
