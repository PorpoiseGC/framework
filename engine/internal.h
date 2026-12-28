/* Shared between the engine's own files. */
#ifndef INTERNAL_H
#define INTERNAL_H
#include <gccore.h>
#include "engine.h"
#include "gcdev.h"

void gfx_start(void);
void gfx_forget(void);                                         /* sends every setting again, for example after somebody else drew */
void gfx_before_copy(void);
void sound_start(void);
extern volatile int cards_in_use;                              /* threads that talk to a card. The log goes over the same wires, and is lost meanwhile */
typedef int Worker(int kind, const char *what, u8 **data, u32 *bytes);
Job *start_other(Worker *work, int kind, const char *what);
void say_waiting(void);
GXColor colour_of(uint32_t rgba);
#endif
