/* What the engine offers to the Rust kit. Everything that needs a libogc2 header lives behind this file, and nothing else does. */
#ifndef ENGINE_H
#define ENGINE_H
#include <stdint.h>

/* ---- the television ---- */
/* Nothing here hands back a struct: C and Rust do not agree on how that is done on this chip. */
void eng_frame_begin(void);
void eng_frame_end(uint32_t background);                       /* hands the picture over, and waits for the TV */
int  eng_tv(int *shown);                                       /* 50 or 60, and how many pictures the TV showed since the last call */
uint64_t eng_microseconds(void);

/* ---- flat drawing: corners in sixteenths of a pixel, four for each rectangle ---- */
typedef struct { int16_t x, y; uint32_t colour; uint16_t u, v; } Corner;
typedef struct { const void *pixels; uint16_t width, height; uint8_t format, repeat, smooth, levels; } Texture;
enum { BLEND_NORMAL, BLEND_GLOW, BLEND_SOLID };
void eng_flat(const Texture *texture, const Corner *corners, int count, int blend);

/* ---- models: lists of commands made beforehand ---- */
enum { PART_NORMALS = 1, PART_COLOURS = 2, PART_TEXTURE = 4 };
typedef struct { const void *list; uint32_t bytes; const Texture *texture; uint32_t colour; uint32_t kind; } Part;
typedef struct { float direction[3]; uint32_t colour, ambient; } Light;   /* the direction is already seen from the camera */
void eng_space(const float projection[4][4], const Light *light);
void eng_fog(float start, float end, float near, float far, uint32_t colour);
void eng_board(const float corners[4][3], const uint16_t part[4], const Texture *texture, uint32_t tint, int blend);   /* a picture that stands in the world */
void eng_parts(const float place[3][4], const float normals[3][4], const Part *parts, int count, uint32_t tint, int blend);
void eng_flush(void *memory, uint32_t bytes);                   /* after writing something that the graphics chip will read */
void eng_wait_graphics(void);                                  /* before freeing something that it may still be reading */

/* ---- controllers ---- */
typedef struct { int32_t connected, held; int8_t x, y, cx, cy; uint8_t l, r; } Pad;
void eng_pads(Pad pads[4]);
void eng_motor(int port, int on);

/* ---- sound: signed 16-bit samples, a multiple of 32 bytes at an address that is one too ---- */
void eng_play(int voice, const void *samples, uint32_t bytes, int rate, int left, int right, int forever);
void eng_voice_volume(int voice, int left, int right);
void eng_voice_pause(int voice, int paused);
void eng_voice_stop(int voice);
int  eng_voice_busy(int voice);

/* ---- the memory card, answers as in kit/src/save.rs ---- */
int  eng_card_read(const char *file, void **out, uint32_t *bytes);   /* waits; free what comes out */
void eng_card_write(const char *file, const char *title, const void *icon, const void *data, uint32_t bytes, int anyway);
int  eng_card_state(void);

void eng_stream_open(int rate);
void eng_stream_close(void);
int  eng_stream_room(void);
void eng_stream_push(const int16_t *samples, int count);
void eng_stream_pause(int paused);
void eng_stream_volume(int volume);

/* ---- being a web page ---- */
void eng_site_open(int port);
void eng_site_close(void);
int  eng_site_state(void);                                      /* 0 looking for a network, 1 ready, 2 there is none */
const char *eng_site_address(void);
const char *eng_site_visit(void);                              /* what a browser asked, once, or nothing */
void eng_site_answer(const void *data, uint32_t bytes);

/* ---- work beside the game: 0 reads a file, 1 a folder, 2 writes, 3 reads a part, 10 to 12 for whole memory cards, 20 fetches from the network. Answers as in kit/src/files.rs ---- */
typedef struct Job Job;
Job *eng_file_start(int kind, const char *path, const void *data, uint32_t bytes);
int  eng_file_state(Job *job, const void **data, uint32_t *bytes);
void eng_file_end(Job *job);                                   /* fine while it is still busy */
Job *eng_card_start(int kind, const char *what);               /* 10 lists a card, 11 copies a file, 12 deletes one */
Job *eng_fetch_start(const char *address);

/* ---- when something goes wrong ---- */
_Noreturn void eng_stop(const char *message, const char *file, int line);
int  eng_try(void (*work)(void *), void *with, char *problem, int size);  /* 0 if it broke: only development builds can come back from that */
void eng_say(const char *line);                                /* to the log */

/* ---- development only ---- */
const void *eng_new_code(int *fresh);                          /* a new table of scenes, once, after the Mac sent one */
const char *eng_note(void);                                    /* a line from the Mac, or an empty one */
void eng_count(const char *name, int value);
void eng_zone(const char *name, int begin);
void *eng_memory(uint32_t bytes, uint32_t align);
void eng_free(void *memory);
int  eng_argument(const char *key, char *out, int size);
#endif
