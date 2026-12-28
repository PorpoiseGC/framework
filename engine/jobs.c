/* Threads for slow work, so that the picture never waits for a card or a network. */
#include "internal.h"
#include <malloc.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#define STACK (64 * 1024)

struct Job {
	lwp_t thread;
	Worker *worker;
	Work work;
	int uses;
	volatile int state;
	bool dropped; /* nobody wants the answer any more, so the thread cleans up */
};

static volatile int busy_jobs;
static mutex_t cards = LWP_MUTEX_NULL; /* only one thread at a time may talk to a card */

void cards_init(void)
{
	LWP_MutexInit(&cards, false);
}

/* Waits until no other thread talks to a card. */
void cards_take(void)
{
	LWP_MutexLock(cards);
	cards_in_use++;
}

void cards_give_back(void)
{
	cards_in_use--;
	LWP_MutexUnlock(cards);
}

static void clean_up(Job *job)
{
	free((void *)job->work.input);
	free(job->work.data);
	free(job);
}

static void *run(void *with)
{
	Job *job = with;
	if (job->uses == USES_CARDS)
		cards_take();
	int answer = job->worker(&job->work);
	if (job->uses == USES_CARDS)
		cards_give_back();
	u32 level = IRQ_Disable();
	bool dropped = job->dropped;
	job->state = answer;
	busy_jobs--;
	IRQ_Restore(level);
	if (dropped)
		clean_up(job);
	return NULL;
}

Job *job_start(Worker *worker, int uses, int kind, const char *what, const void *input, u32 bytes)
{
	Job *job = calloc(1, sizeof *job);
	job->worker = worker;
	job->uses = uses;
	job->state = JOB_BUSY;
	u32 level = IRQ_Disable();
	busy_jobs++;
	IRQ_Restore(level);
	job->work.kind = kind;
	snprintf(job->work.what, sizeof job->work.what, "%s", what);
	if (bytes) {
		void *copy = malloc(bytes);
		memcpy(copy, input, bytes);
		job->work.input = copy;
		job->work.input_bytes = bytes;
	}
	if (LWP_CreateThread(&job->thread, run, job, NULL, STACK, BESIDE_THE_GAME) != 0) {
		job->thread = LWP_THREAD_NULL;
		run(job);
	}
	return job;
}

int eng_busy_jobs(void)
{
	return busy_jobs;
}

int eng_file_state(Job *job, const void **data, uint32_t *bytes)
{
	*data = job->work.data;
	*bytes = job->work.bytes;
	return job->state;
}

void eng_file_end(Job *job)
{
	u32 level = IRQ_Disable();
	bool busy = job->state == JOB_BUSY;
	if (busy) {
		job->dropped = true;
		LWP_DetachThread(job->thread);
	}
	IRQ_Restore(level);
	if (busy)
		return;
	if (job->thread != LWP_THREAD_NULL)
		LWP_JoinThread(job->thread, NULL);
	clean_up(job);
}
