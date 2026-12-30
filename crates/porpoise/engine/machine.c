/* Controllers and memory. */
#include "internal.h"
#include <malloc.h>
#include <stdlib.h>

#define CHIP_ALIGN 32 /* the graphics and sound chips only read from addresses that are a multiple of this */
#define BACK_BUTTONS (PAD_BUTTON_START | PAD_TRIGGER_Z)
#define FRAMES_TO_HOLD 45
#define SMALLEST_FOR_CHIPS 1024 /* data of this many bytes may be meant for a chip */

static volatile bool leaving;

/* Holding START and Z goes back to the launcher, in every program that a launcher started. */
static void look_for_the_way_back(void)
{
	static int held = FRAMES_TO_HOLD; /* buttons that are down when the program starts do not count */
	bool both = false;
	for (int port = 0; port < 4; port++)
		both |= (PAD_ButtonsHeld(port) & BACK_BUTTONS) == BACK_BUTTONS;
	held = both ? held + 1 : 0;
	if (held == FRAMES_TO_HOLD && is_loader_there())
		leaving = true;
}

static void on_reset(void)
{
	leaving = true;
}

/* On a console, the interrupt is enough. Dolphin only shows the button as down. The button must have been up once, because the player may still hold it from the program before. After some loaders, Dolphin shows it as down for ever. */
int eng_wants_to_leave(void)
{
	static bool was_up;
	bool down = SYS_ResetButtonDown();
	was_up |= !down;
	return leaving || (down && was_up);
}

static u32 answered_since_last_frame; /* one bit for each controller */
static u32 pressed[4]; /* buttons that went down since the last frame */

/* Runs in an interrupt after each frame of the TV. A press can be shorter than a slow frame of the game, and would be lost otherwise. */
static void look_at_controllers(u32 retrace)
{
	static u32 before[4];
	(void)retrace;
	answered_since_last_frame |= PAD_ScanPads();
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
