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
GXColor colour_of(uint32_t rgba);
#endif
