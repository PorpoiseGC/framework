/* Loops over many numbers, faster than compiled code. What they return may differ from the same sum in Rust in the last bits, so they are only for drawing. */
#include "internal.h"

/* Moves points by a matrix, in place. The processor calculates two numbers at once (paired singles). x and y are one pair, from the columns of the matrix, and z comes from its row. Each round takes two points, so that no sum waits for the one before. */
void eng_points(const float matrix[3][4], float (*points)[3], int count)
{
	float columns[12] __attribute__((aligned(8)));
	for (int i = 0; i < 4; i++) {
		columns[i * 2] = matrix[0][i];
		columns[i * 2 + 1] = matrix[1][i];
		columns[8 + i] = matrix[2][i];
	}
	if (count & 1) {
		float *p = points[--count];
		float x = p[0], y = p[1], z = p[2];
		for (int i = 0; i < 3; i++)
			p[i] = matrix[i][0] * x + matrix[i][1] * y + matrix[i][2] * z + matrix[i][3];
	}
	int pairs = count / 2;
	if (!pairs)
		return;
	float *at = points[0];
	asm volatile("psq_l 0,0(%2),0,0; psq_l 1,8(%2),0,0; psq_l 2,16(%2),0,0; psq_l 3,24(%2),0,0\n"
				 "psq_l 4,32(%2),0,0; psq_l 5,40(%2),0,0; mtctr %1\n"
				 "1: psq_l 6,0(%0),0,0; psq_l 7,8(%0),1,0; ps_madds0 8,0,6,3; psq_l 10,12(%0),0,0\n"
				 "ps_mul 9,4,6; psq_l 11,20(%0),1,0; ps_madds0 12,0,10,3; ps_madds1 8,1,6,8\n"
				 "ps_mul 13,4,10; ps_madd 9,5,7,9; ps_madds1 12,1,10,12; ps_madds0 8,2,7,8\n"
				 "ps_madd 13,5,11,13; ps_sum0 9,9,9,9; ps_madds0 12,2,11,12; psq_st 8,0(%0),0,0\n"
				 "ps_sum0 13,13,13,13; psq_st 9,8(%0),1,0; psq_st 12,12(%0),0,0; psq_st 13,20(%0),1,0\n"
				 "addi %0,%0,24; bdnz 1b"
				 : "+b"(at)
				 : "r"(pairs), "b"(columns)
				 : "ctr", "memory", "fr0", "fr1", "fr2", "fr3", "fr4", "fr5", "fr6", "fr7", "fr8", "fr9", "fr10",
				 "fr11", "fr12", "fr13");
}

enum { LINE = 32 }; /* bytes in a line of the cache */

static inline int blend(int from, int to, int part)
{
	return from + (((to - from) * part) >> 8);
}

/* A line of the target is set to zero in the cache, so it is not read from memory first. Each finished line is sent to memory at once. */
static inline void claim(void *line)
{
	asm volatile("dcbz 0,%0" : : "r"(line) : "memory");
}

static inline void send(void *line)
{
	asm volatile("dcbst 0,%0" : : "r"(line) : "memory");
}

void eng_pose(const Pose *a, const Pose *b, int part, int16_t *places, int place_count, int8_t *normals, int normal_count)
{
	if (video_is_drawing())
		GX_WaitDrawDone(); /* the chip may still read the pose before this one */
	const int in_line = LINE / sizeof *places;
	for (int i = 0; i < place_count; i += in_line) {
		claim(places + i);
		for (int k = i; k < i + in_line && k < place_count; k++)
			places[k] = (int16_t)blend(a->places[k], b->places[k], part);
		send(places + i);
	}
	for (int i = 0; i < normal_count; i += LINE) {
		claim(normals + i);
		for (int k = i; k < i + LINE && k < normal_count; k++)
			normals[k] = (int8_t)blend(a->normals[k], b->normals[k], part);
		send(normals + i);
	}
	asm volatile("sync");
	GX_InvVtxCache();
}
