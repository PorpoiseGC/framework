/* Start-up, and the frames on the TV. */
#include "internal.h"
#include <malloc.h>
#include <string.h>
#include <ogc/lwp_watchdog.h>

#define FIFO_BYTES (256 * 1024)

static GXRModeObj *mode;
static void *screens[2];
static int back;
static uint32_t shown;
volatile uint32_t porpoise_frame; /* scripts watch this, so that a press lasts a number of frames */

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

void VIDEO_SetFramebuffer(void *picture); /* libogc2 has this function, but its headers do not declare it */

/* With some settings, Dolphin keeps the frame only on the graphics card, and writes this purple to memory in its place. */
#define NOT_KEPT 0x01FE01FE

/* Shows a frame in other memory: black, or a copy of the one that is on the TV. It does not wait, so it also works while interrupts are off. */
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

void video_view(void)
{
	GX_SetViewport(0, 0, mode->fbWidth, mode->efbHeight, 0, 1);
	GX_SetScissor(0, 0, mode->fbWidth, mode->efbHeight);
}

static void start_graphics(void)
{
	void *fifo = memalign(32, FIFO_BYTES);
	memset(fifo, 0, FIFO_BYTES);
	GX_Init(fifo, FIFO_BYTES);
	video_view();
	GX_SetDispCopySrc(0, 0, mode->fbWidth, mode->efbHeight);
	GX_SetDispCopyDst(mode->fbWidth, GX_SetDispCopyYScale(GX_GetYScaleFactor(mode->efbHeight, mode->xfbHeight)));
	video_filter(true);
	GX_SetFieldMode(mode->field_rendering, mode->viHeight == 2 * mode->xfbHeight ? GX_ENABLE : GX_DISABLE);
	GX_SetPixelFmt(mode->aa ? GX_PF_RGB565_Z16 : GX_PF_RGB8_Z24, GX_ZC_LINEAR);
	GX_InvVtxCache();
	GX_InvalidateTexAll();
	gfx_start();
}

GXColor color_of(uint32_t c)
{
	return (GXColor){c >> 24, c >> 16, c >> 8, c};
}

void eng_frame_begin(void)
{
	gfx_forget();
}

/* When the parts of a frame began and ended, by the clock. The chip's end comes from an interrupt. */
static struct {
	u64 begin, draw, sent;
	u32 update, sent_update; /* microseconds */
	volatile u64 drawn;
	u32 retrace; /* the frame of the TV that showed the last one */
	bool waits; /* sent to the chip, and not on the TV yet */
	FrameTimes last;
} times;

static void note_drawn(void)
{
	times.drawn = gettime();
}

void eng_frame_update(int begin)
{
	if (begin)
		times.begin = gettime();
	else
		times.update = ticks_to_microsecs(gettime() - times.begin);
}

void eng_frame_draw(void)
{
	times.draw = gettime();
}

void eng_frame_end(uint32_t background)
{
	eng_frame_show();
	gfx_before_copy();
	GX_SetCopyClear(color_of(background), GX_MAX_Z24);
	GX_CopyDisp(screens[back], GX_TRUE);
	gc_gpu("picture");
	times.drawn = 0;
	GX_SetDrawDoneCallback(note_drawn);
	GX_SetDrawDone();
	times.sent = gettime();
	times.sent_update = times.update;
	times.waits = true;
}

/* Waits until the chip has drawn the frame that was sent last, and until the TV shows it. */
void eng_frame_show(void)
{
	if (!times.waits)
		return;
	times.waits = false;
	u64 wait = gettime();
	GX_WaitDrawDone();
	u64 done = gettime();
	times.last.gpu = ticks_to_microsecs((times.drawn ? times.drawn : done) - times.draw);
	times.last.update = times.sent_update;
	times.last.draw = ticks_to_microsecs(times.sent - times.draw);
	times.last.wait = ticks_to_microsecs(done - wait);
	gc_frame();
	say_waiting();
	porpoise_frame++;
	VIDEO_SetNextFramebuffer(screens[back]);
	VIDEO_Flush();
	VIDEO_WaitForFlush(); /* not VIDEO_WaitVSync, which waits one TV frame too long when the TV starts a frame during the flush */
	back ^= 1;
	u32 now = VIDEO_GetRetraceCount();
	times.last.shown = now - times.retrace;
	times.retrace = now;
	times.last.count++;
}

bool video_is_drawing(void)
{
	return times.waits;
}

void eng_frame_times(FrameTimes *out)
{
	*out = times.last;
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
	reset_start();
	porpoise_main(game_patch);
	return 0;
}
