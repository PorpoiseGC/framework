/* What saves and whole memory cards share. */
#include "internal.h"

#define PATIENCE 60 /* pictures: a card that was just put in needs a moment */

s32 card_mount(int slot, void *area, s32 *sector)
{
	static bool ready;
	if (!ready)
		CARD_Init("KITG", "HB");
	ready = true;
	s32 size = 0, error = CARD_ERROR_BUSY;
	for (int i = 0; i < PATIENCE && error == CARD_ERROR_BUSY; i++) {
		error = CARD_ProbeEx(slot, &size, sector);
		if (error == CARD_ERROR_BUSY)
			VIDEO_WaitVSync();
	}
	return error < 0 ? error : CARD_Mount(slot, area, NULL);
}
