//! cliff 带的设备层**调用边界**（CliffDevicePath；E-0300 增补九 B4／B5／B6／D 节消费·w44⑧ W9 写码窗；
//! 零新 REA job）——边界上的原语、语义映射与事件骨架。各式以 `evidence/parsers/e0300-w44g-models.py`
//! 的可执行式为准（增补九 K8）。
//!
//! # 证据契约（判读 asm＋真实字节执行对拍；摘要 `evidence/summaries/e0300-w44g-cliffskirt-probe.txt` B4／B5／D／I2）
//!
//! | 体 | 边界语义 | 本层转录 |
//! |---|---|---|
//! | `FUN_6f0e38e0(A)`／`FUN_6f0e38d0(B)` | 设备虚槽 24／25（GL `FUN_6f0e7050`／`6f0e7030`）：`ctx+0x224:=A`、`ctx+0x228:=B`。格式 (0,2)＝静态顶点（不蒙皮）＋布局 2（位置 3f＋法线 3f＋UV0）；(0,3)＝带色交织 0x24（回退 `FUN_6f737310`） | [`VertexFormat`]·[`FORMAT_STATIC`]·[`LAYOUT_POS_NRM_UV0`]·[`LAYOUT_INTERLEAVED_COLOR`] |
//! | `FUN_6f0e35b0`（`inc [0x6fbc543c]`→槽 26） | ECX＝顶点数、EDX＝位置指针、栈 11 参 (位置步长, 法线指针, 法线步长, 颜色指针, 颜色步长, 蒙皮指针, 蒙皮步长, UV0 指针, UV0 步长, UV1 指针, UV1 步长)；**置空规则**：法线／颜色／蒙皮／UV0／UV1 的指针为 0 时其步长一并清 0（位置步长不清）；GL 槽 26 `FUN_6f0f17a0`→`FUN_6f0f1370`（`ctx+0x224==0`→`glVertexPointer(3,GL_FLOAT,…)`；法线步长 0→`glDisableClientState(GL_NORMAL_ARRAY)`＋`glNormal3fv`，否则 `glNormalPointer`；`switch(ctx+0x228)` 0..5 选 UV 开关与颜色数组） | [`VertexStream`]·[`StreamSpec`] |
//! | `FUN_6f705090(mode,count,idx,统计桶,conv,转发参)` | conv≠0→`FUN_6f705120`（线框边展开；`ctx+0x970` 位 6 无可达写方 ⇒ 不可达）；否则 `FUN_6f0e3520` 直绘（`inc [0x6fbc5440]`→槽 27 记 `ctx+0xbc0/0xbc4/0xbc8`→槽 28 `glDrawElements(DAT_6fb66d8c[mode],count,GL_UNSIGNED_SHORT,idx)`、`(ctx+0x504&0x20)==0` 时 `glFinish`→槽 29 空转）＋统计（桶≠−1：`[0x6fbedc88+4·桶]++`、`[0x6fbedc7c+4·桶]+=FUN_6f70a260(mode,count)`） | [`DeviceCall::DrawIndexed`]·[`mode_to_gl`]·[`primitive_count`] |
//! | `FUN_6f0e3670`（`dec [0x6fbc543c]`→槽 30） | 结束批发射；GL `FUN_6f0f1b60`＝统计 | [`DeviceCall::EndBatch`] |
//! | `FUN_6f704950(值,EDX,fmt)`→`FUN_6f704970(对象,EDX,fmt)` | `return [值+0xc]`；写绑定块 `0x6fbedb08{EDX,1,—,对象,fmt}`→`FUN_6f0e34b0`（槽 38：GL 拷 6 dword 到 `ctx+0x38c` 并与 `ctx+0x508` 比较、`ctx+0x520` 置脏）→`FUN_6f0e3710(1,&0xffffffff)`（**材质槽 1 复位白**，增补十 C 正名；旧「辅助纹理级」作废）。**参数正名（增补十 B）**：EDX＝状态 record 掩码（投影传 0、回退传类号 state）、`fmt`＝混合档（两路皆 2） | [`DeviceCall::BindTexture`]·[`BoundaryEvent`] |
//! | `FUN_6f0e3500(ECX)` | 槽 40 绑定设备缓冲（BASE／GL `FUN_6f0e5990` 空体；D3D `FUN_6f0ee890`）——cliff 纹理面的已上传支 `(ctx+0x150≠0)∧conv==0 ∧ 组+4≠0`；`ctx+0x150` 唯一置 1 途径＝控制台 `termesh` ⇒ **常规路径不可达** | [`DeviceCall::BindDeviceBuffer`]（不发射） |
//! | `FUN_6f726500(块,&vec,&色)`←`FUN_6f73a830` | `vec=(块+0x38+256.0, 块+0x3c+256.0, (块+0x44+块+0x40)·0.5)`、`色=块+0x48`→`FUN_6f0cc650(ECX=8,栈=vec)`（E-0304 ③逐物体选灯格）；`256.0`＝初始化 thunk `0x6f017bf0/0x6f017c10` | [`light_point`]·[`DeviceCall::SelectLightCell`] |
//! | 缺省纯色桶 `FUN_6f703b80(c)`→`FUN_6f703410`→`FUN_6f703460` | 色 dword＝`DAT_6fb6a558[c]`（22 项）、第 4 字节＝α表 `0x6fa54518[t]`＝{40,80,c0,ff}→`FUN_6f0d1200`（8×8 纯色纹理，回调 `FUN_6f0d3760`，旗标 `(色&~0x3e)|1`）；**通道命名 `0xAARRGGBB`**（R＝位 16..23；真字节 GL 链：类 2 `0xffff0000`→GL 像素 `ff0000ff`） | [`default_bucket_color`]·[`solid_texture_flags`]·[`solid_texture_gl_pixels`] |
//! | 类型纹理旗标 `(类型号&~0x2e)\|0x11`（`FUN_6f725bc0`→`FUN_6f6fe6d0(path,&flags,1,1)`） | bit0–1＝过滤档 1（MAG／MIN 均 LINEAR）、bit2／bit3＝S／T 轴重复（0＝钳：无扩展 `GL_CLAMP 0x2900`、有扩展 `CLAMP_TO_EDGE`）、bit4＝单层、bit5＝16bpp 源（0＝32bpp）；类型号 0..15 域恒 `0x11` | [`texture_flag_bits`] |
//!
//! # 边界（如实）
//!
//! - 本层到**调用边界**为止：GL 槽内沿 E-0106／E-0212 在库面，D3D 派生体不逐；格式 (0,2)／(0,3) 的
//!   着色与混合语义＝E-0304／E-0234 的应用侧，不在此重做。
//! - `conv≡0`：线框路 `FUN_6f705120` 不落（审计 `wire=unreachable`）；`ctx+0x95c`（线框替代色类）
//!   构造 −1、全 .text 位移 0x95c 写站恰 1 处 ⇒ 恒 −1（不换色）。已上传支不落（`ctx+0x150≡0`）。
//!   控制台可达性未取证（增补九 I4）。
//! - 逐块灯色的块原点／z 范围（`块+0x38..+0x44`）与块 `+0x48` 灯参数的写方不在本增补＝显式入参。

use crate::render::terrain_cliff_band::Vec3;
use crate::render::terrain_cliff_model::TextureKey;

// ── 地址与静态表锚 ──

/// `FUN_6f0e38e0`（顶点流格式 A→设备 vt+0x60）。
pub const FN_SET_FORMAT_A: u32 = 0x6f0e_38e0;
/// `FUN_6f0e38d0`（顶点流格式 B→设备 vt+0x64）。
pub const FN_SET_FORMAT_B: u32 = 0x6f0e_38d0;
/// `FUN_6f0e35b0`（批发射顶点流→设备 vt+0x68）。
pub const FN_EMIT_STREAM: u32 = 0x6f0e_35b0;
/// `FUN_6f705090`（索引绘制分派）。
pub const FN_DRAW_INDEXED: u32 = 0x6f70_5090;
/// `FUN_6f0e3520`（索引绘制→vt+0x6c→vt+0x70→vt+0x74）。
pub const FN_DRAW_INDEXED_RAW: u32 = 0x6f0e_3520;
/// `FUN_6f705120`（线框边展开；原版不可达）。
pub const FN_WIRE_EXPAND: u32 = 0x6f70_5120;
/// `FUN_6f70a260`（图元计数：mode 3→count/3、4/5→count−2、其余 0）。
pub const FN_PRIMITIVE_COUNT: u32 = 0x6f70_a260;
/// `FUN_6f704950`（纹理绑定，值→对象）。
pub const FN_BIND_TEXTURE: u32 = 0x6f70_4950;
/// `FUN_6f704970`（纹理绑定，对象：写绑定块＋辅助纹理级复位）。
pub const FN_BIND_TEXTURE_OBJECT: u32 = 0x6f70_4970;
/// `FUN_6f0e34b0`（绑定块提交→设备 vt+0x98）。
pub const FN_BIND_BLOCK: u32 = 0x6f0e_34b0;
/// `FUN_6f0e3710`（辅助纹理级复位）。
pub const FN_AUX_RESET: u32 = 0x6f0e_3710;
/// `FUN_6f0e3500`（绑定设备缓冲→设备 vt+0xa0）。
pub const FN_BIND_DEVICE_BUFFER: u32 = 0x6f0e_3500;
/// `FUN_6f0e3670`（结束批发射→设备 vt+0x78）。
pub const FN_END_BATCH: u32 = 0x6f0e_3670;
/// `FUN_6f0cc650`（逐物体选灯格；ECX＝类号 8）。
pub const FN_SELECT_LIGHT_CELL: u32 = 0x6f0c_c650;
/// `FUN_6f726500`（逐块灯色取点）。
pub const FN_BLOCK_LIGHT: u32 = 0x6f72_6500;
/// `FUN_6f73a830`（逐块灯色施加）。
pub const FN_BLOCK_LIGHT_APPLY: u32 = 0x6f73_a830;
/// `FUN_6f703b80`（缺省纯色桶取用：色类）。
pub const FN_DEFAULT_BUCKET: u32 = 0x6f70_3b80;
/// `FUN_6f703460`（桶色值：色表[c] 第 4 字节换 α 表[t]）。
pub const FN_BUCKET_COLOR: u32 = 0x6f70_3460;
/// `FUN_6f0d1200`（纯色纹理创建 8×8）。
pub const FN_SOLID_TEXTURE: u32 = 0x6f0d_1200;

/// 设备 vt+0x60：顶点流格式 A。
pub const VT_SLOT_FORMAT_A: u32 = 0x60;
/// 设备 vt+0x64：顶点流格式 B。
pub const VT_SLOT_FORMAT_B: u32 = 0x64;
/// 设备 vt+0x68：批发射顶点流。
pub const VT_SLOT_EMIT: u32 = 0x68;
/// 设备 vt+0x6c：记 mode／count／idx。
pub const VT_SLOT_RECORD: u32 = 0x6c;
/// 设备 vt+0x70：`glDrawElements`。
pub const VT_SLOT_DRAW: u32 = 0x70;
/// 设备 vt+0x74：绘制后提交（GL 侧空转）。
pub const VT_SLOT_SUBMIT_END: u32 = 0x74;
/// 设备 vt+0x78：结束批发射。
pub const VT_SLOT_END_BATCH: u32 = 0x78;
/// 设备 vt+0x98：绑定块提交。
pub const VT_SLOT_BIND_BLOCK: u32 = 0x98;
/// 设备 vt+0xa0：绑定设备缓冲。
pub const VT_SLOT_BIND_DEVICE_BUFFER: u32 = 0xa0;

/// 内部 mode→GL 枚举表 `DAT_6fb66d8c`（7 dword；`glDrawElements` 的 mode 取此表 [内部 mode]）：
/// `0→0`、`1→GL_LINES`、`2→GL_LINE_STRIP`、`3→GL_TRIANGLES`、`4→GL_TRIANGLE_STRIP`、`5→GL_TRIANGLE_FAN`、`6→0`。
pub const MODE_GL_TABLE: [u32; 7] = [0, 1, 3, 4, 5, 6, 0];
/// `GL_LINES`。
pub const GL_LINES: u32 = 1;
/// `GL_LINE_STRIP`。
pub const GL_LINE_STRIP: u32 = 3;
/// `GL_TRIANGLES`。
pub const GL_TRIANGLES: u32 = 4;
/// `GL_TRIANGLE_STRIP`。
pub const GL_TRIANGLE_STRIP: u32 = 5;
/// `GL_TRIANGLE_FAN`。
pub const GL_TRIANGLE_FAN: u32 = 6;
/// `GL_UNSIGNED_SHORT`（`glDrawElements` 的类型）。
pub const GL_UNSIGNED_SHORT: u32 = 0x1403;

/// 格式 A＝0：静态顶点（`ctx+0x224:=0`，不蒙皮）。
pub const FORMAT_STATIC: u32 = 0;
/// 布局 2：位置 3f＋法线 3f＋UV0（`ctx+0x228:=2`）。
pub const LAYOUT_POS_NRM_UV0: u32 = 2;
/// 布局 3：带色交织 0x24（投影 pass 的回退 `FUN_6f737310` 用格式 (0,3)）。
pub const LAYOUT_INTERLEAVED_COLOR: u32 = 3;

/// `ctx+0x150`（控制台 `termesh` 翻转位）：构造 0、唯一置 1 途径＝控制台命令 ⇒ 常规路径恒 0。
pub const CTX_150_TERMESH: u32 = 0;
/// `ctx+0x95c`（线框替代色类）：构造 −1、无其它写站 ⇒ 恒 −1（`FUN_6f705120` 不换色）。
pub const CTX_95C_WIRE_CLASS: i32 = -1;
/// 裙边体 `FUN_6f736d50` 的门 `[0x6fb6a5f0]`。
pub const SKIRT_GATE_VA: u32 = 0x6fb6_a5f0;
/// 裙边门的盘面值（全镜像 dword 出现点恰 1 处＝读，无写站无取址站）⇒ 原版 1.27 恒早退。
pub const SKIRT_GATE_VALUE: u32 = 0;
/// 材质槽 1 复位实参 `FUN_6f0e3710(1,&[0x6fb6a508]=0xffffffff)`（增补十 C 正名；
/// 事件文法里的 `aux` 是 w44f 探针的旧记号，保留不改）。
pub const AUX_RESET_ARGS: (u32, u32, u32) = (1, 0, 0xffff_ffff);
/// 选灯格类号（`FUN_6f0cc650` 的 ECX）。
pub const LIGHT_CELL_KIND: u32 = 8;
/// 逐块灯色取点的块中心偏移 `256.0`（`512.0×0.5`，初始化 thunk `0x6f017bf0／0x6f017c10`）。
pub const LIGHT_CELL_BLOCK_OFFSET: f32 = f32::from_bits(0x4380_0000);

/// 缺省纯色桶色表 `DAT_6fb6a558`（22 dword，下标＝色类 c；高字节 0，由 α 表换入）。
pub const BUCKET_COLOR_TABLE: [u32; 22] = [
    0x0000_0000,
    0x00ff_ffff,
    0x00ff_0000,
    0x0000_ff00,
    0x0000_00ff,
    0x0040_4040,
    0x0080_8080,
    0x00c0_c0c0,
    0x00ff_ff00,
    0x00ff_8080,
    0x00ff_00ff,
    0x0080_ff80,
    0x0080_80ff,
    0x0000_ffff,
    0x0080_0000,
    0x0000_8000,
    0x0000_0080,
    0x0080_8000,
    0x0080_0080,
    0x0000_8080,
    0x006f_2583,
    0x00d4_5e19,
];
/// α表 `@0x6fa54518`（下标 t；`FUN_6f703b80` 走 t=3）。
pub const BUCKET_ALPHA_TABLE: [u8; 4] = [0x40, 0x80, 0xc0, 0xff];
/// 纯色纹理边长。
pub const SOLID_TEXTURE_SIZE: u32 = 8;

// ── 边界上的语义映射 ──

/// 内部 mode→GL 枚举（表 `DAT_6fb66d8c`）；越表＝`None`。
pub const fn mode_to_gl(mode: u32) -> Option<u32> {
    match mode {
        0..=6 => Some(MODE_GL_TABLE[mode as usize]),
        _ => None,
    }
}

/// `FUN_6f70a260(mode,count)`：mode 3→`count/3`、4／5→`count−2`、其余 0。
pub const fn primitive_count(mode: u32, count: u32) -> u32 {
    match mode {
        3 => count / 3,
        4 | 5 => count.wrapping_sub(2),
        _ => 0,
    }
}

/// 顶点流格式（格式 A＝`ctx+0x224`、格式 B＝`ctx+0x228`）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct VertexFormat {
    /// 格式 A：0＝静态顶点（不蒙皮）；1＝CPU 调色板蒙皮。
    pub skin: u32,
    /// 格式 B（布局）：2＝位置 3f＋法线 3f＋UV0；3＝带色交织 0x24。
    pub layout: u32,
}

impl VertexFormat {
    /// 格式 (0,2)：cliff 纹理面与阴影投影 pass。
    pub const CLIFF: Self = Self {
        skin: FORMAT_STATIC,
        layout: LAYOUT_POS_NRM_UV0,
    };
    /// 格式 (0,3)：投影 pass 的回退绘制。
    pub const FALLBACK: Self = Self {
        skin: FORMAT_STATIC,
        layout: LAYOUT_INTERLEAVED_COLOR,
    };

    /// `FUN_6f0e38e0(A)`：`ctx+0x224:=a`。
    pub const fn apply_a(&mut self, a: u32) {
        self.skin = a;
    }

    /// `FUN_6f0e38d0(B)`：`ctx+0x228:=b`。
    pub const fn apply_b(&mut self, b: u32) {
        self.layout = b;
    }
}

/// 顶点流的指针／步长规格（`Option`＝指针非空时的步长；`None`＝指针为 0）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StreamSpec {
    /// 顶点数（ECX）。
    pub count: u32,
    /// 位置步长（位置指针非空，步长不清）。
    pub pos_stride: u32,
    /// 法线 (指针非空, 步长)。
    pub normal: Option<u32>,
    /// 颜色。
    pub color: Option<u32>,
    /// 蒙皮。
    pub skin: Option<u32>,
    /// UV0。
    pub uv0: Option<u32>,
    /// UV1。
    pub uv1: Option<u32>,
}

/// `FUN_6f0e35b0` 转发到设备槽 26 的 13 参（已施加置空规则）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct VertexStream {
    /// 顶点数。
    pub count: u32,
    /// 位置步长。
    pub pos_stride: u32,
    /// 法线步长（指针 0 ⇒ 0）。
    pub nrm_stride: u32,
    /// 颜色步长（指针 0 ⇒ 0）。
    pub color_stride: u32,
    /// 蒙皮步长（指针 0 ⇒ 0）。
    pub skin_stride: u32,
    /// UV0 步长（指针 0 ⇒ 0）。
    pub uv0_stride: u32,
    /// UV1 步长（指针 0 ⇒ 0）。
    pub uv1_stride: u32,
}

impl VertexStream {
    /// 置空规则：法线／颜色／蒙皮／UV0／UV1 的指针为 0 时其步长一并清 0（位置步长不清）。
    pub fn from_spec(spec: StreamSpec) -> Self {
        Self {
            count: spec.count,
            pos_stride: spec.pos_stride,
            nrm_stride: spec.normal.unwrap_or(0),
            color_stride: spec.color.unwrap_or(0),
            skin_stride: spec.skin.unwrap_or(0),
            uv0_stride: spec.uv0.unwrap_or(0),
            uv1_stride: spec.uv1.unwrap_or(0),
        }
    }

    /// cliff 纹理面／阴影投影的发射实参 `(count, pos, 12, 法线, 12, 色 0/0, 蒙皮 0/0, UV0, 8|0, UV1 0/0)`。
    pub const fn cliff(count: u32, has_uv0: bool) -> Self {
        Self {
            count,
            pos_stride: 12,
            nrm_stride: 12,
            color_stride: 0,
            skin_stride: 0,
            uv0_stride: if has_uv0 { 8 } else { 0 },
            uv1_stride: 0,
        }
    }

    /// 回退绘制 `FUN_6f737310` 的发射实参（V6 位级；SPLAT-EV 勘误①②采纳）：`ECX=顶点数
    /// [obj+0x54], EDX=位置指针[obj+0x58], 栈{0xc, 法线[obj+0x68], 0xc, 色指针, stride,
    /// 0,0, UV[obj+0x78], 8, 0,0}`——`per_vertex_color`（`[obj+0x84]==[obj+0x54]`，色数==
    /// 顶点数）⇒ 逐顶点色 `stride=4`；否则 `FUN_6f7261d0` 单常量色 `stride=0`（置空规则；
    /// 旧读法「equal⇒常量色 stride4」标反，增补十 B 原文不改）。
    pub const fn fallback(count: u32, per_vertex_color: bool) -> Self {
        Self {
            count,
            pos_stride: 12,
            nrm_stride: 12,
            color_stride: if per_vertex_color { 4 } else { 0 },
            skin_stride: 0,
            uv0_stride: 8,
            uv1_stride: 0,
        }
    }
}

/// 设备调用边界上的一次调用（原语级；GL 槽内沿 E-0106／E-0212）。
#[derive(Debug, Clone, PartialEq)]
pub enum DeviceCall {
    /// `set_vertex_format(A,B)`：`FUN_6f0e38e0(A)`＋`FUN_6f0e38d0(B)`（成对出现）。
    SetVertexFormat(VertexFormat),
    /// `bind_texture(value,state,blend)`：`FUN_6f704950(纹理值,EDX,fmt)`→`[值+0xc]`→`FUN_6f704970`。
    BindTexture {
        /// 槽 `+0` 纹理值的键（对象＝`[值+0xc]`）。
        key: TextureKey,
        /// 绑定块 EDX＝状态 record 掩码（投影 0；回退类号 state）。旧名「纹理级」作废（增补十 B）。
        state: u32,
        /// 混合档（`ctx+0x3a0`；两路皆 2）。
        blend: u32,
    },
    /// 阴影投影的掩码贴图绑定：`FUN_6f704970([[块+0x78]+8],0,2)`。
    BindShadowTexture {
        /// 块序。
        block: usize,
        /// 状态 record 掩码（投影 0）。
        state: u32,
        /// 混合档（2）。
        blend: u32,
    },
    /// `emit_vertex_stream(...)`：`FUN_6f0e35b0`。
    EmitVertexStream(VertexStream),
    /// `draw_indexed(mode,count,idx)`：`FUN_6f705090`（conv=0→`FUN_6f0e3520`）。
    DrawIndexed {
        /// 内部 mode。
        mode: u32,
        /// count。
        count: u32,
    },
    /// `end_batch()`：`FUN_6f0e3670`。
    EndBatch,
    /// `bind_device_buffer(h)`：`FUN_6f0e3500(h)`（已上传支；常规路径不可达）。
    BindDeviceBuffer {
        /// 组 `+4` 设备缓冲句柄。
        handle: u32,
    },
    /// `select_light_cell(8,point)`：`FUN_6f0cc650(ECX=8,栈=向量)`。
    SelectLightCell {
        /// 类号。
        kind: u32,
        /// 取点 `(块+0x38+256.0, 块+0x3c+256.0, (块+0x44+块+0x40)·0.5)`。
        point: Vec3,
    },
}

/// 设备虚槽级事件（探针事件元组的同形；`FUN_6f0e3520` 展开为 槽 27→28→29 三事件）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BoundaryEvent {
    /// 槽 24：`ctx+0x224:=a`。
    FormatA(u32),
    /// 槽 25：`ctx+0x228:=b`。
    FormatB(u32),
    /// 槽 38：绑定块提交 `0x6fbedb08{unit,1,—,对象,fmt}`。
    BindBlock,
    /// `FUN_6f0e3710(1,&0xffffffff)` 辅助纹理级复位。
    AuxReset,
    /// 槽 26：批发射（顶点数）。
    Emit(u32),
    /// 槽 27：记 `(mode,count)`。
    Elements(u32, u32),
    /// 槽 28：`glDrawElements`。
    Draw,
    /// 槽 29：绘制后提交。
    SubmitEnd,
    /// 槽 30：结束批发射。
    EndBatch,
    /// 槽 40：绑定设备缓冲。
    BindBuffer(u32),
    /// `FUN_6f0cc650(kind,栈=向量)`（位型）。
    SelectLightCell {
        /// 类号。
        kind: u32,
        /// 取点位型。
        point: [u32; 3],
    },
}

/// 调用流→虚槽级事件骨架（探针 `cliff_face` 模型的事件元组同形）。
pub fn boundary_events(calls: &[DeviceCall]) -> Vec<BoundaryEvent> {
    let mut out = Vec::with_capacity(calls.len() * 2);
    for call in calls {
        match call {
            DeviceCall::SetVertexFormat(f) => {
                out.push(BoundaryEvent::FormatA(f.skin));
                out.push(BoundaryEvent::FormatB(f.layout));
            }
            DeviceCall::BindTexture { .. } | DeviceCall::BindShadowTexture { .. } => {
                out.push(BoundaryEvent::BindBlock);
                out.push(BoundaryEvent::AuxReset);
            }
            DeviceCall::EmitVertexStream(s) => out.push(BoundaryEvent::Emit(s.count)),
            DeviceCall::DrawIndexed { mode, count } => {
                out.push(BoundaryEvent::Elements(*mode, *count));
                out.push(BoundaryEvent::Draw);
                out.push(BoundaryEvent::SubmitEnd);
            }
            DeviceCall::EndBatch => out.push(BoundaryEvent::EndBatch),
            DeviceCall::BindDeviceBuffer { handle } => out.push(BoundaryEvent::BindBuffer(*handle)),
            DeviceCall::SelectLightCell { kind, point } => {
                out.push(BoundaryEvent::SelectLightCell {
                    kind: *kind,
                    point: [point[0].to_bits(), point[1].to_bits(), point[2].to_bits()],
                })
            }
        }
    }
    out
}

/// 事件骨架文本（探针事件元组文法：`种类 实参…` 以 `|` 连接）。
pub fn event_text(events: &[BoundaryEvent]) -> String {
    events
        .iter()
        .map(|e| match e {
            BoundaryEvent::FormatA(a) => format!("fmt_a {a}"),
            BoundaryEvent::FormatB(b) => format!("fmt_b {b}"),
            BoundaryEvent::BindBlock => "bind_block".to_string(),
            BoundaryEvent::AuxReset => {
                let (a, b, c) = AUX_RESET_ARGS;
                format!("aux {a} {b} {c}")
            }
            BoundaryEvent::Emit(n) => format!("emit {n}"),
            BoundaryEvent::Elements(m, n) => format!("elements {m} {n}"),
            BoundaryEvent::Draw => "draw".to_string(),
            BoundaryEvent::SubmitEnd => "submit_end".to_string(),
            BoundaryEvent::EndBatch => "end_batch".to_string(),
            BoundaryEvent::BindBuffer(h) => format!("bind_buffer {h}"),
            BoundaryEvent::SelectLightCell { kind, point } => format!(
                "light {kind} {:08x} {:08x} {:08x}",
                point[0], point[1], point[2]
            ),
        })
        .collect::<Vec<_>>()
        .join("|")
}

// ── 类型纹理与缺省纯色桶（CliffTypeTexture） ──

/// 类型纹理旗标的位命名。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TextureFlagBits {
    /// bit0–1：过滤档（1＝MAG／MIN 均 LINEAR）。
    pub filter: u8,
    /// bit2：S 轴重复（0＝钳）。
    pub s_repeat: bool,
    /// bit3：T 轴重复（0＝钳）。
    pub t_repeat: bool,
    /// bit4：单层。
    pub single_layer: bool,
    /// bit5：16bpp 源（0＝32bpp）。
    pub bpp16: bool,
}

/// 旗标位命名：`0x11` ⇒ 过滤档 1、S／T 钳、单层、32bpp。
pub const fn texture_flag_bits(flags: u32) -> TextureFlagBits {
    TextureFlagBits {
        filter: (flags & 3) as u8,
        s_repeat: flags & 4 != 0,
        t_repeat: flags & 8 != 0,
        single_layer: flags & 0x10 != 0,
        bpp16: flags & 0x20 != 0,
    }
}

/// `FUN_6f703460(&槽,c,t)`：色 dword＝`DAT_6fb6a558[c]` 的字节 2＝R、1＝G、0＝B，字节 3 换 α表 [t]
/// ⇒ `0xAARRGGBB`。类号或 α 下标越表＝`None`。
pub fn default_bucket_color(class: usize, alpha_index: usize) -> Option<u32> {
    let color = *BUCKET_COLOR_TABLE.get(class)?;
    let alpha = *BUCKET_ALPHA_TABLE.get(alpha_index)?;
    Some((color & 0x00ff_ffff) | (u32::from(alpha) << 24))
}

/// 纯色纹理旗标 `(色&~0x3e)|1`。
pub const fn solid_texture_flags(color: u32) -> u32 {
    (color & !0x3e) | 1
}

/// 纯色像素：色 dword 经行变换 `FUN_6f0eb9b0`（交换字节 0↔2）⇒ GL RGBA 内存序（R＝位 16..23）。
pub const fn solid_texture_gl_pixels(color: u32) -> [u8; 4] {
    let [b0, b1, b2, b3] = color.to_le_bytes();
    [b2, b1, b0, b3]
}

/// `FUN_6f726500(块,…)` 的取点：`(块+0x38+256.0, 块+0x3c+256.0, (块+0x44+块+0x40)·0.5)`
/// （`z_min_max`＝`(块+0x40, 块+0x44)`）。
pub fn light_point(origin_xy: (f32, f32), z_min_max: (f32, f32)) -> Vec3 {
    [
        origin_xy.0 + LIGHT_CELL_BLOCK_OFFSET,
        origin_xy.1 + LIGHT_CELL_BLOCK_OFFSET,
        (z_min_max.1 + z_min_max.0) * 0.5,
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 地址锚、槽号与静态表（摘要 B4／B5／D／E 节）。
    #[test]
    fn anchors() {
        assert_eq!(FN_SET_FORMAT_A, 0x6f0e38e0);
        assert_eq!(FN_SET_FORMAT_B, 0x6f0e38d0);
        assert_eq!(FN_EMIT_STREAM, 0x6f0e35b0);
        assert_eq!(FN_DRAW_INDEXED, 0x6f705090);
        assert_eq!(FN_WIRE_EXPAND, 0x6f705120);
        assert_eq!(FN_SELECT_LIGHT_CELL, 0x6f0cc650);
        assert_eq!(FN_SOLID_TEXTURE, 0x6f0d1200);
        assert_eq!(
            (
                VT_SLOT_FORMAT_A,
                VT_SLOT_FORMAT_B,
                VT_SLOT_EMIT,
                VT_SLOT_RECORD,
                VT_SLOT_DRAW
            ),
            (0x60, 0x64, 0x68, 0x6c, 0x70)
        );
        assert_eq!(
            (
                VT_SLOT_SUBMIT_END,
                VT_SLOT_END_BATCH,
                VT_SLOT_BIND_BLOCK,
                VT_SLOT_BIND_DEVICE_BUFFER
            ),
            (0x74, 0x78, 0x98, 0xa0)
        );
        assert_eq!(MODE_GL_TABLE, [0, 1, 3, 4, 5, 6, 0]);
        assert_eq!(AUX_RESET_ARGS, (1, 0, 0xffff_ffff));
        assert_eq!(LIGHT_CELL_BLOCK_OFFSET.to_bits(), 0x4380_0000);
        assert_eq!(BUCKET_ALPHA_TABLE, [0x40, 0x80, 0xc0, 0xff]);
    }

    /// 置空规则与图元计数取点（模型 `light_point`／`fallback` 同批外部查询口径）。
    #[test]
    fn stream_and_counts() {
        let s = VertexStream::from_spec(StreamSpec {
            count: 7,
            pos_stride: 12,
            normal: None,
            color: Some(4),
            skin: None,
            uv0: Some(8),
            uv1: None,
        });
        assert_eq!(
            (
                s.count,
                s.pos_stride,
                s.nrm_stride,
                s.color_stride,
                s.skin_stride,
                s.uv0_stride,
                s.uv1_stride
            ),
            (7, 12, 0, 4, 0, 8, 0)
        );
        assert_eq!(primitive_count(3, 9), 3);
        assert_eq!(primitive_count(1, 7), 0);
        assert_eq!(primitive_count(4, 9), 7);
        assert_eq!((mode_to_gl(3), mode_to_gl(7)), (Some(4), None));
        assert_eq!(VertexFormat::CLIFF, VertexFormat { skin: 0, layout: 2 });
        assert_eq!(VertexFormat::FALLBACK.layout, 3);
        assert_eq!(default_bucket_color(2, 3), Some(0xffff_0000));
        assert_eq!(default_bucket_color(22, 3), None);
        assert_eq!(
            solid_texture_gl_pixels(0xffff_0000),
            [0xff, 0x00, 0x00, 0xff]
        );
    }
}
