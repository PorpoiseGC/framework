/* Samples that are made while they are heard. They wait in a ring of small pieces, and the sound chip asks for the next one. */
#include "internal.h"
#include <asndlib.h>
#include <string.h>

#define PIECES 8
#define HEARD_NOW 2 /* pieces the chip has taken, and must not be written */
#define PIECE 1024 /* samples: 32 ms at 32 kHz */
#define VOICE 15

static s16 pieces[PIECES][PIECE] __attribute__((aligned(32)));
static volatile u32 pushed, heard; /* whole pieces since the start */
static u32 filled; /* samples in the piece that is not whole yet */
static int rate, loud = 255;
static bool running;

/* Called by the sound chip. */
static void next_piece(s32 voice)
{
	if (heard == pushed)
		return;
	if (ASND_AddVoice(voice, pieces[heard % PIECES], sizeof pieces[0]) == SND_OK)
		heard++;
}

/* At the start, and again after it ran dry. */
static void start_if_silent(void)
{
	bool silent = !running || ASND_StatusVoice(VOICE) == SND_UNUSED;
	if (!silent || pushed - heard < HEARD_NOW)
		return;
	running = true;
	void *first = pieces[heard++ % PIECES];
	ASND_SetVoice(VOICE, VOICE_MONO_16BIT, rate, 0, first, sizeof pieces[0], loud, loud, next_piece);
}

void eng_stream_open(int samples_a_second)
{
	ASND_StopVoice(VOICE);
	pushed = heard = filled = 0;
	running = false;
	rate = samples_a_second;
}

void eng_stream_close(void)
{
	ASND_StopVoice(VOICE);
	running = false;
}

int eng_stream_room(void)
{
	u32 waiting = pushed - heard;
	if (waiting >= PIECES - HEARD_NOW)
		return 0;
	return (int)((PIECES - HEARD_NOW - waiting) * PIECE - filled);
}

void eng_stream_push(const int16_t *samples, int count)
{
	while (count > 0) {
		s16 *piece = pieces[pushed % PIECES];
		int now = PIECE - (int)filled;
		if (now > count)
			now = count;
		memcpy(piece + filled, samples, (size_t)now * sizeof *samples);
		samples += now;
		count -= now;
		filled += (u32)now;
		if (filled == PIECE) {
			DCFlushRange(piece, sizeof pieces[0]);
			filled = 0;
			pushed++;
		}
	}
	start_if_silent();
}

void eng_stream_pause(int paused)
{
	ASND_PauseVoice(VOICE, paused);
}

void eng_stream_volume(int volume)
{
	loud = volume;
	ASND_ChangeVolumeVoice(VOICE, volume, volume);
}
