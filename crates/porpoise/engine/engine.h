/* What the engine offers to the Rust code. Only the C files include libogc2 headers. Never return a struct by value across this border: C and Rust do that differently on this chip, and the values come out wrong. Fill in what a pointer points at instead. */
#ifndef ENGINE_H
#define ENGINE_H
#include <stdint.h>

/* ---- the TV: video.c ---- */

void eng_frame_begin(void);
/* Marks where the update of a frame starts and ends, and where its drawing starts. */
void eng_frame_update(int begin);
void eng_frame_draw(void);
/* Copies the finished frame to memory, and clears the next one to `background`. The chip may still be drawing afterwards. */
void eng_frame_end(uint32_t background);
/* Waits until the chip is done with the last frame, and shows it at the TV's next frame. */
void eng_frame_show(void);

/* How long the last frame took, in microseconds. `draw` is the processor's part of the drawing. `gpu` counts from the first command until everything is drawn, so it includes time in which the chip waits for the processor. */
typedef struct {
	uint32_t update, draw, gpu;
	uint32_t wait; /* the processor waited this long for the chip */
	uint32_t shown; /* frames of the TV until this one was seen: 1 when nothing was missed */
	uint32_t count; /* frames since the start */
} FrameTimes;

void eng_frame_times(FrameTimes *times);
/* Returns how many frames the TV shows in a second, 50 or 60. `shown` gets the number of frames that it showed since the last call. */
int eng_tv(int *shown);
uint64_t eng_microseconds(void);

/* ---- drawing: gfx.c ---- */

enum { BLEND_NORMAL, BLEND_GLOW, BLEND_SOLID };

typedef struct {
	const void *pixels;
	uint16_t width, height;
	uint8_t format, repeat, smooth, mip_levels;
	int8_t lod_bias; /* mipmaps, in tenths of a level: a higher number keeps the sharper levels for longer */
	uint8_t anisotropy; /* anisotropic filtering, 0 to 2 */
	uint8_t nearest_mipmap; /* uses the nearest mipmap level, and does not blend two */
	uint8_t unused;
} Texture;

/* A corner of a flat rectangle. The position is in sixteenths of a pixel, and 32768 in `u` and `v` is the whole texture. Each rectangle has four. */
typedef struct {
	int16_t x, y;
	uint32_t color;
	uint16_t u, v;
} Corner;

void eng_flat(const Texture *texture, const Corner *corners, int count, int blend);
/* Sets the width of the drawing area. It always fills the screen, so a wide TV stretches it. */
void eng_page(float width);
/* While `on` is 1, flat drawing only shows where nothing with depth was drawn. */
void eng_draw_behind(int on);

/* The frame drawn so far, kept in memory of this size, and drawn again. `share` is its opacity, 0 to 255. */
uint32_t eng_picture_bytes(void);
void eng_keep_picture(void *pixels);
void eng_show_picture(const void *pixels, int share);

/* A model is drawn from display lists that were made beforehand. `kind` says what each vertex has besides its position. */
enum { PART_NORMALS = 1, PART_COLORS = 2, PART_TEXTURE = 4, PART_NUMBERED = 8, PART_NUMBERED_NORMALS = 16 };

/* With PART_NUMBERED, a vertex names its position and color by index in these tables. With PART_NUMBERED_NORMALS, also its normal, for models that change shape. */
typedef struct {
	const Texture *texture;
	const int16_t (*places)[3];
	const int8_t (*normals)[3];
	const uint32_t *palette;
	uint32_t color;
	uint32_t kind;
} Part;

/* A piece of a display list. */
typedef struct {
	const void *list;
	uint32_t bytes;
} Run;

/* How a model looks in one draw. DEPTH_LOOK_ONLY tests the depth and does not write it. DEPTH_HIDDEN draws only where something is in front. */
enum { DEPTH_OFF, DEPTH_ON, DEPTH_LOOK_ONLY, DEPTH_HIDDEN };

typedef struct {
	uint32_t tint;
	uint32_t highlight; /* a color to mix in. Its alpha is how much of it */
	const Texture *environment; /* the environment map for reflections, or NULL */
	/* The blurred environment map, or NULL. With this one, the alpha of each color is its gloss, and `reflection` and the color of `tint` are ignored. */
	const Texture *dull;
	uint32_t reflection;
	int32_t blend, depth;
} Look;

/* `place` is in camera coordinates. */
typedef struct {
	float place[3];
	uint32_t color;
} Lamp;

enum { MOST_LAMPS = 3 };

void eng_space(const float projection[4][4], const Lamp *lamps, int count, uint32_t ambient);
void eng_fog(float start, float end, float near, float far, uint32_t color);
void eng_model(const float place[3][4], const float normals[3][4], const Look *look);
void eng_part(const Part *part, const Run *runs, int count);
/* An image that stands in the 3D world. Its corners are in camera coordinates. */
void eng_board(const float corners[4][3], const uint16_t part[4], const Texture *texture, uint32_t tint, int blend);

/* Writes data from the processor's cache to main memory. Call it before the graphics chip reads something new. */
void eng_flush(void *memory, uint32_t bytes);
/* Waits until the graphics chip has drawn everything. Call it before freeing something that it may still read. */
void eng_wait_graphics(void);

/* Three numbers for each position, and three for each normal. */
typedef struct {
	const int16_t *places;
	const int8_t *normals;
} Pose;

/* Writes a shape between two poses, and sends it to main memory. `part` is the share of the second pose, of 256. The targets start at a multiple of 32, and the rest of their last 32 bytes becomes zero. */
void eng_pose(const Pose *a, const Pose *b, int part, int16_t *places, int place_count, int8_t *normals, int normal_count);
/* Moves points by a matrix, in place. */
void eng_points(const float matrix[3][4], float (*points)[3], int count);

/* Call it when `porpoise::gx` has changed what each vertex has, so that the next drawing of the engine sends its own again. */
void eng_gx_inputs(void);
/* Sets everything back that `porpoise::gx` may have changed. */
void eng_gx_end(void);
/* Waits for the chip, and returns how many pixels passed the depth test since GX_ClearPixMetric. */
uint32_t eng_pixels(void);

/* ---- controllers and memory: machine.c ---- */

typedef struct {
	int32_t connected, held;
	int32_t pressed; /* went down since the last frame, also when it is up again */
	int8_t x, y, cx, cy;
	uint8_t l, r;
} Pad;

void eng_pads(Pad pads[4]);
void eng_motor(int port, int on);
/* Starts another program from the disc. With `back_buttons`, holding START and Z there counts as Reset. Returns only when there is none with that name. */
int eng_start_program(const char *path, int back_buttons);
/* The path of the program that ran before this one, or an empty text. */
const char *eng_last_program(void);
void *eng_memory(uint32_t bytes, uint32_t align);
void eng_free(void *memory);

/* Runs `work` in a thread that gets the processor while the game waits. Returns `false`, and does nothing, without memory for one. */
bool eng_background(void (*work)(void *), void *with);
uint32_t eng_memory_left(void);

/* ---- the Reset button, and the end of the program: reset.c ---- */

/* Returns 1 once after the player pressed Reset, or held START and Z in a program that a launcher started. Call it in each frame: two seconds after a press without a call, the engine ends the program. */
int eng_reset_was_pressed(void);
/* Ends the program, after everything is written. When a launcher started it, the launcher comes back. */
_Noreturn void eng_quit(void);

/* ---- sound: sound.c, and chip.c for the mixing. A volume of 32768 is the volume of the file ---- */

#define VOICES 64

/* One channel of packed sound (ADPCM): 14 samples in 8 bytes. */
typedef struct {
	const uint8_t *packed;
	const int16_t *guesses; /* ADPCM coefficients: 8 pairs, where 2048 is 1.0 */
	int16_t before[2]; /* the two samples before `loop_start`, the newest first */
} SoundChannel;

typedef struct {
	int32_t voice;
	int32_t left, right; /* 32768 is the volume of the file. A negative volume inverts the phase, which a surround receiver plays from behind */
	uint32_t pitch; /* 65536 is 48000 samples a second */
	int32_t length; /* samples */
	int32_t loop_start; /* in samples, or -1 for a sound that does not loop */
	int32_t channels; /* 1, or 2 for left and right */
	SoundChannel channel[2];
	/* The fields below may be 0. */
	uint32_t place[2]; /* the address of the samples in sound memory. If it is 0, the samples are in main memory, at `packed` */
	int32_t plain; /* 1 for 16-bit samples, 0 for packed ones. Plain samples must be in sound memory */
	int32_t low_pass; /* the frequency in Hz above which the sound gets quieter. 0 turns the filter off */
	int32_t echo; /* the volume of the echo. 32768 is the volume of the file */
	int32_t wait; /* milliseconds until it starts */
	int32_t is_music; /* 1 for music, which `eng_all_sounds` does not change */
	int32_t track; /* the number of a track, from 1. Its samples come while it plays */
	int32_t cost; /* the steps that the sound chip needs for one block of this sound */
	int32_t is_paused;
} Start;

/* New settings for a voice that plays. They change gradually within one block, so there is no click. */
typedef struct {
	int32_t voice, left, right, echo;
	uint32_t pitch;
	int32_t low_pass, cost;
} VoiceChange;

/* Starts all sounds at the same moment. A voice that still plays fades first. */
void eng_play(const Start *starts, int count);
void eng_voice_stop(int voice);
int eng_voice_busy(int voice);
void eng_voice_change(const VoiceChange *change);
/* Fades a voice out and keeps its position in the sound, or fades it in from there. */
void eng_voice_pause(int voice, int paused);
/* With 1, both speakers play the same. The default is the player's choice in the console's menu. */
void eng_sound_mono(int mono);
int eng_sound_is_mono(void);
/* Sets the volume of all sounds except music, and their low-pass in Hz. 0 turns the filter off. */
void eng_all_sounds(int volume, int low_pass);
/* Returns the longest time that the sound chip needed for a block since the last call, in thousandths of the time of a block. */
int eng_sound_chip_load(void);
/* Returns how many steps of the chip's program are left for voices in each block. The number follows how long the chip really takes. */
int eng_sound_chip_room(void);
/* Returns how many sounds did not play since the start, because sound memory was full. */
int eng_sound_without_room(void);

/* Sound memory (ARAM), 16 MB that the processor cannot read directly: sound_memory.c. */
/* Returns the address of `bytes` free bytes, or 0 if there is no room. */
uint32_t eng_sound_memory_take(uint32_t bytes);
/* Frees the memory at `place`, and stops the voices that play it. */
void eng_sound_memory_give(uint32_t place);
/* Copies samples to `place` and waits until the copy is complete. `data` and `bytes` must be multiples of 32. */
void eng_sound_memory_write(uint32_t place, const void *data, uint32_t bytes);
uint32_t eng_sound_memory_left(void);

/* A track plays packed music while the caller still reads it: tracks.c. Each side has a ring of TRACK_PACKS packs in sound memory. A pack has 14 samples. */
#define TRACKS 4
#define TRACK_PACKS 8192 /* 2.4 seconds at 48,000 samples a second */
/* Returns the number of the new track, from 1, or 0 if all are open. Track 1 uses the voice VOICES - TRACKS, track 2 the next one. */
int eng_track_open(const int16_t *guesses, int rate);
void eng_track_close(int track);
/* Returns how many packs `eng_track_push` can take. */
int eng_track_free_packs(int track);
/* Each pack is 8 bytes for the left side and 8 for the right. */
void eng_track_push(int track, const uint8_t *packs, int count);
/* Marks the end of the music. Needs 40 free packs, because it adds silence. */
void eng_track_finish(int track);
int eng_track_waiting(int track); /* packs that did not play yet */
int eng_track_gaps(int track); /* blocks that were silent, because too few samples were pushed */
/* Returns how many blocks of sound were not ready in time. The sound fades out and in at each. */
int eng_sound_late(void);
/* Output restarts and missed replies from the sound chip since the program started. */
uint32_t eng_sound_restarts(void);
uint32_t eng_sound_replies(void);
uint32_t eng_sound_reloads(void);
uint32_t eng_sound_unfinished(void);
int eng_sound_unfinished_voice(void);

/* One stream of samples that the game makes while they play: stream.c. */
void eng_stream_open(int rate);
void eng_stream_close(void);
/* How many pairs of samples fit now. */
int eng_stream_free_samples(void);
void eng_stream_push(const int16_t *samples, int count);
void eng_stream_finish(void);
uint32_t eng_stream_samples_played(void); /* pairs, since it was opened */
int eng_stream_waiting(void);
void eng_stream_pause(int paused);
void eng_stream_volume(int volume);

/* ---- the save on the memory card: save.c. Results are SAVE_ values ---- */

enum { SAVE_READY, SAVE_NONE_YET, SAVE_NO_CARD, SAVE_FULL, SAVE_DAMAGED, SAVE_WRONG_DEVICE, SAVE_FAILED, SAVE_BUSY, SAVE_UNREAD };

/* Waits for the card. The caller frees `out`. */
int eng_card_read(const char *file, void **out, uint32_t *bytes);
/* Returns at once. Ask eng_card_state for the result. During another write, the new data waits, and replaces data that waits already. Without `anyway`, a damaged save and a save that this program has not read stay as they are. */
void eng_card_write(
    const char *file, const char *title, const void *icon, const void *data, uint32_t bytes, int anyway);
int eng_card_state(void);
/* Waits until the last eng_card_write is done. */
void eng_card_finish(void);
/* What was read last is no save that this program understands, so it counts as damaged. */
void eng_card_reject(void);

/* Why a read from the disc waits, if one does: disc.c. */
enum { DISC_FINE, DISC_LID_OPEN, DISC_MISSING, DISC_WRONG, DISC_UNREADABLE };

int eng_disc_trouble(void);

/* ---- work in the background: jobs.c. Results are JOB_ values ---- */

enum { JOB_FINE, JOB_NO_CARD, JOB_NOT_FOUND, JOB_FAILED, JOB_STORAGE_FULL, JOB_ALREADY_EXISTS, JOB_NO_NETWORK, JOB_BUSY };

enum { FILE_READ, FILE_LIST, FILE_WRITE, FILE_READ_PART };

enum { CARD_WORK_LIST, CARD_WORK_COPY, CARD_WORK_DELETE };

typedef struct Job Job;

/* Names the game's own folder on an SD card: files.c. Call it before the first file job. */
void eng_name_game(const char *name);
/* Files on an SD card or a disc: files.c. For FILE_READ_PART, `data` is two numbers: the first byte, and how many. */
Job *eng_file_start(int work, const char *path, const void *data, uint32_t bytes);
/* Whole memory cards: cards.c. `what` is the slot, A or B. To copy or delete a file, its game code, company code and name follow. */
Job *eng_card_start(int work, const char *what);
/* Fetches a page from the network: net.c. */
Job *eng_fetch_start(const char *address);
/* The number of jobs that still run, also those that the game has dropped. */
int eng_busy_jobs(void);

int eng_file_state(Job *job, const void **data, uint32_t *bytes);
/* Frees the job. If it is still busy, it frees itself at its end. */
void eng_file_end(Job *job);

/* ---- a web server: net.c ---- */

enum { NETWORK_LOOKING, NETWORK_READY, NETWORK_MISSING };

void eng_server_open(int port);
void eng_server_close(void);
int eng_server_state(void);
const char *eng_server_address(void);
/* Returns each request of a browser once, or NULL. */
const char *eng_server_request(void);
void eng_server_respond(const void *data, uint32_t bytes);

/* ---- when the game crashes: trouble.c ---- */

_Noreturn void eng_stop(const char *message, const char *file, int line);
/* Runs `work`. Returns 0 when it crashed, with the reason in `problem`. A release cannot come back from a crash. */
int eng_try(void (*work)(void *), void *with, char *problem, int size);
/* Call it now and then during work that takes longer than two seconds, or gcdev reports an endless loop. Only in a development build. */
void eng_still_alive(void);

/* ---- for development: development.c ---- */

/* Adds a line to the log. */
void eng_say(const char *line);
/* Returns the table of scenes of new code from the Mac, once, or NULL. `fresh` is not 0 when the types changed, so the scene must start again. */
const void *eng_new_code(int *fresh);
/* The last line of text from the Mac, or an empty one. */
const char *eng_note(void);
/* A setting from the Mac. Returns 0 when it has no value. */
int eng_argument(const char *key, char *out, int size);
/* A moment that a script on the Mac can wait for. */
void eng_mark(const char *name);
void eng_count(const char *name, int value);
void eng_zone(const char *name, int begin);
/* Everything that was drawn since the last call has this name in the profile. */
void eng_gpu_pass(const char *name);
#endif
