/* Controllers and memory. */
#include "internal.h"
#include <malloc.h>
#include <stdlib.h>

#define CHIP_ALIGN 32 /* the graphics and sound chips only read from addresses that are a multiple of this */
#define SMALLEST_FOR_CHIPS 1024 /* data of this many bytes may be meant for a chip */

static u32 answered_since_last_frame; /* one bit for each controller */
volatile u32 pads_seen;
static u32 pressed[4]; /* buttons that went down since the last frame */

/* Runs in an interrupt after each frame of the TV. A press can be shorter than a slow frame of the game, and would be lost otherwise. */
static void look_at_controllers(u32 retrace)
{
	static u32 before[4];
	(void)retrace;
	u32 answered = PAD_ScanPads();
	answered_since_last_frame |= answered;
	for (int port = 0; port < 4; port++) {
		u32 now = PAD_ButtonsHeld(port);
		pressed[port] |= now & ~before[port];
		before[port] = now;
	}
	pads_seen |= answered;
}

void pads_start(void)
{
	PAD_Init();
}

void eng_pads(Pad pads[4])
{
	/* Whether the interrupt reads the controllers too. That starts after the first answer: in development, gcdev reports the first answer over the network, which is impossible while interrupts are off. */
	static bool listening;
	if (!listening)
		look_at_controllers(0);
	u32 level = IRQ_Disable();
	if (listening) {
		look_at_controllers(0); /* once more, for the newest state */
	} else if (answered_since_last_frame) {
		listening = true;
		VIDEO_SetPostRetraceCallback(look_at_controllers);
	}
	for (int port = 0; port < 4; port++) {
		pads[port] = (Pad){
		    .connected = (answered_since_last_frame >> port) & 1,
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
	answered_since_last_frame = 0;
	IRQ_Restore(level);
}

void eng_motor(int port, int on)
{
	PAD_ControlMotor(port, on ? PAD_MOTOR_RUMBLE : PAD_MOTOR_STOP);
}

/* Memory that was never used, and memory that was freed. */
uint32_t eng_memory_left(void)
{
	u32 never = (u32)SYS_GetArenaHi() - (u32)SYS_GetArenaLo();
	return never + (u32)mallinfo().fordblks;
}

void *eng_memory(uint32_t bytes, uint32_t align)
{
	if (align < 8)
		align = 8;
	if (align < CHIP_ALIGN && bytes >= SMALLEST_FOR_CHIPS)
		align = CHIP_ALIGN;
	return memalign(align, bytes);
}

void eng_free(void *memory)
{
	free(memory);
}
