/* The only owner of the graphics chip's settings. Each setter compares with what the chip has, and sends only what changed. */
#include "internal.h"
#include <string.h>

#define FLAT GX_VTXFMT0
#define SOLID GX_VTXFMT1

/* Bits of `kind`: PART_ as in engine.h, and this one. */
#define KIND_LETTERS 16

enum { NOTHING, FLAT_SPACE, DEEP_SPACE };

enum { DEPTH_OFF, DEPTH_ON, DEPTH_LOOK_ONLY }; /* the last one is for see-through things: they hide nothing */

enum { MIX_COLOURS = 1, MIX_TEXTURE, MIX_LETTERS };

/* What the chip has been told. */
static struct {
	int space, blend, kind, mix, depth, cull;
	const Texture *texture;
	uint32_t material, tint;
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
	now.texture = NULL;
	now.space = NOTHING;
	now.material = now.tint = 0;
	GX_SetChanMatColor(GX_COLOR0A0, colour_of(0));
	GX_SetTevColor(GX_TEVREG0, colour_of(0));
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
	GX_SetTexCoordGen(GX_TEXCOORD0, GX_TG_MTX2x4, GX_TG_TEX0, GX_IDENTITY);
	GX_SetCurrentMtx(GX_PNMTX0);
	GX_SetNumChans(1);
	GX_SetNumTevStages(1);
	GX_SetDither(GX_TRUE);
	gfx_forget();
}

static void set_depth(int depth)
{
	if (now.depth == depth)
		return;
	now.depth = depth;
	bool look = depth != DEPTH_OFF;
	GX_SetZMode(look, look ? GX_LEQUAL : GX_ALWAYS, depth == DEPTH_ON);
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

static void set_texture(const Texture *t)
{
	if (now.texture == t)
		return;
	now.texture = t;
	GXTexObj object;
	bool levels = t->levels > 1;
	u8 wrap = t->repeat ? GX_REPEAT : GX_CLAMP;
	u8 near = t->smooth ? GX_LINEAR : GX_NEAR;
	u8 far = levels ? GX_LIN_MIP_LIN : near;
	GX_InitTexObj(&object, (void *)t->pixels, t->width, t->height, t->format, wrap, wrap, levels);
	GX_InitTexObjLOD(&object, far, near, 0, (f32)(t->levels - 1), 0, GX_FALSE, GX_FALSE, GX_ANISO_1);
	GX_LoadTexObj(&object, GX_TEXMAP0);
}

/* How the chip makes a dot from the picture and the colours. */
static void set_mix(int mix)
{
	if (now.mix == mix)
		return;
	now.mix = mix;
	bool texture = mix != MIX_COLOURS;
	GX_SetTevOrder(
	    GX_TEVSTAGE0, texture ? GX_TEXCOORD0 : GX_TEXCOORDNULL, texture ? GX_TEXMAP0 : GX_TEXMAP_NULL, GX_COLOR0A0);
	GX_SetTevOp(GX_TEVSTAGE0, GX_MODULATE); /* sets the usual ends as well: no bias, clamped, to the picture */
	if (mix == MIX_COLOURS) {
		/* corner colours times the tint, which waits in a register */
		GX_SetTevColorIn(GX_TEVSTAGE0, GX_CC_ZERO, GX_CC_RASC, GX_CC_C0, GX_CC_ZERO);
		GX_SetTevAlphaIn(GX_TEVSTAGE0, GX_CA_ZERO, GX_CA_RASA, GX_CA_A0, GX_CA_ZERO);
	}
	if (mix == MIX_LETTERS) {
		/* letters only say how solid each dot is, so their edges do not go dark */
		GX_SetTevColorIn(GX_TEVSTAGE0, GX_CC_ZERO, GX_CC_ZERO, GX_CC_ZERO, GX_CC_RASC);
	}
}

/* Which data each corner carries, and where its colour comes from. */
static void set_kind(int kind)
{
	if (now.kind == kind)
		return;
	now.kind = kind;
	bool normals = kind & PART_NORMALS, colours = kind & PART_COLOURS, texture = kind & PART_TEXTURE;
	GX_ClearVtxDesc();
	GX_SetVtxDesc(GX_VA_POS, GX_DIRECT);
	if (normals)
		GX_SetVtxDesc(GX_VA_NRM, GX_DIRECT);
	if (colours)
		GX_SetVtxDesc(GX_VA_CLR0, GX_DIRECT);
	if (texture)
		GX_SetVtxDesc(GX_VA_TEX0, GX_DIRECT);
	GX_SetNumTexGens(texture ? 1 : 0);
	u8 source = colours ? GX_SRC_VTX : GX_SRC_REG;
	GX_SetChanCtrl(GX_COLOR0, normals, GX_SRC_REG, source, GX_LIGHT0, GX_DF_CLAMP, GX_AF_NONE);
	GX_SetChanCtrl(GX_ALPHA0, GX_DISABLE, GX_SRC_REG, source, GX_LIGHTNULL, GX_DF_NONE, GX_AF_NONE);
	set_mix(kind & KIND_LETTERS ? MIX_LETTERS : texture ? MIX_TEXTURE : MIX_COLOURS);
}

/* A colour for the whole model: the register that stands in for corner colours. */
static void set_material(uint32_t colour)
{
	if (now.material == colour)
		return;
	now.material = colour;
	GX_SetChanMatColor(GX_COLOR0A0, colour_of(colour));
}

/* The register that MIX_COLOURS multiplies with. */
static void set_tint(uint32_t colour)
{
	if (now.tint == colour)
		return;
	now.tint = colour;
	GX_SetTevColor(GX_TEVREG0, colour_of(colour));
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

void eng_parts(
    const float place[3][4], const float normals[3][4], const Part *parts, int count, uint32_t tint, int blend)
{
	enter_deep();
	set_blend(blend);
	set_depth(blend == BLEND_SOLID ? DEPTH_ON : DEPTH_LOOK_ONLY);
	set_cull(GX_CULL_BACK);
	GX_LoadPosMtxImm((MtxP)place, GX_PNMTX0);
	if (normals)
		GX_LoadNrmMtxImm((MtxP)normals, GX_PNMTX0);
	for (const Part *part = parts; part < parts + count; part++) {
		set_kind((int)part->kind);
		if (part->texture) {
			set_texture(part->texture);
			set_material(multiply(part->colour, tint));
		} else {
			set_material(part->colour);
			set_tint(tint);
		}
		GX_CallDispList((void *)part->list, part->bytes);
	}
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
