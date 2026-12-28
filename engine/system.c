/* Controllers, memory, messages, and coming back after the game's code broke. */
#include "internal.h"
#include <malloc.h>
#include <setjmp.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

void eng_pads(Pad pads[4])
{
	u32 answered = PAD_ScanPads();
	for (int i = 0; i < 4; i++)
		pads[i] = (Pad){(answered >> i) & 1, PAD_ButtonsHeld(i), PAD_StickX(i), PAD_StickY(i), PAD_SubStickX(i), PAD_SubStickY(i), PAD_TriggerL(i), PAD_TriggerR(i)};
}
void eng_motor(int port, int on) { PAD_ControlMotor(port, on ? PAD_MOTOR_RUMBLE : PAD_MOTOR_STOP); }

void *eng_memory(uint32_t bytes, uint32_t align) { return memalign(align < 32 && bytes >= 1024 ? 32 : align < 8 ? 8 : align, bytes); }
void eng_free(void *memory) { free(memory); }

#ifdef GCDEV
extern vu32 gcdev_new_code, gcdev_fresh, gcdev_in_game, gcdev_crash[];
extern void (*gcdev_recover)(void);
extern char gcdev_say[];
static jmp_buf safe;
static char problem[160];
static int trying;
vu32 kit_reloads, kit_broke;

static void after_crash(void)
{
	if (gcdev_crash[1] == 99) strcpy(problem, "One frame took over two seconds: a loop that never ends?");
	else strcpy(problem, "The code used memory that is not its own");
	printf("@gc broke %x %x\n", (unsigned)gcdev_crash[2], (unsigned)gcdev_crash[3]);
	gcdev_crash[0] = 0;
	longjmp(safe, 1);
}
int eng_try(void (*work)(void *), void *with, char *out, int size)
{
	static u32 turn;
	gcdev_recover = after_crash;
	if (setjmp(safe)) { trying = 0; gcdev_in_game = 0; kit_broke++; snprintf(out, (size_t)size, "%s", problem); return 0; }
	trying = 1;
	if (!++turn) turn = 1;
	gcdev_in_game = turn;
	work(with);
	gcdev_in_game = 0;
	trying = 0;
	return 1;
}
const void *eng_new_code(int *fresh)
{
	if (!gcdev_new_code) return NULL;
	const void *table = *(const void *const *)gcdev_new_code;
	*fresh = (int)gcdev_fresh;
	gcdev_new_code = 0;
	gcdev_say[0] = 0;
	kit_reloads++;
	printf("@gc code live %u\n", (unsigned)kit_reloads);
	return table;
}
const char *eng_note(void) { return gcdev_say; }
#else
int eng_try(void (*work)(void *), void *with, char *out, int size) { (void)out; (void)size; work(with); return 1; }
const void *eng_new_code(int *fresh) { (void)fresh; return NULL; }
const char *eng_note(void) { return ""; }
#endif

static void crash_screen(const char *message, const char *file, int line)
{
	GXRModeObj *mode = VIDEO_GetPreferredMode(NULL);
	void *screen = VIDEO_GetCurrentFramebuffer();
	console_init(screen, 40, 60, mode->fbWidth - 80, mode->xfbHeight - 120, mode->fbWidth * VI_DISPLAY_PIX_SZ);
	printf("\n\n  The game stopped\n\n  %s\n\n  %s line %d\n\n\n  Hold START to leave\n", message, file, line);
	for (int held = 0; held < 30; VIDEO_WaitVSync()) { PAD_ScanPads(); held = PAD_ButtonsHeld(0) & PAD_BUTTON_START ? held + 1 : 0; }
	exit(1);
}

void eng_stop(const char *message, const char *file, int line)
{
	say_waiting();
	SYS_Report("stopped: %s (%s line %d)\n", message, file, line);
#ifdef GCDEV
	printf("@gc stopped %s line %d: %s\n", file, line, message);
	if (trying) { snprintf(problem, sizeof problem, "%s\n%s line %d", message, file, line); longjmp(safe, 1); }
#endif
	crash_screen(message, file, line);
	__builtin_unreachable();
}

volatile int cards_in_use;
static char waiting[4096];
static size_t waiting_used;

void say_waiting(void)
{
	if (cards_in_use || !waiting_used) return;
	for (char *line = strtok(waiting, "\n"); line; line = strtok(NULL, "\n"))
#ifdef GCDEV
		printf("%s\n", line);
#else
		SYS_Report("%s\n", line);
#endif
	waiting_used = 0;
}
void eng_say(const char *line)
{
	size_t n = strlen(line);
	if (waiting_used + n + 2 > sizeof waiting) return;
	memcpy(waiting + waiting_used, line, n);
	waiting_used += n;
	waiting[waiting_used++] = '\n';
	waiting[waiting_used] = 0;
}
void eng_count(const char *name, int value) { (void)name; (void)value; gc_count(name, value); }
void eng_zone(const char *name, int begin) {
#ifdef GCDEV
	gc_event(begin ? 'B' : 'E', gc_zone_id(name));
#else
	(void)name; (void)begin;
#endif
}
int eng_argument(const char *key, char *out, int size)
{
	(void)key; (void)size;
	const char *value = gc_arg(key);
	out[0] = 0;
	if (!value) return 0;
	snprintf(out, (size_t)size, "%s", value);
	return 1;
}
