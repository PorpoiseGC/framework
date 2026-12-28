/* The only owner of the graphics chip's settings. Each setter compares with what the chip has, and sends only what changed. */
#include "internal.h"
#include <string.h>

#define FLAT GX_VTXFMT0
#define SOLID GX_VTXFMT1

enum { NOTHING, FLAT_SPACE, DEEP_SPACE };
static struct { int space, blend, kind, tev, depth, cull; const Texture *texture; uint32_t material, tint; } now;
static Mtx44 deep_projection;
static Light light;
static bool fog;

void gfx_forget(void) { memset(&now, 0xFF, sizeof now); now.texture = NULL; now.space = NOTHING; now.material = now.tint = 0;
	GX_SetChanMatColor(GX_COLOR0A0, colour_of(0)); GX_SetTevColor(GX_TEVREG0, colour_of(0));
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

static void set_depth(int on)
{
	if (now.depth == on) return;
	now.depth = on;
	GX_SetZMode(on ? GX_TRUE : GX_FALSE, on ? GX_LEQUAL : GX_ALWAYS, on == 1);        /* 2 tests without writing, for see-through things */
}

static void set_cull(int cull)
{
	if (now.cull == cull) return;
	now.cull = cull;
	GX_SetCullMode((u8)cull);
}

static void set_blend(int blend)
{
	if (now.blend == blend) return;
	now.blend = blend;
	if (blend == BLEND_SOLID) GX_SetBlendMode(GX_BM_NONE, GX_BL_ONE, GX_BL_ZERO, GX_LO_CLEAR);
	else GX_SetBlendMode(GX_BM_BLEND, GX_BL_SRCALPHA, blend == BLEND_GLOW ? GX_BL_ONE : GX_BL_INVSRCALPHA, GX_LO_CLEAR);
}

static void set_texture(const Texture *t)
{
	if (now.texture == t) return;
	now.texture = t;
	GXTexObj object;
	u8 wrap = t->repeat ? GX_REPEAT : GX_CLAMP;
	GX_InitTexObj(&object, (void *)t->pixels, t->width, t->height, t->format, wrap, wrap, t->levels > 1);
	u8 near = t->smooth ? GX_LINEAR : GX_NEAR;
	GX_InitTexObjLOD(&object, t->levels > 1 ? GX_LIN_MIP_LIN : near, near, 0, (f32)(t->levels - 1), 0, GX_FALSE, GX_FALSE, GX_ANISO_1);
	GX_LoadTexObj(&object, GX_TEXMAP0);
}

/* Which data each corner carries, and how the chip mixes it: bits as in PART_, and 16 for letters */
static void set_kind(int kind)
{
	if (now.kind == kind) return;
	now.kind = kind;
	bool letters = kind & 16, normals = kind & PART_NORMALS, colours = kind & PART_COLOURS, texture = kind & PART_TEXTURE;
	GX_ClearVtxDesc();
	GX_SetVtxDesc(GX_VA_POS, GX_DIRECT);
	if (normals) GX_SetVtxDesc(GX_VA_NRM, GX_DIRECT);
	if (colours) GX_SetVtxDesc(GX_VA_CLR0, GX_DIRECT);
	if (texture) GX_SetVtxDesc(GX_VA_TEX0, GX_DIRECT);
	u8 source = colours ? GX_SRC_VTX : GX_SRC_REG;
	GX_SetChanCtrl(GX_COLOR0, normals ? GX_ENABLE : GX_DISABLE, GX_SRC_REG, source, GX_LIGHT0, GX_DF_CLAMP, GX_AF_NONE);
	GX_SetChanCtrl(GX_ALPHA0, GX_DISABLE, GX_SRC_REG, source, GX_LIGHTNULL, GX_DF_NONE, GX_AF_NONE);
	GX_SetNumTexGens(texture ? 1 : 0);
	int mix = letters ? 3 : texture ? 2 : 1;
	if (now.tev == mix) return;
	now.tev = mix;
	GX_SetTevOrder(GX_TEVSTAGE0, texture ? GX_TEXCOORD0 : GX_TEXCOORDNULL, texture ? GX_TEXMAP0 : GX_TEXMAP_NULL, GX_COLOR0A0);
	GX_SetTevOp(GX_TEVSTAGE0, GX_MODULATE);                                            /* the usual ends: no bias, clamped, to the picture */
	if (mix == 1) {                                                                    /* corner colours times the tint, which waits in a register */
		GX_SetTevColorIn(GX_TEVSTAGE0, GX_CC_ZERO, GX_CC_RASC, GX_CC_C0, GX_CC_ZERO);
		GX_SetTevAlphaIn(GX_TEVSTAGE0, GX_CA_ZERO, GX_CA_RASA, GX_CA_A0, GX_CA_ZERO);
	}
	if (mix == 3) GX_SetTevColorIn(GX_TEVSTAGE0, GX_CC_ZERO, GX_CC_ZERO, GX_CC_ZERO, GX_CC_RASC);     /* letters only say how solid each dot is, so their edges do not go dark */
}

static void enter_flat(void)
{
	if (now.space == FLAT_SPACE) return;
	now.space = FLAT_SPACE;
	Mtx44 projection;
	Mtx still;
	guOrtho(projection, 0, 480, 0, 640, 0, 1);
	GX_LoadProjectionMtx(projection, GX_ORTHOGRAPHIC);
	guMtxIdentity(still);
	GX_LoadPosMtxImm(still, GX_PNMTX0);
	if (fog) GX_SetFog(GX_FOG_NONE, 0, 0, 0, 0, (GXColor){0, 0, 0, 0});
	set_depth(0);
	set_cull(GX_CULL_NONE);
	GX_SetAlphaCompare(GX_ALWAYS, 0, GX_AOP_AND, GX_ALWAYS, 0);
}

void eng_flat(const Texture *texture, const Corner *corners, int count, int blend)
{
	enter_flat();
	set_blend(blend);
	set_kind(PART_COLOURS | PART_TEXTURE | (texture->format == GX_TF_I4 ? 16 : 0));
	set_texture(texture);
	GX_Begin(GX_QUADS, FLAT, (u16)count);
	for (const u32 *word = (const u32 *)corners, *end = word + count * 3; word < end; word += 3) {      /* a corner is exactly three words */
		wgPipe->U32 = word[0];
		wgPipe->U32 = word[1];
		wgPipe->U32 = word[2];
	}
	GX_End();
}

/* ---- the world with depth ---- */
static f32 fog_start, fog_end, fog_near, fog_far;
static uint32_t fog_colour;

void eng_space(const float projection[4][4], const Light *with)
{
	memcpy(deep_projection, projection, sizeof deep_projection);
	light = *with;
	fog = false;
	now.space = NOTHING;
}

void eng_fog(float start, float end, float near, float far, uint32_t colour)
{
	fog = true;
	fog_start = start; fog_end = end; fog_near = near; fog_far = far; fog_colour = colour;
	now.space = NOTHING;
}

static void enter_deep(void)
{
	if (now.space == DEEP_SPACE) return;
	now.space = DEEP_SPACE;
	GX_LoadProjectionMtx(deep_projection, GX_PERSPECTIVE);
	GXLightObj object;
	memset(&object, 0, sizeof object);
	GX_InitLightPos(&object, light.direction[0] * 1e4f, light.direction[1] * 1e4f, light.direction[2] * 1e4f);
	GX_InitLightColor(&object, colour_of(light.colour));
	GX_InitLightAttn(&object, 1, 0, 0, 1, 0, 0);
	GX_LoadLightObj(&object, GX_LIGHT0);
	GX_SetChanAmbColor(GX_COLOR0A0, colour_of(light.ambient));
	if (fog) GX_SetFog(GX_FOG_PERSP_LIN, fog_start, fog_end, fog_near, fog_far, colour_of(fog_colour));
	GX_SetAlphaCompare(GX_GREATER, 8, GX_AOP_AND, GX_ALWAYS, 0);                       /* holes in textures do not hide what is behind them */
}

static uint32_t mix(uint32_t a, uint32_t b)
{
	if (b == 0xFFFFFFFFu) return a;
	uint32_t out = 0;
	for (int shift = 0; shift < 32; shift += 8) out |= (((a >> shift & 255) * (b >> shift & 255) + 127) / 255) << shift;
	return out;
}

void eng_parts(const float place[3][4], const float normals[3][4], const Part *parts, int count, uint32_t tint, int blend)
{
	enter_deep();
	set_blend(blend);
	set_depth(blend == BLEND_SOLID ? 1 : 2);
	set_cull(GX_CULL_BACK);
	GX_LoadPosMtxImm((MtxP)place, GX_PNMTX0);
	if (normals) GX_LoadNrmMtxImm((MtxP)normals, GX_PNMTX0);
	for (const Part *part = parts; part < parts + count; part++) {
		set_kind((int)part->kind);
		if (part->texture) set_texture(part->texture);
		uint32_t material = part->texture ? mix(part->colour, tint) : part->colour, over = part->texture ? now.tint : tint;
		if (now.material != material) { now.material = material; GX_SetChanMatColor(GX_COLOR0A0, colour_of(material)); }
		if (now.tint != over) { now.tint = over; GX_SetTevColor(GX_TEVREG0, colour_of(over)); }
		GX_CallDispList((void *)part->list, part->bytes);
	}
}

void eng_board(const float corners[4][3], const uint16_t part[4], const Texture *texture, uint32_t tint, int blend)
{
	Mtx still;
	enter_deep();
	set_blend(blend);
	set_depth(blend == BLEND_GLOW ? 2 : 1);
	set_cull(GX_CULL_NONE);
	set_kind(PART_COLOURS | PART_TEXTURE);
	set_texture(texture);
	guMtxScale(still, 256, 256, 256);                                                 /* corners are seen from the camera already, and fit in 512 to each side */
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
	GX_SetZMode(GX_TRUE, GX_LEQUAL, GX_TRUE);
	GX_SetColorUpdate(GX_TRUE);
	now.depth = 1;
}

void eng_flush(void *memory, uint32_t bytes) { DCFlushRange(memory, bytes); GX_InvVtxCache(); GX_InvalidateTexAll(); }
void eng_wait_graphics(void) { GX_DrawDone(); }
