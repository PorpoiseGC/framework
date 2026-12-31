#include "mixer.h"
#include <math.h>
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
	bool on, stopping;
	int at; /* the next sample to play */
	bool unpacked; /* `now` holds the samples around `at` */
	Channel channels[SIDES];
	int16_t last[SIDES], next[SIDES]; /* the two samples that a changed pitch plays between */
	uint32_t part; /* how far between them, of 65536 */
	int level[SIDES + 1], wanted[SIDES + 1]; /* left, right and echo. 32768 is as loud as in the file */
	int share, share_wanted; /* of the low-pass, or 0 */
	int filtered[SIDES]; /* its last results */
	int wait; /* samples until it starts */
	uint32_t step; /* how far to go for each sample that comes out, of 65536 */
} Voice;
enum { ECHO = 2 };

static Voice voices[VOICES];
static int32_t echo_line[SIDES][ECHO_LINE];
static int echo_at, echo_last[SIDES], echo_left; /* samples until the echo has died away */
static int all_level = 32768, all_wanted = 32768, all_share, all_filtered[SIDES];
static int held = 32767; /* the limiter's volume */
bool mixer_limits;
uint32_t mixer_cut;

int low_pass_share(int hertz)
{
	if (hertz <= 0 || hertz >= MIXER_RATE / 2)
		return 0;
	int share = (int)(32767.0f * (1.0f - expf(-6.2831853f * (float)hertz / MIXER_RATE)));
	return share > 0 ? share : 1;
}

int limiter_rise(int from, int count)
{
	int rise = (int)((int64_t)(32767 - from) * count * 5 / MIXER_RATE);
	return from + (rise > 0 || from == 32767 ? rise : 1);
}

/* The delays are counted at 32,000 samples a second. */
Echo make_echo(void)
{
	static const int back[4] = {2911, 3643, 1277, 1709};
	Echo echo = {.feed = 16384, .again = 26214, .wet = 13763, .wet_again = 6881};
	for (int i = 0; i < 4; i++)
		echo.back[i] = back[i] * (MIXER_RATE / 1000) / 32;
	float through = 1.0f - powf(0.58f, 32000.0f / MIXER_RATE);
	echo.near = (int)(through * 0.6f * 32768);
	echo.cross = (int)(through * 0.4f * 32768);
	echo.keep = 32768 - echo.near - echo.cross;
	return echo;
}

static int16_t in_range(int value)
{
	return (int16_t)(value < -32768 ? -32768 : value > 32767 ? 32767 : value);
}

static void unpack(Channel *channel, const Start *sound, int side, int pack)
{
	if (sound->plain) {
		memcpy(channel->now, sound_memory_read(side, sound->place[side] + (uint32_t)pack * sizeof channel->now, sizeof channel->now), sizeof channel->now);
		return;
	}
	const SoundChannel *from = &sound->channel[side];
	const uint8_t *bytes = sound->place[side] ? sound_memory_read(side, sound->place[side] + (uint32_t)pack * PACK_BYTES, PACK_BYTES) : from->packed + pack * PACK_BYTES;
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
			unpack(&voice->channels[side], sound, side, voice->at / PACK);

		int now = PACK - in_pack;
		if (now > count - taken)
			now = count - taken;
		if (now > sound->length - voice->at)
			now = sound->length - voice->at;
		Track *track = sound->track ? &tracks[sound->track - 1] : NULL;
		if (track && (uint32_t)now > track->pushed - track->heard)
			now = (int)(track->pushed - track->heard);
		if (!now) { /* the end of a track */
			voice->on = false;
			break;
		}
		for (int side = 0; side < sound->channels; side++)
			memcpy(out[side] + taken, voice->channels[side].now + in_pack, (size_t)now * sizeof(int16_t));
		taken += now;
		voice->at += now;
		if (track)
			track->heard += (uint32_t)now;
		voice->unpacked = voice->at % PACK != 0;

		if (voice->at < sound->length)
			continue;
		if (sound->loop_start < 0) {
			voice->on = false;
			break;
		}
		voice->at = sound->loop_start;
		voice->unpacked = false;
		for (int side = 0; side < sound->channels && !track; side++) /* a track goes on where it was */
			for (int i = 0; i < 2; i++)
				voice->channels[side].before[i] = sound->channel[side].before[i];
	}
	return taken;
}

/* How many samples after `at` are unpacked and can be used without a look at the end of a pack, a sound or a track. */
static int ready_samples(const Voice *voice)
{
	const Start *sound = &voice->sound;
	if (!voice->unpacked)
		return 0;
	int ready = PACK - voice->at % PACK;
	if (ready > sound->length - voice->at)
		ready = sound->length - voice->at;
	if (sound->track) {
		const Track *track = &tracks[sound->track - 1];
		uint32_t waiting = track->pushed - track->heard;
		if ((uint32_t)ready > waiting)
			ready = (int)waiting;
	}
	return ready - 1; /* `take` does the last one */
}

/* Unpacks samples at a higher or lower pitch, in a straight line between two samples. Returns how many there were.
   It runs for every sample of every voice, so it calls `take` only at the end of a pack. */
static int take_with_pitch(Voice *voice, int16_t *const out[SIDES], int count)
{
	bool is_stereo = voice->sound.channels == SIDES;
	Track *track = voice->sound.track ? &tracks[voice->sound.track - 1] : NULL;
	uint32_t part = voice->part, step = voice->step;
	int16_t *left = out[0], *right = out[1];
	int i = 0;
	while (i < count) {
		int ready = ready_samples(voice), used = 0;
		const int16_t *from = voice->channels[0].now + voice->at % PACK, *from_right = voice->channels[1].now + voice->at % PACK;
		int last = voice->last[0], next = voice->next[0], last_right = voice->last[1], next_right = voice->next[1];
		while (i < count) {
			if (part >= PLAIN_PITCH) {
				if (used >= ready)
					break;
				part -= PLAIN_PITCH;
				last = next;
				next = from[used];
				last_right = next_right;
				next_right = from_right[used++];
				continue;
			}
			int along = (int)(part >> 1);
			left[i] = (int16_t)(last + (((next - last) * along) >> 15));
			if (is_stereo)
				right[i] = (int16_t)(last_right + (((next_right - last_right) * along) >> 15));
			i++;
			part += step;
		}
		voice->at += used;
		if (track)
			track->heard += (uint32_t)used;
		voice->last[0] = (int16_t)last;
		voice->next[0] = (int16_t)next;
		voice->last[1] = (int16_t)last_right;
		voice->next[1] = (int16_t)next_right;
		if (i == count)
			break;
		int16_t *const one[SIDES] = {&voice->next[0], &voice->next[1]};
		part -= PLAIN_PITCH;
		voice->last[0] = voice->next[0];
		voice->last[1] = voice->next[1];
		if (!voice->on || !take(voice, one, 1)) {
			voice->on = false;
			break;
		}
	}
	voice->part = part;
	return i;
}

/* The volume changes in a straight line, because a jump would click. */
static void add_side(int32_t *sum, const int16_t *samples, int taken, int count, int from, int to)
{
	int step = (int)((int64_t)(to - from) * 32768 / count);
	int level = (int)((uint32_t)from << 15);
	for (int i = 0; i < taken; i++, level += step)
		sum[i * SIDES] += samples[i] * (level >> 15) >> 15;
}

static void low_pass(int16_t *samples, int count, int share, int *last)
{
	int now = *last;
	for (const int16_t *end = samples + count; samples < end; samples++) {
		now += ((*samples - now) * share + 16384) >> 15;
		*samples = (int16_t)now;
	}
	*last = now;
}

/* Moves an eighth of the way in each block, and at least by 1. No filter counts as 32767. */
static int next_share(int share, int wanted)
{
	int from = share ? share : 32767, to = wanted ? wanted : 32767;
	int by = (to - from) / 8;
	from = by ? from + by : to;
	return from == 32767 ? 0 : from;
}

static void add_voice(Voice *voice, int32_t *sum, int32_t *echo, int count)
{
	static int16_t left[MIXER_MOST], right[MIXER_MOST];
	if (voice->stopping && voice->wait) {
		voice->on = false;
		return;
	}
	if (voice->wait >= count) {
		voice->wait -= count;
		return;
	}
	voice->wait = 0;
	bool is_silent = true;
	for (int side = 0; side < SIDES; side++)
		is_silent &= !voice->level[side] && !voice->wanted[side];
	const Start *sound = &voice->sound;
	if (voice->stopping && is_silent) {
		voice->on = false;
		return;
	}
	if (sound->track && (is_silent || !track_has(&tracks[sound->track - 1], (uint32_t)((uint64_t)voice->step * (uint32_t)count >> 16) + 3)))
		return; /* it waits where it is */

	int16_t *const out[SIDES] = {left, right};
	bool plain = voice->step == PLAIN_PITCH;
	int taken = plain ? take(voice, out, count) : take_with_pitch(voice, out, count);
	if (voice->share)
		for (int side = 0; side < sound->channels; side++)
			low_pass(out[side], taken, voice->share, &voice->filtered[side]);
	voice->share = next_share(voice->share, voice->share_wanted);
	for (int side = 0; side < SIDES; side++) {
		int from = voice->level[side], to = voice->wanted[side];
		if (from || to)
			add_side(sum + side, out[side % sound->channels], taken, count, from, to);
		voice->level[side] = to;
	}
	int from = voice->level[ECHO] / sound->channels, to = voice->wanted[ECHO] / sound->channels;
	if (from || to) {
		for (int side = 0; side < sound->channels; side++)
			add_side(echo, out[side], taken, count, from, to);
		echo_left = ECHO_LASTS * MIXER_RATE;
	}
	voice->level[ECHO] = voice->wanted[ECHO];
	if (voice->stopping)
		voice->on = false;
}

static void add_echo(int32_t *sum, const int32_t *sent, int count)
{
	static Echo echo;
	if (!echo.keep)
		echo = make_echo();
	int a = echo_last[0], b = echo_last[1];
	for (int i = 0; i < count; i++) {
		int back[4];
		for (int tap = 0; tap < 4; tap++)
			back[tap] = echo_line[tap & 1][(echo_at - echo.back[tap]) & (ECHO_LINE - 1)];
		a = (int)(((int64_t)a * echo.keep + (int64_t)back[0] * echo.near + (int64_t)back[3] * echo.cross) >> 15);
		b = (int)(((int64_t)b * echo.keep + (int64_t)back[1] * echo.near + (int64_t)back[2] * echo.cross) >> 15);
		int into = (int)((int64_t)sent[i * SIDES] * echo.feed >> 15);
		echo_line[0][echo_at] = into + (int)((int64_t)b * echo.again >> 15);
		echo_line[1][echo_at] = into + (int)((int64_t)a * echo.again >> 15);
		echo_at = (echo_at + 1) & (ECHO_LINE - 1);
		sum[i * SIDES] += (int)(((int64_t)a * echo.wet + (int64_t)back[2] * echo.wet_again) >> 15);
		sum[i * SIDES + 1] += (int)(((int64_t)b * echo.wet + (int64_t)back[3] * echo.wet_again) >> 15);
	}
	echo_last[0] = a;
	echo_last[1] = b;
	echo_left -= count;
	if (echo_left <= 0) {
		memset(echo_line, 0, sizeof echo_line);
		echo_last[0] = echo_last[1] = 0;
	}
}

/* The low-pass and the volume of all sounds together. */
static void change_all(int32_t *sum, int count)
{
	if (all_share)
		for (int side = 0; side < SIDES; side++)
			for (int i = 0; i < count; i++) {
				int32_t *sample = &sum[i * SIDES + side];
				all_filtered[side] += (int)(((int64_t)(*sample - all_filtered[side]) * all_share) >> 15);
				*sample = all_filtered[side];
			}
	if (all_level != 32768 || all_wanted != 32768)
		for (int i = 0; i < count; i++) {
			int level = all_level + (all_wanted - all_level) * i / count;
			sum[i * SIDES] = (int)((int64_t)sum[i * SIDES] * level >> 15);
			sum[i * SIDES + 1] = (int)((int64_t)sum[i * SIDES + 1] * level >> 15);
		}
	all_level = all_wanted;
}

static void limit(int32_t *sum, int count)
{
	enum { QUICKLY = 64 };
	int peak = 0;
	for (int i = 0; i < count * SIDES; i++) {
		int loud = sum[i] < 0 ? -sum[i] : sum[i];
		peak = loud > peak ? loud : peak;
	}
	int to = peak > LIMIT ? (int)((int64_t)LIMIT * 32768 / peak) : 32767;
	int rise = limiter_rise(held, count), from = held;
	to = to < rise ? to : rise;
	held = to;
	if (from == 32767 && to == 32767)
		return;
	for (int i = 0; i < count; i++) {
		int level = i < QUICKLY ? from + (to - from) * i / QUICKLY : to;
		sum[i * SIDES] = (int)((int64_t)sum[i * SIDES] * level >> 15);
		sum[i * SIDES + 1] = (int)((int64_t)sum[i * SIDES + 1] * level >> 15);
	}
}

static void add_voices(bool music, int32_t *sum, int32_t *echo, int count)
{
	for (Voice *voice = voices; voice < voices + VOICES; voice++)
		if (voice->on && !voice->sound.is_music == !music)
			add_voice(voice, sum, echo, count);
}

void mixer_mix(int16_t *out, int count)
{
	static int32_t sum[MIXER_MOST * SIDES], echo[MIXER_MOST * SIDES];
	memset(sum, 0, (size_t)count * SIDES * sizeof *sum);
	memset(echo, 0, (size_t)count * SIDES * sizeof *echo);
	add_voices(false, sum, echo, count);
	if (echo_left > 0)
		add_echo(sum, echo, count);
	change_all(sum, count);
	add_voices(true, sum, echo, count);
	stream_add(sum, count);
	if (mixer_limits)
		limit(sum, count);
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
	voice->level[ECHO] = voice->wanted[ECHO] = start->echo;
	voice->share = voice->share_wanted = low_pass_share(start->low_pass);
	voice->wait = start->wait * (MIXER_RATE / 1000);
	voice->step = start->pitch;
	voice->part = 2 * PLAIN_PITCH; /* takes the first two samples at once */
	voice->on = start->length > 0;
}

void mixer_volume(int voice, int left, int right)
{
	if (voices[voice].stopping)
		return;
	voices[voice].wanted[0] = left;
	voices[voice].wanted[1] = right;
}

void mixer_play_from(const Start *start, int at)
{
	mixer_play(start);
	voices[start->voice].at = at / PACK * PACK;
}

void mixer_stop(int voice)
{
	voices[voice].stopping = true;
	memset(voices[voice].wanted, 0, sizeof voices[voice].wanted);
}

bool mixer_busy(int voice)
{
	return voices[voice].on && !voices[voice].stopping;
}

void mixer_change(const VoiceChange *change)
{
	Voice *voice = &voices[change->voice];
	if (voice->stopping)
		return;
	mixer_volume(change->voice, change->left, change->right);
	voice->wanted[ECHO] = change->echo;
	voice->step = change->pitch;
	voice->share_wanted = low_pass_share(change->low_pass);
}

void mixer_all_sounds(int volume, int low_pass)
{
	all_wanted = volume;
	all_share = low_pass_share(low_pass);
}

void mixer_stop_place(uint32_t place)
{
	for (int voice = 0; voice < VOICES; voice++)
		if (voices[voice].sound.place[0] == place || voices[voice].sound.place[1] == place)
			mixer_stop(voice);
}
