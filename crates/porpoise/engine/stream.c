/* Samples that the game makes while they play. They wait in a ring until the next block of sound takes them. */
#include "sound.h"
#include <string.h>

#define RING_SIZE 8192 /* pairs of samples, a power of two */
#define PAIRS_TO_START 1024 /* must wait before the stream plays, also after an underrun */

static int16_t ring[RING_SIZE][2];
static volatile uint32_t pushed, heard; /* since the start */
static uint32_t part, pitch; /* the position between two samples, and the step to the next position, of 65536 */
static int level = 32768, wanted = 32768; /* the volume now, and the volume that it moves to */
static bool running, paused, ending;

void stream_open(int rate)
{
	running = paused = ending = false;
	pushed = heard = part = 0;
	pitch = (uint32_t)((uint64_t)rate * 65536 / SOUND_RATE);
	level = wanted = 32768;
}

void stream_close(void)
{
	running = false;
	pushed = heard = 0;
}

int stream_free_samples(void)
{
	return (int)(RING_SIZE - (pushed - heard));
}

/* Pairs of samples, left and right in turn. */
void stream_push(const int16_t *samples, int count)
{
	uint32_t at = pushed % RING_SIZE;
	uint32_t first = RING_SIZE - at < (uint32_t)count ? RING_SIZE - at : (uint32_t)count;
	memcpy(ring[at], samples, first * sizeof ring[0]);
	memcpy(ring[0], samples + first * 2, ((uint32_t)count - first) * sizeof ring[0]);
	pushed += (uint32_t)count;
}

/* Plays the rest of the ring to its end, also when it is shorter than PAIRS_TO_START. */
void stream_finish(void)
{
	static const int16_t silence[2];
	if (ending)
		return;
	ending = true;
	stream_push(silence, 1); /* the last sample needs one after it, to play towards */
}

uint32_t stream_samples_played(void)
{
	return heard;
}

int stream_waiting(void)
{
	return (int)(pushed - heard);
}

void stream_pause(bool now)
{
	paused = now;
}

void stream_volume(int volume)
{
	wanted = volume;
	if (!running)
		level = volume; /* nothing is heard, so it needs no soft change */
}

void stream_add(int32_t *sum, int count)
{
	if (paused || (!running && !ending && pushed - heard < PAIRS_TO_START))
		return;
	running = true;
	for (int i = 0; i < count; i++) {
		if (pushed - heard < 2) {
			running = false; /* an underrun */
			break;
		}
		const int16_t *last = ring[heard % RING_SIZE], *next = ring[(heard + 1) % RING_SIZE];
		int now = level + (wanted - level) * i / count;
		for (int side = 0; side < 2; side++) {
			int sample = last[side] + (((next[side] - last[side]) * (int)(part >> 1)) >> 15);
			sum[i * 2 + side] += sample * now >> 15;
		}
		part += pitch;
		heard += part >> 16;
		part &= 65535;
	}
	level = wanted;
}

/* Returns whether the stream has samples to add. */
bool stream_is_heard(void)
{
	return !paused && (running || ending || pushed - heard >= PAIRS_TO_START);
}
