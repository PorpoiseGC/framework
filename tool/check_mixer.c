/* Tests `mixer.c` and `stream.c` on the Mac. `check_mixer.py` runs it. */
#include "mixer.h"
#include "packed_sound.h"
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#define PAIRS 480
#define FULL 32768

static int failed;
static int16_t out[PAIRS * 2];

static void check(bool right, const char *what)
{
	printf("%s %s\n", right ? "ok  " : "FAIL", what);
	failed += !right;
}

/* A sound without prediction: every sample is its 4-bit number times 256. */
static const int16_t no_guesses[16];
static uint8_t steps[8 * 4]; /* 56 samples: 0, 256, 512 ... 1792, 0, 256 ... */

static void make_steps(void)
{
	for (int i = 0; i < 56; i++) {
		steps[i / 14 * 8] = 8;
		steps[i / 14 * 8 + 1 + i % 14 / 2] |= (uint8_t)((i % 8) << (i % 2 ? 0 : 4));
	}
}

static Start start(int voice, int volume, uint32_t pitch, int loop_start)
{
	return (Start){voice, volume, volume, pitch, 56, loop_start, 1, {{steps, no_guesses, {0, 0}}}};
}

static void check_voices(void)
{
	Start once = start(3, FULL, 65536, -1);
	mixer_play(&once);
	mixer_mix(out, PAIRS);
	check(out[2 * 5] == 5 * 256 && out[2 * 5 + 1] == 5 * 256, "a sound comes out as it went in, on both sides");
	check(out[2 * 55] == 7 * 256 && out[2 * 56] == 0 && !mixer_busy(3), "it ends after its last sample");

	Start round = start(3, FULL, 65536, 19);
	mixer_play(&round);
	mixer_mix(out, PAIRS);
	check(out[2 * 56] == 19 % 8 * 256 && out[2 * (56 + 37)] == 19 % 8 * 256, "it repeats from the middle of a pack");
	mixer_stop(3);

	Start low = start(3, FULL, 32768, -1);
	mixer_play(&low);
	mixer_mix(out, PAIRS);
	check(abs(out[2 * 5] - 5 * 128) <= 1 && abs(out[2 * 12] - 6 * 256) <= 1, "half the pitch lasts twice as long");

	Start left = start(3, FULL, 65536, 0), right = start(4, FULL, 65536, 0);
	left.right = right.left = 0;
	mixer_play(&left);
	mixer_play(&right);
	mixer_volume(4, 0, 0);
	mixer_mix(out, PAIRS);
	mixer_mix(out, PAIRS);
	bool heard = false, silent = true;
	for (int i = 0; i < PAIRS; i++) {
		heard |= out[2 * i] != 0;
		silent &= out[2 * i + 1] == 0;
	}
	check(heard && silent, "left and right are apart, and a volume changes within one block");
	mixer_stop(3);
	mixer_stop(4);
}

/* A sound that porpoise-build compressed. It has what a real sound uses: predictions, corrections of many sizes, and a loop. */
static void check_packed(void)
{
	Start real = {3, FULL, FULL, 65536, LENGTH, LOOP_START, 1, {{packed, guesses, {before[0], before[1]}}}};
	mixer_play(&real);
	int worst = 0, worst_after = 0;
	for (int i = 0; i < 4 * PAIRS; i++) {
		if (i % PAIRS == 0)
			mixer_mix(out, PAIRS);
		int place = i < LENGTH ? i : LOOP_START + (i - LENGTH) % (LENGTH - LOOP_START);
		int wrong = abs(out[2 * (i % PAIRS)] - original[place]);
		int *most = i < LENGTH ? &worst : &worst_after;
		*most = wrong > *most ? wrong : *most;
	}
	printf("     wrong by at most %d of 12000, and %d in the repeats\n", worst, worst_after);
	check(worst < 120, "a packed sound comes out as it was recorded");
	check(worst_after < 120, "its repeats are just as good");
	mixer_stop(3);
}

/* A prediction can be outside the range of 16 bits. It must stay at the limit, or loud parts of a sound crackle. */
static void check_loudest(void)
{
	static const int16_t same_as_before[16] = {2048};
	static uint8_t up[8]; /* 14 samples, each 28672 more than the one before */
	memset(up, 0x77, sizeof up);
	up[0] = 12;
	Start loud = {3, FULL, FULL, 65536, 14, -1, 1, {{up, same_as_before, {0, 0}}}};
	mixer_play(&loud);
	mixer_mix(out, PAIRS);
	check(out[0] == 28672 && out[2] == 32767 && out[2 * 13] == 32767, "a sample past the end of its range stays at the end");
	mixer_stop(3);
}

/* The largest difference between two samples that follow each other. */
static int largest_step(int before_these)
{
	int most = abs(out[0] - before_these);
	for (int i = 1; i < PAIRS; i++) {
		int step = abs(out[2 * i] - out[2 * i - 2]);
		most = step > most ? step : most;
	}
	return most;
}

static void check_volume(void)
{
	static uint8_t flat[8]; /* 14 samples of 1792 */
	memset(flat, 0x77, sizeof flat);
	flat[0] = 8;
	Start level = {3, FULL, FULL, 65536, 14, 0, 1, {{flat, no_guesses, {0, 0}}}};
	mixer_play(&level);
	mixer_mix(out, PAIRS);
	int last = out[2 * PAIRS - 2];
	mixer_volume(3, 0, 0);
	mixer_mix(out, PAIRS);
	check(last == 1792 && out[PAIRS] > 800 && out[PAIRS] < 1000 && largest_step(last) <= 5, "a volume goes down without a step, which would click");
	last = out[2 * PAIRS - 2];
	mixer_volume(3, FULL / 2, FULL / 2);
	mixer_mix(out, PAIRS);
	int rises = largest_step(last);
	last = out[2 * PAIRS - 2];
	mixer_mix(out, PAIRS);
	check(rises <= 5 && out[0] == 896 && out[PAIRS] == 896 && largest_step(last) <= 5, "and up again, and then stays");
	mixer_stop(3);
}

static void check_too_loud(void)
{
	uint32_t before = mixer_cut;
	for (int pack = 0; pack < 4; pack++)
		steps[pack * 8]++; /* twice as loud */
	for (int voice = 0; voice < VOICES; voice++) {
		Start loud = start(voice, FULL, 65536, 0);
		mixer_play(&loud);
	}
	mixer_mix(out, PAIRS);
	int most = 0;
	for (int i = 0; i < PAIRS * 2; i++)
		most = out[i] > most ? out[i] : most;
	check(most == 32767 && mixer_cut > before, "what is too loud is cut, and counted");
	for (int voice = 0; voice < VOICES; voice++)
		mixer_stop(voice);
}

static void check_stream(void)
{
	static int16_t line[4096][2];
	for (int i = 0; i < 4096; i++)
		line[i][0] = line[i][1] = (int16_t)(i * 4);
	stream_open(24000);
	stream_push(line[0], 512);
	mixer_mix(out, PAIRS);
	check(out[2 * 100] == 0, "a stream waits until enough was pushed");
	stream_push(line[512], 4096 - 512);
	mixer_mix(out, PAIRS);
	check(out[2 * 100] == 200 && out[2 * 101] == 202, "24000 samples a second become 48000");

	int room = stream_free_samples();
	stream_pause(true);
	mixer_mix(out, PAIRS);
	check(out[2 * 100] == 0 && stream_free_samples() == room, "a paused stream is silent and keeps its place");
	stream_pause(false);
	for (int i = 0; i < 20; i++)
		mixer_mix(out, PAIRS);
	check(out[2 * 100] == 0, "a stream that runs dry is silent");

	stream_open(48000);
	stream_push(line[1], 100);
	mixer_mix(out, PAIRS);
	bool waits = out[2 * 50] == 0;
	stream_finish();
	mixer_mix(out, PAIRS);
	check(waits && out[2 * 99] == 400 && out[2 * 100] == 0 && stream_samples_played() == 100 && stream_waiting() == 1,
	    "a finished stream is heard to its last sample, and says so");
	stream_close();

	stream_open(48000);
	stream_volume(16384);
	stream_push(line[0], 2048);
	mixer_mix(out, PAIRS);
	check(out[2 * 1] == 2 && out[2 * 100] == 200, "a volume from before the start is there at the first sample");
	stream_open(48000);
	stream_push(line[0], 2048);
	mixer_mix(out, PAIRS);
	check(out[2 * 100] == 400, "a new stream starts with the full volume");
	stream_close();
}

int main(void)
{
	make_steps();
	mixer_mix(out, PAIRS);
	check(out[0] == 0 && out[PAIRS] == 0, "it is silent at first");
	check_voices();
	check_packed();
	check_volume();
	check_loudest();
	check_too_loud();
	check_stream();
	return failed != 0;
}
