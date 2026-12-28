/* The only owner of the graphics chip's settings. Each setter compares with what the chip has, and sends only what changed. */
#include "internal.h"
#include <string.h>

#define FLAT GX_VTXFMT0
#define SOLID GX_VTXFMT1

/* Bits of `kind`: PART_ as in engine.h, and these. */
#define KIND_LETTERS 16
#define KIND_SHINE 32
#define KIND_HIGHLIGHT 64

enum { NOTHING, FLAT_SPACE, DEEP_SPACE };

/* What the chip has been told. */
static struct {
	int space, blend, kind, depth, cull;
	const Texture *texture, *room;
	const void *places, *palette;
	uint32_t material, tint, highlight, shine;
} now;

static Mtx44 deep_projection;
static Light light;

static struct {
	bool on;
	f32 start, end, near, far;
	uint32_t colour;
} fog;

void gfx_forget(void)
{
	memset(&now, 0xFF, sizeof now); /* -1 is no setting at all, so everything is sent again */
	now.texture = now.room = NULL;
	now.places = now.palette = NULL;
	now.space = NOTHING;
	now.material = now.tint = now.highlight = now.shine = 0;
	GX_SetChanMatColor(GX_COLOR0A0, colour_of(0));
	GX_SetTevColor(GX_TEVREG0, colour_of(0));
	GX_SetTevColor(GX_TEVREG1, colour_of(0));
	GX_SetTevKColor(GX_KCOLOR0, colour_of(0));
}

void gfx_start(void)
{
	/* One layout for flat drawing and one for models. They never change, so tools can write lists for them. */
	GX_SetVtxAttrFmt(FLAT, GX_VA_POS, GX_POS_XY, GX_S16, 4);
	GX_SetVtxAttrFmt(FLAT, GX_VA_CLR0, GX_CLR_RGBA, GX_RGBA8, 0);
	GX_SetVtxAttrFmt(FLAT, GX_VA_TEX0, GX_TEX_ST, GX_U16, 15);
	GX_SetVtxAttrFmt(SOLID, GX_VA_POS, GX_POS_XYZ, GX_S16, 14);
	GX_SetVtxAttrFmt(SOLID, GX_VA_NRM, GX_NRM_XYZ, GX_S8, 0);
	GX_SetVtxAttrFmt(SOLID, GX_VA_CLR0, GX_CLR_RGBA, GX_RGBA8, 0);
	GX_SetVtxAttrFmt(SOLID, GX_VA_TEX0, GX_TEX_ST, GX_S16, 10);
	GX_SetCurrentMtx(GX_PNMTX0);
	GX_SetNumChans(1);
	GX_SetDither(GX_TRUE);
	gfx_forget();
}

/* Things that one can see through only look at the depth: they hide nothing. */
static void set_depth(int depth)
{
	if (now.depth == depth)
		return;
	now.depth = depth;
	u8 compare = depth == DEPTH_OFF ? GX_ALWAYS : depth == DEPTH_HIDDEN ? GX_GREATER : GX_LEQUAL;
	GX_SetZMode(depth != DEPTH_OFF, compare, depth == DEPTH_ON);
}

static void set_cull(int cull)
{
	if (now.cull == cull)
		return;
	now.cull = cull;
	GX_SetCullMode((u8)cull);
}

static void set_blend(int blend)
{
	if (now.blend == blend)
		return;
	now.blend = blend;
	if (blend == BLEND_SOLID)
		GX_SetBlendMode(GX_BM_NONE, GX_BL_ONE, GX_BL_ZERO, GX_LO_CLEAR);
	else
		GX_SetBlendMode(GX_BM_BLEND, GX_BL_SRCALPHA, blend == BLEND_GLOW ? GX_BL_ONE : GX_BL_INVSRCALPHA, GX_LO_CLEAR);
}

static void load_texture(const Texture *t, u8 slot)
{
	GXTexObj object;
	bool levels = t->levels > 1;
	u8 wrap = t->repeat ? GX_REPEAT : GX_CLAMP;
	u8 near = t->smooth ? GX_LINEAR : GX_NEAR;
	u8 far = levels ? GX_LIN_MIP_LIN : near;
	GX_InitTexObj(&object, (void *)t->pixels, t->width, t->height, t->format, wrap, wrap, levels);
	GX_InitTexObjLOD(&object, far, near, 0, (f32)(t->levels - 1), 0, GX_FALSE, GX_FALSE, GX_ANISO_1);
	GX_LoadTexObj(&object, slot);
}

static void set_texture(const Texture *t)
{
	if (now.texture == t)
		return;
	now.texture = t;
	load_texture(t, GX_TEXMAP0);
}

/* Which data each corner carries, and where its colour comes from. */
static void set_corners(int kind)
{
	bool normals = kind & PART_NORMALS, colours = kind & PART_COLOURS, numbered = kind & PART_NUMBERED;
	GX_ClearVtxDesc();
	GX_SetVtxDesc(GX_VA_POS, numbered ? GX_INDEX16 : GX_DIRECT);
	if (normals)
		GX_SetVtxDesc(GX_VA_NRM, GX_DIRECT);
	if (colours)
		GX_SetVtxDesc(GX_VA_CLR0, numbered ? GX_INDEX8 : GX_DIRECT);
	if (kind & PART_TEXTURE)
		GX_SetVtxDesc(GX_VA_TEX0, GX_DIRECT);
	u8 source = colours ? GX_SRC_VTX : GX_SRC_REG;
	GX_SetChanCtrl(GX_COLOR0, normals, GX_SRC_REG, source, GX_LIGHT0, GX_DF_CLAMP, GX_AF_NONE);
	GX_SetChanCtrl(GX_ALPHA0, GX_DISABLE, GX_SRC_REG, source, GX_LIGHTNULL, GX_DF_NONE, GX_AF_NONE);
}

/* The first step of a dot: its colour, from the light, the corners and the picture. */
static void mix_surface(int kind)
{
	bool texture = kind & PART_TEXTURE;
	GX_SetTevOrder(
	    GX_TEVSTAGE0, texture ? GX_TEXCOORD0 : GX_TEXCOORDNULL, texture ? GX_TEXMAP0 : GX_TEXMAP_NULL, GX_COLOR0A0);
	GX_SetTevOp(GX_TEVSTAGE0, GX_MODULATE); /* sets the usual ends as well: no bias, clamped, to the picture */
	if (!texture) {
		/* corner colours times the tint, which waits in a register */
		GX_SetTevColorIn(GX_TEVSTAGE0, GX_CC_ZERO, GX_CC_RASC, GX_CC_C0, GX_CC_ZERO);
		GX_SetTevAlphaIn(GX_TEVSTAGE0, GX_CA_ZERO, GX_CA_RASA, GX_CA_A0, GX_CA_ZERO);
	}
	if (kind & KIND_LETTERS) {
		/* letters only say how solid each dot is, so their edges do not go dark */
		GX_SetTevColorIn(GX_TEVSTAGE0, GX_CC_ZERO, GX_CC_ZERO, GX_CC_ZERO, GX_CC_RASC);
	}
}

/* A later step, which changes the colour and leaves alone how solid it is. */
static void mix_more(u8 stage, u8 coordinate, u8 picture, u8 a, u8 b, u8 c, u8 d)
{
	GX_SetTevOrder(stage, coordinate, picture, GX_COLORNULL);
	GX_SetTevOp(stage, GX_PASSCLR);
	GX_SetTevColorIn(stage, a, b, c, d);
	GX_SetTevAlphaIn(stage, GX_CA_ZERO, GX_CA_ZERO, GX_CA_ZERO, GX_CA_APREV);
}

static void set_kind(int kind)
{
	if (now.kind == kind)
		return;
	now.kind = kind;
	set_corners(kind);
	mix_surface(kind);
	u8 stages = 1, coordinates = kind & PART_TEXTURE ? 1 : 0;
	if (kind & KIND_SHINE) {
		/* what the room looks like in the direction this dot faces, times how much it shines */
		GX_SetTexCoordGen(GX_TEXCOORD0 + coordinates, GX_TG_MTX2x4, GX_TG_NRM, GX_TEXMTX0);
		GX_SetTevKColorSel(stages, GX_TEV_KCSEL_K0);
		mix_more(stages++, GX_TEXCOORD0 + coordinates++, GX_TEXMAP1, GX_CC_ZERO, GX_CC_TEXC, GX_CC_KONST, GX_CC_CPREV);
	} else if (coordinates) {
		GX_SetTexCoordGen(GX_TEXCOORD0, GX_TG_MTX2x4, GX_TG_TEX0, GX_IDENTITY);
	}
	if (kind & KIND_HIGHLIGHT)
		mix_more(stages++, GX_TEXCOORDNULL, GX_TEXMAP_NULL, GX_CC_CPREV, GX_CC_C1, GX_CC_A1, GX_CC_ZERO);
	GX_SetNumTexGens(coordinates);
	GX_SetNumTevStages(stages);
}

/* A colour for the whole model: the register that stands in for corner colours. */
static void set_material(uint32_t colour)
{
	if (now.material == colour)
		return;
	now.material = colour;
	GX_SetChanMatColor(GX_COLOR0A0, colour_of(colour));
}

/* What mix_surface multiplies colours with when there is no picture. */
static void set_tint(uint32_t colour)
{
	if (now.tint == colour)
		return;
	now.tint = colour;
	GX_SetTevColor(GX_TEVREG0, colour_of(colour));
}

static void set_highlight(uint32_t colour)
{
	if (now.highlight == colour)
		return;
	now.highlight = colour;
	GX_SetTevColor(GX_TEVREG1, colour_of(colour));
}

static void set_shine(const Texture *room, uint32_t amount)
{
	if (now.room != room) {
		now.room = room;
		load_texture(room, GX_TEXMAP1);
	}
	if (now.shine == amount)
		return;
	now.shine = amount;
	GX_SetTevKColor(GX_KCOLOR0, colour_of(amount));
}

static void set_tables(const Part *part)
{
	if (now.places != part->places) {
		now.places = part->places;
		GX_SetArray(GX_VA_POS, (void *)part->places, sizeof part->places[0]);
	}
	if (part->palette && now.palette != part->palette) {
		now.palette = part->palette;
		GX_SetArray(GX_VA_CLR0, (void *)part->palette, sizeof part->palette[0]);
	}
}

/* ---- flat drawing ---- */

static void enter_flat(void)
{
	if (now.space == FLAT_SPACE)
		return;
	now.space = FLAT_SPACE;
	Mtx44 projection;
	Mtx still;
	guOrtho(projection, 0, 480, 0, 640, 0, 1);
	GX_LoadProjectionMtx(projection, GX_ORTHOGRAPHIC);
	guMtxIdentity(still);
	GX_LoadPosMtxImm(still, GX_PNMTX0);
	if (fog.on)
		GX_SetFog(GX_FOG_NONE, 0, 0, 0, 0, (GXColor){0, 0, 0, 0});
	set_depth(DEPTH_OFF);
	set_cull(GX_CULL_NONE);
	GX_SetAlphaCompare(GX_ALWAYS, 0, GX_AOP_AND, GX_ALWAYS, 0);
}

void eng_flat(const Texture *texture, const Corner *corners, int count, int blend)
{
	enter_flat();
	set_blend(blend);
	set_kind(PART_COLOURS | PART_TEXTURE | (texture->format == GX_TF_I4 ? KIND_LETTERS : 0));
	set_texture(texture);
	GX_Begin(GX_QUADS, FLAT, (u16)count);
	const u32 *word = (const u32 *)corners; /* a corner is exactly three words */
	for (const u32 *end = word + count * 3; word < end; word += 3) {
		wgPipe->U32 = word[0];
		wgPipe->U32 = word[1];
		wgPipe->U32 = word[2];
	}
	GX_End();
}

/* ---- the world with depth ---- */

void eng_space(const float projection[4][4], const Light *with)
{
	memcpy(deep_projection, projection, sizeof deep_projection);
	light = *with;
	fog.on = false;
	now.space = NOTHING;
}

void eng_fog(float start, float end, float near, float far, uint32_t colour)
{
	fog = (typeof(fog)){true, start, end, near, far, colour};
	now.space = NOTHING;
}

/* The sun: a lamp so far away that its light comes from one direction. */
static void set_light(void)
{
	const f32 far = 1e4f;
	GXLightObj object;
	memset(&object, 0, sizeof object);
	GX_InitLightPos(&object, light.direction[0] * far, light.direction[1] * far, light.direction[2] * far);
	GX_InitLightColor(&object, colour_of(light.colour));
	GX_InitLightAttn(&object, 1, 0, 0, 1, 0, 0);
	GX_LoadLightObj(&object, GX_LIGHT0);
	GX_SetChanAmbColor(GX_COLOR0A0, colour_of(light.ambient));
}

static void enter_deep(void)
{
	if (now.space == DEEP_SPACE)
		return;
	now.space = DEEP_SPACE;
	GX_LoadProjectionMtx(deep_projection, GX_PERSPECTIVE);
	set_light();
	if (fog.on)
		GX_SetFog(GX_FOG_PERSP_LIN, fog.start, fog.end, fog.near, fog.far, colour_of(fog.colour));
	GX_SetAlphaCompare(GX_GREATER, 8, GX_AOP_AND, GX_ALWAYS, 0); /* holes in textures do not hide what is behind them */
}

/* One colour times another, where 255 is one. */
static uint32_t multiply(uint32_t a, uint32_t b)
{
	if (b == 0xFFFFFFFFu)
		return a;
	uint32_t out = 0;
	for (int shift = 0; shift < 32; shift += 8) {
		uint32_t product = (a >> shift & 255) * (b >> shift & 255);
		out |= (product + 127) / 255 << shift;
	}
	return out;
}

static Look look;

/* Turns the way a surface faces into a place in the picture of the room, whose middle is straight ahead. */
static void load_room_matrix(const float normals[3][4])
{
	Mtx room;
	memset(room, 0, sizeof room);
	for (int i = 0; i < 3; i++) {
		room[0][i] = normals[0][i] * .48f;
		room[1][i] = normals[1][i] * -.48f;
	}
	room[0][3] = room[1][3] = .5f;
	GX_LoadTexMtxImm(room, GX_TEXMTX0, GX_MTX2x4);
}

void eng_model(const float place[3][4], const float normals[3][4], const Look *with)
{
	look = *with;
	enter_deep();
	set_blend(look.blend);
	set_depth(look.depth);
	set_cull(GX_CULL_BACK);
	GX_LoadPosMtxImm((MtxP)place, GX_PNMTX0);
	GX_LoadNrmMtxImm((MtxP)normals, GX_PNMTX0);
	if (look.room) {
		load_room_matrix(normals);
		set_shine(look.room, look.shine);
	}
	if (look.highlight & 255)
		set_highlight(look.highlight);
}

void eng_part(const Part *part, const Run *runs, int count)
{
	int extra = (look.highlight & 255 ? KIND_HIGHLIGHT : 0) | (look.room && part->kind & PART_NORMALS ? KIND_SHINE : 0);
	set_kind((int)part->kind | extra);
	if (part->texture) {
		set_texture(part->texture);
		set_material(multiply(part->colour, look.tint));
	} else {
		set_material(part->colour);
		set_tint(look.tint);
	}
	if (part->kind & PART_NUMBERED)
		set_tables(part);
	for (const Run *run = runs; run < runs + count; run++)
		GX_CallDispList((void *)run->list, run->bytes);
}

void eng_board(const float corners[4][3], const uint16_t part[4], const Texture *texture, uint32_t tint, int blend)
{
	Mtx still;
	enter_deep();
	set_blend(blend);
	set_depth(blend == BLEND_GLOW ? DEPTH_LOOK_ONLY : DEPTH_ON);
	set_cull(GX_CULL_NONE);
	set_kind(PART_COLOURS | PART_TEXTURE);
	set_texture(texture);
	guMtxScale(still, 256, 256, 256); /* corners are seen from the camera already, and fit in 512 to each side */
	GX_LoadPosMtxImm(still, GX_PNMTX0);
	const u16 across[4] = {part[0], part[2], part[2], part[0]}, down[4] = {part[1], part[1], part[3], part[3]};
	GX_Begin(GX_QUADS, SOLID, 4);
	for (int i = 0; i < 4; i++) {
		GX_Position3s16((s16)(corners[i][0] * 64), (s16)(corners[i][1] * 64), (s16)(corners[i][2] * 64));
		GX_Color1u32(tint);
		GX_TexCoord2s16((s16)(across[i] / 32), (s16)(down[i] / 32));
	}
	GX_End();
}

void gfx_before_copy(void)
{
	set_depth(DEPTH_ON); /* the clear that comes with the copy obeys the write switches */
	GX_SetColorUpdate(GX_TRUE);
}

void eng_flush(void *memory, uint32_t bytes)
{
	DCFlushRange(memory, bytes);
	GX_InvVtxCache();
	GX_InvalidateTexAll();
}

void eng_wait_graphics(void)
{
	GX_DrawDone();
}
