/* Start-up, the TV picture, and the few settings that last. */
#include "internal.h"
#include <malloc.h>
#include <string.h>
#include <ogc/lwp_watchdog.h>

#define FIFO_BYTES (256 * 1024)

static GXRModeObj *mode;
static void *screens[2];
static int back;
static uint32_t shown;
volatile uint32_t porpoise_frame; /* scripted runs watch this, so that a press lasts a number of frames */

static void start_tv(void)
{
	VIDEO_Init();
	mode = VIDEO_GetPreferredMode(NULL);
	for (int i = 0; i < 2; i++) {
		screens[i] = MEM_K0_TO_K1(SYS_AllocateFramebuffer(mode));
		VIDEO_ClearFrameBuffer(mode, screens[i], COLOR_BLACK);
	}
	VIDEO_Configure(mode);
	VIDEO_SetNextFramebuffer(screens[0]);
	VIDEO_SetBlack(FALSE);
	VIDEO_Flush();
	VIDEO_WaitVSync();
	if (mode->viTVMode & VI_NON_INTERLACE)
		VIDEO_WaitVSync();
	back = 1;
	shown = VIDEO_GetRetraceCount();
}

void VIDEO_SetFramebuffer(void *picture); /* the library has it, and its headers do not say so */

#define NOT_KEPT                                                                                                       \
	0x01FE01FE /* Dolphin writes this purple where the picture should be, when its settings keep pictures only on the graphics card */

/* Shows a picture in other memory, black or a copy of the one that is on the TV. It waits for nothing, so it also works when interrupts are off. */
void video_keep(void *to, u32 bytes, bool copy)
{
	const u32 *from = screens[back ^ 1];
	u32 ours = VIDEO_GetFrameBufferSize(mode) / 4;
	for (u32 i = 0; i < bytes / 4; i++)
		((vu32 *)to)[i] = copy && i < ours && from[i] != NOT_KEPT ? from[i] : COLOR_BLACK;
	VIDEO_SetFramebuffer(to);
}

void video_filter(bool on)
{
	if (on)
		GX_SetCopyFilter(mode->aa, mode->sample_pattern, GX_TRUE, mode->vfilter);
	else
		GX_SetCopyFilter(GX_FALSE, NULL, GX_FALSE, NULL);
}

static void start_graphics(void)
{
	void *fifo = memalign(32, FIFO_BYTES);
	memset(fifo, 0, FIFO_BYTES);
	GX_Init(fifo, FIFO_BYTES);
	GX_SetViewport(0, 0, mode->fbWidth, mode->efbHeight, 0, 1);
	GX_SetScissor(0, 0, mode->fbWidth, mode->efbHeight);
	GX_SetDispCopySrc(0, 0, mode->fbWidth, mode->efbHeight);
	GX_SetDispCopyDst(mode->fbWidth, GX_SetDispCopyYScale(GX_GetYScaleFactor(mode->efbHeight, mode->xfbHeight)));
	video_filter(true);
	GX_SetFieldMode(mode->field_rendering, mode->viHeight == 2 * mode->xfbHeight ? GX_ENABLE : GX_DISABLE);
	GX_SetPixelFmt(mode->aa ? GX_PF_RGB565_Z16 : GX_PF_RGB8_Z24, GX_ZC_LINEAR);
	GX_InvVtxCache();
	GX_InvalidateTexAll();
	gfx_start();
}

GXColor colour_of(uint32_t c)
{
	return (GXColor){c >> 24, c >> 16, c >> 8, c};
}

void eng_frame_begin(void)
{
	gfx_forget();
}

void eng_frame_end(uint32_t background)
{
	gfx_before_copy();
	GX_SetCopyClear(colour_of(background), GX_MAX_Z24);
	GX_CopyDisp(screens[back], GX_TRUE);
	gc_gpu("picture");
	GX_DrawDone();
	gc_frame();
	say_waiting();
	porpoise_frame++;
	VIDEO_SetNextFramebuffer(screens[back]);
	VIDEO_Flush();
	VIDEO_WaitVSync();
	back ^= 1;
}

int eng_tv(int *pictures)
{
	uint32_t now = VIDEO_GetRetraceCount();
	*pictures = (int)(now - shown);
	shown = now;
	return (mode->viTVMode >> 2) == VI_PAL ? 50 : 60;
}

uint64_t eng_microseconds(void)
{
	return ticks_to_microsecs(gettime());
}

extern const void *const game_patch; /* the table of scenes, see entry.c */
void porpoise_main(const void *scenes);

int main(void)
{
	fill_memory_with_junk();
	gc_init();
	start_tv();
	start_graphics();
	pads_start();
	sound_start();
	cards_init();
	porpoise_main(game_patch);
	return 0;
}
