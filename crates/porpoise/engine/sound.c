/* Gives blocks of sound to the console. The console asks for the next block when it starts one. A thread of its own has them mixed, by the sound chip or by the processor, so the sound goes on when the game draws slowly. */
#include "internal.h"
#include "mixer.h"
#include <string.h>
#include <unistd.h>

#define PAIRS 512 /* 10.7 ms when the processor mixes */
#define BLOCKS 4
#define AHEAD 2 /* blocks that are ready */
#define MIXER_PRIORITY 100 /* the game's thread has 64 */
#define REST 5000 /* microseconds between two blocks that nobody hears */

static s16 blocks[BLOCKS][PAIRS * 2] ATTRIBUTE_ALIGN(32);
static volatile u32 playing, mixed; /* block numbers, counted from the start */
static volatile u32 late;
static volatile bool on;
static bool has_chip;
static sem_t wake;
static lwp_t mixer;

static u32 block_bytes(void)
{
	return (has_chip ? CHIP_PAIRS : PAIRS) * 2 * sizeof(s16);
}

u32 sound_block(void)
{
	return mixed;
}

/* The hardware calls this when a block starts, to learn which one comes after it. */
static void name_next(void)
{
	if (mixed > playing)
		playing++;
	else
		late++;
	AUDIO_InitDMA((u32)blocks[playing % BLOCKS], block_bytes());
	LWP_SemPost(wake);
}

static void mix_block(s16 *block)
{
	if (has_chip) {
		chip_mix(block);
		return;
	}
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
		while (on && mixed < playing + AHEAD) {
			mix_block(blocks[(mixed + 1) % BLOCKS]);
			mixed++;
		}
	}
	/* A memory card needs the chip for a moment. It gets it between two blocks, so blocks must go on, though nobody hears them. */
	while (has_chip) {
		chip_mix(blocks[0]);
		usleep(REST);
	}
	return NULL;
}

void sound_start(void)
{
	DCFlushRange(blocks, sizeof blocks);
	on = true;
	mixed = 1; /* block 0 plays first and block 1 is ready, both silent */
	AUDIO_Init(NULL);
	sound_memory_start();
	has_chip = chip_start();
	mixer_rate = has_chip ? CHIP_RATE : MIXER_RATE;
	mixer_limits = true;
	LWP_SemInit(&wake, 0, BLOCKS);
	LWP_CreateThread(&mixer, mix, NULL, NULL, 16 * 1024, MIXER_PRIORITY);
	AUDIO_SetDSPSampleRate(has_chip ? AI_SAMPLERATE_32KHZ : AI_SAMPLERATE_48KHZ);
	AUDIO_RegisterDMACallback(name_next);
	AUDIO_InitDMA((u32)blocks[0], block_bytes());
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

int eng_sound_chip(void)
{
	return has_chip;
}

int eng_sound_chip_load(void)
{
	return has_chip ? chip_load() : 0;
}

/* The mixer's thread can run at any moment, so turn interrupts off while several values change. */

void eng_play(const Start *starts, int count)
{
	u32 level = IRQ_Disable();
	for (int i = 0; i < count; i++)
		(has_chip ? chip_play : mixer_play)(&starts[i]);
	IRQ_Restore(level);
}

void eng_voice_volume(int voice, int left, int right)
{
	u32 level = IRQ_Disable();
	(has_chip ? chip_volume : mixer_volume)(voice, left, right);
	IRQ_Restore(level);
}

void eng_voice_change(const VoiceChange *change)
{
	u32 level = IRQ_Disable();
	(has_chip ? chip_change : mixer_change)(change);
	IRQ_Restore(level);
}

void eng_all_sounds(int volume, int low_pass)
{
	u32 level = IRQ_Disable();
	(has_chip ? chip_all_sounds : mixer_all_sounds)(volume, low_pass);
	IRQ_Restore(level);
}

void eng_voice_stop(int voice)
{
	(has_chip ? chip_stop : mixer_stop)(voice);
}

void sound_stop_place(uint32_t place)
{
	(has_chip ? chip_stop_place : mixer_stop_place)(place);
}

int eng_voice_busy(int voice)
{
	return (has_chip ? chip_busy : mixer_busy)(voice);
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
