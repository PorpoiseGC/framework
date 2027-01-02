/* Tests `stream.c` on the Mac. `check_stream.py` runs it. */
#include "sound.h"
#include "read_retry.h"
#include <stdio.h>
#include <string.h>

#define PAIRS 480

static int failed;
static int32_t out[PAIRS * 2];

static void check(bool right, const char *what)
{
	printf("%s %s\n", right ? "ok  " : "FAIL", what);
	failed += !right;
}

static void mix(void)
{
	memset(out, 0, sizeof out);
	stream_add(out, PAIRS);
}

int main(void)
{
	unsigned int failures = 0;
	check(retry_read(&failures) && retry_read(&failures) && retry_read(&failures), "a reader may retry three times");
	check(!retry_read(&failures), "a broken card cannot keep a reader busy forever");
	static int16_t line[4096][2];
	for (int i = 0; i < 4096; i++)
		line[i][0] = line[i][1] = (int16_t)(i * 4);
	stream_open(24000);
	stream_push(line[0], 512);
	mix();
	check(out[2 * 100] == 0, "a stream waits until enough was pushed");
	stream_push(line[512], 4096 - 512);
	mix();
	check(out[2 * 100] == 200 && out[2 * 101] == 202, "24000 samples a second become 48000");

	int room = stream_free_samples();
	stream_pause(true);
	mix();
	check(out[2 * 100] == 0 && stream_free_samples() == room, "a paused stream is silent and keeps its place");
	stream_pause(false);
	for (int i = 0; i < 20; i++)
		mix();
	check(out[2 * 100] == 0, "a stream that runs dry is silent");

	stream_open(48000);
	stream_push(line[1], 100);
	mix();
	bool waits = out[2 * 50] == 0;
	stream_finish();
	mix();
	check(waits && out[2 * 99] == 400 && out[2 * 100] == 0 && stream_samples_played() == 100 && stream_waiting() == 1,
	    "a finished stream is heard to its last sample, and says so");
	stream_close();

	stream_open(48000);
	stream_volume(16384);
	stream_push(line[0], 2048);
	mix();
	check(out[2 * 1] == 2 && out[2 * 100] == 200, "a volume from before the start is there at the first sample");
	stream_open(48000);
	stream_push(line[0], 2048);
	mix();
	check(out[2 * 100] == 400, "a new stream starts with the full volume");
	stream_close();
	return failed != 0;
}
