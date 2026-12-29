/* What the engine offers to the Rust code. Everything that needs a libogc2 header lives behind this file, and nothing else does. Nothing here hands back a struct: C and Rust do not agree on how that is done on this chip. */
#ifndef ENGINE_H
#define ENGINE_H
#include <stdint.h>

/* ---- the television: video.c ---- */

void eng_frame_begin(void);
/* Hands the picture over, and waits for the TV. */
void eng_frame_end(uint32_t background);
/* 50 or 60, and in `shown` how many pictures the TV showed since the last call. */
int eng_tv(int *shown);
uint64_t eng_microseconds(void);

/* ---- drawing: gfx.c ---- */

enum { BLEND_NORMAL, BLEND_GLOW, BLEND_SOLID };

typedef struct {
	const void *pixels;
	uint16_t width, height;
	uint8_t format, repeat, smooth, mip_levels;
	int8_t lod_bias; /* tenths of a level: how much later the smaller copies are used */
	uint8_t anisotropy; /* 0 to 2: how much work goes into surfaces that are seen from the side */
	uint8_t nearest_mipmap; /* takes the nearest smaller copy and mixes no two */
	uint8_t unused;
} Texture;

/* Flat drawing: places in sixteenths of a pixel, four corners for each rectangle. */
typedef struct {
	int16_t x, y;
	uint32_t color;
	uint16_t u, v;
} Corner;

void eng_flat(const Texture *texture, const Corner *corners, int count, int blend);
/* How wide the page is from here on, always for the whole screen. A wide TV stretches it. */
void eng_page(float width);
/* While this is on, flat drawing only shows where nothing with depth was drawn. */
void eng_draw_behind(int on);

/* The picture so far, kept in memory of this size, and shown again: `share` of 255 is all of it. */
uint32_t eng_picture_bytes(void);
void eng_keep_picture(void *pixels);
void eng_show_picture(const void *pixels, int share);

/* Models are lists of commands made beforehand. `kind` says what each corner carries besides its place. */
enum { PART_NORMALS = 1, PART_COLORS = 2, PART_TEXTURE = 4, PART_NUMBERED = 8, PART_NUMBERED_NORMALS = 16 };

/* With PART_NUMBERED, corners name their place and their color by number, in these tables. Shapes that bend also name the way they face. */
typedef struct {
	const Texture *texture;
	const int16_t (*places)[3];
	const int8_t (*normals)[3];
	const uint32_t *palette;
	uint32_t color;
	uint32_t kind;
} Part;

/* A piece of a list. */
typedef struct {
	const void *list;
	uint32_t bytes;
} Run;

/* How a model looks this time. DEPTH_HIDDEN draws only where something is in front. */
enum { DEPTH_OFF, DEPTH_ON, DEPTH_LOOK_ONLY, DEPTH_HIDDEN };

typedef struct {
	uint32_t tint;
	uint32_t highlight; /* a color to mix in, as much as it is solid */
	const Texture *environment; /* what shines on it, or nothing */
	const Texture *
	    dull; /* the same out of focus. With this one, each color says how glossy it is, and `reflection` and the color of the tint count for nothing */
	uint32_t reflection;
	int32_t blend, depth;
} Look;

/* The place is already seen from the camera. */
typedef struct {
	float place[3];
	uint32_t color;
} Lamp;

enum { MOST_LAMPS = 3 };

void eng_space(const float projection[4][4], const Lamp *lamps, int count, uint32_t ambient);
void eng_fog(float start, float end, float near, float far, uint32_t color);
void eng_model(const float place[3][4], const float normals[3][4], const Look *look);
void eng_part(const Part *part, const Run *runs, int count);
/* A picture that stands in the world. Its corners are already seen from the camera. */
void eng_board(const float corners[4][3], const uint16_t part[4], const Texture *texture, uint32_t tint, int blend);

/* After writing something that the graphics chip will read. */
void eng_flush(void *memory, uint32_t bytes);
/* Before freeing something that it may still be reading. */
void eng_wait_graphics(void);

/* ---- controllers and memory: machine.c ---- */

typedef struct {
	int32_t connected, held;
	int32_t pressed; /* went down since the last picture, also when it is up again */
	int8_t x, y, cx, cy;
	uint8_t l, r;
} Pad;

void eng_pads(Pad pads[4]);
void eng_motor(int port, int on);
/* Somebody pressed the console's Reset button, or held START and Z to go back to the launcher. */
int eng_wants_to_leave(void);
/* Back to where the program was started from. */
void eng_quit(void);
/* Another program on the disc. It only comes back when there is none with that name. */
int eng_start_program(const char *path);
/* The one that ran before this program, or nothing. */
const char *eng_last_program(void);
void *eng_memory(uint32_t bytes, uint32_t align);
void eng_free(void *memory);
uint32_t eng_memory_left(void);

/* ---- sound: sound.c, and mixer.c for how it is made. For volumes, 32768 is as loud as in the file ---- */

#define VOICES 16

/* One channel, packed: 14 samples in 8 bytes. */
typedef struct {
	const uint8_t *packed;
	const int16_t *guesses; /* eight pairs of factors, of 2048, for the two samples before */
	int16_t before[2]; /* those two at `loop_start`, the newest first */
} SoundChannel;

typedef struct {
	int32_t voice;
	int32_t left, right;
	uint32_t pitch; /* 65536 is 48000 samples a second */
	int32_t length; /* samples */
	int32_t loop_start; /* -1: it is played once */
	int32_t channels; /* 1, or 2 for left and right */
	SoundChannel channel[2];
} Start;

/* All begin at the same moment. */
void eng_play(const Start *starts, int count);
void eng_voice_volume(int voice, int left, int right);
void eng_voice_stop(int voice);
int eng_voice_busy(int voice);
/* How often a block of sound was not ready in time. */
int eng_sound_late(void);

/* One stream of samples that are made while they are heard: stream.c. */
void eng_stream_open(int rate);
void eng_stream_close(void);
/* How many pairs fit now. */
int eng_stream_free_samples(void);
void eng_stream_push(const int16_t *samples, int count);
void eng_stream_finish(void);
uint32_t eng_stream_samples_played(void); /* pairs, since it was opened */
int eng_stream_waiting(void);
void eng_stream_pause(int paused);
void eng_stream_volume(int volume);

/* ---- the save on the memory card: save.c. Answers are in the order of SAVE_ ---- */

enum { SAVE_READY, SAVE_NONE_YET, SAVE_NO_CARD, SAVE_FULL, SAVE_DAMAGED, SAVE_WRONG_DEVICE, SAVE_FAILED, SAVE_BUSY, SAVE_UNREAD };

/* Waits for the card. Free what comes out. */
int eng_card_read(const char *file, void **out, uint32_t *bytes);
/* Comes back at once; ask eng_card_state how it goes. A damaged save and one that this program has not read stay as they are, unless `anyway` is given. */
void eng_card_write(
    const char *file, const char *title, const void *icon, const void *data, uint32_t bytes, int anyway);
int eng_card_state(void);
/* Waits until what was started is written. */
void eng_card_finish(void);
/* What was read last is no save that this program understands, so it counts as damaged. */
void eng_card_reject(void);

/* Why a read from the disc waits, if one does: disc.c. */
enum { DISC_FINE, DISC_LID_OPEN, DISC_MISSING, DISC_WRONG, DISC_UNREADABLE };

int eng_disc_trouble(void);

/* ---- work beside the game: jobs.c. Answers are in the order of JOB_ ---- */

enum { JOB_FINE, JOB_NO_CARD, JOB_NOT_FOUND, JOB_FAILED, JOB_STORAGE_FULL, JOB_ALREADY_EXISTS, JOB_BUSY };

enum { FILE_READ, FILE_LIST, FILE_WRITE, FILE_READ_PART };

enum { CARD_WORK_LIST, CARD_WORK_COPY, CARD_WORK_DELETE };

typedef struct Job Job;

/* Files on an SD card: files.c. For FILE_READ_PART the data are two numbers: from where, and how many bytes. */
Job *eng_file_start(int work, const char *path, const void *data, uint32_t bytes);
/* Whole memory cards: cards.c. `what` is the slot, A or B, and for one file also its game, company and name. */
Job *eng_card_start(int work, const char *what);
/* A page from the network: net.c. */
Job *eng_fetch_start(const char *address);
/* How much work is not done yet, also when nobody wants the answer any more. */
int eng_busy_jobs(void);

int eng_file_state(Job *job, const void **data, uint32_t *bytes);
/* Fine while it is still busy. */
void eng_file_end(Job *job);

/* ---- being a web page: net.c ---- */

enum { NETWORK_LOOKING, NETWORK_READY, NETWORK_MISSING };

void eng_server_open(int port);
void eng_server_close(void);
int eng_server_state(void);
const char *eng_server_address(void);
/* What a browser asked, once, or nothing. */
const char *eng_server_request(void);
void eng_server_respond(const void *data, uint32_t bytes);

/* ---- when something goes wrong: trouble.c ---- */

_Noreturn void eng_stop(const char *message, const char *file, int line);
/* 0 if the work broke, with the reason in `problem`. Only development builds can come back from that. */
int eng_try(void (*work)(void *), void *with, char *problem, int size);
/* For work that takes longer than two seconds, now and then: it is not stuck. Only in a development build. */
void eng_still_alive(void);

/* ---- for development: development.c ---- */

/* A line for the log. */
void eng_say(const char *line);
/* A new table of scenes, once, after the Mac sent one. */
const void *eng_new_code(int *fresh);
/* A line from the Mac, or an empty one. */
const char *eng_note(void);
/* A setting from the Mac. */
int eng_argument(const char *key, char *out, int size);
/* A moment that a script on the Mac can wait for. */
void eng_mark(const char *name);
void eng_count(const char *name, int value);
void eng_zone(const char *name, int begin);
#endif
