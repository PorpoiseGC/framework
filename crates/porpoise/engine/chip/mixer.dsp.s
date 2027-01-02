/* The mixer that runs on the sound chip (DSP). `tool/chip_program.py` assembles it into `../chip_program.h`, and `../chip.c` tells it what to mix. docs/contributing/sound-chip.md explains both.

   For each block, the CPU sends 0xFACE0001 and then the address of a head. The head leads to the voices, and says where the finished block goes. The chip keeps nothing between two blocks: what the next block needs goes back into the head and the voices. So another program, such as the one for memory cards, can have the chip in between.

   Order: sounds, echo, low-pass and volume of all sounds, music, the CPU's own samples, limiter. The program mixes at a quarter of the volume, so that loud sums do not overflow. */

DMACR:	equ	0xffc9
DMABLEN:	equ	0xffcb
DMADSPM:	equ	0xffcd
DMAMMEMH:	equ	0xffce
DMAMMEML:	equ	0xffcf
ACFMT:	equ	0xffd1
ACSAH:	equ	0xffd4
ACCAH:	equ	0xffd8
ACCAL:	equ	0xffd9
ACPDS:	equ	0xffda
ACYN1:	equ	0xffdb
ACYN2:	equ	0xffdc
ACDAT:	equ	0xffdd
ACGAN:	equ	0xffde
DIRQ:	equ	0xfffb
DMBH:	equ	0xfffc
DMBL:	equ	0xfffd
CMBH:	equ	0xfffe
CMBL:	equ	0xffff

BLOCK:	equ	256

/* Data memory. The right side follows the left side. The assembler ignores case, so no label may have one of these names. */
LEFT:	equ	0x0000
RIGHT:	equ	0x0100
SEND:	equ	0x0200	/* what goes into the echo */
SOUND:	equ	0x0300	/* the samples of one voice, before its volumes are applied */
VOICE:	equ	0x0400	/* the voice that is mixed now: `Record` in chip.c */
HEAD:	equ	0x0480	/* `Head` in chip.c */
TAPS:	equ	0x0800	/* four pieces of the echo's lines, 272 words each. Later the CPU's samples, then the finished block */
BEFORE:	equ	0x0a00	/* the block before this one, which is finished now. Until then, the echo needs these words */
LINES:	equ	0x0c40	/* what goes into the two lines, 256 words each */
WORK:	equ	0x0f00

HEADH:	equ	WORK
HEADL:	equ	WORK+1
VOICEH:	equ	WORK+2
VOICEL:	equ	WORK+3
VOICES_LEFT:	equ	WORK+4
TAP0:	equ	WORK+5
TAP1:	equ	WORK+6
TAP2:	equ	WORK+7
TAP3:	equ	WORK+8

/* A voice. The program writes the first 32 words back to main memory. */
V_REPEATS:	equ	VOICE	/* 0 no, 1 from its loop start, 2 a ring that is refilled */
V_ENDED:	equ	VOICE+1
V_PLACES:	equ	VOICE+2	/* start, end, now: 32 bits each */
V_NOWH:	equ	VOICE+6
V_NOWL:	equ	VOICE+7
V_FORMAT:	equ	VOICE+8
V_GAIN:	equ	VOICE+9
V_PACK:	equ	VOICE+10
V_YN1:	equ	VOICE+11
V_YN2:	equ	VOICE+12
V_LOOP_PACK:	equ	VOICE+13
V_LOOP_YN1:	equ	VOICE+14
V_LOOP_YN2:	equ	VOICE+15
V_PART:	equ	VOICE+16
V_STEPH:	equ	VOICE+17
V_STEPL:	equ	VOICE+18
V_BEFORE:	equ	VOICE+19
V_SAMPLE:	equ	VOICE+20
V_LOW_PASS:	equ	VOICE+21	/* 0 none */
V_FILTERED:	equ	VOICE+22
V_FRESH:	equ	VOICE+23	/* samples to read before the first */
V_FINISHED:	equ	VOICE+24
V_VOLUMES:	equ	VOICE+32	/* left, right and echo: volume and change for each sample, 32 bits each */
V_GUESSES:	equ	VOICE+44

/* The head. The program writes the first 32 words back to main memory. */
H_OUT:	equ	HEAD
H_VOICESH:	equ	HEAD+2
H_VOICESL:	equ	HEAD+3
H_SOUNDS:	equ	HEAD+4
H_MUSIC:	equ	HEAD+5
H_ECHO_LAST:	equ	HEAD+6	/* both sides */
H_MUFFLED:	equ	HEAD+8	/* both sides */
H_NEEDED:	equ	HEAD+10	/* the gain that the waiting block needs */
H_HELD:	equ	HEAD+11	/* the limiter's gain */
H_RISE:	equ	HEAD+12	/* the highest gain that the limiter may reach in this block */
H_LIMIT:	equ	HEAD+13
H_MUFFLE:	equ	HEAD+14	/* 0 none */
H_HAS_ECHO:	equ	HEAD+15
H_VOLUME:	equ	HEAD+16	/* of all sounds: volume and change */
H_CPUH:	equ	HEAD+20	/* the CPU's own samples, or 0 */
H_CPUL:	equ	HEAD+21
H_FINISHED:	equ	HEAD+22	/* the final write reached main memory */
H_TAPS:	equ	HEAD+32	/* for each of four: address, words to skip */
H_LINES:	equ	HEAD+44	/* two addresses */
H_MIRROR:	equ	HEAD+48	/* 1: also write both lines behind their ends */
H_MIRRORS:	equ	HEAD+49	/* two addresses */
H_KEEP:	equ	HEAD+53	/* the coefficients of the echo */
H_NEAR:	equ	HEAD+54
H_CROSS:	equ	HEAD+55
H_FEED:	equ	HEAD+56
H_AGAIN:	equ	HEAD+57
H_WET:	equ	HEAD+58
H_WET2:	equ	HEAD+59
H_WAITING:	equ	HEAD+60	/* where the waiting block is in main memory */

_start:
	jmp	begin
	jmp	nothing
	jmp	nothing
	jmp	nothing
	jmp	nothing
	jmp	sample_end
	jmp	nothing
	jmp	nothing

/* At 0x10: another program had the chip, and this one is back. */
come_back:
	call	set_up
	si	@DMBH,#0xdcd1
	si	@DMBL,#0x0001
	si	@DIRQ,#0x01
	jmp	wait

begin:
	call	set_up
	si	@DMBH,#0xdcd1
	si	@DMBL,#0x0000
	si	@DIRQ,#0x01
	jmp	wait

set_up:
	sbset	#0x02
	sbset	#0x03
	sbclr	#0x04
	sbset	#0x05
	sbset	#0x06
	s16
	clr15
	m2
	lri	$config,#0xff
	lri	$wr0,#0xffff
	lri	$wr1,#0xffff
	lri	$wr2,#0xffff
	lri	$wr3,#0xffff
	ret

/* In 16-bit mode, a load leaves the top byte of an accumulator as it was, and a comparison sees it. */
wait:
	s40
	call	receive
	mrr	$acc1.m,$acc0.m
	s16
	cmpi	$acc1.m,#0xface
	jne	wait
	call	receive
	sr	@HEADH,$acc0.m
	sr	@HEADL,$acc0.l
	si	@DMACR,#0
	lri	$acc1.m,#HEAD
	lri	$acc1.l,#128
	call	dma

/* Each voice is rounded down by half a step on average, so both sides start half a step for each voice higher. */
	clr	$acc0
	clr	$acc1
	lr	$acc0.m,@H_SOUNDS
	lr	$acx0.h,@H_MUSIC
	addr	$acc0.m,$acx0.h
	lsr	$acc0,#1
	lri	$ar0,#LEFT
	lri	$acx0.l,#512
	loop	$acx0.l
	srri	@$ar0,$acc0.m
	lri	$acx0.l,#256
	loop	$acx0.l
	srri	@$ar0,$acc1.m

	lr	$acc0.m,@H_VOICESH
	lr	$acc0.l,@H_VOICESL
	sr	@VOICEH,$acc0.m
	sr	@VOICEL,$acc0.l
	lr	$acc0.m,@H_SOUNDS
	call	mix_voices
	clr	$acc0
	lr	$acc0.m,@H_HAS_ECHO
	tst	$acc0
	callne	add_echo
	call	all_sounds
	lr	$acc0.m,@H_MUSIC
	call	mix_voices
	call	add_cpu
	call	limit

	lri	$acc0.m,#1
	sr	@H_FINISHED,$acc0.m
	si	@DMACR,#1
	lr	$acc0.m,@HEADH
	lr	$acc0.l,@HEADL
	lri	$acc1.m,#HEAD
	lri	$acc1.l,#64
	call	dma
/* Done. The CPU answers with 3 to go on, or with 1 if another program needs the chip. */
	si	@DMBH,#0xdcd1
	si	@DMBL,#0x0002
	si	@DIRQ,#0x01
	call	receive
	clr	$acc1
	mrr	$acc1.m,$acc0.l
	cmpi	$acc1.m,#1
	jeq	hand_over
	jmp	wait

mix_voices:
	sr	@VOICES_LEFT,$acc0.m
next_voice:
	clr	$acc0
	lr	$acc0.m,@VOICES_LEFT
	tst	$acc0
	reteq
	decm	$acc0.m
	sr	@VOICES_LEFT,$acc0.m
	si	@DMACR,#0
	call	copy_voice
	call	mix_voice
	lri	$acc0.m,#1
	sr	@V_FINISHED,$acc0.m
	si	@DMACR,#1
	lri	$acc1.l,#64
	call	copy_some
	clr	$acc0
	lr	$acc0.m,@VOICEH
	lr	$acc0.l,@VOICEL
	clr	$acc1
	lri	$acc1.l,#128
	add	$acc0,$acc1
	sr	@VOICEH,$acc0.m
	sr	@VOICEL,$acc0.l
	jmp	next_voice

copy_voice:
	lri	$acc1.l,#128
copy_some:
	lri	$acc1.m,#VOICE
	lr	$acc0.m,@VOICEH
	lr	$acc0.l,@VOICEL
	jmp	dma

mix_voice:
	lr	$acc0.m,@V_FORMAT
	srs	@ACFMT,$acc0.m
	lri	$ar0,#V_GUESSES
	lri	$ar1,#0xffa0
	lri	$ix0,#16
	bloop	$ix0,guesses_end
	lrri	$acc0.m,@$ar0
guesses_end:
	srri	@$ar1,$acc0.m
	lri	$ar0,#V_PLACES
	lri	$ar1,#ACSAH
	lri	$ix0,#6
	bloop	$ix0,places_end
	lrri	$acc0.m,@$ar0
places_end:
	srri	@$ar1,$acc0.m
	lr	$acc0.m,@V_GAIN
	srs	@ACGAN,$acc0.m
	lr	$acc0.m,@V_PACK
	srs	@ACPDS,$acc0.m
	lr	$acc0.m,@V_YN1
	srs	@ACYN1,$acc0.m
	lr	$acc0.m,@V_YN2
	srs	@ACYN2,$acc0.m

/* Pitch: a line between two samples. acc1 is the step, ix2 the part, acx0 the two samples. */
	lr	$ix2,@V_PART
	lr	$acc1.m,@V_STEPH
	lr	$acc1.l,@V_STEPL
	lr	$acx0.l,@V_BEFORE
	lr	$acx0.h,@V_SAMPLE
	lr	$ix0,@V_FRESH
	bloop	$ix0,fresh_end
	mrr	$acx0.l,$acx0.h
fresh_end:
	lrs	$acx0.h,@ACDAT
	lri	$ar0,#SOUND
	lri	$ix0,#BLOCK
	clr	$acc0
	bloop	$ix0,pitch_end
	mrr	$acc0.l,$ix2
	add	$acc0,$acc1
	bloop	$acc0.m,read_end
	mrr	$acx0.l,$acx0.h
read_end:
	lrs	$acx0.h,@ACDAT
	mrr	$ix2,$acc0.l
	clr	$acc0
	mrr	$acc0.l,$ix2
	lsr	$acc0,#1
	mrr	$acx1.h,$acc0.l
	mulx	$acx0.h,$acx1.h
	msubx	$acx0.l,$acx1.h
	movpz	$acc0
	addr	$acc0.m,$acx0.l
	srri	@$ar0,$acc0.m
pitch_end:
	clr	$acc0

	sr	@V_PART,$ix2
	sr	@V_BEFORE,$acx0.l
	sr	@V_SAMPLE,$acx0.h
	sr	@V_FRESH,$acc0.m
	lrs	$acc0.m,@ACCAH
	sr	@V_NOWH,$acc0.m
	lrs	$acc0.m,@ACCAL
	sr	@V_NOWL,$acc0.m
	lrs	$acc0.m,@ACPDS
	sr	@V_PACK,$acc0.m
	lrs	$acc0.m,@ACYN1
	sr	@V_YN1,$acc0.m
	lrs	$acc0.m,@ACYN2
	sr	@V_YN2,$acc0.m

	clr	$acc1
	lr	$acc1.m,@V_LOW_PASS
	tst	$acc1
	jeq	no_filter
	clr	$acc0
	lr	$acc0.m,@V_FILTERED
	lri	$ar0,#SOUND
	call	low_pass
	jmp	is_filtered
/* A low-pass that starts later goes on from the last sample. From another value, it would click. */
no_filter:
	lr	$acc0.m,@SOUND+255
is_filtered:
	sr	@V_FILTERED,$acc0.m

	lri	$ar3,#V_VOLUMES
	lri	$ar1,#LEFT
	call	add_to_bus
	lri	$ar1,#RIGHT
	call	add_to_bus
	lri	$ar1,#SEND
/* falls through */

/* Adds a voice to one side, in three steps for each sample. Silent sides are skipped. */
add_to_bus:
	clr	$acc1
	clr	$acc0
	lrri	$acc1.m,@$ar3
	lrri	$acc1.l,@$ar3
	lrri	$acc0.m,@$ar3
	lrri	$acc0.l,@$ar3
	mrr	$acx1.h,$acc0.m
	mrr	$acx1.l,$acc0.l
	tst	$acc0
	jne	is_heard
	tst	$acc1
	reteq
is_heard:
	mrr	$ar2,$ar1
	lri	$ar0,#SOUND
	s40
	lri	$ix0,#BLOCK
	lrri	$acx0.h,@$ar0
	bloop	$ix0,bus_end
	mulc'l	$acc1.m,$acx0.h : $acc0.m,@$ar1
	addp'l	$acc0 : $acx0.h,@$ar0
bus_end:
	addax's	$acc1,$acx1 : @$ar2,$acc0.m
	s16
	ret

/* 256 samples at ar0, in place. acc1.m is how much of each new sample comes through, and acc0.m the last result. */
low_pass:
	mrr	$acx1.l,$acc1.m
	neg	$acc1
	addi	$acc1.m,#0x7fff
	mrr	$acx1.h,$acc1.m
	mrr	$ar2,$ar0
	lri	$ix0,#BLOCK
	lrri	$acx0.l,@$ar0
	bloop	$ix0,low_pass_end
	mulx'l	$acx0.l,$acx1.l : $acx0.l,@$ar0
	mrr	$acx0.h,$acc0.m
	maddx	$acx0.h,$acx1.h
	movpz	$acc0
low_pass_end:
	srri	@$ar2,$acc0.m
	ret

/* The reader is at the end of the sample, and goes on at the start. After a sound that does not repeat, it gives zeros. */
sample_end:
	mrr	$st1,$acc0.m
	lr	$acc0.m,@V_REPEATS
	andf	$acc0.m,#3
	jlz	stops
	andf	$acc0.m,#2
	jlz	from_loop_start
	lr	$acc0.m,@V_LOOP_PACK
	srs	@ACPDS,$acc0.m
	lrs	$acc0.m,@ACYN1
	srs	@ACYN1,$acc0.m
	lrs	$acc0.m,@ACYN2
	srs	@ACYN2,$acc0.m
	mrr	$acc0.m,$st1
	rti
from_loop_start:
	lr	$acc0.m,@V_LOOP_PACK
	srs	@ACPDS,$acc0.m
	lr	$acc0.m,@V_LOOP_YN1
	srs	@ACYN1,$acc0.m
	lr	$acc0.m,@V_LOOP_YN2
	srs	@ACYN2,$acc0.m
	mrr	$acc0.m,$st1
	rti
stops:
	lri	$acc0.m,#1
	sr	@V_ENDED,$acc0.m
/* The reader gives zeros until a write to ACYN2. Leave it stopped until the next voice sets its own format and addresses. */
	mrr	$acc0.m,$st1
nothing:
	rti

/* The low-pass and the volume of all sounds together. */
all_sounds:
	clr	$acc1
	lr	$acc1.m,@H_MUFFLE
	tst	$acc1
	jeq	no_low_pass
	clr	$acc0
	lr	$acc0.m,@H_MUFFLED
	lri	$ar0,#LEFT
	call	low_pass
	sr	@H_MUFFLED,$acc0.m
	clr	$acc1
	lr	$acc1.m,@H_MUFFLE
	clr	$acc0
	lr	$acc0.m,@H_MUFFLED+1
	lri	$ar0,#RIGHT
	call	low_pass
	sr	@H_MUFFLED+1,$acc0.m
	jmp	set_volume
no_low_pass:
	lr	$acc0.m,@LEFT+255
	sr	@H_MUFFLED,$acc0.m
	lr	$acc0.m,@RIGHT+255
	sr	@H_MUFFLED+1,$acc0.m
set_volume:
	lri	$ar0,#LEFT
	call	slide
	lri	$ar0,#RIGHT
slide:
	clr	$acc1
	lr	$acc1.m,@H_VOLUME
	lr	$acc1.l,@H_VOLUME+1
	lr	$acx1.h,@H_VOLUME+2
	lr	$acx1.l,@H_VOLUME+3
	mrr	$ar2,$ar0
	lri	$ix0,#BLOCK
	lrri	$acx0.h,@$ar0
	bloop	$ix0,slide_end
	mulc'l	$acc1.m,$acx0.h : $acx0.h,@$ar0
	addax	$acc1,$acx1
	movpz	$acc0
slide_end:
	srri	@$ar2,$acc0.m
	ret

/* The CPU's own samples, left and right in turn. */
add_cpu:
	clr	$acc0
	lr	$acc0.m,@H_CPUH
	lr	$acc0.l,@H_CPUL
	tst	$acc0
	reteq
	si	@DMACR,#0
	lri	$acc1.m,#TAPS
	lri	$acc1.l,#1024
	call	dma
	lri	$ar1,#LEFT
	lri	$ar2,#TAPS
	call	add_side
	lri	$ar2,#TAPS+1
add_side:
	lri	$ix2,#2
	lri	$ix0,#BLOCK
	s40
	bloop	$ix0,add_side_end
	lrrn	$acc0.m,@$ar2
	asr	$acc0,#2
	lrr	$acx0.h,@$ar1
	addr	$acc0.m,$acx0.h
add_side_end:
	srri	@$ar1,$acc0.m
	s16
	ret

/* The limiter. Each block waits in main memory until the next one is mixed. So the volume goes down in the 64 samples before a loud block, and not after it began. It goes up again slowly. */
limit:
	si	@DMACR,#0
	lri	$acc1.m,#BEFORE
	call	waiting_block
	si	@DMACR,#1
	lri	$acc1.m,#LEFT
	call	waiting_block
	s40
	clr	$acc1
	lri	$ar0,#LEFT
	lri	$ix0,#512
	bloop	$ix0,peak_end
	lrri	$acc0.m,@$ar0
	abs	$acc0
	cmp
	ifgt
	mrr	$acc1.m,$acc0.m
peak_end:
	nop
	clr	$acc0
	lr	$acc0.m,@H_LIMIT
	cmp
	jge	is_quiet
/* limit / peak, one bit after the other. The bits of the result move up from below. */
	lri	$ix0,#15
	bloop	$ix0,divide_end
	asl	$acc0,#1
	cmp
	jlt	divide_end
	sub	$acc0,$acc1
	inc	$acc0
divide_end:
	nop
	mrr	$acx0.h,$acc0.l
	clr	$acc0
	mrr	$acc0.m,$acx0.h
	jmp	has_fit
is_quiet:
	lri	$acc0.m,#0x7fff
has_fit:
	clr	$acc1
	lr	$acc1.m,@H_NEEDED
	sr	@H_NEEDED,$acc0.m
	cmp
	ifgt
	mrr	$acc0.m,$acc1.m
	clr	$acc1
	lr	$acc1.m,@H_RISE
	cmp
	ifgt
	mrr	$acc0.m,$acc1.m
	clr	$acc1
	lr	$acc1.m,@H_HELD
	sr	@H_HELD,$acc0.m
	mrr	$ix3,$acc0.m
	mrr	$ix1,$acc1.m
	sub	$acc0,$acc1
	asr	$acc0,#6
	mrr	$acx1.h,$acc0.m
	mrr	$acx1.l,$acc0.l
	lri	$ix2,#2
	lri	$ar0,#BEFORE
	lri	$ar2,#TAPS+1
	call	finish_side
	lri	$ar0,#BEFORE+256
	lri	$ar2,#TAPS
	call	finish_side
	s16
	si	@DMACR,#1
	lr	$acc0.m,@H_OUT
	lr	$acc0.l,@H_OUT+1
	lri	$acc1.m,#TAPS
	lri	$acc1.l,#1024
	jmp	dma

waiting_block:
	lr	$acc0.m,@H_WAITING
	lr	$acc0.l,@H_WAITING+1
	lri	$acc1.l,#1024
	jmp	dma

/* The hardware takes the right side first. */
finish_side:
	clr	$acc1
	mrr	$acc1.m,$ix1
	lri	$ix0,#64
	bloop	$ix0,ramp_end
	lrri	$acx0.h,@$ar0
	mulc	$acc1.m,$acx0.h
	addax	$acc1,$acx1
	movp	$acc0
	asl	$acc0,#2
ramp_end:
	srrn	@$ar2,$acc0.m
	mrr	$acx0.l,$ix3
	mrr	$acc1.m,$acx0.l
	lri	$ix0,#192
	bloop	$ix0,rest_end
	lrri	$acx0.h,@$ar0
	mulc	$acc1.m,$acx0.h
	movp	$acc0
	asl	$acc0,#2
rest_end:
	srrn	@$ar2,$acc0.m
	ret

/* Two delay lines that feed each other through a low-pass. */
add_echo:
	si	@DMACR,#0
	lri	$ar0,#H_TAPS
	lri	$ar1,#TAP0
	lri	$ix1,#TAPS
	lri	$ix0,#4
	bloop	$ix0,taps_end
	lrri	$acc0.m,@$ar0
	lrri	$acc0.l,@$ar0
	mrr	$acc1.m,$ix1
	lri	$acc1.l,#544
	call	dma
	clr	$acc1
	mrr	$acc1.m,$ix1
	lrri	$acx1.h,@$ar0
	addr	$acc1.m,$acx1.h
	srri	@$ar1,$acc1.m
	mrr	$acc1.m,$ix1
	addi	$acc1.m,#272
taps_end:
	mrr	$ix1,$acc1.m

/* a = keep a + near p + cross q2, in the place of p. The same for b with q and p2. */
	lr	$ar0,@TAP0
	lr	$ar1,@TAP3
	lri	$ar3,#H_ECHO_LAST
	call	soften
	lr	$ar0,@TAP1
	lr	$ar1,@TAP2
	call	soften

/* into the lines: feed echo + again of the other side */
	lr	$acx0.l,@H_FEED
	lr	$acx0.h,@H_AGAIN
	lri	$ar0,#SEND
	lr	$ar1,@TAP1
	lri	$ar2,#LINES
	call	blend
	lri	$ar0,#SEND
	lr	$ar1,@TAP0
	call	blend

/* what is heard: wet a + wet2 p2 */
	lr	$acx0.l,@H_WET
	lr	$acx0.h,@H_WET2
	lr	$ar0,@TAP0
	lr	$ar1,@TAP2
	lri	$ar2,#LEFT
	call	blend_in
	lr	$ar0,@TAP1
	lr	$ar1,@TAP3
	call	blend_in

	si	@DMACR,#1
	lri	$ar0,#H_LINES
	call	write_lines
	clr	$acc0
	lr	$acc0.m,@H_MIRROR
	tst	$acc0
	reteq
	lri	$ar0,#H_MIRRORS
write_lines:
	lrri	$acc0.m,@$ar0
	lrri	$acc0.l,@$ar0
	lri	$acc1.m,#LINES
	lri	$acc1.l,#512
	call	dma
	lrri	$acc0.m,@$ar0
	lrri	$acc0.l,@$ar0
	lri	$acc1.m,#0x0d40
	lri	$acc1.l,#512
	jmp	dma

soften:
	mrr	$ar2,$ar0
	lr	$acx0.l,@H_NEAR
	lr	$acx0.h,@H_CROSS
	clr	$acc0
	clr	$acc1
	lr	$acc1.m,@H_KEEP
	s40
	lrr	$acc0.m,@$ar3
	lri	$ix0,#BLOCK
	lrri	$acx1.l,@$ar0
	bloop	$ix0,soften_end
	mulx'l	$acx0.l,$acx1.l : $acx1.h,@$ar1
	maddx'l	$acx0.h,$acx1.h : $acx1.l,@$ar0
	mrr	$acx1.h,$acc0.m
	maddc	$acc1.m,$acx1.h
	movpz	$acc0
soften_end:
	srri	@$ar2,$acc0.m
	srri	@$ar3,$acc0.m
	s16
	ret

blend:
	lri	$ix0,#BLOCK
	s40
	lrri	$acx1.l,@$ar0
	bloop	$ix0,blend_end
	mulx'l	$acx0.l,$acx1.l : $acx1.h,@$ar1
	maddx'l	$acx0.h,$acx1.h : $acx1.l,@$ar0
	movpz	$acc0
blend_end:
	srri	@$ar2,$acc0.m
	s16
	ret

blend_in:
	lri	$ix0,#BLOCK
	s40
	lrri	$acx1.l,@$ar0
	bloop	$ix0,blend_in_end
	mulx'l	$acx0.l,$acx1.l : $acx1.h,@$ar1
	maddx'l	$acx0.h,$acx1.h : $acx1.l,@$ar0
	lrr	$acc0.m,@$ar2
	addp	$acc0
blend_in_end:
	srri	@$ar2,$acc0.m
	s16
	ret

receive:
	lrs	$acc0.m,@CMBH
	andcf	$acc0.m,#0x8000
	jlnz	receive
	lrs	$acc0.l,@CMBL
	ret

/* acc0: an address in main memory. acc1: an address in the chip and a number of bytes. */
dma:
	srs	@DMAMMEMH,$acc0.m
	srs	@DMAMMEML,$acc0.l
	srs	@DMADSPM,$acc1.m
	srs	@DMABLEN,$acc1.l
wait_dma:
	lrs	$acc0.m,@DMACR
	andf	$acc0.m,#0x0004
	jlnz	wait_dma
	ret

/* The CPU sends ten mails that say what to save of this program, and which program runs next. The chip's own ROM then loads it and jumps there. */
hand_over:
	call	receive
	mrr	$acx0.h,$acc0.m
	mrr	$acx0.l,$acc0.l
	call	receive
	mrr	$acx1.l,$acc0.l
	call	receive
	mrr	$acx1.h,$acc0.l
	clr	$acc1
	mrr	$acc1.m,$acx1.l
	tst	$acc1
	jeq	nothing_to_keep
	si	@DMACR,#1
	mrr	$acc1.l,$acx1.l
	mrr	$acc1.m,$acx1.h
	mrr	$acc0.m,$acx0.h
	mrr	$acc0.l,$acx0.l
	call	dma
nothing_to_keep:
	call	receive
	mrr	$ix0,$acc0.m
	mrr	$ix1,$acc0.l
	call	receive
	mrr	$ix3,$acc0.l
	call	receive
	mrr	$ix2,$acc0.l
	call	receive
	mrr	$ar0,$acc0.l
	call	receive
	mrr	$acx0.h,$acc0.m
	mrr	$acx0.l,$acc0.l
	call	receive
	mrr	$acx1.l,$acc0.l
	call	receive
	mrr	$acx1.h,$acc0.l
	jmp	0x80b5
