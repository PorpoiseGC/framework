/* The log, settings and new code from the Mac, and numbers for the profiler. In a release, most of it does nothing. */
#include "internal.h"
#include <stdio.h>
#include <string.h>

/* ---- the log ---- */

volatile int cards_in_use;
static char waiting[4096];
static size_t used;

void eng_say(const char *line)
{
	size_t length = strlen(line);
	if (used + length + 2 > sizeof waiting)
		return;
	memcpy(waiting + used, line, length);
	used += length;
	waiting[used++] = '\n';
	waiting[used] = 0;
}

void say_waiting(void)
{
	if (cards_in_use || !used)
		return;
	for (char *line = strtok(waiting, "\n"); line; line = strtok(NULL, "\n")) {
#ifdef GCDEV
		printf("%s\n", line);
#else
		SYS_Report("%s\n", line);
#endif
	}
	used = 0;
}

int eng_argument(const char *key, char *out, int size)
{
	(void)key; /* in a release, no setting has a value */
	const char *value = gc_arg(key);
	snprintf(out, (size_t)size, "%s", value ? value : "");
	return value != NULL;
}

/* ---- memory as a console has it ---- */

/* Memory starts full of zeros in Dolphin, and with anything in it on a console. `porpoise check` asks for junk, so that a game that relies on zeros fails. */
void fill_memory_with_junk(void)
{
	if (!gc_arg("junk"))
		return;
	u8 *from = SYS_GetArenaLo();
	size_t bytes = (size_t)((u8 *)SYS_GetArenaHi() - from);
	memset(from, 0xA5, bytes);
	DCFlushRange(from, bytes);
	eng_say("@junk fills the memory");
}

/* ---- new code and numbers ---- */

#ifdef GCDEV
extern vu32 gcdev_new_code, gcdev_fresh;
extern char gcdev_say[];
vu32 porpoise_reloads; /* scripts count these */

const void *eng_new_code(int *fresh)
{
	if (!gcdev_new_code)
		return NULL;
	const void *table = *(const void *const *)gcdev_new_code;
	*fresh = (int)gcdev_fresh;
	gcdev_new_code = 0;
	gcdev_say[0] = 0;
	porpoise_reloads++;
	printf("@gc code live %u\n", (unsigned)porpoise_reloads);
	return table;
}

const char *eng_note(void)
{
	return gcdev_say;
}

void eng_mark(const char *name)
{
	gc_mark(name);
}

void eng_count(const char *name, int value)
{
	gc_count(name, value);
}

void eng_zone(const char *name, int begin)
{
	gc_event(begin ? 'B' : 'E', gc_zone_id(name));
}

void eng_gpu_pass(const char *name)
{
	gc_gpu(name);
}
#else
const void *eng_new_code(int *fresh)
{
	(void)fresh;
	return NULL;
}

const char *eng_note(void)
{
	return "";
}

void eng_mark(const char *name)
{
	(void)name;
}

void eng_count(const char *name, int value)
{
	(void)name;
	(void)value;
}

void eng_zone(const char *name, int begin)
{
	(void)name;
	(void)begin;
}

void eng_gpu_pass(const char *name)
{
	(void)name;
}
#endif
