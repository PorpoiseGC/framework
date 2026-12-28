/* Controllers and memory. */
#include "internal.h"
#include <malloc.h>
#include <stdlib.h>

#define FOR_CHIPS 32 /* the graphics and sound chips only read from addresses that are a multiple of this */
#define BACK_BUTTONS (PAD_BUTTON_START | PAD_TRIGGER_Z)
#define BACK_AFTER 45 /* pictures */
#define LARGE_ENOUGH 1024 /* things of this size may be meant for a chip */

/* Any program that a launcher started goes back to it when START and Z are held, also one that has no way out itself. */
static void look_for_the_way_back(void)
{
	static int held = BACK_AFTER; /* so buttons that were already down when the program began do not count */
	bool both = false;
	for (int port = 0; port < 4; port++)
		both |= (PAD_ButtonsHeld(port) & BACK_BUTTONS) == BACK_BUTTONS;
	held = both ? held + 1 : 0;
	if (held == BACK_AFTER && is_loader_there())
		eng_quit();
}

void eng_pads(Pad pads[4])
{
	u32 answered = PAD_ScanPads();
	look_for_the_way_back();
	for (int port = 0; port < 4; port++) {
		pads[port] = (Pad){
		    .connected = (answered >> port) & 1,
		    .held = PAD_ButtonsHeld(port),
		    .x = PAD_StickX(port),
		    .y = PAD_StickY(port),
		    .cx = PAD_SubStickX(port),
		    .cy = PAD_SubStickY(port),
		    .l = PAD_TriggerL(port),
		    .r = PAD_TriggerR(port),
		};
	}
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
