//! What the settings of the graphics chip can be. Each value is the one that GX uses, so tables made for GX fit.
macro_rules! names {
    ($($(#[$about:meta])* $name:ident { $($value:ident = $number:expr, $gx:literal;)+ })+) => {
        $($(#[$about])*
        #[repr(u8)]
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub enum $name { $(#[doc = concat!("`", $gx, "`")] $value = $number,)+ })+
    };
}

names! {
    /// How vertices become points, lines or triangles.
    Primitive {
        Quads = 0x80, "GX_QUADS";
        Triangles = 0x90, "GX_TRIANGLES";
        TriangleStrip = 0x98, "GX_TRIANGLESTRIP";
        TriangleFan = 0xA0, "GX_TRIANGLEFAN";
        Lines = 0xA8, "GX_LINES";
        LineStrip = 0xB0, "GX_LINESTRIP";
        Points = 0xB8, "GX_POINTS";
    }
    /// A part of a vertex. `PositionMatrix` and `TexMatrix0` to `TexMatrix7` choose a matrix for each vertex, and are always direct.
    Attribute {
        PositionMatrix = 0, "GX_VA_PTNMTXIDX";
        TexMatrix0 = 1, "GX_VA_TEX0MTXIDX";
        TexMatrix1 = 2, "GX_VA_TEX1MTXIDX";
        TexMatrix2 = 3, "GX_VA_TEX2MTXIDX";
        TexMatrix3 = 4, "GX_VA_TEX3MTXIDX";
        TexMatrix4 = 5, "GX_VA_TEX4MTXIDX";
        TexMatrix5 = 6, "GX_VA_TEX5MTXIDX";
        TexMatrix6 = 7, "GX_VA_TEX6MTXIDX";
        TexMatrix7 = 8, "GX_VA_TEX7MTXIDX";
        Position = 9, "GX_VA_POS";
        Normal = 10, "GX_VA_NRM";
        Color0 = 11, "GX_VA_CLR0";
        Color1 = 12, "GX_VA_CLR1";
        Tex0 = 13, "GX_VA_TEX0";
        Tex1 = 14, "GX_VA_TEX1";
        Tex2 = 15, "GX_VA_TEX2";
        Tex3 = 16, "GX_VA_TEX3";
        Tex4 = 17, "GX_VA_TEX4";
        Tex5 = 18, "GX_VA_TEX5";
        Tex6 = 19, "GX_VA_TEX6";
        Tex7 = 20, "GX_VA_TEX7";
    }
    /// Where the chip finds an attribute of a vertex.
    ///
    /// `Direct` is in the command itself. The others give the number of an entry in an array.
    Input {
        None = 0, "GX_NONE";
        Direct = 1, "GX_DIRECT";
        Index8 = 2, "GX_INDEX8";
        Index16 = 3, "GX_INDEX16";
    }
    /// The numbers that a position, normal or texture coordinate is made of.
    Size {
        U8 = 0, "GX_U8";
        I8 = 1, "GX_S8";
        U16 = 2, "GX_U16";
        I16 = 3, "GX_S16";
        F32 = 4, "GX_F32";
    }
    /// How a vertex color is stored.
    ColorSize {
        Rgb565 = 0, "GX_RGB565";
        Rgb8 = 1, "GX_RGB8";
        Rgbx8 = 2, "GX_RGBX8";
        Rgba4 = 3, "GX_RGBA4";
        Rgba6 = 4, "GX_RGBA6";
        Rgba8 = 5, "GX_RGBA8";
    }
    /// How a texture is stored. `Cmpr` has 4 bits for each pixel.
    TextureFormat {
        I4 = 0, "GX_TF_I4";
        I8 = 1, "GX_TF_I8";
        Ia4 = 2, "GX_TF_IA4";
        Ia8 = 3, "GX_TF_IA8";
        Rgb565 = 4, "GX_TF_RGB565";
        Rgb5a3 = 5, "GX_TF_RGB5A3";
        Rgba8 = 6, "GX_TF_RGBA8";
        Cmpr = 14, "GX_TF_CMPR";
    }
    /// What a texture shows outside of its edges.
    Wrap {
        Clamp = 0, "GX_CLAMP";
        Repeat = 1, "GX_REPEAT";
        Mirror = 2, "GX_MIRROR";
    }
    /// How a texture is read when it is smaller or larger on the screen. The names with `Mip` need mipmaps.
    Filter {
        Near = 0, "GX_NEAR";
        Linear = 1, "GX_LINEAR";
        NearMipNear = 2, "GX_NEAR_MIP_NEAR";
        LinearMipNear = 3, "GX_LIN_MIP_NEAR";
        NearMipLinear = 4, "GX_NEAR_MIP_LIN";
        LinearMipLinear = 5, "GX_LIN_MIP_LIN";
    }
    /// A light channel. `Color0` and `Alpha0` are separate, and `Both0` sets the two together.
    Channel {
        Color0 = 0, "GX_COLOR0";
        Color1 = 1, "GX_COLOR1";
        Alpha0 = 2, "GX_ALPHA0";
        Alpha1 = 3, "GX_ALPHA1";
        Both0 = 4, "GX_COLOR0A0";
        Both1 = 5, "GX_COLOR1A1";
    }
    /// Where a channel gets its material or ambient color.
    From {
        Register = 0, "GX_SRC_REG";
        Vertex = 1, "GX_SRC_VTX";
    }
    /// How the angle to a light counts.
    Diffuse {
        None = 0, "GX_DF_NONE";
        Signed = 1, "GX_DF_SIGNED";
        Clamp = 2, "GX_DF_CLAMP";
    }
    /// How the distance or the direction of a light counts.
    Attenuation {
        Specular = 0, "GX_AF_SPEC";
        Spot = 1, "GX_AF_SPOT";
        None = 2, "GX_AF_NONE";
    }
    /// What a stage reads as its color from the vertices.
    Raster {
        Color0 = 4, "GX_COLOR0A0";
        Color1 = 5, "GX_COLOR1A1";
        Zero = 6, "GX_COLORZERO";
        BumpAlpha = 7, "GX_ALPHA_BUMP";
        None = 0xFF, "GX_COLORNULL";
    }
    /// A color that goes into a stage. The result is `d + a * (1 - c) + b * c`.
    ColorIn {
        Prev = 0, "GX_CC_CPREV";
        PrevAlpha = 1, "GX_CC_APREV";
        C0 = 2, "GX_CC_C0";
        A0 = 3, "GX_CC_A0";
        C1 = 4, "GX_CC_C1";
        A1 = 5, "GX_CC_A1";
        C2 = 6, "GX_CC_C2";
        A2 = 7, "GX_CC_A2";
        Tex = 8, "GX_CC_TEXC";
        TexAlpha = 9, "GX_CC_TEXA";
        Raster = 10, "GX_CC_RASC";
        RasterAlpha = 11, "GX_CC_RASA";
        One = 12, "GX_CC_ONE";
        Half = 13, "GX_CC_HALF";
        Konst = 14, "GX_CC_KONST";
        Zero = 15, "GX_CC_ZERO";
    }
    /// An alpha that goes into a stage.
    AlphaIn {
        Prev = 0, "GX_CA_APREV";
        A0 = 1, "GX_CA_A0";
        A1 = 2, "GX_CA_A1";
        A2 = 3, "GX_CA_A2";
        Tex = 4, "GX_CA_TEXA";
        Raster = 5, "GX_CA_RASA";
        Konst = 6, "GX_CA_KONST";
        Zero = 7, "GX_CA_ZERO";
    }
    /// How a stage joins its four inputs. The names with `Greater` and `Equal` compare `a` and `b`, and add `c` where that is true.
    Op {
        Add = 0, "GX_TEV_ADD";
        Sub = 1, "GX_TEV_SUB";
        R8Greater = 8, "GX_TEV_COMP_R8_GT";
        R8Equal = 9, "GX_TEV_COMP_R8_EQ";
        Gr16Greater = 10, "GX_TEV_COMP_GR16_GT";
        Gr16Equal = 11, "GX_TEV_COMP_GR16_EQ";
        Bgr24Greater = 12, "GX_TEV_COMP_BGR24_GT";
        Bgr24Equal = 13, "GX_TEV_COMP_BGR24_EQ";
        Rgb8Greater = 14, "GX_TEV_COMP_RGB8_GT";
        Rgb8Equal = 15, "GX_TEV_COMP_RGB8_EQ";
    }
    /// What a stage adds to its result.
    Bias {
        Zero = 0, "GX_TB_ZERO";
        AddHalf = 1, "GX_TB_ADDHALF";
        SubHalf = 2, "GX_TB_SUBHALF";
    }
    /// What a stage multiplies its result by.
    Scale {
        One = 0, "GX_CS_SCALE_1";
        Two = 1, "GX_CS_SCALE_2";
        Four = 2, "GX_CS_SCALE_4";
        Half = 3, "GX_CS_DIVIDE_2";
    }
    /// Where a stage writes its result. The last stage must write to `Prev`.
    Register {
        Prev = 0, "GX_TEVPREV";
        R0 = 1, "GX_TEVREG0";
        R1 = 2, "GX_TEVREG1";
        R2 = 3, "GX_TEVREG2";
    }
    /// A ready-made stage.
    Mode {
        Modulate = 0, "GX_MODULATE";
        Decal = 1, "GX_DECAL";
        Blend = 2, "GX_BLEND";
        Replace = 3, "GX_REPLACE";
        PassColor = 4, "GX_PASSCLR";
    }
    /// The constant that `ColorIn::Konst` or `AlphaIn::Konst` stands for in a stage. `K0` to `K3` are for colors only.
    Konst {
        One = 0, "GX_TEV_KCSEL_1";
        SevenEighths = 1, "GX_TEV_KCSEL_7_8";
        ThreeQuarters = 2, "GX_TEV_KCSEL_3_4";
        FiveEighths = 3, "GX_TEV_KCSEL_5_8";
        Half = 4, "GX_TEV_KCSEL_1_2";
        ThreeEighths = 5, "GX_TEV_KCSEL_3_8";
        Quarter = 6, "GX_TEV_KCSEL_1_4";
        Eighth = 7, "GX_TEV_KCSEL_1_8";
        K0 = 0x0C, "GX_TEV_KCSEL_K0";
        K1 = 0x0D, "GX_TEV_KCSEL_K1";
        K2 = 0x0E, "GX_TEV_KCSEL_K2";
        K3 = 0x0F, "GX_TEV_KCSEL_K3";
        K0Red = 0x10, "GX_TEV_KCSEL_K0_R";
        K1Red = 0x11, "GX_TEV_KCSEL_K1_R";
        K2Red = 0x12, "GX_TEV_KCSEL_K2_R";
        K3Red = 0x13, "GX_TEV_KCSEL_K3_R";
        K0Green = 0x14, "GX_TEV_KCSEL_K0_G";
        K1Green = 0x15, "GX_TEV_KCSEL_K1_G";
        K2Green = 0x16, "GX_TEV_KCSEL_K2_G";
        K3Green = 0x17, "GX_TEV_KCSEL_K3_G";
        K0Blue = 0x18, "GX_TEV_KCSEL_K0_B";
        K1Blue = 0x19, "GX_TEV_KCSEL_K1_B";
        K2Blue = 0x1A, "GX_TEV_KCSEL_K2_B";
        K3Blue = 0x1B, "GX_TEV_KCSEL_K3_B";
        K0Alpha = 0x1C, "GX_TEV_KCSEL_K0_A";
        K1Alpha = 0x1D, "GX_TEV_KCSEL_K1_A";
        K2Alpha = 0x1E, "GX_TEV_KCSEL_K2_A";
        K3Alpha = 0x1F, "GX_TEV_KCSEL_K3_A";
    }
    /// A part of a color, for a swap table.
    Part {
        Red = 0, "GX_CH_RED";
        Green = 1, "GX_CH_GREEN";
        Blue = 2, "GX_CH_BLUE";
        Alpha = 3, "GX_CH_ALPHA";
    }
    /// A comparison with what is already there.
    Test {
        Never = 0, "GX_NEVER";
        Less = 1, "GX_LESS";
        Equal = 2, "GX_EQUAL";
        LessEqual = 3, "GX_LEQUAL";
        Greater = 4, "GX_GREATER";
        NotEqual = 5, "GX_NEQUAL";
        GreaterEqual = 6, "GX_GEQUAL";
        Always = 7, "GX_ALWAYS";
    }
    /// How two alpha tests join.
    Join {
        And = 0, "GX_AOP_AND";
        Or = 1, "GX_AOP_OR";
        Xor = 2, "GX_AOP_XOR";
        Xnor = 3, "GX_AOP_XNOR";
    }
    /// What a color is multiplied by before the two are added. `OtherColor` is the color of the other side: of the screen for the source, and of the source for the screen.
    Factor {
        Zero = 0, "GX_BL_ZERO";
        One = 1, "GX_BL_ONE";
        OtherColor = 2, "GX_BL_SRCCLR";
        InverseOtherColor = 3, "GX_BL_INVSRCCLR";
        SourceAlpha = 4, "GX_BL_SRCALPHA";
        InverseSourceAlpha = 5, "GX_BL_INVSRCALPHA";
        TargetAlpha = 6, "GX_BL_DSTALPHA";
        InverseTargetAlpha = 7, "GX_BL_INVDSTALPHA";
    }
    /// The side of a triangle that is not drawn. The front is clockwise.
    Cull {
        None = 0, "GX_CULL_NONE";
        Front = 1, "GX_CULL_FRONT";
        Back = 2, "GX_CULL_BACK";
        All = 3, "GX_CULL_ALL";
    }
    /// How fog grows with the distance.
    Fog {
        None = 0, "GX_FOG_NONE";
        Linear = 2, "GX_FOG_LIN";
        Exp = 4, "GX_FOG_EXP";
        Exp2 = 5, "GX_FOG_EXP2";
        ReverseExp = 6, "GX_FOG_REVEXP";
        ReverseExp2 = 7, "GX_FOG_REVEXP2";
    }
    /// How large a point or a line is on its texture.
    PointTexture {
        Zero = 0, "GX_TO_ZERO";
        Sixteenth = 1, "GX_TO_SIXTEENTH";
        Eighth = 2, "GX_TO_EIGHTH";
        Fourth = 3, "GX_TO_FOURTH";
        Half = 4, "GX_TO_HALF";
        One = 5, "GX_TO_ONE";
    }
    /// What a texture coordinate is made from.
    Source {
        Position = 0, "GX_TG_POS";
        Normal = 1, "GX_TG_NRM";
        Binormal = 2, "GX_TG_BINRM";
        Tangent = 3, "GX_TG_TANGENT";
        Tex0 = 4, "GX_TG_TEX0";
        Tex1 = 5, "GX_TG_TEX1";
        Tex2 = 6, "GX_TG_TEX2";
        Tex3 = 7, "GX_TG_TEX3";
        Tex4 = 8, "GX_TG_TEX4";
        Tex5 = 9, "GX_TG_TEX5";
        Tex6 = 10, "GX_TG_TEX6";
        Tex7 = 11, "GX_TG_TEX7";
    }
    /// How many bits of a color move a coordinate, for [`Indirect`](super::Indirect).
    IndirectFormat {
        Eight = 0, "GX_ITF_8";
        Five = 1, "GX_ITF_5";
        Four = 2, "GX_ITF_4";
        Three = 3, "GX_ITF_3";
    }
    /// Which parts of the color can move a coordinate both ways.
    IndirectBias {
        None = 0, "GX_ITB_NONE";
        S = 1, "GX_ITB_S";
        T = 2, "GX_ITB_T";
        St = 3, "GX_ITB_ST";
        U = 4, "GX_ITB_U";
        Su = 5, "GX_ITB_SU";
        Tu = 6, "GX_ITB_TU";
        Stu = 7, "GX_ITB_STU";
    }
    /// The matrix that turns a color into a distance.
    IndirectMatrix {
        Off = 0, "GX_ITM_OFF";
        M0 = 1, "GX_ITM_0";
        M1 = 2, "GX_ITM_1";
        M2 = 3, "GX_ITM_2";
        S0 = 5, "GX_ITM_S0";
        S1 = 6, "GX_ITM_S1";
        S2 = 7, "GX_ITM_S2";
        T0 = 9, "GX_ITM_T0";
        T1 = 10, "GX_ITM_T1";
        T2 = 11, "GX_ITM_T2";
    }
    /// After how many pixels a moved coordinate starts again. `Zero` leaves only the distance.
    IndirectWrap {
        Off = 0, "GX_ITW_OFF";
        W256 = 1, "GX_ITW_256";
        W128 = 2, "GX_ITW_128";
        W64 = 3, "GX_ITW_64";
        W32 = 4, "GX_ITW_32";
        W16 = 5, "GX_ITW_16";
        Zero = 6, "GX_ITW_0";
    }
}

/// A place for a matrix in the memory of the graphics chip. A vertex names it with [`Vertices::matrix`](super::Vertices::matrix).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Slot(pub u8);

impl Slot {
    /// For texture coordinates that need no matrix.
    pub const IDENTITY: Slot = Slot(60);

    /// Returns the slot of position matrix 0 to 9. Its normal matrix has the same number.
    pub const fn position(number: u8) -> Slot {
        assert!(number < 10, "there are 10 position matrices, 0 to 9");
        Slot(number * 3)
    }
    /// Returns the slot of texture matrix 0 to 9.
    pub const fn texture(number: u8) -> Slot {
        assert!(number < 10, "there are 10 texture matrices, 0 to 9");
        Slot(30 + number * 3)
    }
}
