#include "mixer.h"
#include <string.h>

/* ADPCM: 8 bytes hold 14 samples. The first byte chooses the coefficients and the scale, and then each sample has 4 bits. */
#define PACK 14
#define PACK_BYTES 8
#define PLAIN_PITCH 65536
#define SIDES 2

/* One channel of a sound while it is unpacked. Each sample is predicted from the two before it. */
typedef struct {
	int before[2]; /* the newest first */
	int16_t now[PACK];
} Channel;

typedef struct {
	Start sound;
	bool on;
	int at; /* the next sample to play */
	bool unpacked; /* `now` holds the samples around `at` */
	Channel channels[SIDES];
	int16_t last[SIDES], next[SIDES]; /* the two samples that a changed pitch plays between */
	uint32_t part; /* how far between them, of 65536 */
	int level[SIDES], wanted[SIDES]; /* 32768 is as loud as in the file */
} Voice;

static Voice voices[VOICES];
uint32_t mixer_cut;

static int16_t in_range(int value)
{
	return (int16_t)(value < -32768 ? -32768 : value > 32767 ? 32767 : value);
}

static void unpack(Channel *channel, const SoundChannel *from, int pack)
{
	const uint8_t *bytes = from->packed + pack * PACK_BYTES;
	int head = *bytes++, shift = (head & 15) + 11;
	const int16_t *guess = from->guesses + (head >> 4 & 7) * 2;
	int one = channel->before[0], two = channel->before[1];
	for (int i = 0; i < PACK; i++) {
		int byte = (int8_t)bytes[i / 2];
		int wrong = i & 1 ? (int8_t)((uint8_t)byte << 4) >> 4 : byte >> 4;
		int sample = in_range((wrong * (1 << shift) + 1024 + guess[0] * one + guess[1] * two) >> 11);
		two = one;
		one = sample;
		channel->now[i] = (int16_t)sample;
	}
	channel->before[0] = one;
	channel->before[1] = two;
}

/* Unpacks the next samples at the pitch of the file. Returns how many there were: fewer than `count` when the sound ends. */
static int take(Voice *voice, int16_t *const out[SIDES], int count)
{
	const Start *sound = &voice->sound;
	int taken = 0;
	while (taken < count) {
		int in_pack = voice->at % PACK;
		for (int side = 0; side < sound->channels && !voice->unpacked; side++)
			unpack(&voice->channels[side], &sound->channel[side], voice->at / PACK);

		int now = PACK - in_pack;
		if (now > count - taken)
			now = count - taken;
		if (now > sound->length - voice->at)
			now = sound->length - voice->at;
		for (int side = 0; side < sound->channels; side++)
			memcpy(out[side] + taken, voice->channels[side].now + in_pack, (size_t)now * sizeof(int16_t));
		taken += now;
		voice->at += now;
		voice->unpacked = voice->at % PACK != 0;

		if (voice->at < sound->length)
			continue;
		if (sound->loop_start < 0) {
			voice->on = false;
			break;
		}
		voice->at = sound->loop_start;
		voice->unpacked = false;
		for (int side = 0; side < sound->channels; side++)
			for (int i = 0; i < 2; i++)
				voice->channels[side].before[i] = sound->channel[side].before[i];
	}
	return taken;
}

/* Unpacks samples at a higher or lower pitch, in a straight line between two samples. Returns how many there were. */
static int take_with_pitch(Voice *voice, int16_t *const out[SIDES], int count)
{
	for (int i = 0; i < count; i++) {
		while (voice->part >= PLAIN_PITCH) {
			int16_t *const next[SIDES] = {&voice->next[0], &voice->next[1]};
			voice->part -= PLAIN_PITCH;
			voice->last[0] = voice->next[0];
			voice->last[1] = voice->next[1];
			if (!voice->on || !take(voice, next, 1)) {
				voice->on = false;
				return i;
			}
		}
		for (int side = 0; side < voice->sound.channels; side++) {
			int far = voice->next[side] - voice->last[side];
			out[side][i] = (int16_t)(voice->last[side] + ((far * (int)(voice->part >> 1)) >> 15));
		}
		voice->part += voice->sound.pitch;
	}
	return count;
}

/* The volume changes in a straight line, because a jump would click. */
static void add_side(int32_t *sum, const int16_t *samples, int taken, int count, int from, int to)
{
	int step = (int)((int64_t)(to - from) * 32768 / count);
	int level = (int)((uint32_t)from << 15);
	for (int i = 0; i < taken; i++, level += step)
		sum[i * SIDES] += samples[i] * (level >> 15) >> 15;
}

static void add_voice(Voice *voice, int32_t *sum, int count)
{
	static int16_t left[MIXER_MOST], right[MIXER_MOST];
	int16_t *const out[SIDES] = {left, right};
	bool plain = voice->sound.pitch == PLAIN_PITCH;
	int taken = plain ? take(voice, out, count) : take_with_pitch(voice, out, count);
	for (int side = 0; side < SIDES; side++) {
		int from = voice->level[side], to = voice->wanted[side];
		if (from || to)
			add_side(sum + side, out[side % voice->sound.channels], taken, count, from, to);
		voice->level[side] = to;
	}
}

void mixer_mix(int16_t *out, int count)
{
	static int32_t sum[MIXER_MOST * SIDES];
	memset(sum, 0, (size_t)count * SIDES * sizeof *sum);
	for (Voice *voice = voices; voice < voices + VOICES; voice++)
		if (voice->on)
			add_voice(voice, sum, count);
	stream_add(sum, count);
	for (int i = 0; i < count * SIDES; i++) {
		out[i] = in_range(sum[i]);
		mixer_cut += out[i] != sum[i];
	}
}

void mixer_play(const Start *start)
{
	Voice *voice = &voices[start->voice];
	memset(voice, 0, sizeof *voice);
	voice->sound = *start;
	voice->level[0] = voice->wanted[0] = start->left;
	voice->level[1] = voice->wanted[1] = start->right;
	voice->part = 2 * PLAIN_PITCH; /* takes the first two samples at once */
	voice->on = start->length > 0;
}

void mixer_volume(int voice, int left, int right)
{
	voices[voice].wanted[0] = left;
	voices[voice].wanted[1] = right;
}

void mixer_stop(int voice)
{
	voices[voice].on = false;
}

bool mixer_busy(int voice)
{
	return voices[voice].on;
}
