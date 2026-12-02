//! `RIBB` 丝带发射器（`0x164` POD 对象：配置／逐帧发射／段四角／条带绘制核）
//! （E-0235 增补·W16 事实㊸ 消费·w44⑯ W17-W 写码窗；零新 REA job）。
//!
//! # 证据契约（Game.dll `e04d1716…`；摘要 `evidence/summaries/e0300-w16-shore-ribb-static.txt`，
//! sha256 `785c1c17…`，`PASS=123 / FAIL=0`）
//!
//! | 体 | 式与语义 | 本层转录 |
//! |---|---|---|
//! | `0x164` 对象（POD，无虚表） | 构造/更新链 `6f13edd0→6f13e9a0`（`6f13f100` 扩数组、`19a750` 清零、`19ade0` 复位）；场景入口 `0x6f1396d0` 步长 `0x164` 遍历调 `6f19bc20`，由渲染树第 3 类 pass（`FUN_6f137790`）驱动，不经 `6f73a830` | [`RibbonEmitter`]·[`render_scene_ribbons`] |
//! | `FUN_6f19b0e0` 配置 | 段数 `n = ceil(length / seg_len)`；`[+0x50]=1/n`、`[+0x54]=dv`、`[+0x58]=du`、`[+0x5c]=1/dv`、`[+0x60]=1/du`、`[+0xf0]=length`、`[+0x128]=color`、`[+0x150] |= 3`（几何+颜色脏）、`[+0x158]=[+0x15c]=10.0f`（宽度缺省） | [`RibbonConfig`]·[`RibbonEmitter::configure`] |
//! | `FUN_6f19c520` 逐帧 | `dt = max((now - last)/1000.0, 0.0)`；`dt >= lifetime (+0xf4)` 环形缓冲复位（转存历史位姿、`head=tail=0`）；否则 `6f19ad00` 弹出过期段；脏位 `& 3 != 0` 且可见 `[+0x20] != 0` 时 `emit = length * dt + acc`，`emit >= 1.0` 按 `ceil(emit - 1.0) + 1` 发射并回写小数余量 | [`RibbonEmitter::update`]·[`RibbonUpdateReport`] |
//! | `FUN_6f19ae90` 发射 | `dir = cur - prev`（`+0x24..0x2c` 对 `+0x144..0x14c`），`speed = |dir|`；抽象基向量 × 两宽标量（`+0x15c`/`+0x158`）产出四角 `+0xbc/+0xc8/+0xd4/+0xe0` 写入段环 `+0x100`（步长 `0x18`） | [`RibbonBasis`]·[`RibbonCorners`]·[`RibbonEmitter::emit_corners`] |
//! | `FUN_6f19bc20` 绘制 | 无段（`head == tail`）早退 `None`（返 0）；格式 `(0, 3)`（`6f0e38e0(0)`/`6f0e38d0(3)`）、顶点步长 `0x14`（`6f0e35b0`）、u16 索引环 `2n + 2`（`6f0e3550`，mode 4 `GL_TRIANGLE_STRIP`）、颜色 `+0x128`＋alpha `(+0x12b) << 24`（`6f0e3710`/`6f0e34b0`）、收批 `6f0e3640`/`6f0e3670` | [`RibbonDrawBatch`]·[`RibbonDeviceOp`]·[`RibbonEmitter::build_draw_batch`] |
//!
//! # 边界（如实，不猜）
//!
//! - `FUN_6f19ae90` 中基向量 `+0x74/+0x78/+0x7c` 属于模型 right/up 还是 camera basis 为 W16 待桥复核项，
//!   本模块以显式 [`RibbonBasis`] 抽象入参承载，不猜测空间来源；
//! - `FUN_6f83b730`（MDX `'RIBB'` 块字段→`0x164` 对象偏移映射）归后续资产读体窗，此处由 [`RibbonConfig`] 显式传入。

use crate::render::particles::advance_cursor;

// ── 地址与常量锚（E-0235 事实㊸） ──

/// `FUN_6f83b730`（MDX `'RIBB'` 分节读入体）。
pub const FN_RIBB_MDX_PARSE: u32 = 0x6f83_b730;
/// `FUN_6f19a750`（`0x164` 丝带对象清零构造）。
pub const FN_RIBB_CTOR_CLEAR: u32 = 0x6f19_a750;
/// `FUN_6f19ade0`（丝带环复位）。
pub const FN_RIBB_RESET: u32 = 0x6f19_ade0;
/// `FUN_6f19b0e0`（丝带参数配置体，12 参 `ret 0x30`）。
pub const FN_RIBB_CONFIGURE: u32 = 0x6f19_b0e0;
/// `FUN_6f19c520`（丝带逐帧推进与发射体）。
pub const FN_RIBB_FRAME_UPDATE: u32 = 0x6f19_c520;
/// `FUN_6f19ad00`（过期段环游标弹出体）。
pub const FN_RIBB_POP_OLD: u32 = 0x6f19_ad00;
/// `FUN_6f19ae90`（段四角生成发射体）。
pub const FN_RIBB_EMIT_CORNERS: u32 = 0x6f19_ae90;
/// `FUN_6f19bc20`（丝带条带绘制核）。
pub const FN_RIBB_RENDER: u32 = 0x6f19_bc20;
/// `0x6f1396d0`（场景渲染树第 3 类 pass 遍历 `0x164` 数组调用 `6f19bc20` 入口）。
pub const FN_RIBB_SCENE_LOOP: u32 = 0x6f13_96d0;
/// `FUN_6f13f100`（丝带实例数组扩容）。
pub const FN_RIBB_GROW: u32 = 0x6f13_f100;
/// `FUN_6f13e9a0`（丝带发射器构造/更新编排体）。
pub const FN_RIBB_BUILD_UPDATE: u32 = 0x6f13_e9a0;

/// 丝带发射器对象步长（`0x164` = 356 字节，POD 无虚表）。
pub const RIBB_OBJECT_STRIDE: usize = 0x164;
/// 丝带条带批顶点步长（`0x14` = 20 字节：`pos [f32; 3]` + `uv [f32; 2]`）。
pub const RIBB_VERTEX_STRIDE: u32 = 0x14;
/// 丝带段环条目步长（`+0x100`，`0x18` = 24 字节）。
pub const RIBB_SEGMENT_RING_STRIDE: usize = 0x18;
/// 缺省丝带半宽标量（`+0x158` / `+0x15c` = `10.0f`，`0x41200000`）。
pub const RIBB_DEFAULT_WIDTH: f32 = 10.0;
/// 配置期置位的几何＋颜色脏位掩码（`[+0x150] |= 3`）。
pub const RIBB_DIRTY_GEOM_COLOR: u32 = 3;
/// 绘制顶点格式 A（`FUN_6f0e38e0(0)`）。
pub const RIBB_VERTEX_FORMAT_A: u32 = 0;
/// 绘制拓扑/布局 B（`FUN_6f0e38d0(3)`）。
pub const RIBB_VERTEX_FORMAT_B: u32 = 3;
/// 索引绘制图元模式（`4` = `GL_TRIANGLE_STRIP`，传 `FUN_6f0e3550`）。
pub const RIBB_DRAW_MODE_STRIP: u32 = 4;

// ── 配置与几何抽象类型 ──

/// `FUN_6f19b0e0` 配置输入参数。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RibbonConfig {
    /// `+0xf0`：发射速率/长度参数（用于段数与 `emit = length * dt + acc`）。
    pub length: f32,
    /// 单段长度（用于计算段数 `n = ceil(length / seg_len)`）。
    pub segment_length: f32,
    /// `+0xf4`：丝带寿命（秒）。
    pub lifetime: f32,
    /// `+0x58`：U 轴步进。
    pub du: f32,
    /// `+0x54`：V 轴步进。
    pub dv: f32,
    /// `+0x128`：颜色 dword（最高字节 `+0x12b` 为 alpha）。
    pub color_rgba: u32,
    /// UV 矩形四标量 `[u0, v0, u1, v1]`。
    pub uv_rect: [f32; 4],
    /// 可选宽标量对 `[width_a (+0x158), width_b (+0x15c)]`；缺省 `[10.0, 10.0]`。
    pub widths: Option<[f32; 2]>,
}

/// `FUN_6f19ae90` 抽象基向量接口。
///
/// 边界注记（E-0235 事实㊸）：`+0x74/+0x78/+0x7c` 对应的具体空间（模型 right/up 还是 camera basis）
/// 属待桥复核项，由调用方显式供给，本层不猜测推导。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RibbonBasis {
    /// 主偏移轴（乘 `width_a`/`width_b` 计算当前点两端）。
    pub primary_axis: [f32; 3],
    /// 历史点偏移轴（乘 `width_a`/`width_b` 计算上一帧端点）。
    pub secondary_axis: [f32; 3],
}

/// `FUN_6f19ae90` 产出的单段四角与运动量。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RibbonCorners {
    /// `dir = cur - prev`。
    pub dir: [f32; 3],
    /// `speed = |dir|`。
    pub speed: f32,
    /// `+0xbc`：起点边 1（`cur - primary * width_b`）。
    pub corner_start_1: [f32; 3],
    /// `+0xc8`：起点边 2（`prev - secondary * width_b`）。
    pub corner_start_2: [f32; 3],
    /// `+0xd4`：终点边 1（`cur + primary * width_a`）。
    pub corner_end_1: [f32; 3],
    /// `+0xe0`：终点边 2（`prev + secondary * width_a`）。
    pub corner_end_2: [f32; 3],
}

/// 丝带段环条目（`+0x100`，步长 `0x18` 字节承载的顶点对＋年龄）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RibbonSegment {
    /// 本段上边缘顶点（`corner_start_1`）。
    pub edge_a: [f32; 3],
    /// 本段下边缘顶点（`corner_end_1`）。
    pub edge_b: [f32; 3],
    /// 当前存活年龄（秒）。
    pub age: f32,
}

/// 丝带条带顶点（步长 `0x14` = 20 字节：`pos [f32; 3]` + `uv [f32; 2]`）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RibbonVertex {
    pub pos: [f32; 3],
    pub uv: [f32; 2],
}

/// `FUN_6f19c520` 单帧更新审计报告。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RibbonUpdateReport {
    /// 钳制后的时间步（秒）。
    pub dt: f32,
    /// 是否触发寿命到期整环复位（`dt >= lifetime`）。
    pub reset: bool,
    /// 本帧弹出的过期段数。
    pub popped: u32,
    /// 本帧新发射的段数（`ceil(emit - 1.0) + 1`）。
    pub emitted: u32,
    /// 更新后活跃段数（`+0xfc`）。
    pub active_segments: usize,
    /// 回写到 `+0x1c` 的小数余量累加器。
    pub emit_acc: f32,
}

/// `FUN_6f19bc20` 发射至设备层的调用边界序列。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RibbonDeviceOp {
    /// `6f0e38e0(0)`＋`6f0e38d0(3)`。
    SetVertexFormat { format_a: u32, format_b: u32 },
    /// `6f0e35b0` 开批（顶点步长 `0x14`）。
    BeginBatch {
        vertex_count: u32,
        vertex_stride: u32,
        color_base_rgba: u32,
    },
    /// `6f0e3550` 绑定 u16 索引环（`2n + 2`，mode = 4 strip）。
    BindIndexRing { index_count: u32, mode: u32 },
    /// `6f0e36d0` 起段。
    SegmentBegin { seg_index: usize },
    /// `6f0e3710` 送颜色 `+0x128` 与 alpha 字节 `(+0x12b) << 24`。
    SetSegmentColor { color_rgba: u32, alpha_shifted: u32 },
    /// `6f0e34b0` 送段顶点偏移（`+0x100 + i * 0x18`）。
    SubmitSegmentPos {
        seg_index: usize,
        byte_offset: usize,
    },
    /// `6f0e3540`＋`6f0e36c0` 收段。
    SegmentEnd { seg_index: usize },
    /// `6f0e3640`＋`6f0e3670` 收批提交。
    EndBatch,
}

/// `FUN_6f19bc20` 绘制批次产物（`head != tail` 时返回 `Some`，原版返 1；无段返回 `None`，原版返 0）。
#[derive(Debug, Clone, PartialEq)]
pub struct RibbonDrawBatch {
    /// 活跃段数 `n`（`+0xfc`）。
    pub segment_count: usize,
    /// 顶点步长（恒 `0x14`）。
    pub vertex_stride: u32,
    /// 颜色 dword（`+0x128`）。
    pub color_rgba: u32,
    /// alpha 字节（`+0x12b`，即 `(color_rgba >> 24) as u8`）。
    pub alpha_byte: u8,
    /// 移位后 alpha 掩码（`(alpha_byte as u32) << 24`）。
    pub alpha_shifted: u32,
    /// strip 顶点列表（长度恒 `2n + 2`）。
    pub vertices: Vec<RibbonVertex>,
    /// u16 索引环（长度恒 `2n + 2`）。
    pub indices: Vec<u16>,
    /// 设备调用边界序列。
    pub ops: Vec<RibbonDeviceOp>,
}

// ── 0x164 RIBB 丝带发射器核 ──

/// `0x164` 字节 `AVCRibbonEmitter` 丝带发射器核心状态（POD，无虚表）。
#[derive(Debug, Clone, PartialEq)]
pub struct RibbonEmitter {
    /// `+0x10`：环头游标。
    pub head: u32,
    /// `+0x14`：环尾游标。
    pub tail: u32,
    /// `+0x1c`：发射余量累加器。
    pub emit_acc: f32,
    /// `+0x20`：可见门。
    pub visible: bool,
    /// `+0x24..0x2c`：当前世界位置。
    pub cur_pos: [f32; 3],
    /// `+0x144..0x14c`：上一帧世界位置。
    pub prev_pos: [f32; 3],
    /// `+0x50`：段时间步 `1 / n`。
    pub time_step: f32,
    /// `+0x54`：`dv`。
    pub dv: f32,
    /// `+0x58`：`du`。
    pub du: f32,
    /// `+0x5c`：`1 / dv`。
    pub inv_dv: f32,
    /// `+0x60`：`1 / du`。
    pub inv_du: f32,
    /// UV 矩形四标量。
    pub uv_rect: [f32; 4],
    /// `+0xf0`：发射长度/速率。
    pub length: f32,
    /// `+0xf4`：寿命（秒）。
    pub lifetime: f32,
    /// `+0x128`：颜色 dword（最高字节 `+0x12b` 为 alpha）。
    pub color_rgba: u32,
    /// `+0x150`：脏位掩码（配置后 `|= 3`）。
    pub dirty_flags: u32,
    /// `+0x158`：宽标量 A（缺省 `10.0f`）。
    pub width_a: f32,
    /// `+0x15c`：宽标量 B（缺省 `10.0f`）。
    pub width_b: f32,
    /// 最近时间戳（毫秒，`6f154d30` 显式入参化）。
    pub last_time_ms: i64,
    /// 最近一次 `19ae90` 产出的四角（`+0xbc/+0xc8/+0xd4/+0xe0`）。
    pub last_corners: Option<RibbonCorners>,
    /// `+0x100` 环形段缓冲（容量 `>= 2`，可容纳 `capacity - 1` 个活跃段）。
    capacity: u32,
    segments: Vec<RibbonSegment>,
}

impl RibbonEmitter {
    /// `FUN_6f19a750`：清零构造（宽度先零，需由 `configure` 写入 `10.0f` 与脏位 `3`）。
    pub fn new_cleared() -> Self {
        Self {
            head: 0,
            tail: 0,
            emit_acc: 0.0,
            visible: true,
            cur_pos: [0.0; 3],
            prev_pos: [0.0; 3],
            time_step: 0.0,
            dv: 0.0,
            du: 0.0,
            inv_dv: 0.0,
            inv_du: 0.0,
            uv_rect: [0.0, 0.0, 1.0, 1.0],
            length: 0.0,
            lifetime: 0.0,
            color_rgba: 0xffff_ffff,
            dirty_flags: 0,
            width_a: 0.0,
            width_b: 0.0,
            last_time_ms: 0,
            last_corners: None,
            capacity: 2,
            segments: vec![
                RibbonSegment {
                    edge_a: [0.0; 3],
                    edge_b: [0.0; 3],
                    age: 0.0,
                };
                2
            ],
        }
    }

    /// `FUN_6f19b0e0`：配置丝带发射器参数。
    pub fn configure(&mut self, cfg: &RibbonConfig) {
        let seg_count = if cfg.segment_length > 0.0 {
            (cfg.length / cfg.segment_length).ceil().max(1.0) as u32
        } else {
            1
        };
        self.time_step = 1.0 / (seg_count as f32);
        self.dv = cfg.dv;
        self.du = cfg.du;
        self.inv_dv = if cfg.dv != 0.0 { 1.0 / cfg.dv } else { 0.0 };
        self.inv_du = if cfg.du != 0.0 { 1.0 / cfg.du } else { 0.0 };
        self.length = cfg.length;
        self.lifetime = cfg.lifetime;
        self.color_rgba = cfg.color_rgba;
        self.uv_rect = cfg.uv_rect;
        self.dirty_flags |= RIBB_DIRTY_GEOM_COLOR;
        let [wa, wb] = cfg
            .widths
            .unwrap_or([RIBB_DEFAULT_WIDTH, RIBB_DEFAULT_WIDTH]);
        self.width_a = wa;
        self.width_b = wb;

        // 环形容量至少为 seg_count + 4，避免短时间突发溢流覆写 tail。
        let cap = (seg_count + 4).max(4);
        self.capacity = cap;
        self.segments = vec![
            RibbonSegment {
                edge_a: [0.0; 3],
                edge_b: [0.0; 3],
                age: 0.0,
            };
            cap as usize
        ];
        self.head = 0;
        self.tail = 0;
        self.emit_acc = 0.0;
    }

    /// `FUN_6f19ade0`：复位环形缓冲并把当前位姿转存至历史位。
    pub fn reset_ring(&mut self, cur_pos: [f32; 3]) {
        self.cur_pos = cur_pos;
        self.prev_pos = cur_pos;
        self.head = 0;
        self.tail = 0;
        self.emit_acc = 0.0;
    }

    /// 当前活跃段数（`+0xfc`）。
    pub fn active_segment_count(&self) -> usize {
        ((self.head + self.capacity - self.tail) % self.capacity) as usize
    }

    /// `FUN_6f19ae90`：根据 `cur - prev` 方向、抽象基向量与两宽标量计算四角并写入段环。
    pub fn emit_corners(
        &mut self,
        cur_pos: [f32; 3],
        basis: RibbonBasis,
        initial_age: f32,
    ) -> RibbonCorners {
        self.cur_pos = cur_pos;
        let dir = [
            self.cur_pos[0] - self.prev_pos[0],
            self.cur_pos[1] - self.prev_pos[1],
            self.cur_pos[2] - self.prev_pos[2],
        ];
        let speed = (dir[0] * dir[0] + dir[1] * dir[1] + dir[2] * dir[2]).sqrt();
        let sub = |p: [f32; 3], ax: [f32; 3], w: f32| {
            [p[0] - ax[0] * w, p[1] - ax[1] * w, p[2] - ax[2] * w]
        };
        let add = |p: [f32; 3], ax: [f32; 3], w: f32| {
            [p[0] + ax[0] * w, p[1] + ax[1] * w, p[2] + ax[2] * w]
        };
        let corners = RibbonCorners {
            dir,
            speed,
            corner_start_1: sub(self.cur_pos, basis.primary_axis, self.width_b),
            corner_start_2: sub(self.prev_pos, basis.secondary_axis, self.width_b),
            corner_end_1: add(self.cur_pos, basis.primary_axis, self.width_a),
            corner_end_2: add(self.prev_pos, basis.secondary_axis, self.width_a),
        };

        // 若环满则先弹出最老段腾槽。
        let next_head = (self.head + 1) % self.capacity;
        if next_head == self.tail {
            advance_cursor(&mut self.tail, 1, self.capacity);
        }
        self.segments[self.head as usize] = RibbonSegment {
            edge_a: corners.corner_start_1,
            edge_b: corners.corner_end_1,
            age: initial_age,
        };
        advance_cursor(&mut self.head, 1, self.capacity);
        self.prev_pos = cur_pos;
        self.last_corners = Some(corners);
        corners
    }

    /// `FUN_6f19c520`：逐帧更新（显式传入当前毫秒时间戳 `now_ms`，保证纯函数确定性）。
    ///
    /// - `dt = clamp((now_ms - last_time_ms) / 1000.0, >= 0.0)`；
    /// - `dt >= lifetime` → 环形缓冲复位（转存当前位姿，`head = tail = 0`，`emit_acc = 0.0`）；
    /// - 否则推进活跃段年龄并经 `6f19ad00` 弹出 `age >= lifetime` 的过期段；
    /// - 当 `(dirty_flags & 3) != 0 && visible` 时：
    ///   `emit = length * dt + emit_acc`；若 `emit >= 1.0`，发射 `ceil(emit - 1.0) + 1` 段
    ///   并回写小数余量 `emit - emit.floor()`；否则仅把 `emit` 写回 `emit_acc`。
    pub fn update(
        &mut self,
        now_ms: i64,
        cur_pos: [f32; 3],
        basis: RibbonBasis,
    ) -> RibbonUpdateReport {
        let mut dt = ((now_ms - self.last_time_ms) as f32) / 1000.0;
        if dt < 0.0 {
            dt = 0.0;
        }
        self.last_time_ms = now_ms;

        let mut reset = false;
        let mut popped = 0u32;
        let mut emitted = 0u32;

        if self.lifetime > 0.0 && dt >= self.lifetime {
            self.reset_ring(cur_pos);
            reset = true;
        } else {
            // 推进现有活跃段年龄并按 6f19ad00 弹出过期段。
            let mut cursor = self.tail;
            while cursor != self.head {
                self.segments[cursor as usize].age += dt;
                advance_cursor(&mut cursor, 1, self.capacity);
            }
            while self.tail != self.head && self.segments[self.tail as usize].age >= self.lifetime {
                advance_cursor(&mut self.tail, 1, self.capacity);
                popped += 1;
            }
        }

        if (self.dirty_flags & RIBB_DIRTY_GEOM_COLOR) != 0 && self.visible {
            let emit = self.length * dt + self.emit_acc;
            if emit >= 1.0 {
                let count = ((emit - 1.0).ceil() as u32) + 1;
                for _ in 0..count {
                    let _ = self.emit_corners(cur_pos, basis, 0.0);
                    emitted += 1;
                }
                self.emit_acc = emit - emit.floor();
            } else {
                self.emit_acc = emit;
            }
        }

        RibbonUpdateReport {
            dt,
            reset,
            popped,
            emitted,
            active_segments: self.active_segment_count(),
            emit_acc: self.emit_acc,
        }
    }

    /// `FUN_6f19bc20`：构建条带绘制批与设备调用边界序列。
    ///
    /// - `head == tail`（无活跃段）直接早退返 `None`（对应原版返 `0`）；
    /// - 存在 `n` 段时：生成 `2n + 2` 顶点（步长 `0x14`）与 `2n + 2` 个 `u16` strip 索引，
    ///   颜色取 `+0x128`、alpha 取 `+0x12b` 左移 24 位，返回 `Some(batch)`（原版返 `1`）。
    pub fn build_draw_batch(&self) -> Option<RibbonDrawBatch> {
        if self.head == self.tail {
            return None;
        }
        let n = self.active_segment_count();
        let vert_count = 2 * n + 2;
        let alpha_byte = ((self.color_rgba >> 24) & 0xff) as u8;
        let alpha_shifted = (alpha_byte as u32) << 24;

        let mut vertices = Vec::with_capacity(vert_count);
        let mut cursor = self.tail;
        let mut seg_idx = 0usize;
        let mut last_seg = self.segments[self.tail as usize];

        while cursor != self.head {
            let seg = self.segments[cursor as usize];
            last_seg = seg;
            let u = self.uv_rect[0] + (seg_idx as f32) * self.time_step * self.du;
            vertices.push(RibbonVertex {
                pos: seg.edge_a,
                uv: [u, self.uv_rect[1]],
            });
            vertices.push(RibbonVertex {
                pos: seg.edge_b,
                uv: [u, self.uv_rect[3]],
            });
            advance_cursor(&mut cursor, 1, self.capacity);
            seg_idx += 1;
        }

        // 收尾边（+2 顶点，构成 2n + 2 完整 strip 顶点与索引环）。
        let u_end = self.uv_rect[0] + (n as f32) * self.time_step * self.du;
        let tail_corners = self.last_corners;
        let (end_a, end_b) = match tail_corners {
            Some(c) => (c.corner_start_1, c.corner_end_1),
            None => (last_seg.edge_a, last_seg.edge_b),
        };
        vertices.push(RibbonVertex {
            pos: end_a,
            uv: [u_end, self.uv_rect[1]],
        });
        vertices.push(RibbonVertex {
            pos: end_b,
            uv: [u_end, self.uv_rect[3]],
        });

        let indices: Vec<u16> = (0..vert_count as u16).collect();

        let mut ops = Vec::with_capacity(4 + n * 4);
        ops.push(RibbonDeviceOp::SetVertexFormat {
            format_a: RIBB_VERTEX_FORMAT_A,
            format_b: RIBB_VERTEX_FORMAT_B,
        });
        ops.push(RibbonDeviceOp::BeginBatch {
            vertex_count: vert_count as u32,
            vertex_stride: RIBB_VERTEX_STRIDE,
            color_base_rgba: self.color_rgba,
        });
        ops.push(RibbonDeviceOp::BindIndexRing {
            index_count: vert_count as u32,
            mode: RIBB_DRAW_MODE_STRIP,
        });
        for i in 0..n {
            ops.push(RibbonDeviceOp::SegmentBegin { seg_index: i });
            ops.push(RibbonDeviceOp::SetSegmentColor {
                color_rgba: self.color_rgba,
                alpha_shifted,
            });
            ops.push(RibbonDeviceOp::SubmitSegmentPos {
                seg_index: i,
                byte_offset: i * RIBB_SEGMENT_RING_STRIDE,
            });
            ops.push(RibbonDeviceOp::SegmentEnd { seg_index: i });
        }
        ops.push(RibbonDeviceOp::EndBatch);

        Some(RibbonDrawBatch {
            segment_count: n,
            vertex_stride: RIBB_VERTEX_STRIDE,
            color_rgba: self.color_rgba,
            alpha_byte,
            alpha_shifted,
            vertices,
            indices,
            ops,
        })
    }
}

/// `0x6f1396d0` 场景遍历入口：按步长 `0x164` 遍历丝带发射器切片并调用 `FUN_6f19bc20`
/// （由渲染树第 3 类 pass `RenderQueueCategory::Pass3Ribbon` 驱动，不经 `FUN_6f73a830`）。
pub fn render_scene_ribbons(emitters: &[RibbonEmitter]) -> Vec<(usize, RibbonDrawBatch)> {
    let mut out = Vec::new();
    for (idx, emitter) in emitters.iter().enumerate() {
        if let Some(batch) = emitter.build_draw_batch() {
            out.push((idx, batch));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn configure_defaults_and_empty_draw_early_return() {
        let mut e = RibbonEmitter::new_cleared();
        e.configure(&RibbonConfig {
            length: 10.0,
            segment_length: 2.5,
            lifetime: 1.0,
            du: 0.5,
            dv: 0.25,
            color_rgba: 0x80ff_4020,
            uv_rect: [0.0, 0.0, 1.0, 1.0],
            widths: None,
        });
        assert_eq!(e.time_step, 0.25);
        assert_eq!(e.inv_du, 2.0);
        assert_eq!(e.inv_dv, 4.0);
        assert_eq!(e.width_a.to_bits(), 0x4120_0000);
        assert_eq!(e.width_b.to_bits(), 0x4120_0000);
        assert_eq!(e.dirty_flags & 3, 3);
        assert!(e.build_draw_batch().is_none(), "无段应早退 None");
    }
}
