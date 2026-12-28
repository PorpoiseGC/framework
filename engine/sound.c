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
