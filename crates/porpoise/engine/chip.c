/* The mixer on the sound chip (DSP). The program is chip/mixer.dsp.s, and this file tells it what to mix. The samples are in sound memory, so mixing takes no time from the processor or from main memory. */
#include "chip_program.h"
#include "internal.h"
#include "sound.h"
#include <math.h>
#include <ogc/lwp_watchdog.h>
#include <string.h>
#include <unistd.h>

#define PACK 14
#define MOST (VOICES * 2) /* channels in one block. A stereo sound needs two */
#define COPIES 256 /* sounds from the game's files that were copied to sound memory */
#define TRIES 20 /* blocks, about 0.1 seconds, until a sound without room in sound memory is given up */
#define TRIES_FOR_ONE 5 /* blocks until the room of a dropped copy is free */
#define FULL 32767
#define BLOCK_TICKS (TB_TIMER_CLOCK * SOUND_BLOCK / (SOUND_RATE / 1000))
#define QUARTER 14 /* The chip mixes at a quarter of the volume, so that loud sums do not overflow. 32768 << 14 is a quarter of 1 << 31 */
#define LIMIT 27000 /* the highest sample that the limiter lets through */
#define ECHO_LINE 8192 /* samples, a power of two */
#define ECHO_LASTS 5 /* seconds after the last sound that echoes */
/* Steps of the chip's program in the time of one block: how many there are, how many Porpoise uses, and how many it needs even without voices. */
#define STEPS 432000
#define STEPS_TO_USE (STEPS * 85 / 100)
#define STEPS_AT_LEAST 11000
#define STEPS_ECHO 8000
#define STEPS_IN_A_TICK 2
#define PACE 1024 /* a chip that takes one cycle for each step */
enum { FORMAT_PACKED = 0, FORMAT_PLAIN = 10, ONCE = 0, AGAIN = 1, RING = 2, ECHO = 2 };

typedef struct {
	s32 volume, change; /* change for each sample */
} __attribute__((packed)) Slide;

/* What the chip's program reads for each channel. The layout matches the V_ names in chip/mixer.dsp.s. The chip changes the first 64 bytes. */
typedef struct {
	u16 repeats, ended;
	u32 start, end, now;
	u16 format, gain, pack;
	s16 yn1, yn2;
	u16 loop_pack;
	s16 loop_yn1, loop_yn2;
	u16 part;
	u32 step;
	s16 before, sample;
	u16 low_pass;
	s16 filtered;
	u16 fresh;
	u16 finished, none[7];
	Slide volumes[3];
	s16 guesses[16];
	u16 none_either[4];
} __attribute__((packed, aligned(4))) Record;
_Static_assert(sizeof(Record) == 128 && offsetof(Record, finished) == 48 && offsetof(Record, volumes) == 64, "as in mixer.dsp.s");

/* What the chip's program reads once for each block. The layout matches the H_ names in chip/mixer.dsp.s. The chip changes the first 64 bytes. */
typedef struct {
	u32 out, voices;
	u16 sounds, music;
	s16 echo_last[2], filtered[2];
	u16 needed, held, rise, limit, low_pass, has_echo;
	Slide volume;
	u32 own;
	u16 finished, none[9];
	struct {
		u32 from;
		u16 skip;
	} __attribute__((packed)) taps[4];
	u32 lines[2];
	u16 mirror;
	u32 mirrors[2];
	u16 keep, near, cross, feed, again, wet, wet_again;
	u32 waiting;
	u16 none_either[2];
} __attribute__((packed, aligned(32))) Head;
_Static_assert(sizeof(Head) == 128 && offsetof(Head, finished) == 44 && offsetof(Head, taps) == 64, "as in mixer.dsp.s");

typedef struct {
	const uint8_t *packed;
	uint32_t place, bytes;
	volatile bool ready;
	u32 used; /* the number of the block in which it was last needed */
	ARQRequest request;
} Copy;

typedef struct {
	Start sound;
	bool on, stopping, paused, is_placed; /* is_placed: its samples have a place in sound memory */
	int tries; /* blocks in which there was no room */
	int cost;
	int level[3], wanted[3];
	int share, share_wanted;
	int wait; /* blocks */
	Copy *copies[2]; /* the samples that must be in sound memory before the sound starts */
	Record channels[2];
	Record *sent[2]; /* the entries of the two channels in `list`, or 0 */
} Slot;

/* The echo: two delay lines that feed each other through a low-pass. */
typedef struct {
	int back[4]; /* the delays in samples: left and right, then a shorter one for left and right */
	int keep, near, cross; /* the low-pass: the shares of the last result, of the same side and of the other side */
	int feed, again; /* the shares that go into a delay line: from the sounds, and from the other line */
	int wet, wet_again; /* the volumes of the long and the short delay in the result */
} Echo;

static Slot slots[VOICES];
static Copy copies[COPIES];
static Head head;
static Record list[MOST] ATTRIBUTE_ALIGN(32);
static s16 lines[2][ECHO_LINE + SOUND_BLOCK] ATTRIBUTE_ALIGN(32);
static s16 own[SOUND_BLOCK * 2] ATTRIBUTE_ALIGN(32); /* the samples of the stream, which the processor calculates */
static s16 waiting[SOUND_BLOCK * 2] ATTRIBUTE_ALIGN(32); /* a mixed block that the limiter has not finished */
static dsptask_t task;
static sem_t done;
static Echo echo;
static int echo_at, echo_left;
static int all_level = 32768, all_wanted = 32768;
static int all_share, all_share_wanted; /* the low-pass of all sounds */
static volatile int without_room; /* sounds that did not play */
static volatile u64 sent_at, done_at;
static u32 longest;
static int steps; /* the steps that the voices of this block need */
static int pace = PACE; /* the measured time of a step, where PACE is one cycle */

/* Returns the coefficient of a low-pass, up to 32767. 0 turns the filter off. */
static int low_pass_share(int hertz)
{
	if (hertz <= 0 || hertz >= SOUND_RATE / 2)
		return 0;
	int share = (int)(32767.0f * (1.0f - expf(-6.2831853f * (float)hertz / SOUND_RATE)));
	return share > 0 ? share : 1;
}

/* Returns the highest volume that the limiter may reach after `count` samples. 32767 is full volume. */
static int limiter_rise(int from, int count)
{
	int rise = (int)((int64_t)(32767 - from) * count * 5 / SOUND_RATE);
	return from + (rise > 0 || from == 32767 ? rise : 1);
}

/* The lengths of the delay lines are for 32,000 samples a second. */
static Echo make_echo(void)
{
	static const int back[4] = {2911, 3643, 1277, 1709};
	Echo echo = {.feed = 16384, .again = 26214, .wet = 13763, .wet_again = 6881};
	for (int i = 0; i < 4; i++)
		echo.back[i] = back[i] * (SOUND_RATE / 1000) / 32;
	float through = 1.0f - powf(0.58f, 32000.0f / SOUND_RATE);
	echo.near = (int)(through * 0.6f * 32768);
	echo.cross = (int)(through * 0.4f * 32768);
	echo.keep = 32768 - echo.near - echo.cross;
	return echo;
}

/* ---- positions in sound memory. The chip counts packed samples in half bytes, and the first byte of each pack holds settings and no samples ---- */

static u32 place_of(const Start *sound, int side, int sample)
{
	if (sound->plain)
		return sound->place[side] / 2 + (u32)sample;
	return sound->place[side] * 2 + (u32)(sample / PACK * 16 + 2 + sample % PACK);
}

static int sample_at(const Start *sound, int side, u32 place)
{
	if (sound->plain)
		return (int)(place - sound->place[side] / 2);
	int in_ring = (int)(place - sound->place[side] * 2);
	return in_ring / 16 * PACK + in_ring % 16 - 2;
}

/* ---- copies of the game's sounds, which are in main memory, to sound memory ---- */

static void copy_is_done(ARQRequest *request)
{
	((Copy *)((char *)request - offsetof(Copy, request)))->ready = true;
}

static bool is_in_use(const Copy *copy)
{
	for (const Slot *slot = slots; slot < slots + VOICES; slot++)
		if (slot->on && (slot->copies[0] == copy || slot->copies[1] == copy))
			return true;
	return !copy->ready;
}

static u32 bytes_of(int samples)
{
	return ((u32)(samples + PACK - 1) / PACK * 8 + 31) & ~31u;
}

/* Drops the copies that were not needed for the longest time, until they had `bytes` together. */
static void drop_copies(u32 bytes)
{
	for (u32 dropped = 0; dropped < bytes;) {
		Copy *oldest = NULL;
		for (Copy *copy = copies; copy < copies + COPIES; copy++)
			if (copy->packed && !is_in_use(copy) && (!oldest || (s32)(copy->used - oldest->used) < 0))
				oldest = copy;
		if (!oldest)
			return;
		dropped += oldest->bytes;
		oldest->packed = NULL;
		eng_sound_memory_give(oldest->place);
	}
}

/* Returns the copy of a packed sound in sound memory. If there is none, starts to make it. Returns NULL if there is no room yet. With `may_drop`, it makes room, which is free a few blocks later. */
static Copy *copy_of(const uint8_t *packed, int samples, bool may_drop)
{
	u32 bytes = bytes_of(samples);
	Copy *copy = NULL;
	for (Copy *one = copies; one < copies + COPIES; one++) {
		if (one->packed == packed) {
			one->used = sound_block();
			return one;
		}
		if (!one->packed && !copy)
			copy = one;
	}
	if (copy)
		copy->place = eng_sound_memory_take(bytes);
	if (!copy || !copy->place) {
		if (may_drop)
			drop_copies(bytes);
		return NULL;
	}
	copy->packed = packed;
	copy->bytes = bytes;
	copy->used = sound_block();
	copy->ready = false;
	DCStoreRange((void *)packed, bytes);
	ARQ_PostRequestAsync(&copy->request, 0, ARQ_MRAMTOARAM, ARQ_PRIO_LO, copy->place, MEM_VIRTUAL_TO_PHYSICAL(packed), bytes, copy_is_done);
	return copy;
}

/* ---- called by sound.c ---- */

static void set_up_channel(Slot *slot, int side)
{
	const Start *sound = &slot->sound;
	const SoundChannel *from = &sound->channel[side];
	int loop = sound->loop_start > 0 ? sound->loop_start : 0;
	Record *channel = &slot->channels[side];
	/* The chip takes a step before each sample. Its first step must end at the first sample of the sound, with the first two samples read. */
	u32 step = sound->pitch;
	u16 part = (u16)-step;
	u32 read = (part + (u64)step) >> 16;
	*channel = (Record){
	    .repeats = sound->track ? RING : sound->loop_start < 0 ? ONCE : AGAIN,
	    .start = place_of(sound, side, loop), .end = place_of(sound, side, sound->length - 1), .now = place_of(sound, side, 0),
	    .format = sound->plain ? FORMAT_PLAIN : FORMAT_PACKED, .gain = sound->plain ? 2048 : 0,
	    .step = step, .part = part, .fresh = (u16)(read < 2 ? 2 - read : 0),
	};
	if (sound->plain)
		return;
	memcpy(channel->guesses, from->guesses, sizeof channel->guesses);
	if (sound->track)
		return; /* tracks.c sets the first bytes when it gets the music */
	channel->pack = from->packed[0];
	channel->loop_pack = from->packed[loop / PACK * 8];
	channel->loop_yn1 = from->before[0];
	channel->loop_yn2 = from->before[1];
}

/* Finds or makes a place in sound memory for the samples of a slot. If there is no room, `send_slot` tries again in the next block. */
static void place_sound(Slot *slot)
{
	Start *sound = &slot->sound;
	for (int side = 0; side < sound->channels; side++) {
		if (sound->place[side])
			continue;
		Copy *copy = copy_of(sound->channel[side].packed, sound->length, slot->tries % TRIES_FOR_ONE == 0);
		if (!copy) {
			if (++slot->tries > TRIES) {
				slot->on = false;
				without_room++;
			}
			return;
		}
		slot->copies[side] = copy;
		sound->place[side] = copy->place;
	}
	for (int side = 0; side < sound->channels; side++)
		set_up_channel(slot, side);
	slot->is_placed = true;
}

int chip_without_room(void)
{
	return without_room;
}

void chip_play(const Start *start)
{
	Slot *slot = &slots[start->voice];
	memset(slot, 0, sizeof *slot);
	slot->sound = *start;
	if (start->length <= 0)
		return;
	slot->wanted[0] = start->left;
	slot->wanted[1] = start->right;
	slot->wanted[ECHO] = start->echo;
	slot->cost = start->cost;
	slot->paused = start->is_paused;
	if (!slot->paused)
		memcpy(slot->level, slot->wanted, sizeof slot->level);
	slot->share = slot->share_wanted = low_pass_share(start->low_pass);
	slot->wait = start->wait * (SOUND_RATE / 1000) / SOUND_BLOCK;
	slot->on = true;
	place_sound(slot);
}

void chip_change(const VoiceChange *change)
{
	Slot *slot = &slots[change->voice];
	if (slot->stopping)
		return;
	slot->wanted[0] = change->left;
	slot->wanted[1] = change->right;
	slot->cost = change->cost;
	slot->wanted[ECHO] = change->echo;
	slot->sound.pitch = slot->channels[0].step = slot->channels[1].step = change->pitch;
	slot->share_wanted = low_pass_share(change->low_pass);
}

void chip_all_sounds(int volume, int low_pass)
{
	all_wanted = volume;
	all_share_wanted = low_pass_share(low_pass);
}

/* Fades a voice out within one block and then stops it. Without the fade, the player would hear a click. */
void chip_stop(int voice)
{
	Slot *slot = &slots[voice];
	u32 level = IRQ_Disable();
	slot->stopping = true;
	memset(slot->wanted, 0, sizeof slot->wanted);
	IRQ_Restore(level);
}

void chip_pause(int voice, bool paused)
{
	slots[voice].paused = paused;
}

void chip_stop_place(uint32_t place)
{
	for (int voice = 0; voice < VOICES; voice++)
		if (slots[voice].on && (slots[voice].sound.place[0] == place || slots[voice].sound.place[1] == place))
			chip_stop(voice);
}

bool chip_busy(int voice)
{
	return slots[voice].on && !slots[voice].stopping;
}

/* ---- mixing one block ---- */

static int next_share(int share, int wanted)
{
	int from = share ? share : FULL, to = wanted ? wanted : FULL;
	int by = (to - from) / 8;
	from = by ? from + by : to;
	return from == FULL ? 0 : from;
}

static bool is_silent(const Slot *slot, const int goal[3])
{
	for (int i = 0; i < 3; i++)
		if (slot->level[i] || goal[i])
			return false;
	return true;
}

/* Moves the position of a silent sound that repeats, so that the chip does not have to read it. */
static void skip_block(Slot *slot)
{
	Record *channel = slot->channels;
	u64 far = channel->part + (u64)channel->step * SOUND_BLOCK;
	u32 length = channel->end + 1 - channel->start;
	channel->part = (u16)far;
	channel->now = channel->start + (channel->now - channel->start + (u32)(far >> 16)) % length;
	slot->share = slot->share_wanted;
}

/* Returns the most samples that one block can read from a sound. */
static u32 samples_for(const Record *channel)
{
	return (u32)((channel->part + (u64)channel->step * SOUND_BLOCK) >> 16) + channel->fresh + 1;
}

/* Returns whether a track has samples left to play. */
static bool prepare_track(Slot *slot)
{
	Track *track = &tracks[slot->sound.track - 1];
	Record *channel = slot->channels;
	u32 most = samples_for(channel);
	u32 left = track->pushed - track->heard;
	int at = sample_at(&slot->sound, 0, channel->now);
	bool is_last = left < most && at + (int)left <= TRACK_SAMPLES;
	for (int side = 0; side < 2; side++) {
		if (track->heard == 0 || track->restarting)
			slot->channels[side].pack = track->headers[at / (PACK * RESTART_PACKS)][side];
		slot->channels[side].loop_pack = track->headers[0][side];
		if (is_last && left) {
			slot->channels[side].repeats = ONCE;
			slot->channels[side].end = place_of(&slot->sound, side, at + (int)left - 1);
		}
	}
	track->restarting = false;
	if (!left)
		slot->on = false;
	return left > 0;
}

static void send_slot(Slot *slot, int *count)
{
	slot->sent[0] = slot->sent[1] = NULL;
	int channels = slot->sound.channels;
	if (!slot->is_placed) {
		if (slot->stopping)
			slot->on = false;
		else
			place_sound(slot);
		return;
	}
	for (int side = 0; side < channels; side++)
		if (slot->copies[side] && !slot->copies[side]->ready)
			return;
	static const int silence[3];
	Track *track = slot->sound.track ? &tracks[slot->sound.track - 1] : NULL;
	bool is_low = track && track_is_low(track, samples_for(slot->channels));
	const int *goal = slot->paused || is_low ? silence : slot->wanted;
	bool is_quiet = is_silent(slot, goal);
	if (slot->stopping && (is_quiet || slot->wait > 0)) {
		slot->on = false;
		return;
	}
	if (slot->paused && is_quiet)
		return;
	if (slot->wait > 0) {
		slot->wait -= !slot->paused;
		return;
	}
	if (track) {
		if (is_low && is_quiet && track->heard && !is_silent(slot, slot->wanted))
			track->gaps++;
		if (is_quiet || !prepare_track(slot))
			return;
	} else if (is_quiet && slot->sound.plain && slot->channels[0].repeats && channels == 1) {
		skip_block(slot);
		return;
	}
	for (int side = 0; side < channels; side++) {
		Record *channel = &list[(*count)++];
		*channel = slot->channels[side];
		channel->finished = 0;
		channel->low_pass = (u16)slot->share;
		for (int to = 0; to < 3; to++) {
			bool is_heard = channels == 1 || to == side || to == ECHO;
			int from = slot->level[to], change = goal[to] - from;
			if (to == ECHO && channels == 2)
				from /= 2, change /= 2;
			channel->volumes[to] = is_heard ? (Slide){from << QUARTER, change * ((1 << QUARTER) / SOUND_BLOCK)} : (Slide){0};
		}
		slot->sent[side] = channel;
	}
	if (slot->level[ECHO] || goal[ECHO])
		echo_left = ECHO_LASTS * SOUND_RATE;
	memcpy(slot->level, goal, sizeof slot->level);
	steps += slot->cost;
	slot->share = next_share(slot->share, slot->share_wanted);
}

static int send_slots(bool music, int *count)
{
	int before = *count;
	for (Slot *slot = slots; slot < slots + VOICES; slot++)
		if (slot->on && !slot->sound.is_music == !music)
			send_slot(slot, count);
	return *count - before;
}

/* Reads back the values that the chip changed. If a slot got a new sound during the block, its `sent` is 0. */
static void take_back(void)
{
	for (Slot *slot = slots; slot < slots + VOICES; slot++) {
		if (!slot->on || !slot->sent[0])
			continue;
		if (slot->sound.track) {
			int now = sample_at(&slot->sound, 0, slot->sent[0]->now), before = sample_at(&slot->sound, 0, slot->channels[0].now);
			if (!slot->sent[0]->ended)
				tracks[slot->sound.track - 1].heard += (u32)((now - before + TRACK_SAMPLES) % TRACK_SAMPLES);
		}
		for (int side = 0; side < slot->sound.channels; side++) {
			u32 step = slot->channels[side].step;
			memcpy(&slot->channels[side], slot->sent[side], offsetof(Record, volumes));
			slot->channels[side].step = step;
		}
		if (slot->channels[0].ended)
			slot->on = false;
	}
}

static void prepare_echo(void)
{
	head.has_echo = echo_left > 0;
	if (!head.has_echo)
		return;
	for (int tap = 0; tap < 4; tap++) {
		int from = (echo_at - echo.back[tap]) & (ECHO_LINE - 1);
		head.taps[tap].from = MEM_VIRTUAL_TO_PHYSICAL(&lines[tap & 1][from & ~15]);
		head.taps[tap].skip = from & 15;
	}
	for (int side = 0; side < 2; side++) {
		head.lines[side] = MEM_VIRTUAL_TO_PHYSICAL(&lines[side][echo_at]);
		head.mirrors[side] = MEM_VIRTUAL_TO_PHYSICAL(&lines[side][ECHO_LINE]);
	}
	head.mirror = echo_at == 0;
	echo_at = (echo_at + SOUND_BLOCK) & (ECHO_LINE - 1);
	echo_left -= SOUND_BLOCK;
	if (echo_left <= 0) {
		memset(lines, 0, sizeof lines);
		DCFlushRange(lines, sizeof lines);
		memset(head.echo_last, 0, sizeof head.echo_last);
	}
}

static void prepare_stream(void)
{
	static s32 sum[SOUND_BLOCK * 2];
	head.own = 0;
	if (!stream_is_heard())
		return;
	memset(sum, 0, sizeof sum);
	stream_add(sum, SOUND_BLOCK);
	for (int i = 0; i < SOUND_BLOCK * 2; i++)
		own[i] = (s16)(sum[i] < -32768 ? -32768 : sum[i] > 32767 ? 32767 : sum[i]);
	DCFlushRange(own, sizeof own);
	head.own = MEM_VIRTUAL_TO_PHYSICAL(own);
}

/* The chip normally takes a word immediately. Sleep between checks if it stops reading, then let the reply timeout check who owns the chip. */
static bool send(u32 mail)
{
	DSP_SendMailTo(mail);
	for (int spins = 0; DSP_CheckMailTo(); spins++) {
		if (spins < 32)
			continue;
		if (gettime() - sent_at >= TB_TIMER_CLOCK * 250u)
			return false;
		usleep(1000);
	}
	return true;
}

/* Updates `pace` slowly, because a block also takes longer when another program used the chip. */
static void learn_pace(u32 ticks)
{
	int expected = steps + STEPS_AT_LEAST + (head.has_echo ? STEPS_ECHO : 0);
	if (expected < STEPS / 8)
		return; /* the block is too short to measure */
	int now = (int)((u64)ticks * STEPS_IN_A_TICK * PACE / (u32)expected);
	now = now > PACE * 4 ? PACE * 4 : now;
	pace += (now - pace) / 32;
}

int chip_room(void)
{
	return STEPS_TO_USE / 16 * PACE / pace * 16 - STEPS_AT_LEAST - STEPS_ECHO;
}

static volatile int unfinished_voice = -1;

int eng_sound_unfinished_voice(void)
{
	return unfinished_voice;
}

/* Both sides need a fresh decoder and the same position. Skip the interrupted block up to the next saved header, without consuming samples that have not arrived. */
static void skip_music(Slot *slot)
{
	Track *track = &tracks[slot->sound.track - 1];
	u32 group = PACK * RESTART_PACKS;
	u32 left = track->pushed - track->heard;
	u32 skip = samples_for(slot->channels);
	skip += (group - (track->heard + skip) % group) % group;
	track->heard += skip < left ? skip : left;
	track->gaps++;
	track->restarting = true;
	if (skip >= left && track->ending) {
		slot->on = false;
		return;
	}
	slot->sound.pitch = slot->channels[0].step;
	for (int side = 0; side < 2; side++) {
		set_up_channel(slot, side);
		u32 at = track->heard % TRACK_SAMPLES;
		slot->channels[side].now = place_of(&slot->sound, side, (int)at);
	}
}

/* The chip returns each channel in order. A new sound can have replaced the old one while the mixer waited. Only change a slot that still points at the first missing record. */
static void skip_unfinished(int count)
{
	unfinished_voice = -1;
	int first = 0;
	while (first < count && list[first].finished)
		first++;
	if (first == count)
		return;
	for (int voice = 0; voice < VOICES; voice++) {
		Slot *slot = &slots[voice];
		if (!slot->on || (slot->sent[0] != &list[first] && slot->sent[1] != &list[first]))
			continue;
		unfinished_voice = voice;
		if (slot->sound.track && !slot->stopping) {
			skip_music(slot);
			return;
		}
		if (slot->sound.loop_start < 0 || slot->stopping) {
			slot->on = false;
			return;
		}
		/* Start both sides together with the original decoder history and the current pitch. */
		slot->sound.pitch = slot->channels[0].step;
		for (int side = 0; side < slot->sound.channels; side++)
			set_up_channel(slot, side);
		return;
	}
}

static volatile u32 recovered_replies, reloads, unfinished;

u32 eng_sound_reloads(void)
{
	return reloads;
}

u32 eng_sound_unfinished(void)
{
	return unfinished;
}

u32 eng_sound_replies(void)
{
	return recovered_replies;
}

/* Resetting the chip can turn off the sound output. Keep its current block so the output callback can ask for the next one. */
static void reset_mixer(void)
{
	bool playing = AUDIO_GetDMAEnableFlag();
	u32 address = AUDIO_GetDMAStartAddr(), bytes = AUDIO_GetDMALength();
	DSP_Reset();
	DSP_Init();
	if (playing && !AUDIO_GetDMAEnableFlag()) {
		AUDIO_InitDMA(address, bytes);
		AUDIO_StartDMA();
	}
}

/* libogc2 waits for boot mail inside DSP_AddTask. Do this on the mixer thread below game priority so even a chip that never boots leaves the game responsive. */
static void load_mixer(void)
{
	lwp_t mixer = LWP_GetSelf();
	u32 priority = (u32)LWP_GetThreadPriority(mixer);
	LWP_SetThreadPriority(mixer, LWP_PRIO_NORMAL - 1);
	DSP_AddTask(&task);
	LWP_SetThreadPriority(mixer, priority);
}

/* Only the normal handler may read the mailbox and answer the chip. Give a new interrupt time to arrive before asking the handler to take an unread reply. */
static bool wait_for_reply(bool starting, bool blocked)
{
	bool waiting = false, silent = false, reloaded = false;
	while (LWP_SemTimedWait(done, SOUND_TIMEOUT) == ETIMEDOUT) {
		u32 level = IRQ_Disable();
		__UnmaskIrq(IM_DSP_DSP);
		if (LWP_SemTryWait(done) == 0) {
			IRQ_Restore(level);
			break;
		}
		irq_handler_t handler = IRQ_GetHandler(IRQ_DSP_DSP);
		const volatile u16 *control = (const volatile u16 *)0xCC00500A;
		const u16 interrupt = 0x0080;
		bool unread = DSP_CheckMailTo();
		bool clear = !(*control & interrupt);
		bool reply = DSP_CheckMailFrom();
		/* After a handover the mixer stays yielded until the handler reads the resume message. */
		bool running = task.state == DSPTASK_RUN || (starting && task.state == DSPTASK_INIT);
		bool ready = clear && !unread && reply && (running || task.state == DSPTASK_YIELD);
		/* The task list belongs to all users of the chip. Reload only a lone mixer after two timeouts. An unread word is ours only if our send timed out. */
		bool stalled = clear && !reply && (!unread || blocked) && running && !task.prev && !task.next && !DSP_GetDMAStatus();
		if (waiting && ready && handler) {
			handler(IRQ_DSP_DSP, NULL);
			if (!starting)
				recovered_replies++;
			ready = false;
		} else if (silent && stalled) {
			reset_mixer();
			IRQ_Restore(level);
			load_mixer();
			starting = reloaded = true;
			blocked = silent = waiting = false;
			continue;
		}
		silent = stalled;
		waiting = ready;
		IRQ_Restore(level);
	}
	return !reloaded;
}

void chip_mix(s16 *out)
{
	int count = 0;
	steps = 0;
	u32 level = IRQ_Disable();
	head.sounds = (u16)send_slots(false, &count);
	head.music = (u16)send_slots(true, &count);
	head.volume = (Slide){all_level == 32768 ? 0x7FFFFFFF : all_level << 16, (all_wanted - all_level) * (65536 / SOUND_BLOCK)};
	if (all_wanted == 32768 && all_level != 32768)
		head.volume.change -= 1; /* the volume must stay below 1 << 31 */
	all_level = all_wanted;
	head.low_pass = (u16)all_share;
	all_share = next_share(all_share, all_share_wanted);
	IRQ_Restore(level);
	prepare_echo();
	prepare_stream();
	head.out = MEM_VIRTUAL_TO_PHYSICAL(out);
	head.finished = 0;
	head.voices = MEM_VIRTUAL_TO_PHYSICAL(list);
	head.rise = (u16)limiter_rise(head.held, SOUND_BLOCK);
	DCFlushRange(list, (u32)count * sizeof list[0]);
	DCFlushRange(&head, sizeof head);
	DCInvalidateRange(out, SOUND_BLOCK * 4);

	sent_at = gettime();
	bool sent = send(0xFACE0001) && send(MEM_VIRTUAL_TO_PHYSICAL(&head));
	if (!wait_for_reply(false, !sent)) {
		/* The chip may have written only part of the block. Keep the old voice positions. */
		DCInvalidateRange(&head, sizeof head);
		DCInvalidateRange(list, (u32)count * sizeof list[0]);
		level = IRQ_Disable();
		skip_unfinished(sent ? count : 0);
		if (!head.finished)
			unfinished++;
		reloads++;
		recovered_replies++;
		IRQ_Restore(level);
		/* A block held by the limiter before the stall would otherwise play after the silence. */
		memset(waiting, 0, sizeof waiting);
		DCFlushRange(waiting, sizeof waiting);
		memset(out, 0, SOUND_BLOCK * 4);
		DCFlushRange(out, SOUND_BLOCK * 4);
		return;
	}

	u32 took = (u32)(done_at - sent_at);
	longest = took > longest ? took : longest;
	learn_pace(took);
	DCInvalidateRange(&head, sizeof head);
	DCInvalidateRange(list, (u32)count * sizeof list[0]);
	level = IRQ_Disable();
	take_back();
	IRQ_Restore(level);
}

int chip_load(void)
{
	u32 level = IRQ_Disable();
	u32 most = longest;
	longest = 0;
	IRQ_Restore(level);
	return (int)((u64)most * 1000 / BLOCK_TICKS);
}

/* ---- the start ---- */

static void is_done(dsptask_t *unused)
{
	(void)unused;
	done_at = gettime();
	LWP_SemPost(done);
}

void chip_start(void)
{
	static u16 data[32] ATTRIBUTE_ALIGN(32);
	DSP_Init();
	echo = make_echo();
	head = (Head){.needed = FULL, .held = FULL, .waiting = MEM_VIRTUAL_TO_PHYSICAL(waiting), .limit = LIMIT / 4, .keep = (u16)echo.keep, .near = (u16)echo.near, .cross = (u16)echo.cross,
	    .feed = (u16)echo.feed, .again = (u16)echo.again, .wet = (u16)echo.wet, .wet_again = (u16)echo.wet_again};
	DCFlushRange(chip_program, sizeof chip_program);
	DCFlushRange(data, sizeof data);
	DCFlushRange(lines, sizeof lines);
	DCFlushRange(waiting, sizeof waiting);
	LWP_SemInit(&done, 0, 1);
	task = (dsptask_t){
	    .prio = 255, .iram_maddr = (void *)MEM_VIRTUAL_TO_PHYSICAL(chip_program), .iram_len = sizeof chip_program,
	    .dram_maddr = (void *)MEM_VIRTUAL_TO_PHYSICAL(data), .dram_len = 32, .resume_vec = 0x10, .init_cb = is_done, .res_cb = is_done,
	};
}

void chip_connect(void)
{
	load_mixer();
	wait_for_reply(true, false);
}
