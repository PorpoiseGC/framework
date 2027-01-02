/* A background reader can repeat a failed read without making the game wait. */
#ifndef READ_RETRY_H
#define READ_RETRY_H
#include <stdbool.h>
#include <unistd.h>

#define READ_RETRIES 3
#define FIRST_DELAY_US 20000

/* The caller keeps the same destination and file offset until the read succeeds. */
static inline bool retry_read(unsigned int *failures)
{
	if (*failures >= READ_RETRIES)
		return false;
	usleep(FIRST_DELAY_US << *failures);
	(*failures)++;
	return true;
}
#endif
