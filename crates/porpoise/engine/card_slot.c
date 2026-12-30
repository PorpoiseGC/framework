/* Opens a memory card, for saves and for whole cards. */
#include "internal.h"

#define FRAMES_TO_WAIT_FOR_CARD 60

s32 card_mount(int slot, void *area, s32 *sector)
{
	static bool ready;
	if (!ready)
		CARD_Init("PORP", "HB");
	ready = true;
	s32 size = 0, error = CARD_ERROR_BUSY;
	for (int i = 0; i < FRAMES_TO_WAIT_FOR_CARD && error == CARD_ERROR_BUSY; i++) {
		error = CARD_ProbeEx(slot, &size, sector);
		if (error == CARD_ERROR_BUSY)
			VIDEO_WaitVSync();
	}
	return error < 0 ? error : CARD_Mount(slot, area, NULL);
}
