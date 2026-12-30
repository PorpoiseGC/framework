/* Mixes sounds into 48 kHz stereo. It uses nothing of the console, so `tool/check_mixer.py` can run it on the Mac. */
#ifndef MIXER_H
#define MIXER_H
#include <stdbool.h>
#include <stdint.h>
#include "engine.h"

#define MIXER_RATE 48000
#define MIXER_MOST 1024 /* pairs of samples in one go */

void mixer_play(const Start *start);
void mixer_volume(int voice, int left, int right);
void mixer_stop(int voice);
bool mixer_busy(int voice);
/* `count` pairs, left and right in turn. */
void mixer_mix(int16_t *out, int count);

/* How many samples were cut off because the mix was too loud. */
extern uint32_t mixer_cut;

/* The stream, in stream.c. It adds itself to the mix. */
void stream_add(int32_t *sum, int count);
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
