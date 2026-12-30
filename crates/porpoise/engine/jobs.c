/* Background threads for slow work, so that a frame never waits for a card or the network. */
#include "internal.h"
#include <malloc.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <unistd.h>

#define STACK (64 * 1024)

struct Job {
	lwp_t thread;
	Worker *worker;
	Work work;
	bool writes;
	volatile int state;
	bool dropped; /* the game does not want the result, so the thread cleans up */
};

static volatile int busy_jobs, writing_jobs;
static mutex_t cards = LWP_MUTEX_NULL; /* only one thread at a time may talk to a card */
static mutex_t drive = LWP_MUTEX_NULL;

void cards_init(void)
{
	LWP_MutexInit(&cards, false);
	LWP_MutexInit(&drive, false);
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

void drive_take(void)
{
	LWP_MutexLock(drive);
}

void drive_give_back(void)
{
	LWP_MutexUnlock(drive);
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
	int answer = job->worker(&job->work);
	u32 level = IRQ_Disable();
	bool dropped = job->dropped;
	job->state = answer;
	busy_jobs--;
	writing_jobs -= job->writes;
	IRQ_Restore(level);
	if (dropped)
		clean_up(job);
	return NULL;
}

Job *job_start(Worker *worker, bool writes, int kind, const char *what, const void *input, u32 bytes)
{
	Job *job = calloc(1, sizeof *job);
	job->worker = worker;
	job->writes = writes;
	job->state = JOB_BUSY;
	u32 level = IRQ_Disable();
	busy_jobs++;
	writing_jobs += writes;
	IRQ_Restore(level);
	job->work.kind = kind;
	snprintf(job->work.what, sizeof job->work.what, "%s", what);
	if (bytes) {
		void *copy = malloc(bytes);
		memcpy(copy, input, bytes);
		job->work.input = copy;
		job->work.input_bytes = bytes;
	}
	if (LWP_CreateThread(&job->thread, run, job, NULL, STACK, BACKGROUND_PRIORITY) != 0) {
		job->thread = LWP_THREAD_NULL;
		run(job);
	}
	return job;
}

bool jobs_are_writing(void)
{
	return writing_jobs > 0;
}

void jobs_finish_writing(void)
{
	while (writing_jobs)
		usleep(1000);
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

/* ---- work of the game itself ---- */

typedef struct {
	void (*work)(void *);
	void *with;
} OwnWork;

static void *run_own(void *with)
{
	OwnWork own = *(OwnWork *)with;
	free(with);
	own.work(own.with);
	return NULL;
}

bool eng_background(void (*work)(void *), void *with)
{
	OwnWork *own = malloc(sizeof *own);
	if (!own)
		return false;
	*own = (OwnWork){work, with};
	lwp_t thread;
	if (LWP_CreateThread(&thread, run_own, own, NULL, STACK, BACKGROUND_PRIORITY) != 0) {
		free(own);
		return false;
	}
	LWP_DetachThread(thread);
	return true;
}
