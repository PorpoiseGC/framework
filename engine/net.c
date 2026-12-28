/* A small web server and a small web browser on threads of their own, so a slow network never holds up a picture. */
#define _GNU_SOURCE
#include "internal.h"
#include <errno.h>
#include <network.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <unistd.h>

enum { LOOKING, READY, NOTHING };
static volatile int state = LOOKING;
static char address[16];
static mutex_t starting = LWP_MUTEX_NULL;

static int net_ready(void)
{
	static volatile bool tried;
	if (starting == LWP_MUTEX_NULL) LWP_MutexInit(&starting, false);
	LWP_MutexLock(starting);
	if (!tried) {
		char mask[16], gate[16];
		u32 own = gc_arg("host") ? net_gethostip() : 0;                            /* the link to the Mac has started it already */
		if (own) snprintf(address, sizeof address, "%u.%u.%u.%u", (unsigned)(own >> 24), (unsigned)(own >> 16 & 255), (unsigned)(own >> 8 & 255), (unsigned)(own & 255));
		state = own || if_config(address, mask, gate, true) >= 0 ? READY : NOTHING;
		tried = true;
	}
	LWP_MutexUnlock(starting);
	return state == READY;
}

/* ---- being a page ---- */
#define REQUEST 4096
static lwp_t server = LWP_THREAD_NULL;
static volatile bool open_now;
static char request[REQUEST];
static volatile bool asked;
static u8 *volatile answer;
static volatile u32 answer_bytes;
static u16 port;

static bool send_all(s32 to, const u8 *data, u32 bytes)
{
	while (bytes) {
		s32 n = net_send(to, data, bytes > 1460 ? 1460 : bytes, 0);
		if (n == -EAGAIN || n == -EWOULDBLOCK || n == -ENOMEM || n == -ENOBUFS) { usleep(2000); continue; }
		if (n <= 0) return false;
		data += n; bytes -= n;
	}
	return true;
}
static bool is_complete(const char *all, int used)
{
	const char *end = strstr(all, "\r\n\r\n"), *length = strcasestr(all, "content-length:");
	return end && (!length || length > end || used - (end + 4 - all) >= atoi(length + 15));
}
static void one_visit(s32 client)
{
	int used = 0;
	while (used < REQUEST - 1) {
		s32 n = net_recv(client, request + used, REQUEST - 1 - used, 0);
		if (n <= 0) return;
		used += n; request[used] = 0;
		if (is_complete(request, used)) break;
	}
	answer = NULL;
	asked = true;
	for (int i = 0; i < 1000 && !answer && open_now; i++) usleep(5000);     /* the game has five seconds */
	if (answer) { send_all(client, answer, answer_bytes); free(answer); answer = NULL; }
}
static void *serve(void *unused)
{
	(void)unused;
	if (!net_ready()) return NULL;
	s32 door = net_socket(AF_INET, SOCK_STREAM, IPPROTO_IP), again = 1;
	struct sockaddr_in here = {.sin_family = AF_INET, .sin_port = htons(port), .sin_addr.s_addr = htonl(INADDR_ANY)};
	net_setsockopt(door, SOL_SOCKET, SO_REUSEADDR, &again, sizeof again);
	if (net_bind(door, (struct sockaddr *)&here, sizeof here) < 0 || net_listen(door, 4) < 0) { state = NOTHING; net_close(door); return NULL; }
	while (open_now) {
		struct sockaddr_in who;
		socklen_t size = sizeof who;
		fd_set doors;
		struct timeval soon = {0, 100000};
		FD_ZERO(&doors);
		FD_SET(door, &doors);
		if (net_select(door + 1, &doors, NULL, NULL, &soon) <= 0) continue;
		s32 client = net_accept(door, (struct sockaddr *)&who, &size);
		if (client < 0) continue;
		one_visit(client);
		net_close(client);
	}
	net_close(door);
	return NULL;
}
void eng_site_open(int at) { port = (u16)at; open_now = true; LWP_CreateThread(&server, serve, NULL, NULL, 32 * 1024, 50); }
void eng_site_close(void) { open_now = false; if (server != LWP_THREAD_NULL) LWP_JoinThread(server, NULL); server = LWP_THREAD_NULL; }
int  eng_site_state(void) { return state; }
const char *eng_site_address(void) { return address; }
const char *eng_site_visit(void) { if (!asked) return NULL; asked = false; return request; }
void eng_site_answer(const void *data, uint32_t bytes) { u8 *copy = malloc(bytes); memcpy(copy, data, bytes); answer_bytes = bytes; answer = copy; }

/* ---- fetching one: gives the body of an answer that says 200 ---- */
static int net_fetch(int kind, const char *url, u8 **data, u32 *bytes)
{
	(void)kind;
	char host[128], page[200] = "/";
	int door = 80;
	if (strncmp(url, "http://", 7) || !net_ready()) return 1;
	snprintf(host, sizeof host, "%.*s", (int)strcspn(url + 7, ":/"), url + 7);
	const char *rest = url + 7 + strlen(host);
	if (*rest == ':') { door = atoi(rest + 1); rest = strchr(rest, '/'); }
	if (rest && *rest == '/') snprintf(page, sizeof page, "%s", rest);
	struct sockaddr_in there = {.sin_family = AF_INET, .sin_port = htons(door)};
	if (!inet_aton(host, &there.sin_addr)) return 1;                                          /* the library for this console looks up no names, so only numbers work */
	s32 to = net_socket(AF_INET, SOCK_STREAM, IPPROTO_IP);
	if (to < 0) return 3;
	if (net_connect(to, (struct sockaddr *)&there, sizeof there) < 0) { net_close(to); return 2; }
	char ask[400];
	int n = snprintf(ask, sizeof ask, "GET %s HTTP/1.0\r\nHost: %s\r\nConnection: close\r\n\r\n", page, host);
	u32 used = 0, room = 16384;
	u8 *all = malloc(room);
	bool good = send_all(to, (u8 *)ask, n);
	while (good) {
		if (used + 1500 > room) all = realloc(all, room *= 2);
		s32 got = net_recv(to, all + used, room - used - 1, 0);
		if (got <= 0) break;
		used += got;
	}
	net_close(to);
	all[used] = 0;
	char *body = good && used ? strstr((char *)all, "\r\n\r\n") : NULL;
	int code = 0;
	if (body && used > 12) code = atoi((char *)all + 9);                                    /* after "HTTP/1.1 " */
	if (code != 200) { free(all); return code == 404 ? 2 : 3; }
	body += 4;
	*bytes = used - (u32)(body - (char *)all);
	memmove(all, body, *bytes);
	*data = all;
	return 0;
}
Job *eng_fetch_start(const char *address) { return start_other(net_fetch, 20, address); }
