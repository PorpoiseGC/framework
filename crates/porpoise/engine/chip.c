/* The mixer on the sound chip (DSP). The program is chip/mixer.dsp.s, and this file tells it what to mix. Samples lie in sound memory, so neither the processor nor main memory has work with them. */
#include "chip_program.h"
#include "internal.h"
#include "mixer.h"
#include <ogc/lwp_watchdog.h>
#include <string.h>

#define PACK 14
#define MOST 40 /* channels in one block. A stereo sound needs two */
#define COPIES 256 /* sounds from the game's files that were copied to sound memory */
#define FULL 32767
#define BLOCK_TICKS (TB_TIMER_CLOCK * CHIP_PAIRS / (CHIP_RATE / 1000))
#define QUARTER 14 /* the chip adds up at a quarter of the volume: 32768 << 14 is a quarter of 1 << 31 */
enum { FORMAT_PACKED = 0, FORMAT_PLAIN = 10, ONCE = 0, AGAIN = 1, RING = 2, ECHO = 2 };

typedef struct {
	s32 volume, change; /* change for each sample */
} __attribute__((packed)) Slide;

/* What the chip needs to know of a channel. The layout matches the V_ names in chip/mixer.dsp.s. The chip changes the first 64 bytes. */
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
	u16 none[8];
	Slide volumes[3];
	s16 guesses[16];
	u16 none_either[4];
} __attribute__((packed, aligned(4))) Record;
_Static_assert(sizeof(Record) == 128 && offsetof(Record, volumes) == 64, "as in mixer.dsp.s");

/* The layout matches the H_ names there. The chip changes the first 64 bytes. */
typedef struct {
	u32 out, voices;
	u16 sounds, music;
	s16 echo_last[2], filtered[2];
	u16 peak, held, rise, limit, low_pass, has_echo;
	Slide volume;
	u32 own;
	u16 none[10];
	struct {
		u32 from;
		u16 skip;
	} __attribute__((packed)) taps[4];
	u32 lines[2];
	u16 mirror;
	u32 mirrors[2];
	u16 keep, near, cross, feed, again, wet, wet_again;
	u16 none_either[4];
} __attribute__((packed, aligned(32))) Head;
_Static_assert(sizeof(Head) == 128 && offsetof(Head, taps) == 64, "as in mixer.dsp.s");

typedef struct {
	const uint8_t *packed;
	uint32_t place;
	volatile bool ready;
	ARQRequest request;
} Copy;

typedef struct {
	Start sound;
	bool on, stopping;
	int level[3], wanted[3];
	int share, share_wanted;
	int wait; /* blocks */
	Copy *copies[2]; /* what must be in sound memory before it starts */
	Record channels[2];
	Record *sent[2]; /* where they are in the list that the chip works on */
} Slot;

static Slot slots[VOICES];
static Copy copies[COPIES];
static Head head;
static Record list[MOST] ATTRIBUTE_ALIGN(32);
static s16 lines[2][ECHO_LINE + CHIP_PAIRS] ATTRIBUTE_ALIGN(32);
static s16 own[CHIP_PAIRS * 2] ATTRIBUTE_ALIGN(32); /* samples from the processor: the stream */
static dsptask_t task;
static sem_t done;
static Echo echo;
static int echo_at, echo_left;
static int all_level = 32768, all_wanted = 32768;
static volatile u64 sent_at, done_at;
static u32 longest;

/* ---- places. The chip counts packed samples in half bytes, and each pack starts with a byte that is no sample ---- */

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

/* ---- sounds from the game's files, which are in main memory at first ---- */

static void copy_is_done(ARQRequest *request)
{
	((Copy *)((char *)request - offsetof(Copy, request)))->ready = true;
}

/* Finds the copy of a packed sound, or starts one. Returns NULL when there is no room. */
static Copy *copy_of(const uint8_t *packed, int samples)
{
	u32 bytes = ((u32)(samples + PACK - 1) / PACK * 8 + 31) & ~31u;
	Copy *copy = copies;
	while (copy < copies + COPIES && copy->packed && copy->packed != packed)
		copy++;
	if (copy == copies + COPIES)
		return NULL;
	if (copy->packed)
		return copy;
	copy->place = eng_sound_memory_take(bytes);
	if (!copy->place)
		return NULL;
	copy->packed = packed;
	copy->ready = false;
	DCStoreRange((void *)packed, bytes);
	ARQ_PostRequestAsync(&copy->request, 0, ARQ_MRAMTOARAM, ARQ_PRIO_LO, copy->place, MEM_VIRTUAL_TO_PHYSICAL(packed), bytes, copy_is_done);
	return copy;
}

/* ---- the same functions as in mixer.h ---- */

static u32 step_for(uint32_t pitch)
{
	return (u32)((u64)pitch * MIXER_RATE / CHIP_RATE);
}

static void set_up_channel(Slot *slot, int side)
{
	const Start *sound = &slot->sound;
	const SoundChannel *from = &sound->channel[side];
	int loop = sound->loop_start > 0 ? sound->loop_start : 0;
	Record *channel = &slot->channels[side];
	/* The chip takes a step before each sample. Its first step must end at the first sample of the sound, with the first two samples read. */
	u32 step = step_for(sound->pitch);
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
		return; /* the first bytes come with the music */
	channel->pack = from->packed[0];
	channel->loop_pack = from->packed[loop / PACK * 8];
	channel->loop_yn1 = from->before[0];
	channel->loop_yn2 = from->before[1];
}

void chip_play(const Start *start)
{
	Slot *slot = &slots[start->voice];
	memset(slot, 0, sizeof *slot);
	slot->sound = *start;
	if (start->length <= 0)
		return;
	for (int side = 0; side < start->channels && !start->place[side]; side++) {
		Copy *copy = copy_of(start->channel[side].packed, start->length);
		if (!copy)
			return;
		slot->copies[side] = copy;
		slot->sound.place[side] = copy->place;
	}
	slot->level[0] = slot->wanted[0] = start->left;
	slot->level[1] = slot->wanted[1] = start->right;
	slot->level[ECHO] = slot->wanted[ECHO] = start->echo;
	slot->share = slot->share_wanted = low_pass_share(start->low_pass);
	slot->wait = start->wait * (CHIP_RATE / 1000) / CHIP_PAIRS;
	for (int side = 0; side < start->channels; side++)
		set_up_channel(slot, side);
	slot->on = true;
}

void chip_volume(int voice, int left, int right)
{
	slots[voice].wanted[0] = left;
	slots[voice].wanted[1] = right;
}

void chip_change(const VoiceChange *change)
{
	Slot *slot = &slots[change->voice];
	if (slot->stopping)
		return;
	chip_volume(change->voice, change->left, change->right);
	slot->wanted[ECHO] = change->echo;
	slot->channels[0].step = slot->channels[1].step = step_for(change->pitch);
	slot->share_wanted = low_pass_share(change->low_pass);
}

void chip_all_sounds(int volume, int low_pass)
{
	all_wanted = volume;
	head.low_pass = (u16)low_pass_share(low_pass);
}

/* It fades within one block, because a cut would click. */
void chip_stop(int voice)
{
	Slot *slot = &slots[voice];
	u32 level = IRQ_Disable();
	slot->stopping = true;
	memset(slot->wanted, 0, sizeof slot->wanted);
	IRQ_Restore(level);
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

/* ---- one block ---- */

static int next_share(int share, int wanted)
{
	int from = share ? share : FULL, to = wanted ? wanted : FULL;
	int by = (to - from) / 8;
	from = by ? from + by : to;
	return from == FULL ? 0 : from;
}

static bool is_silent(const Slot *slot)
{
	for (int i = 0; i < 3; i++)
		if (slot->level[i] || slot->wanted[i])
			return false;
	return true;
}

/* A silent sound that repeats moves on without the chip. */
static void skip_block(Slot *slot)
{
	Record *channel = slot->channels;
	u64 far = channel->part + (u64)channel->step * CHIP_PAIRS;
	u32 length = channel->end + 1 - channel->start;
	channel->part = (u16)far;
	channel->now = channel->start + (channel->now - channel->start + (u32)(far >> 16)) % length;
	slot->share = slot->share_wanted;
}

/* Whether a track can play this block. */
static bool prepare_track(Slot *slot)
{
	Track *track = &tracks[slot->sound.track - 1];
	Record *channel = slot->channels;
	u32 most = (u32)((channel->part + (u64)channel->step * CHIP_PAIRS) >> 16) + channel->fresh + 1;
	if (!track_has(track, most))
		return false;
	u32 left = track->pushed - track->heard;
	int at = sample_at(&slot->sound, 0, channel->now);
	bool is_last = left < most && at + (int)left <= TRACK_SAMPLES;
	for (int side = 0; side < 2; side++) {
		if (track->heard == 0)
			slot->channels[side].pack = track->first[side];
		slot->channels[side].loop_pack = track->first[side];
		if (is_last && left) {
			slot->channels[side].repeats = ONCE;
			slot->channels[side].end = place_of(&slot->sound, side, at + (int)left - 1);
		}
	}
	if (!left)
		slot->on = false;
	return left > 0;
}

static void send_slot(Slot *slot, int *count)
{
	slot->sent[0] = slot->sent[1] = NULL;
	int channels = slot->sound.channels;
	for (int side = 0; side < channels; side++)
		if (slot->copies[side] && !slot->copies[side]->ready)
			return;
	if (slot->stopping && is_silent(slot)) {
		slot->on = false;
		return;
	}
	if (slot->wait > 0) {
		slot->wait--;
		return;
	}
	if (slot->sound.track) {
		if (is_silent(slot) || !prepare_track(slot))
			return;
	} else if (is_silent(slot) && slot->sound.plain && slot->channels[0].repeats && channels == 1) {
		skip_block(slot);
		return;
	}
	if (*count + channels > MOST)
		return;
	for (int side = 0; side < channels; side++) {
		Record *channel = &list[(*count)++];
		*channel = slot->channels[side];
		channel->low_pass = (u16)slot->share;
		for (int to = 0; to < 3; to++) {
			bool is_heard = channels == 1 || to == side || to == ECHO;
			int from = slot->level[to], change = slot->wanted[to] - from;
			if (to == ECHO && channels == 2)
				from /= 2, change /= 2;
			channel->volumes[to] = is_heard ? (Slide){from << QUARTER, change * ((1 << QUARTER) / CHIP_PAIRS)} : (Slide){0};
		}
		slot->sent[side] = channel;
	}
	if (slot->level[ECHO] || slot->wanted[ECHO])
		echo_left = ECHO_LASTS * CHIP_RATE;
	memcpy(slot->level, slot->wanted, sizeof slot->level);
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

/* What the chip changed. A slot that got a new sound meanwhile has `sent` 0. */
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
	echo_at = (echo_at + CHIP_PAIRS) & (ECHO_LINE - 1);
	echo_left -= CHIP_PAIRS;
	if (echo_left <= 0) {
		memset(lines, 0, sizeof lines);
		DCFlushRange(lines, sizeof lines);
		memset(head.echo_last, 0, sizeof head.echo_last);
	}
}

static void prepare_stream(void)
{
	static s32 sum[CHIP_PAIRS * 2];
	head.own = 0;
	if (!stream_is_heard())
		return;
	memset(sum, 0, sizeof sum);
	stream_add(sum, CHIP_PAIRS);
	for (int i = 0; i < CHIP_PAIRS * 2; i++)
		own[i] = (s16)(sum[i] < -32768 ? -32768 : sum[i] > 32767 ? 32767 : sum[i]);
	DCFlushRange(own, sizeof own);
	head.own = MEM_VIRTUAL_TO_PHYSICAL(own);
}

void chip_mix(s16 *out)
{
	int count = 0;
	u32 level = IRQ_Disable();
	head.sounds = (u16)send_slots(false, &count);
	head.music = (u16)send_slots(true, &count);
	head.volume = (Slide){all_level == 32768 ? 0x7FFFFFFF : all_level << 16, (all_wanted - all_level) * (65536 / CHIP_PAIRS)};
	if (all_wanted == 32768 && all_level != 32768)
		head.volume.change -= 1; /* it must not reach 1 << 31 */
	all_level = all_wanted;
	IRQ_Restore(level);
	prepare_echo();
	prepare_stream();
	head.out = MEM_VIRTUAL_TO_PHYSICAL(out);
	head.voices = MEM_VIRTUAL_TO_PHYSICAL(list);
	head.rise = (u16)limiter_rise(head.held, CHIP_PAIRS);
	DCFlushRange(list, (u32)count * sizeof list[0]);
	DCFlushRange(&head, sizeof head);
	DCInvalidateRange(out, CHIP_PAIRS * 4);

	sent_at = gettime();
	DSP_SendMailTo(0xFACE0001);
	while (DSP_CheckMailTo());
	DSP_SendMailTo(MEM_VIRTUAL_TO_PHYSICAL(&head));
	while (DSP_CheckMailTo());
	LWP_SemWait(done);

	u32 took = (u32)(done_at - sent_at);
	longest = took > longest ? took : longest;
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

/* A halted chip cannot take mail. Dolphin's fast sound mode has no chip, and takes it all the same. The mail is the start of a normal request to the chip's own program, which later ones replace. */
static bool is_there(void)
{
	while (!DSP_CheckMailFrom());
	DSP_Halt();
	DSP_SendMailTo(0x80F3A001);
	bool waits = DSP_CheckMailTo() != 0;
	DSP_Unhalt();
	while (DSP_CheckMailTo());
	DSP_SendMailTo(0);
	while (DSP_CheckMailTo());
	return waits;
}

bool chip_start(void)
{
	static u16 data[32] ATTRIBUTE_ALIGN(32);
	DSP_Init();
	if (!is_there())
		return false;
	echo = echo_for(CHIP_RATE);
	head = (Head){.held = FULL, .limit = LIMIT / 4, .keep = (u16)echo.keep, .near = (u16)echo.near, .cross = (u16)echo.cross,
	    .feed = (u16)echo.feed, .again = (u16)echo.again, .wet = (u16)echo.wet, .wet_again = (u16)echo.wet_again};
	DCFlushRange(chip_program, sizeof chip_program);
	DCFlushRange(data, sizeof data);
	DCFlushRange(lines, sizeof lines);
	LWP_SemInit(&done, 0, 1);
	task = (dsptask_t){
	    .prio = 255, .iram_maddr = (void *)MEM_VIRTUAL_TO_PHYSICAL(chip_program), .iram_len = sizeof chip_program,
	    .dram_maddr = (void *)MEM_VIRTUAL_TO_PHYSICAL(data), .dram_len = 32, .resume_vec = 0x10, .init_cb = is_done, .res_cb = is_done,
	};
	DSP_AddTask(&task);
	LWP_SemWait(done);
	return true;
}
