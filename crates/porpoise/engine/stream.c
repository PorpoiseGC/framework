/* Samples that are made while they are heard. They wait in a ring until the mixer takes them. */
#include "mixer.h"
#include <string.h>

#define ROOM 8192 /* pairs of samples, a power of two */
#define ENOUGH 1024 /* it begins, also after it ran dry, when this many wait */

static int16_t ring[ROOM][2];
static volatile uint32_t pushed, heard; /* since the start */
static uint32_t part, pitch; /* where between two samples, and how far each step goes, of 65536 */
static int level, wanted = 32768;
static bool running, paused, ending;

void stream_open(int rate)
{
	running = paused = ending = false;
	pushed = heard = part = 0;
	pitch = (uint32_t)((uint64_t)rate * 65536 / MIXER_RATE);
	level = wanted;
}

void stream_close(void)
{
	running = false;
	pushed = heard = 0;
}

int stream_free_samples(void)
{
	return (int)(ROOM - (pushed - heard));
}

/* Pairs of samples, left and right in turn. */
void stream_push(const int16_t *samples, int count)
{
	uint32_t at = pushed % ROOM;
	uint32_t first = ROOM - at < (uint32_t)count ? ROOM - at : (uint32_t)count;
	memcpy(ring[at], samples, first * sizeof ring[0]);
	memcpy(ring[0], samples + first * 2, ((uint32_t)count - first) * sizeof ring[0]);
	pushed += (uint32_t)count;
}

/* Nothing comes after what is in the ring, so play it to the end, however little it is. */
void stream_finish(void)
{
	static const int16_t silence[2];
	if (ending)
		return;
	ending = true;
	stream_push(silence, 1); /* the last sample goes over into this one */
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
}

void stream_add(int32_t *sum, int count)
{
	if (paused || (!running && !ending && pushed - heard < ENOUGH))
		return;
	running = true;
	for (int i = 0; i < count; i++) {
		if (pushed - heard < 2) {
			running = false; /* it ran dry */
			break;
		}
		const int16_t *last = ring[heard % ROOM], *next = ring[(heard + 1) % ROOM];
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
