/* The Reset button, and the end of the program. A thread watches the button. It ends a game that does not answer a press within two seconds. */
#include "internal.h"
#include <stdlib.h>
#include <unistd.h>

#define PRIORITY 80 /* above the game's 64, so that it runs during an endless loop, and below the mixer's */
#define STACK (8 * 1024)
#define BETWEEN_LOOKS 50000 /* microseconds */
#define LOOKS_FOR_ANSWER 40 /* 2 seconds */
#define LOOKS_TO_HOLD 15 /* 0.75 seconds */
#define BACK_BUTTONS (PAD_BUTTON_START | PAD_TRIGGER_Z)

static lwp_t game = LWP_THREAD_NULL;
static volatile bool pressed; /* and the game has not answered */
static volatile bool is_down = true; /* a button that is down when the program starts does not count */
static volatile bool leaving; /* the program is ending already */

static void press(void)
{
	pressed |= !is_down;
	is_down = true;
}

/* A console sends an interrupt for the button, so even a short press counts. Dolphin only shows the button as down. After some loaders, Dolphin shows it as down for ever. */
static void look_at_button(void)
{
	u32 level = IRQ_Disable();
	if (SYS_ResetButtonDown())
		press();
	else
		is_down = false;
	IRQ_Restore(level);
}

/* Holding START and Z counts as Reset only in a program whose launcher asked for that. */
static void look_at_controllers(void)
{
	/* Buttons that are down when the program starts do not count. The player may still hold them from the program before. */
	static int held[4] = {LOOKS_TO_HOLD, LOOKS_TO_HOLD, LOOKS_TO_HOLD, LOOKS_TO_HOLD};
	for (int port = 0; port < 4; port++) {
		if (!(pads_seen >> port & 1))
			continue;
		bool both = (PAD_ButtonsHeld(port) & BACK_BUTTONS) == BACK_BUTTONS;
		held[port] = both ? held[port] + 1 : 0;
		if (held[port] == LOOKS_TO_HOLD && has_back_buttons())
			pressed = true;
	}
}

int eng_reset_was_pressed(void)
{
	u32 level = IRQ_Disable();
	bool was = pressed;
	pressed = false;
	IRQ_Restore(level);
	return was;
}

static void silence(void)
{
	for (int port = 0; port < 4; port++)
		PAD_ControlMotor(port, PAD_MOTOR_STOP_HARD);
	sound_stop();
}

void eng_quit(void)
{
	leaving = true;
	silence();
	eng_card_finish();
	jobs_finish_writing();
	if (is_loader_there())
		jump_to_loader();
	exit(0);
}

/* Threads that write have a lower priority than the game, so a game in an endless loop would stop them for ever. The game keeps running below them, because it may hold a lock that they need. */
static void let_writers_pass(bool is_frozen)
{
	static bool lowered;
	if (is_frozen != lowered)
		LWP_SetThreadPriority(game, is_frozen ? LWP_PRIO_LOWEST : LWP_PRIO_NORMAL);
	lowered = is_frozen;
}

/* Ends the program from this thread, unless the game has just answered or started to write. The game's thread may be anywhere, also inside `printf`. So this calls _exit: exit would wait for the locks of open files. */
static void end_frozen_game(void)
{
	u32 level = IRQ_Disable();
	bool ends = pressed && !leaving && eng_card_state() != SAVE_BUSY && !jobs_are_writing();
	leaving |= ends;
	IRQ_Restore(level);
	if (!ends)
		return;
	SYS_Report("Reset: the game did not answer for two seconds, so Porpoise ends it\n");
	LWP_SuspendThread(game);
	silence();
	if (is_loader_there())
		jump_to_loader();
	_exit(0);
}

static void *watch(void *unused)
{
	(void)unused;
	int looks = 0;
	while (!leaving) {
		usleep(BETWEEN_LOOKS);
		look_at_button();
		look_at_controllers();
		looks = pressed ? looks + 1 : 0;
		bool is_frozen = looks > LOOKS_FOR_ANSWER;
		let_writers_pass(is_frozen);
		if (is_frozen)
			end_frozen_game();
	}
	return NULL;
}

void reset_start(void)
{
	static u8 stack[STACK] ATTRIBUTE_ALIGN(32);
	static lwp_t thread;
	game = LWP_GetSelf();
	SYS_SetResetCallback(press);
	LWP_CreateThread(&thread, watch, NULL, stack, sizeof stack, PRIORITY);
}
