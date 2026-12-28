/* Sixteen voices, mixed by the sound chip through ASND. */
#include "internal.h"
#include <asndlib.h>

void sound_start(void) { ASND_Init(); ASND_Pause(0); }

void eng_play(int voice, const void *samples, uint32_t bytes, int rate, int left, int right, int forever)
{
	if (forever) ASND_SetInfiniteVoice(voice, VOICE_MONO_16BIT, rate, 0, (void *)samples, (s32)bytes, left, right);
	else ASND_SetVoice(voice, VOICE_MONO_16BIT, rate, 0, (void *)samples, (s32)bytes, left, right, NULL);
}
void eng_voice_volume(int voice, int left, int right) { ASND_ChangeVolumeVoice(voice, left, right); }
void eng_voice_pause(int voice, int paused) { ASND_PauseVoice(voice, paused); }
void eng_voice_stop(int voice) { ASND_StopVoice(voice); }
int eng_voice_busy(int voice) { return ASND_StatusVoice(voice) != SND_UNUSED; }

/* ---- a stream: a ring of small pieces, and the sound chip asks for the next one ---- */
#include <string.h>
#define PIECES 8
#define PIECE 1024                                                     /* samples: 32 ms at 32 kHz */
#define VOICE 15
static s16 pieces[PIECES][PIECE] __attribute__((aligned(32)));
static volatile u32 pushed, heard, filled;
static int stream_rate, stream_loud = 255;
static bool running;

static void next_piece(s32 voice)
{
	if (heard == pushed) return;
	if (ASND_AddVoice(voice, pieces[heard % PIECES], sizeof pieces[0]) == SND_OK) heard++;
}
void eng_stream_open(int rate) { ASND_StopVoice(VOICE); pushed = heard = filled = 0; running = false; stream_rate = rate; }
void eng_stream_close(void) { ASND_StopVoice(VOICE); running = false; }
int  eng_stream_room(void) { u32 used = pushed - heard; return used >= PIECES - 2 ? 0 : (int)((PIECES - 2 - used) * PIECE - filled); }      /* two pieces are still being heard */
void eng_stream_push(const int16_t *samples, int count)
{
	while (count > 0) {
		int n = PIECE - (int)filled < count ? PIECE - (int)filled : count;
		memcpy(&pieces[pushed % PIECES][filled], samples, (size_t)n * 2);
		samples += n; count -= n; filled += (u32)n;
		if (filled < PIECE) break;
		DCFlushRange(pieces[pushed % PIECES], sizeof pieces[0]);
		filled = 0; pushed++;
	}
	if (pushed - heard >= 2 && (!running || ASND_StatusVoice(VOICE) == SND_UNUSED)) {       /* at the start, and after it ran dry */
		running = true;
		u32 first = heard++;
		ASND_SetVoice(VOICE, VOICE_MONO_16BIT, stream_rate, 0, pieces[first % PIECES], sizeof pieces[0], stream_loud, stream_loud, next_piece);
	}
}
void eng_stream_pause(int paused) { ASND_PauseVoice(VOICE, paused); }
void eng_stream_volume(int volume) { stream_loud = volume; ASND_ChangeVolumeVoice(VOICE, volume, volume); }
