/* Owns the settings of the graphics chip. Each setter compares with what the chip has, and sends only what changed. No other file may change them without calling gfx_forget. */
#include "internal.h"
#include <string.h>

#define FLAT GX_VTXFMT0
#define SOLID GX_VTXFMT1

/* Bits of `kind`: PART_ as in engine.h, and these. */
#define KIND_LETTERS 32
#define KIND_SHINE 64
#define KIND_GLOSS 128
#define KIND_TINT 256
#define KIND_HIGHLIGHT 512

enum { NOTHING, FLAT_SPACE, DEEP_SPACE };

/* The settings that the chip has. */
static struct {
	int space, blend, kind, corners, depth, cull;
	const Texture *texture, *environment, *dull;
	const void *places, *normals, *palette;
	uint32_t material, tint, highlight, reflection;
	bool has_board_matrix;
} now;

static Mtx44 deep_projection;
static Lamp lamps[MOST_LAMPS];
static int lamp_count;
static uint32_t ambient;
static f32 page = 640;
static bool behind;

static struct {
	bool on;
	f32 start, end, near, far;
	uint32_t color;
} fog;

void gfx_forget(void)
{
	memset(&now, 0xFF, sizeof now); /* -1 is no valid setting, so everything is sent again */
	now.texture = now.environment = now.dull = NULL;
	now.places = now.normals = now.palette = NULL;
	now.space = NOTHING;
	now.material = now.tint = now.highlight = now.reflection = 0;
	now.has_board_matrix = false;
	GX_SetChanMatColor(GX_COLOR0A0, color_of(0));
	GX_SetTevColor(GX_TEVREG0, color_of(0));
	GX_SetTevColor(GX_TEVREG1, color_of(0));
	GX_SetTevKColor(GX_KCOLOR0, color_of(0));
}

static void set_formats(void)
{
	/* One vertex format for flat drawing and one for models. They never change, because the build tools write display lists in them. */
	GX_SetVtxAttrFmt(FLAT, GX_VA_POS, GX_POS_XY, GX_S16, 4);
	GX_SetVtxAttrFmt(FLAT, GX_VA_CLR0, GX_CLR_RGBA, GX_RGBA8, 0);
	GX_SetVtxAttrFmt(FLAT, GX_VA_TEX0, GX_TEX_ST, GX_U16, 15);
	GX_SetVtxAttrFmt(SOLID, GX_VA_POS, GX_POS_XYZ, GX_S16, 14);
	GX_SetVtxAttrFmt(SOLID, GX_VA_NRM, GX_NRM_XYZ, GX_S8, 0);
	GX_SetVtxAttrFmt(SOLID, GX_VA_CLR0, GX_CLR_RGBA, GX_RGBA8, 0);
	GX_SetVtxAttrFmt(SOLID, GX_VA_TEX0, GX_TEX_ST, GX_S16, 10);
}

void gfx_start(void)
{
	set_formats();
	GX_SetCurrentMtx(GX_PNMTX0);
	GX_SetNumChans(1);
	GX_SetDither(GX_TRUE);
	gfx_forget();
}

/* Transparent models test the depth and do not write it, so they hide nothing. */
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
	bool levels = t->mip_levels > 1;
	u8 wrap = t->repeat ? GX_REPEAT : GX_CLAMP;
	u8 near = t->smooth ? GX_LINEAR : GX_NEAR;
	u8 far = levels ? (t->nearest_mipmap ? GX_LIN_MIP_NEAR : GX_LIN_MIP_LIN) : near;
	GX_InitTexObj(&object, (void *)t->pixels, t->width, t->height, t->format, wrap, wrap, levels);
	f32 bias = (f32)t->lod_bias * -.1f;
	GX_InitTexObjLOD(&object, far, near, 0, (f32)(t->mip_levels - 1), bias, GX_FALSE, t->anisotropy > 0, t->anisotropy);
	GX_LoadTexObj(&object, slot);
}

static void set_texture(const Texture *t)
{
	if (now.texture == t)
		return;
	now.texture = t;
	load_texture(t, GX_TEXMAP0);
}

/* Which data each vertex has, and where its color comes from. */
static void set_corners(int kind)
{
	kind &= PART_NORMALS | PART_COLORS | PART_TEXTURE | PART_NUMBERED | PART_NUMBERED_NORMALS;
	if (now.corners == kind)
		return;
	now.corners = kind;
	bool normals = kind & PART_NORMALS, colors = kind & PART_COLORS, numbered = kind & PART_NUMBERED;
	GX_ClearVtxDesc();
	GX_SetVtxDesc(GX_VA_POS, numbered ? GX_INDEX16 : GX_DIRECT);
	if (normals)
		GX_SetVtxDesc(GX_VA_NRM, kind & PART_NUMBERED_NORMALS ? GX_INDEX16 : GX_DIRECT);
	if (colors)
		GX_SetVtxDesc(GX_VA_CLR0, numbered ? GX_INDEX8 : GX_DIRECT);
	if (kind & PART_TEXTURE)
		GX_SetVtxDesc(GX_VA_TEX0, GX_DIRECT);
	u8 source = colors ? GX_SRC_VTX : GX_SRC_REG;
	u8 lit = (u8)((GX_LIGHT0 << lamp_count) - GX_LIGHT0); /* one bit for each lamp */
	GX_SetChanCtrl(GX_COLOR0, normals, GX_SRC_REG, source, lit, GX_DF_CLAMP, GX_AF_NONE);
	GX_SetChanCtrl(GX_ALPHA0, GX_DISABLE, GX_SRC_REG, source, GX_LIGHTNULL, GX_DF_NONE, GX_AF_NONE);
}

/* TEV stage 0: the color of a pixel, from the light, the vertex color and the texture. */
static void mix_surface(int kind)
{
	bool texture = kind & PART_TEXTURE;
	GX_SetTevOrder(
	    GX_TEVSTAGE0, texture ? GX_TEXCOORD0 : GX_TEXCOORDNULL, texture ? GX_TEXMAP0 : GX_TEXMAP_NULL, GX_COLOR0A0);
	GX_SetTevOp(GX_TEVSTAGE0, GX_MODULATE); /* also sets no bias, clamping, and the output register */
	if (!texture) {
		/* vertex color times the tint, which is in a TEV register */
		GX_SetTevColorIn(GX_TEVSTAGE0, GX_CC_ZERO, GX_CC_RASC, GX_CC_C0, GX_CC_ZERO);
		GX_SetTevAlphaIn(GX_TEVSTAGE0, GX_CA_ZERO, GX_CA_RASA, GX_CA_A0, GX_CA_ZERO);
	}
	if (kind & KIND_LETTERS) {
		/* A font texture has only opacity, and the color comes from the vertices. With colors in the texture, filtering would darken the edges. */
		GX_SetTevColorIn(GX_TEVSTAGE0, GX_CC_ZERO, GX_CC_ZERO, GX_CC_ZERO, GX_CC_RASC);
	}
}

/* A later TEV stage, which changes the color and keeps the alpha. */
static void mix_more(u8 stage, u8 coordinate, u8 picture, u8 a, u8 b, u8 c, u8 d)
{
	GX_SetTevOrder(stage, coordinate, picture, GX_COLORNULL);
	GX_SetTevOp(stage, GX_PASSCLR);
	GX_SetTevColorIn(stage, a, b, c, d);
	GX_SetTevAlphaIn(stage, GX_CA_ZERO, GX_CA_ZERO, GX_CA_ZERO, GX_CA_APREV);
}

/* The alpha of each color is its gloss. It blends from the blurred to the sharp environment map, and scales the reflection. */
static u8 mix_gloss(void)
{
	GX_SetTexCoordGen(GX_TEXCOORD0, GX_TG_MTX2x4, GX_TG_NRM, GX_TEXMTX0);
	mix_more(GX_TEVSTAGE0, GX_TEXCOORD0, GX_TEXMAP2, GX_CC_ZERO, GX_CC_ZERO, GX_CC_ZERO, GX_CC_TEXC);
	mix_more(GX_TEVSTAGE1, GX_TEXCOORD0, GX_TEXMAP1, GX_CC_CPREV, GX_CC_TEXC, GX_CC_RASA, GX_CC_ZERO);
	mix_more(GX_TEVSTAGE2, GX_TEXCOORDNULL, GX_TEXMAP_NULL, GX_CC_ZERO, GX_CC_CPREV, GX_CC_RASA, GX_CC_RASC);
	GX_SetTevOrder(GX_TEVSTAGE1, GX_TEXCOORD0, GX_TEXMAP1, GX_COLOR0A0);
	GX_SetTevOrder(GX_TEVSTAGE2, GX_TEXCOORDNULL, GX_TEXMAP_NULL, GX_COLOR0A0);
	GX_SetTevAlphaIn(GX_TEVSTAGE2, GX_CA_ZERO, GX_CA_ZERO, GX_CA_ZERO, GX_CA_A0);
	return 3;
}

static void set_kind(int kind)
{
	if (now.kind == kind)
		return;
	now.kind = kind;
	set_corners(kind);
	u8 stages = 1, coordinates = kind & PART_TEXTURE ? 1 : 0;
	if (kind & KIND_GLOSS) {
		stages = mix_gloss();
		coordinates = 1;
	} else {
		mix_surface(kind);
	}
	if (kind & KIND_TINT) {
		mix_more(stages, GX_TEXCOORDNULL, GX_TEXMAP_NULL, GX_CC_ZERO, GX_CC_CPREV, GX_CC_C0, GX_CC_ZERO);
		GX_SetTevAlphaIn(stages++, GX_CA_ZERO, GX_CA_APREV, GX_CA_A0, GX_CA_ZERO);
	}
	if (kind & KIND_SHINE) {
		/* the environment map in the direction that this pixel faces, times the strength of the reflection */
		GX_SetTexCoordGen(GX_TEXCOORD0 + coordinates, GX_TG_MTX2x4, GX_TG_NRM, GX_TEXMTX0);
		GX_SetTevKColorSel(stages, GX_TEV_KCSEL_K0);
		mix_more(stages++, GX_TEXCOORD0 + coordinates++, GX_TEXMAP1, GX_CC_ZERO, GX_CC_TEXC, GX_CC_KONST, GX_CC_CPREV);
	}
	if (kind & PART_TEXTURE)
		GX_SetTexCoordGen(GX_TEXCOORD0, GX_TG_MTX2x4, GX_TG_TEX0, GX_IDENTITY);
	if (kind & KIND_HIGHLIGHT)
		mix_more(stages++, GX_TEXCOORDNULL, GX_TEXMAP_NULL, GX_CC_CPREV, GX_CC_C1, GX_CC_A1, GX_CC_ZERO);
	GX_SetNumTexGens(coordinates);
	GX_SetNumTevStages(stages);
}

/* One color for the whole model, in the register that is used without vertex colors. */
static void set_material(uint32_t color)
{
	if (now.material == color)
		return;
	now.material = color;
	GX_SetChanMatColor(GX_COLOR0A0, color_of(color));
}

/* What mix_surface multiplies colors with when there is no texture. */
static void set_tint(uint32_t color)
{
	if (now.tint == color)
		return;
	now.tint = color;
	GX_SetTevColor(GX_TEVREG0, color_of(color));
}

static void set_highlight(uint32_t color)
{
	if (now.highlight == color)
		return;
	now.highlight = color;
	GX_SetTevColor(GX_TEVREG1, color_of(color));
}

static void set_reflection(const Texture *environment, const Texture *dull, uint32_t amount)
{
	if (now.environment != environment) {
		now.environment = environment;
		load_texture(environment, GX_TEXMAP1);
	}
	if (dull && now.dull != dull) {
		now.dull = dull;
		load_texture(dull, GX_TEXMAP2);
	}
	if (now.reflection == amount)
		return;
	now.reflection = amount;
	GX_SetTevKColor(GX_KCOLOR0, color_of(amount));
}

static void set_tables(const Part *part)
{
	if (now.places != part->places) {
		now.places = part->places;
		GX_SetArray(GX_VA_POS, (void *)part->places, sizeof part->places[0]);
	}
	if (part->normals && now.normals != part->normals) {
		now.normals = part->normals;
		GX_SetArray(GX_VA_NRM, (void *)part->normals, sizeof part->normals[0]);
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
	guOrtho(projection, 0, 480, 0, page, 0, 1);
	GX_LoadProjectionMtx(projection, GX_ORTHOGRAPHIC);
	guMtxIdentity(still);
	now.has_board_matrix = false;
	if (behind)
		still[2][3] = -.99999f; /* the greatest depth */
	GX_LoadPosMtxImm(still, GX_PNMTX0);
	if (fog.on)
		GX_SetFog(GX_FOG_NONE, 0, 0, 0, 0, (GXColor){0, 0, 0, 0});
	set_depth(behind ? DEPTH_LOOK_ONLY : DEPTH_OFF);
	set_cull(GX_CULL_NONE);
	GX_SetAlphaCompare(GX_ALWAYS, 0, GX_AOP_AND, GX_ALWAYS, 0);
}

void eng_page(float width)
{
	page = width;
	now.space = NOTHING;
}

void eng_draw_behind(int on)
{
	behind = on;
	now.space = NOTHING;
}

/* Font textures have only opacity. */
static int letters(const Texture *texture)
{
	return texture && (texture->format == GX_TF_I4 || texture->format == GX_TF_I8) ? KIND_LETTERS : 0;
}

void eng_flat(const Texture *texture, const Corner *corners, int count, int blend)
{
	enter_flat();
	set_blend(blend);
	set_kind(PART_COLORS | PART_TEXTURE | letters(texture));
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

/* ---- the 3D world ---- */

void eng_space(const float projection[4][4], const Lamp *with, int count, uint32_t shade)
{
	memcpy(deep_projection, projection, sizeof deep_projection);
	memcpy(lamps, with, (size_t)count * sizeof *with);
	lamp_count = count;
	ambient = shade;
	fog.on = false;
	now.space = NOTHING;
	now.kind = now.corners = -1; /* they include the number of lamps */
}

void eng_fog(float start, float end, float near, float far, uint32_t color)
{
	fog = (typeof(fog)){true, start, end, near, far, color};
	now.space = NOTHING;
}

static void set_lamps(void)
{
	for (int i = 0; i < lamp_count; i++) {
		const Lamp *lamp = &lamps[i];
		GXLightObj object;
		memset(&object, 0, sizeof object);
		GX_InitLightPos(&object, lamp->place[0], lamp->place[1], lamp->place[2]);
		GX_InitLightColor(&object, color_of(lamp->color));
		GX_InitLightAttn(&object, 1, 0, 0, 1, 0, 0);
		GX_LoadLightObj(&object, (u8)(GX_LIGHT0 << i));
	}
	GX_SetChanAmbColor(GX_COLOR0A0, color_of(ambient));
}

static void enter_deep(void)
{
	if (now.space == DEEP_SPACE)
		return;
	now.space = DEEP_SPACE;
	GX_LoadProjectionMtx(deep_projection, GX_PERSPECTIVE);
	set_lamps();
	if (fog.on)
		GX_SetFog(GX_FOG_PERSP_LIN, fog.start, fog.end, fog.near, fog.far, color_of(fog.color));
	/* transparent pixels of a texture write no depth, so they hide nothing */
	GX_SetAlphaCompare(GX_GREATER, 3, GX_AOP_AND, GX_ALWAYS, 0);
}

/* Multiplies two colors, where 255 is 1.0. */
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

/* Turns a normal into a position in the environment map. Its middle is straight ahead. */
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
	now.has_board_matrix = false;
	GX_LoadPosMtxImm((MtxP)place, GX_PNMTX0);
	GX_LoadNrmMtxImm((MtxP)normals, GX_PNMTX0);
	if (look.environment) {
		load_room_matrix(normals);
		set_reflection(look.environment, look.dull, look.reflection);
	}
	if (look.highlight & 255)
		set_highlight(look.highlight);
}

void eng_part(const Part *part, const Run *runs, int count)
{
	int kind = (int)part->kind | letters(part->texture);
	bool textured = part->texture != NULL;
	if (look.highlight & 255)
		kind |= KIND_HIGHLIGHT;
	if (look.environment && kind & PART_NORMALS)
		kind |= look.dull && !textured ? KIND_GLOSS : KIND_SHINE;
	if (textured && kind & PART_COLORS && look.tint != 0xFFFFFFFFu)
		kind |= KIND_TINT;
	set_kind(kind);
	if (kind & KIND_TINT)
		set_tint(look.tint);
	if (part->texture) {
		set_texture(part->texture);
		if (!(kind & PART_COLORS))
			set_material(multiply(part->color, look.tint));
	} else if (kind & (PART_COLORS | KIND_GLOSS)) {
		if (!(kind & PART_COLORS))
			set_material(part->color); /* its alpha is the gloss */
		set_tint(look.tint);
	} else {
		/* The color goes into the tint. A new material color makes the chip wait about 270 clocks, and a new tint 5 */
		set_material(0xFFFFFFFFu);
		set_tint(multiply(part->color, look.tint));
	}
	if (part->kind & PART_NUMBERED)
		set_tables(part);
	for (const Run *run = runs; run < runs + count; run++)
		GX_CallDispList((void *)run->list, run->bytes);
}

void eng_board(const float corners[4][3], const uint16_t part[4], const Texture *texture, uint32_t tint, int blend)
{
	enter_deep();
	set_blend(blend);
	set_depth(blend == BLEND_GLOW ? DEPTH_LOOK_ONLY : DEPTH_ON);
	set_cull(GX_CULL_NONE);
	set_kind(PART_COLORS | PART_TEXTURE | letters(texture));
	set_texture(texture);
	if (!now.has_board_matrix) {
		Mtx still;
		guMtxScale(still, 256, 256, 256); /* corners are in camera coordinates, from -512 to 512 */
		GX_LoadPosMtxImm(still, GX_PNMTX0);
		now.has_board_matrix = true;
	}
	const u16 across[4] = {part[0], part[2], part[2], part[0]}, down[4] = {part[1], part[1], part[3], part[3]};
	GX_Begin(GX_QUADS, SOLID, 4);
	for (int i = 0; i < 4; i++) {
		GX_Position3s16((s16)(corners[i][0] * 64), (s16)(corners[i][1] * 64), (s16)(corners[i][2] * 64));
		GX_Color1u32(tint);
		GX_TexCoord2s16((s16)(across[i] / 32), (s16)(down[i] / 32));
	}
	GX_End();
}

/* ---- the frame so far, for smooth edges ---- */

uint32_t eng_picture_bytes(void)
{
	return GX_GetTexBufferSize(640, 480, GX_TF_RGBA8, GX_FALSE, 0);
}

void eng_keep_picture(void *pixels)
{
	set_depth(DEPTH_LOOK_ONLY);
	GX_SetTexCopySrc(0, 0, 640, 480);
	GX_SetTexCopyDst(640, 480, GX_TF_RGBA8, GX_FALSE);
	video_filter(false); /* with the filter on, each copy would blur the frame again */
	GX_CopyTex(pixels, GX_FALSE);
	GX_PixModeSync();
	GX_InvalidateTexAll();
	video_filter(true);
}

void eng_show_picture(const void *pixels, int share)
{
	const Texture kept = {pixels, 640, 480, GX_TF_RGBA8, .smooth = 0, .mip_levels = 1};
	const uint32_t color = 0xFFFFFF00u | (uint32_t)share;
	const s16 right = 640 * 16, down = 480 * 16;
	const f32 width = page;
	page = 640;
	now.space = NOTHING;
	enter_flat();
	set_blend(share == 255 ? BLEND_SOLID : BLEND_NORMAL);
	set_kind(PART_COLORS | PART_TEXTURE);
	load_texture(&kept, GX_TEXMAP0);
	GX_SetTevColorIn(GX_TEVSTAGE0, GX_CC_ZERO, GX_CC_ZERO, GX_CC_ZERO, GX_CC_TEXC);
	GX_SetTevAlphaIn(GX_TEVSTAGE0, GX_CA_ZERO, GX_CA_ZERO, GX_CA_ZERO, GX_CA_RASA);
	GX_Begin(GX_QUADS, FLAT, 4);
	for (int i = 0; i < 4; i++) {
		bool far = i == 1 || i == 2, low = i > 1;
		GX_Position2s16(far ? right : 0, low ? down : 0);
		GX_Color1u32(color);
		GX_TexCoord2u16(far ? 32768 : 0, low ? 32768 : 0);
	}
	GX_End();
	page = width;
	now.space = NOTHING;
	now.kind = -1;
	now.texture = NULL;
}

void gfx_before_copy(void)
{
	/* the clear during the copy only reaches what may be written. Without this, the next frame keeps old depths */
	set_depth(DEPTH_ON);
	GX_SetColorUpdate(GX_TRUE);
}

void eng_flush(void *memory, uint32_t bytes)
{
	if (video_is_drawing())
		GX_WaitDrawDone(); /* the chip may still read the old data */
	DCFlushRange(memory, bytes);
	GX_InvVtxCache();
	GX_InvalidateTexAll();
}

void eng_wait_graphics(void)
{
	GX_DrawDone();
}

/* ---- drawing with porpoise::gx ---- */

void eng_gx_inputs(void)
{
	now.kind = now.corners = -1;
}

void eng_gx_end(void)
{
	set_formats();
	video_view();
	GX_SetCurrentMtx(GX_PNMTX0);
	GX_SetNumChans(1);
	GX_SetNumIndStages(0);
	for (u8 coordinate = 0; coordinate < GX_MAX_TEXCOORD; coordinate++)
		GX_SetTexCoordScaleManually(coordinate, GX_FALSE, 0, 0);
	for (u8 indirect = 0; indirect < GX_MAX_INDTEXSTAGE; indirect++)
		GX_SetIndTexCoordScale(indirect, GX_ITS_1, GX_ITS_1);
	for (u8 stage = 0; stage < GX_MAX_TEVSTAGE; stage++) {
		GX_SetTevDirect(stage);
		GX_SetTevSwapMode(stage, GX_TEV_SWAP0, GX_TEV_SWAP0);
	}
	GX_SetTevSwapModeTable(GX_TEV_SWAP0, GX_CH_RED, GX_CH_GREEN, GX_CH_BLUE, GX_CH_ALPHA);
	GX_SetTevSwapModeTable(GX_TEV_SWAP1, GX_CH_RED, GX_CH_RED, GX_CH_RED, GX_CH_ALPHA);
	GX_SetTevSwapModeTable(GX_TEV_SWAP2, GX_CH_GREEN, GX_CH_GREEN, GX_CH_GREEN, GX_CH_ALPHA);
	GX_SetTevSwapModeTable(GX_TEV_SWAP3, GX_CH_BLUE, GX_CH_BLUE, GX_CH_BLUE, GX_CH_ALPHA);
	GX_SetZCompLoc(GX_TRUE);
	GX_SetColorUpdate(GX_TRUE);
	GX_SetFog(GX_FOG_NONE, 0, 1, .1f, 1, (GXColor){0, 0, 0, 0});
	gfx_forget();
}

uint32_t eng_pixels(void)
{
	u32 top_in, top_out, bottom_in, bottom_out, clear_in, copies;
	GX_DrawDone();
	GX_ReadPixMetric(&top_in, &top_out, &bottom_in, &bottom_out, &clear_in, &copies);
	return top_out + bottom_out; /* libogc2 has already multiplied the chip's counts of 2x2 pixels by 4 */
}
