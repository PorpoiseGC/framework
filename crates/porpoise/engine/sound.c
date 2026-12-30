/* Gives blocks of sound to the console. The console asks for the next block when it starts one. A thread of its own mixes them, so the sound goes on when the game draws slowly. */
#include "internal.h"
#include "mixer.h"
#include <string.h>

#define PAIRS 512 /* 10.7 ms */
#define BLOCKS 3
#define MIXER_PRIORITY 100 /* the game's thread has 64 */

static s16 blocks[BLOCKS][PAIRS * 2] ATTRIBUTE_ALIGN(32);
static volatile u32 playing, mixed; /* block numbers, counted from the start */
static volatile u32 late;
static volatile bool on;
static sem_t wake;
static lwp_t mixer;

/* The hardware calls this when a block starts, to learn which one comes after it. */
static void name_next(void)
{
	if (mixed > playing)
		playing++;
	else
		late++;
	AUDIO_InitDMA((u32)blocks[playing % BLOCKS], sizeof blocks[0]);
	LWP_SemPost(wake);
}

static void mix_block(s16 *block)
{
	mixer_mix(block, PAIRS);
	for (int i = 0; i < PAIRS * 2; i += 2) { /* this hardware takes the right side first */
		s16 left = block[i];
		block[i] = block[i + 1];
		block[i + 1] = left;
	}
	DCFlushRange(block, sizeof blocks[0]);
}

static void *mix(void *unused)
{
	(void)unused;
	while (on) {
		LWP_SemWait(wake);
		while (on && mixed < playing + 1) {
			mix_block(blocks[(mixed + 1) % BLOCKS]);
			mixed++;
		}
	}
	return NULL;
}

void sound_start(void)
{
	DCFlushRange(blocks, sizeof blocks);
	on = true;
	mixed = 1; /* block 0 plays first and block 1 is ready, both silent */
	LWP_SemInit(&wake, 0, BLOCKS);
	LWP_CreateThread(&mixer, mix, NULL, NULL, 16 * 1024, MIXER_PRIORITY);
	AUDIO_Init(NULL);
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

/* The mixer's thread can run at any moment, so turn interrupts off while several values change. */

void eng_play(const Start *starts, int count)
{
	u32 level = IRQ_Disable();
	for (int i = 0; i < count; i++)
		mixer_play(&starts[i]);
	IRQ_Restore(level);
}

void eng_voice_volume(int voice, int left, int right)
{
	u32 level = IRQ_Disable();
	mixer_volume(voice, left, right);
	IRQ_Restore(level);
}

void eng_voice_stop(int voice)
{
	mixer_stop(voice);
}

int eng_voice_busy(int voice)
{
	return mixer_busy(voice);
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
