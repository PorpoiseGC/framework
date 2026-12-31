/* Gives blocks of sound to the console. The console asks for the next block when it starts one. A thread of its own has the sound chip mix them, so the sound goes on when the game draws slowly. */
#include "internal.h"
#include "sound.h"
#include <string.h>
#include <unistd.h>

#define BLOCKS 8
#define AHEAD 4 /* blocks that are ready: 21 ms */
#define MIXER_PRIORITY 100 /* the game's thread has 64 */
#define REST 5000 /* microseconds between two blocks that nobody hears */
#define BLOCKS_TO_FADE 2 /* one may be half done, and the next one fades */

/* A sound that waits until the one before it has faded on the same voice. */
typedef struct {
	Start sound;
	bool waits;
	u32 from; /* the number of a block */
} Next;

static s16 blocks[BLOCKS][SOUND_BLOCK * 2] ATTRIBUTE_ALIGN(32);
static s16 silence[SOUND_BLOCK * 2] ATTRIBUTE_ALIGN(32);
static volatile u32 playing, mixed; /* block numbers, counted from the start */
static volatile u32 late;
static volatile bool on;
static bool is_mono;
static Next nexts[VOICES];
static u32 silent_from[VOICES]; /* the block in which each voice is free of its last sound */
static sem_t wake;
static lwp_t mixer;

u32 sound_block(void)
{
	return mixed;
}

/* The hardware calls this when a block starts, to learn which one comes after it. A block that is not ready is silent: the last one again would rattle. */
static void name_next(void)
{
	s16 *next = silence;
	if (mixed > playing)
		next = blocks[++playing % BLOCKS];
	else
		late++;
	AUDIO_InitDMA((u32)next, sizeof blocks[0]);
	LWP_SemPost(wake);
}

static void start_nexts(void)
{
	u32 level = IRQ_Disable();
	for (Next *next = nexts; next < nexts + VOICES; next++)
		if (next->waits && (s32)(mixed - next->from) >= 0) {
			next->waits = false;
			chip_play(&next->sound);
		}
	IRQ_Restore(level);
}

/* The chip gives the right side first, as this hardware takes it. */
static void mix_block(s16 *block)
{
	start_nexts();
	chip_mix(block);
	if (!is_mono)
		return;
	for (int i = 0; i < SOUND_BLOCK * 2; i += 2)
		block[i] = block[i + 1] = (s16)((block[i] + block[i + 1]) / 2);
	DCFlushRange(block, sizeof blocks[0]);
}

static void *mix(void *unused)
{
	(void)unused;
	while (on) {
		LWP_SemWait(wake);
		while (on && mixed < playing + AHEAD) {
			mix_block(blocks[(mixed + 1) % BLOCKS]);
			mixed++;
		}
	}
	/* A memory card needs the chip for a moment. It gets it between two blocks, so blocks must go on, though nobody hears them. */
	while (true) {
		chip_mix(blocks[0]);
		usleep(REST);
	}
	return NULL;
}

void sound_start(void)
{
	DCFlushRange(blocks, sizeof blocks);
	DCFlushRange(silence, sizeof silence);
	is_mono = SYS_GetSoundMode() == SYS_SOUND_MONO;
	on = true;
	mixed = 1; /* block 0 plays first and block 1 is ready, both silent */
	AUDIO_Init(NULL);
	sound_memory_start();
	chip_start();
	LWP_SemInit(&wake, 0, BLOCKS);
	LWP_CreateThread(&mixer, mix, NULL, NULL, 16 * 1024, MIXER_PRIORITY);
	AUDIO_SetDSPSampleRate(AI_SAMPLERATE_48KHZ);
	AUDIO_RegisterDMACallback(name_next);
	AUDIO_InitDMA((u32)blocks[0], sizeof blocks[0]);
	AUDIO_StartDMA();
}

void sound_stop(void)
{
	AUDIO_StopDMA();
	AUDIO_RegisterDMACallback(NULL);
	on = false;
	LWP_SemPost(wake);
}

int eng_sound_late(void)
{
	return (int)late;
}

int eng_sound_chip_load(void)
{
	return chip_load();
}

/* The mixer's thread can run at any moment, so turn interrupts off while several values change. */

static void stop(int voice)
{
	nexts[voice].waits = false;
	if (!chip_busy(voice))
		return;
	chip_stop(voice);
	silent_from[voice] = mixed + BLOCKS_TO_FADE;
}

void eng_play(const Start *starts, int count)
{
	u32 level = IRQ_Disable();
	u32 from = mixed;
	for (int i = 0; i < count; i++) {
		int voice = starts[i].voice;
		stop(voice);
		if ((s32)(silent_from[voice] - from) > 0)
			from = silent_from[voice];
	}
	for (int i = 0; i < count; i++)
		if (from == mixed)
			chip_play(&starts[i]);
		else
			nexts[starts[i].voice] = (Next){starts[i], true, from};
	IRQ_Restore(level);
}

void eng_voice_change(const VoiceChange *change)
{
	u32 level = IRQ_Disable();
	Next *next = &nexts[change->voice];
	if (next->waits) {
		next->sound.left = change->left;
		next->sound.right = change->right;
		next->sound.echo = change->echo;
		next->sound.pitch = change->pitch;
		next->sound.low_pass = change->low_pass;
	} else {
		chip_change(change);
	}
	IRQ_Restore(level);
}

void eng_all_sounds(int volume, int low_pass)
{
	u32 level = IRQ_Disable();
	chip_all_sounds(volume, low_pass);
	IRQ_Restore(level);
}

void eng_voice_stop(int voice)
{
	u32 level = IRQ_Disable();
	stop(voice);
	IRQ_Restore(level);
}

void sound_stop_place(uint32_t place)
{
	for (int voice = 0; voice < VOICES; voice++) {
		const uint32_t *from = nexts[voice].sound.place;
		if (from[0] == place || from[1] == place)
			nexts[voice].waits = false;
	}
	chip_stop_place(place);
}

int eng_voice_busy(int voice)
{
	return nexts[voice].waits || chip_busy(voice);
}

int eng_sound_is_mono(void)
{
	return is_mono;
}

void eng_sound_mono(int mono)
{
	is_mono = mono;
}

void eng_stream_open(int rate)
{
	u32 level = IRQ_Disable();
	stream_open(rate);
	IRQ_Restore(level);
}

void eng_stream_close(void)
{
	u32 level = IRQ_Disable();
	stream_close();
	IRQ_Restore(level);
}

int eng_stream_free_samples(void)
{
	return stream_free_samples();
}

void eng_stream_push(const int16_t *samples, int count)
{
	stream_push(samples, count);
}

void eng_stream_finish(void)
{
	stream_finish();
}

uint32_t eng_stream_samples_played(void)
{
	return stream_samples_played();
}

int eng_stream_waiting(void)
{
	return stream_waiting();
}

void eng_stream_pause(int paused)
{
	stream_pause(paused);
}

void eng_stream_volume(int volume)
{
	stream_volume(volume);
}
