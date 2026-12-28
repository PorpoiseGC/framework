/* Controllers and memory. */
#include "internal.h"
#include <malloc.h>
#include <stdlib.h>

#define FOR_CHIPS 32 /* the graphics and sound chips only read from addresses that are a multiple of this */
#define LARGE_ENOUGH 1024 /* things of this size may be meant for a chip */

void eng_pads(Pad pads[4])
{
	u32 answered = PAD_ScanPads();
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
	exit(0);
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
