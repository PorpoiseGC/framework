/* A web server and a web client on threads of their own, so that a slow network never delays a frame. */
#define _GNU_SOURCE
#include "internal.h"
#include <errno.h>
#include <network.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <unistd.h>

#define SEGMENT 1460 /* bytes that fit in one packet */
#define REQUEST 4096
#define BETWEEN_LOOKS 100000 /* microseconds */
#define GAME_ANSWERS_WITHIN 1000 /* steps of 5 ms */

static volatile int state = NETWORK_LOOKING;
static char address[16];

/* ---- turning the adapter off ---- */

#define PORT ((vu32 *)0xCC006800) /* the adapter is the third device at the first port */
#define SELECT_ADAPTER 0x250 /* at 32 MHz */
#define WRITE 5

enum { PORT_STATE, PORT_CONTROL = 3, PORT_DATA };

static void tell(u32 word, u32 bytes)
{
	PORT[PORT_DATA] = word << (32 - 8 * bytes);
	PORT[PORT_CONTROL] = (bytes - 1) << 4 | WRITE;
	while (PORT[PORT_CONTROL] & 1)
		;
}

static void set(u32 what, u32 bytes, u32 value)
{
	PORT[PORT_STATE] = SELECT_ADAPTER;
	tell(what, bytes);
	tell(value, 1);
	PORT[PORT_STATE] = 0;
}

/* Turns off the interrupts of the adapter. Otherwise it sends one for each packet, and the next program has no handler for them. Interrupts are off here, so this writes to the adapter's registers itself. The numbers are from libogc2's driver, gcif.c. */
static void quiet(void)
{
	while (PORT[PORT_CONTROL] & 1)
		;
	PORT[PORT_STATE] = 0; /* the library may have been in the middle of something */
	set(0x4200, 2, 0); /* no more interrupts */
	set(0xC0000000, 4, 0); /* receive no more packets */
	set(0xC0000800, 4, 0); /* turn off each kind of interrupt */
	set(0xC0000900, 4, 0xFF); /* clear those that already came */
}

/* Starts the network at the first call, which can take seconds. Without a network, the library goes on asking for an address, so later calls check whether one came. */
static bool is_ready(void)
{
	static mutex_t starting = LWP_MUTEX_NULL;
	static bool tried;
	if (starting == LWP_MUTEX_NULL)
		LWP_MutexInit(&starting, false);
	LWP_MutexLock(starting);
	if (!tried) {
		end_network = quiet;
		/* the link to gcdev on the Mac has started the network already */
		u32 own = gc_arg("host") ? net_gethostip() : 0;
		char mask[16], gate[16];
		bool good = own || if_config(address, mask, gate, true) >= 0;
		if (own)
			strcpy(address, inet_ntoa((struct in_addr){own}));
		state = good ? NETWORK_READY : NETWORK_MISSING;
		tried = true;
	} else if (state == NETWORK_MISSING && net_gethostip()) {
		strcpy(address, inet_ntoa((struct in_addr){net_gethostip()}));
		state = NETWORK_READY;
	}
	LWP_MutexUnlock(starting);
	return state == NETWORK_READY;
}

static bool send_all(s32 to, const void *data, u32 bytes)
{
	const u8 *next = data;
	while (bytes) {
		s32 sent = net_send(to, next, bytes > SEGMENT ? SEGMENT : bytes, 0);
		if (sent == -EAGAIN || sent == -EWOULDBLOCK || sent == -ENOMEM || sent == -ENOBUFS) {
			usleep(2000);
			continue;
		}
		if (sent <= 0)
			return false;
		next += sent;
		bytes -= (u32)sent;
	}
	return true;
}

/* ---- the web server ---- */

static lwp_t server = LWP_THREAD_NULL;
static volatile bool is_open;
static u16 port;
static char request[REQUEST];
static volatile bool asked; /* the request waits for the game */
static void *volatile answer;
static u32 answer_bytes;

/* A request ends with an empty line, or after its body when it has one. */
static bool is_complete(const char *all, int used)
{
	const char *end = strstr(all, "\r\n\r\n");
	if (!end)
		return false;
	const char *length = strcasestr(all, "content-length:");
	if (!length || length > end)
		return true;
	return used - (end + 4 - all) >= atoi(length + strlen("content-length:"));
}

static bool read_request(s32 client)
{
	int used = 0;
	while (used < REQUEST - 1) {
		s32 got = net_recv(client, request + used, REQUEST - 1 - used, 0);
		if (got <= 0)
			return false;
		used += got;
		request[used] = 0;
		if (is_complete(request, used))
			return true;
	}
	return true;
}

static void serve_request(s32 client)
{
	if (!read_request(client))
		return;
	free(answer); /* an answer that came too late for the request before */
	answer = NULL;
	asked = true;
	for (int i = 0; i < GAME_ANSWERS_WITHIN && !answer && is_open; i++)
		usleep(5000);
	asked = false;
	if (!answer)
		return;
	send_all(client, answer, answer_bytes);
	free(answer);
	answer = NULL;
}

static s32 open_listener(void)
{
	s32 listener = net_socket(AF_INET, SOCK_STREAM, IPPROTO_IP), again = 1;
	struct sockaddr_in here = {.sin_family = AF_INET, .sin_port = htons(port), .sin_addr.s_addr = htonl(INADDR_ANY)};
	net_setsockopt(listener, SOL_SOCKET, SO_REUSEADDR, &again, sizeof again);
	if (net_bind(listener, (struct sockaddr *)&here, sizeof here) >= 0 && net_listen(listener, 4) >= 0)
		return listener;
	net_close(listener);
	return -1;
}

/* libbba has no net_poll, so this uses net_select. */
static bool has_client(s32 listener)
{
	fd_set listeners;
	struct timeval soon = {0, 100000};
	FD_ZERO(&listeners);
	FD_SET(listener, &listeners);
	return net_select(listener + 1, &listeners, NULL, NULL, &soon) > 0;
}

static void *serve(void *unused)
{
	(void)unused;
	while (!is_ready()) {
		if (!is_open)
			return NULL;
		usleep(BETWEEN_LOOKS);
	}
	s32 listener = open_listener();
	if (listener < 0) {
		state = NETWORK_MISSING;
		return NULL;
	}
	while (is_open) {
		if (!has_client(listener))
			continue;
		struct sockaddr_in who;
		socklen_t size = sizeof who;
		s32 client = net_accept(listener, (struct sockaddr *)&who, &size);
		if (client < 0)
			continue;
		serve_request(client);
		net_close(client);
	}
	net_close(listener);
	return NULL;
}

void eng_server_open(int at)
{
	port = (u16)at;
	is_open = true;
	LWP_CreateThread(&server, serve, NULL, NULL, 32 * 1024, 50);
}

void eng_server_close(void)
{
	is_open = false;
	if (server != LWP_THREAD_NULL)
		LWP_JoinThread(server, NULL);
	server = LWP_THREAD_NULL;
}

int eng_server_state(void)
{
	return state;
}

const char *eng_server_address(void)
{
	return address;
}

const char *eng_server_request(void)
{
	if (!asked)
		return NULL;
	asked = false;
	return request;
}

void eng_server_respond(const void *data, uint32_t bytes)
{
	void *copy = malloc(bytes);
	memcpy(copy, data, bytes);
	answer_bytes = bytes;
	answer = copy; /* last, because the server's thread waits for it */
}

/* ---- the web client ---- */

typedef struct {
	char host[128];
	char page[200];
	int port;
} Url;

/* Takes http://host:port/page apart. The port and the page may be missing. */
static bool understand(Url *url, const char *text)
{
	const char *start = "http://";
	if (strncmp(text, start, strlen(start)) != 0)
		return false;
	text += strlen(start);
	size_t length = strcspn(text, ":/");
	snprintf(url->host, sizeof url->host, "%.*s", (int)length, text);
	text += length;
	url->port = *text == ':' ? atoi(text + 1) : 80;
	const char *page = strchr(text, '/');
	snprintf(url->page, sizeof url->page, "%s", page ? page : "/");
	return true;
}

/* Receives everything until the other side closes, and adds a zero at the end. */
static char *receive_all(s32 from, u32 *bytes)
{
	u32 used = 0, room = 16384;
	char *all = malloc(room);
	for (;;) {
		if (used + SEGMENT + 1 > room)
			all = realloc(all, room *= 2);
		s32 got = net_recv(from, all + used, room - used - 1, 0);
		if (got <= 0)
			break;
		used += (u32)got;
	}
	all[used] = 0;
	*bytes = used;
	return all;
}

/* Keeps the body of an answer with status 200. */
static int keep_body(Work *work, char *all, u32 bytes)
{
	char *body = strstr(all, "\r\n\r\n");
	int code = body && bytes > 12 ? atoi(all + strlen("HTTP/1.1 ")) : 0;
	if (code != 200) {
		free(all);
		return code == 404 ? JOB_NOT_FOUND : JOB_FAILED;
	}
	body += 4;
	work->bytes = bytes - (u32)(body - all);
	memmove(all, body, work->bytes);
	work->data = (u8 *)all;
	return JOB_FINE;
}

static int fetch(Work *work)
{
	Url url;
	struct sockaddr_in there = {.sin_family = AF_INET};
	if (!understand(&url, work->what))
		return JOB_FAILED;
	/* libbba has no DNS, so only an IP address works. */
	if (!inet_aton(url.host, &there.sin_addr))
		return JOB_FAILED;
	there.sin_port = htons((u16)url.port);
	if (!is_ready())
		return JOB_NO_NETWORK;

	s32 to = net_socket(AF_INET, SOCK_STREAM, IPPROTO_IP);
	if (to < 0)
		return JOB_FAILED;
	char ask[400];
	int length =
	    snprintf(ask, sizeof ask, "GET %s HTTP/1.0\r\nHost: %s\r\nConnection: close\r\n\r\n", url.page, url.host);
	if (net_connect(to, (struct sockaddr *)&there, sizeof there) < 0 || !send_all(to, ask, (u32)length)) {
		net_close(to);
		return JOB_NOT_FOUND;
	}
	u32 bytes;
	char *all = receive_all(to, &bytes);
	net_close(to);
	return keep_body(work, all, bytes);
}

Job *eng_fetch_start(const char *text)
{
	return job_start(fetch, false, 0, text, NULL, 0);
}
