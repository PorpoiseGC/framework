/* Controllers and memory. */
#include "internal.h"
#include <malloc.h>
#include <stdlib.h>

#define FOR_CHIPS 32 /* the graphics and sound chips only read from addresses that are a multiple of this */
#define BACK_BUTTONS (PAD_BUTTON_START | PAD_TRIGGER_Z)
#define BACK_AFTER 45 /* pictures */
#define LARGE_ENOUGH 1024 /* things of this size may be meant for a chip */

static volatile bool leaving;

/* Any program that a launcher started goes back to it when START and Z are held, also one that has no way out itself. */
static void look_for_the_way_back(void)
{
	static int held = BACK_AFTER; /* so buttons that were already down when the program began do not count */
	bool both = false;
	for (int port = 0; port < 4; port++)
		both |= (PAD_ButtonsHeld(port) & BACK_BUTTONS) == BACK_BUTTONS;
	held = both ? held + 1 : 0;
	if (held == BACK_AFTER && is_loader_there())
		leaving = true;
}

static void on_reset(void)
{
	leaving = true;
}

/* The interrupt above is enough on a console, but Dolphin only shows the button as down. It must have been up before: whoever pressed Reset to get here may still hold it, and after some loaders Dolphin shows it as down for ever. */
int eng_wants_to_leave(void)
{
	static bool was_up;
	bool down = SYS_ResetButtonDown();
	was_up |= !down;
	return leaving || (down && was_up);
}

static u32 answered; /* one bit for each controller that did, since the last picture */
static u32 pressed[4]; /* buttons that went down since then */

/* A slow picture can take longer than a quick press. So this looks each time the TV has shown a picture, whatever the game is doing. */
static void look_at_controllers(u32 retrace)
{
	static u32 before[4];
	(void)retrace;
	answered |= PAD_ScanPads();
	for (int port = 0; port < 4; port++) {
		u32 now = PAD_ButtonsHeld(port);
		pressed[port] |= now & ~before[port];
		before[port] = now;
	}
}

void pads_start(void)
{
	PAD_Init();
	SYS_SetResetCallback(on_reset);
}

void eng_pads(Pad pads[4])
{
	/* Whether it also looks between two pictures. Not before the first answer: in development that one is told to the Mac, which is impossible while interrupts are off. */
	static bool listening;
	if (!listening)
		look_at_controllers(0);
	u32 level = IRQ_Disable();
	if (listening) {
		look_at_controllers(0); /* once more, so that nothing is older than it has to be */
	} else if (answered) {
		listening = true;
		VIDEO_SetPostRetraceCallback(look_at_controllers);
	}
	for (int port = 0; port < 4; port++) {
		pads[port] = (Pad){
		    .connected = (answered >> port) & 1,
		    .held = PAD_ButtonsHeld(port),
		    .pressed = pressed[port],
		    .x = PAD_StickX(port),
		    .y = PAD_StickY(port),
		    .cx = PAD_SubStickX(port),
		    .cy = PAD_SubStickY(port),
		    .l = PAD_TriggerL(port),
		    .r = PAD_TriggerR(port),
		};
		pressed[port] = 0;
	}
	answered = 0;
	IRQ_Restore(level);
	look_for_the_way_back();
}

void eng_motor(int port, int on)
{
	PAD_ControlMotor(port, on ? PAD_MOTOR_RUMBLE : PAD_MOTOR_STOP);
}

void eng_quit(void)
{
	for (int port = 0; port < 4; port++)
		PAD_ControlMotor(port, PAD_MOTOR_STOP_HARD);
	sound_stop();
	jobs_finish_writing();
	if (is_loader_there())
		jump_to_loader();
	exit(0);
}

/* What was never used, and what was used and given back. */
uint32_t eng_memory_left(void)
{
	u32 never = (u32)SYS_GetArenaHi() - (u32)SYS_GetArenaLo();
	return never + (u32)mallinfo().fordblks;
}

void *eng_memory(uint32_t bytes, uint32_t align)
{
	if (align < 8)
		align = 8;
	if (align < FOR_CHIPS && bytes >= LARGE_ENOUGH)
		align = FOR_CHIPS;
	return memalign(align, bytes);
}

void eng_free(void *memory)
{
	free(memory);
}
