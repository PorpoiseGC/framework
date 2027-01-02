/* Music that is read while it plays. Each side is a ring of packed samples in sound memory, which the sound chip unpacks. */
#include "internal.h"
#include "sound.h"
#include <string.h>

#define PACK 14
#define SIDE_BYTES 8
#define AT_ONCE 256 /* packs */
#define SILENT_PACKS 40
#define ENOUGH_BLOCKS 8 /* the blocks that a track must have before it plays again after a gap */
#define RING_BYTES (TRACK_PACKS * SIDE_BYTES)

Track tracks[TRACKS];

/* The limit is two blocks: the last one is needed to fade out. */
bool track_is_low(Track *track, uint32_t count)
{
	uint32_t waiting = track->pushed - track->heard;
	track->is_low = !track->ending && waiting < count * (track->is_low ? ENOUGH_BLOCKS : 2);
	return track->is_low;
}

int eng_track_open(const int16_t *guesses, int rate)
{
	int number = 0;
	while (number < TRACKS && tracks[number].open)
		number++;
	if (number == TRACKS)
		return 0;
	Track *track = &tracks[number];
	*track = (Track){.open = true};
	memcpy(track->guesses, guesses, sizeof track->guesses);
	for (int side = 0; side < 2; side++)
		track->place[side] = eng_sound_memory_take(RING_BYTES);
	if (!track->place[0] || !track->place[1]) {
		eng_track_close(number + 1);
		return 0;
	}
	Start start = {
	    .voice = VOICES - TRACKS + number, .pitch = (uint32_t)((uint64_t)rate * 65536 / 48000), .length = TRACK_SAMPLES, .channels = 2,
	    .channel = {{.guesses = track->guesses}, {.guesses = track->guesses + 16}}, .place = {track->place[0], track->place[1]},
	    .is_music = 1, .track = number + 1,
	};
	eng_play(&start, 1);
	return number + 1;
}

void eng_track_close(int number)
{
	Track *track = &tracks[number - 1];
	for (int side = 0; side < 2; side++)
		if (track->place[side])
			eng_sound_memory_give(track->place[side]);
	track->open = false;
}

int eng_track_waiting(int number)
{
	Track *track = &tracks[number - 1];
	return (int)((track->pushed - track->heard + PACK - 1) / PACK);
}

/* One pack always stays unused, because the chip may still read it. */
int eng_track_free_packs(int number)
{
	return TRACK_PACKS - 1 - eng_track_waiting(number);
}

/* Copies packs into the ring, from the pack `to`. The copies start and end at multiples of 32 bytes, so `to` and `count` must be multiples of 4. */
static void write_packs(Track *track, uint32_t to, const uint8_t *packs, int count)
{
	static uint8_t sides[2][AT_ONCE * SIDE_BYTES] ATTRIBUTE_ALIGN(32);
	while (count > 0) {
		int at = (int)(to % TRACK_PACKS);
		int now = count < AT_ONCE ? count : AT_ONCE;
		if (now > TRACK_PACKS - at)
			now = TRACK_PACKS - at;
		memset(sides, 0, sizeof sides);
		for (int i = 0; i < now; i++, packs += 2 * SIDE_BYTES) {
			memcpy(&sides[0][i * SIDE_BYTES], packs, SIDE_BYTES);
			memcpy(&sides[1][i * SIDE_BYTES], packs + SIDE_BYTES, SIDE_BYTES);
		}
		for (int side = 0; side < 2; side++) {
			for (int i = 0; i < now; i += RESTART_PACKS)
				track->headers[(at + i) / RESTART_PACKS][side] = sides[side][i * SIDE_BYTES];
			eng_sound_memory_write(track->place[side] + (uint32_t)(at * SIDE_BYTES), sides[side], ((uint32_t)(now * SIDE_BYTES) + 31) & ~31u);
		}
		to += (uint32_t)now;
		count -= now;
	}
}

void eng_track_push(int number, const uint8_t *packs, int count)
{
	Track *track = &tracks[number - 1];
	write_packs(track, track->pushed / PACK, packs, count);
	track->pushed += (uint32_t)(count * PACK);
}

/* The last block of sound can go a little past the end, where old music would be. */
void eng_track_finish(int number)
{
	static const uint8_t silence[SILENT_PACKS * 2 * SIDE_BYTES];
	Track *track = &tracks[number - 1];
	write_packs(track, track->pushed / PACK, silence, SILENT_PACKS);
	track->ending = true;
}

int eng_track_gaps(int number)
{
	return (int)tracks[number - 1].gaps;
}
