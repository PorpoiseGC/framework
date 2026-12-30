/* When the game crashes. A development build goes on after a repair. A release shows the reason and stops. */
#include "internal.h"
#include <setjmp.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#ifdef GCDEV
#define ENDLESS_LOOP 99 /* gcdev's code for a frame that took over two seconds */

extern vu32 gcdev_in_game, gcdev_crash[];
extern void (*gcdev_recover)(void);

static jmp_buf safe_place;
static char reason[300];
static bool trying;
static lwp_t game_thread; /* only this one can go back to the safe place */
vu32 porpoise_broke; /* scripts count these */

/* gcdev calls this after the processor stopped at an instruction. */
static void after_crash(void)
{
	bool endless = gcdev_crash[1] == ENDLESS_LOOP;
	strcpy(reason, endless ? "One frame took over two seconds: a loop that never ends?"
	                       : "The code used memory that is not its own");
	printf("@gc broke %x %x\n", (unsigned)gcdev_crash[2], (unsigned)gcdev_crash[3]);
	gcdev_crash[0] = 0;
	longjmp(safe_place, 1);
}

/* gcdev reports an endless loop when this number stays the same for two seconds. */
void eng_still_alive(void)
{
	static u32 turn;
	if (++turn == 0)
		turn = 1;
	gcdev_in_game = turn;
}

int eng_try(void (*work)(void *), void *with, char *problem, int size)
{
	gcdev_recover = after_crash;
	if (setjmp(safe_place)) {
		trying = false;
		gcdev_in_game = 0;
		porpoise_broke++;
		snprintf(problem, (size_t)size, "%s", reason);
		return 0;
	}
	game_thread = LWP_GetSelf();
	trying = true;
	eng_still_alive();
	work(with);
	gcdev_in_game = 0;
	trying = false;
	return 1;
}
#else
int eng_try(void (*work)(void *), void *with, char *problem, int size)
{
	(void)problem;
	(void)size;
	work(with);
	return 1;
}
#endif

static void crash_screen(const char *message, const char *file, int line)
{
	sound_stop();
	GXRModeObj *mode = VIDEO_GetPreferredMode(NULL);
	void *screen = VIDEO_GetCurrentFramebuffer();
	console_init(screen, 40, 60, mode->fbWidth - 80, mode->xfbHeight - 120, mode->fbWidth * VI_DISPLAY_PIX_SZ);
	printf("\n\n  The game stopped\n\n  %s\n\n  %s line %d\n\n\n  Hold START to leave\n", message, file, line);
	for (int held = 0; held < 30 && !eng_reset_was_pressed(); VIDEO_WaitVSync()) {
		PAD_ScanPads();
		held = PAD_ButtonsHeld(0) & PAD_BUTTON_START ? held + 1 : 0;
	}
}

void eng_stop(const char *message, const char *file, int line)
{
	say_waiting();
	SYS_Report("stopped: %s (%s line %d)\n", message, file, line);
#ifdef GCDEV
	printf("@gc stopped %s line %d: %s\n", file, line, message);
	if (trying && LWP_GetSelf() == game_thread) {
		snprintf(reason, sizeof reason, "%s\n%s line %d", message, file, line);
		longjmp(safe_place, 1);
	}
#endif
	crash_screen(message, file, line);
	eng_quit();
}
