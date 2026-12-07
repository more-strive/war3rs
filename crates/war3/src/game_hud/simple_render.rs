//! CSimpleRender 实体与格式文本写站 `FUN_6f0c1020`（E-0255 增补（HUD-EV3）Q1
//! 消费；HUD-W3 纯消费写码窗，2026-12-06；零 REA job、零 War3.exe）。
//!
//! 写站 thiscall 逐句契约（64 条整函数钉 sha16 `7332dfa5898e5c52`；执行台
//! 向量＝`evidence/summaries/e0333d-hud-ev3-emu.txt` §1 V1–V5，测试逐条机械
//! 解析对拍）：
//! 1. `[+0x9c]` 旧缓冲非空 ⇒ **首字节原地清 0**（缓冲保留——空串/NULL 路亦
//!    先经此步）；
//! 2. `[+0xa4]`／`[+0xa8]` 无条件清零（含空串与 NULL 路）；
//! 3. 栈参 NULL 或空串 ⇒ 跳到第 5 步；
//! 4. 非空：`[+0x94]`(TextLength)≠0 ⇒ `SStrCopy(dst=[+0x9c], src,
//!    max=TextLength)`（Storm #501，NUL 截断界拷——V4：max=8、短串『1234』⇒
//!    缓冲『1234\0』其后为零）；否则 `strlen`(#506)→len；len>`[+0x98]`(容量)
//!    ⇒ `free([+0x9c])`＋`[+0x9c]`=intern 拷贝＋`[+0x98]`=len（V5：容量 8、
//!    新缓冲『12345678\0』）；len≤容量 ⇒ `SStrCopy(dst, src, max=容量+1)`
//!    （V1：含 NUL 共 len+1 字节、容量不变）；
//! 5. 尾段：`[+0xa0]` 非空 ⇒ `FUN_6f04f1a0` 释放并清槽（V2：恰一次且槽清
//!    零；NULL 路同走）；`FUN_6f0bd630(this, 0)` 重排队——每例恰一次
//!    （V1–V5 全有）。
//!
//! **格式串不解释**（原样存储；% 由调用方 Ordinal_578 预格式化——E-0255
//! 增补 Q1）。**与 CTextFrame `FUN_6f0aa130` SetViewText 的分工**：`String`
//! 语句（simple render 族）→ 本写站（缓冲 +0x9c/TextLength +0x94）；
//! `Frame "TEXT"` 声明 → `FUN_6f0aa130`（+0x1e8/+0x1ec＋脏面）——资源条四
//! 文本帧与 FPS/mem 文本帧全走本写站（E-0333 增补 Q2），落点见
//! [`crate::game_hud::resources::build_contract`]。
//!
//! **ctor 面**（静态钉级；`FUN_6f0bfb10`(parent,2,1) 0xc4B 覆写 [this]=
//! vt `0x6f95ce00`，基构 `FUN_6f0bf740` vt `0x6f95cd88`）：清 +0x84/+0x88/
//! +0x8c/+0x94(TextLength)/+0x98(容量)/+0x9c(缓冲)/+0xa0(引用)/+0xa4/+0xa8，
//! 置 +0xac=`0xff000000`、+0xc0=`0x212`、+0x80=1.0f；色字节 +0x68..+0x6b＝
//! {A,R,G,B} 序（字节初值未逐句取证＝零承载）。配套字段写方：字体
//! `FUN_6f0c0b40(render, 名, 比例)`（+0x90=比例 f32、+0xa0/+0x8c 引用置换
//! ——旧引用释放语义未逐句取证，只落置换面）；色 `FUN_6f0bfa30(render,
//! &argb)`（字节拆写 +0x68..+0x6b，尾调 vt+0x24）。
//!
//! **屏上发射不在本模型**（登记不造帧——见 [`crate::game_hud`] 首帧发射面
//! 与 e0333.md 消费注记三的入口清单）。发射面已由 HUD-W5 落
//! [`crate::game_hud::emission`]（缓冲 `text()` 既有承载接线出字形 quad）。
//!
//! 验收＝`tests/battle_hud_e0333c.rs`（emu §1 第 7–26 行 V1–V5 逐条；
//! static §1 钉值）。

/// 写站 `FUN_6f0c1020`。
pub const WRITE_TEXT_VA: u32 = 0x6f0c_1020;
/// 派生 ctor `FUN_6f0bfb10`（vt `0x6f95ce00`）。
pub const CTOR_VA: u32 = 0x6f0b_fb10;
/// 基构 `FUN_6f0bf740`（vt `0x6f95cd88`）。
pub const BASE_CTOR_VA: u32 = 0x6f0b_f740;
/// 派生虚表。
pub const VT: u32 = 0x6f95_ce00;
/// 基虚表。
pub const BASE_VT: u32 = 0x6f95_cd88;
/// 释放体 `FUN_6f04f1a0`（+0xa0 引用释放）。
pub const REF_RELEASE_VA: u32 = 0x6f04_f1a0;
/// 重排队体 `FUN_6f0bd630`（尾段 `(this, 0)`）。
pub const REQUEUE_VA: u32 = 0x6f0b_d630;
/// 字体写体 `FUN_6f0c0b40`。
pub const SET_FONT_VA: u32 = 0x6f0c_0b40;
/// 色写体 `FUN_6f0bfa30`。
pub const SET_COLOUR_VA: u32 = 0x6f0b_fa30;
/// 兴趣位置位体 `FUN_6f0b95d0`。
pub const INTEREST_VA: u32 = 0x6f0b_95d0;
/// 色尾虚槽 `vt+0x24`。
pub const COLOUR_TAIL_VT_OFF: usize = 0x24;

/// TextLength 限长槽 `[+0x94]`（0＝无界）。
pub const TEXT_LENGTH_OFF: usize = 0x94;
/// 容量槽 `[+0x98]`。
pub const CAPACITY_OFF: usize = 0x98;
/// 缓冲指针槽 `[+0x9c]`。
pub const BUFFER_OFF: usize = 0x9c;
/// 引用槽 `[+0xa0]`。
pub const REF_OFF: usize = 0xa0;
/// 无条件清零槽（写站第 2 步）。
pub const CLEAR_SLOTS: [usize; 2] = [0xa4, 0xa8];
/// 比例槽 `[+0x90]`。
pub const SCALE_OFF: usize = 0x90;
/// 色字节槽 `{A,R,G,B}`（+0x68..+0x6b）。
pub const COLOUR_OFF: usize = 0x68;
/// 派生 ctor 常置槽：+0xac=`0xff000000`、+0xc0=`0x212`、+0x80=1.0f。
pub const FIELD_AC_INIT: u32 = 0xff00_0000;
/// 派生 ctor 常置槽 +0xc0。
pub const FIELD_C0_INIT: u32 = 0x212;
/// 基构常置槽 +0x80。
pub const FIELD_80_INIT: f32 = 1.0;
/// ctor 清零槽全集（+0x84/+0x88/+0x8c/+0x94/+0x98/+0x9c/+0xa0/+0xa4/+0xa8）。
pub const CTOR_CLEARED: [usize; 9] = [0x84, 0x88, 0x8c, 0x94, 0x98, 0x9c, 0xa0, 0xa4, 0xa8];

/// 一次 [`write_text`] 的调用记录（测试对向量面）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WriteTextRecord {
    /// 尾段重排队 `FUN_6f0bd630(this, 0)` 次数（每例恰 1）。
    pub requeues: u32,
    /// `FUN_6f04f1a0` 释放次数（+0xa0 非空 ⇒ 恰 1）。
    pub releases: u32,
    /// 被释放的旧引用值。
    pub released_ref: Option<u32>,
    /// 第 1 步旧缓冲首字节原地清 0（缓冲在场 ⇒ true）。
    pub in_place_clear: bool,
    /// `SStrCopy` 调用（max＝实参第三参；copied＝写入字节数含 NUL）。
    pub strcopy: Option<StrCopyCall>,
    /// intern 拷贝路（旧缓冲释放＋新缓冲＋容量=len）。
    pub interned: bool,
    /// intern 路释放的旧缓冲（缓冲在场 ⇒ true）。
    pub freed_old_buffer: bool,
    /// intern 路新容量 `[+0x98]`。
    pub new_capacity: Option<u32>,
}

/// `SStrCopy` 调用记录。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StrCopyCall {
    /// 实参 max（TextLength 路＝+0x94；适配路＝容量+1）。
    pub max: u32,
    /// 写入字节数（含 NUL）。
    pub copied: usize,
}

impl Default for WriteTextRecord {
    fn default() -> Self {
        Self {
            requeues: 0,
            releases: 0,
            released_ref: None,
            in_place_clear: false,
            strcopy: None,
            interned: false,
            freed_old_buffer: false,
            new_capacity: None,
        }
    }
}

/// CSimpleRender 实体（写站域字段；ctor 面 [`Self::new`]）。
///
/// 缓冲承载：`buffer`＝分配块（len＝分配字节数；`capacity`＝`[+0x98]`）。
/// `text_length`=0 表无界（ctor 形）；`ref_slot`＝`[+0xa0]`（None＝空槽）。
/// `field_a4`/`field_a8` 为写站第 2 步无条件清零槽（值面在档，语义未证）。
#[derive(Debug, Clone, PartialEq)]
pub struct SimpleRender {
    /// 缓冲分配块（`[+0x9c]`；None＝空）。
    pub buffer: Option<Vec<u8>>,
    /// 容量 `[+0x98]`。
    pub capacity: u32,
    /// TextLength `[+0x94]`（0＝无界）。
    pub text_length: u32,
    /// 引用槽 `[+0xa0]`。
    pub ref_slot: Option<u32>,
    /// `[+0xa4]`（写站无条件清零）。
    pub field_a4: u32,
    /// `[+0xa8]`（写站无条件清零）。
    pub field_a8: u32,
    /// 字体比例 `[+0x90]`（f32）。
    pub scale: f32,
    /// 色字节 `{A,R,G,B}`（+0x68..+0x6b）。
    pub colour: [u8; 4],
    /// `[+0xac]`（ctor `0xff000000`）。
    pub field_ac: u32,
    /// `[+0xc0]`（ctor `0x212`）。
    pub field_c0: u32,
    /// `[+0x80]`（基构 1.0f）。
    pub field_80: f32,
}

impl SimpleRender {
    /// 派生 ctor `FUN_6f0bfb10(parent, 2, 1)` 面：全清槽＋常置值。
    pub fn new() -> Self {
        Self {
            buffer: None,
            capacity: 0,
            text_length: 0,
            ref_slot: None,
            field_a4: 0,
            field_a8: 0,
            scale: 0.0,
            // 色字节初值未逐句取证（ctor 41 条钉未转录）——零承载不猜。
            colour: [0; 4],
            field_ac: FIELD_AC_INIT,
            field_c0: FIELD_C0_INIT,
            field_80: FIELD_80_INIT,
        }
    }

    /// 测试/合成面：既有缓冲（emu rig 形——cap+1 字节零块）＋TextLength。
    /// 非引擎 ctor 形（引擎 ctor 缓冲＝空）。
    pub fn with_buffer(capacity: u32, text_length: u32) -> Self {
        let mut r = Self::new();
        r.buffer = Some(vec![0u8; capacity as usize + 1]);
        r.capacity = capacity;
        r.text_length = text_length;
        r
    }

    /// 缓冲在场且非空块（第 1 步门——引擎判 `[+0x9c]`≠0）。
    fn has_buffer(&self) -> bool {
        self.buffer.is_some()
    }

    /// 写站 `FUN_6f0c1020(this, src)`。`src`＝去 NUL 字节串（引擎侧为 NUL
    /// 终止串 strlen）；`None`＝栈参 NULL。返回调用记录（见模块文档逐句）。
    ///
    /// 结构化缺席：缓冲缺席＋TextLength≠0 的组合（ctor 形不会到达——
    /// TextLength≠0 须模板建帧备缓冲）未取证，落「不写不释放」并如实记录
    /// `strcopy=None`，不猜写法。
    pub fn write_text(&mut self, src: Option<&[u8]>) -> WriteTextRecord {
        let mut rec = WriteTextRecord::default();
        // ① [+0x9c] 旧缓冲非空 ⇒ 首字节原地清 0（缓冲保留）。
        if self.has_buffer() {
            if let Some(buf) = self.buffer.as_mut() {
                if !buf.is_empty() {
                    buf[0] = 0;
                    rec.in_place_clear = true;
                }
            }
        }
        // ② [+0xa4]/[+0xa8] 无条件清零（含空串与 NULL 路）。
        self.field_a4 = 0;
        self.field_a8 = 0;
        // ③ 栈参 NULL 或空串 ⇒ 跳到尾段。
        let non_empty = matches!(src, Some(s) if !s.is_empty());
        if non_empty {
            let src = src.expect("③ 已判非 NULL");
            if self.text_length != 0 {
                // ④a TextLength 界拷：SStrCopy(dst=[+0x9c], src, max=+0x94)
                // ——Storm #501 NUL 截断界拷（至多 max−1 有效字符＋NUL）。
                if self.has_buffer() {
                    let max = self.text_length;
                    let chars = (src.len() as u32).min(max - 1) as usize;
                    if let Some(buf) = self.buffer.as_mut() {
                        buf[..chars].copy_from_slice(&src[..chars]);
                        buf[chars] = 0;
                    }
                    rec.strcopy = Some(StrCopyCall {
                        max,
                        copied: chars + 1,
                    });
                }
            } else {
                let len = src.len() as u32;
                if len > self.capacity {
                    // ④b 超长：free(旧缓冲)＋[+0x9c]=intern 拷贝＋[+0x98]=len。
                    if self.buffer.take().is_some() {
                        rec.freed_old_buffer = true;
                    }
                    let mut nb = src.to_vec();
                    nb.push(0);
                    self.buffer = Some(nb);
                    self.capacity = len;
                    rec.interned = true;
                    rec.new_capacity = Some(len);
                } else {
                    // ④c 适配：SStrCopy(dst, src, max=容量+1)——含 NUL 共
                    // len+1 字节、容量不变。
                    let max = self.capacity + 1;
                    let copied = src.len() + 1;
                    if let Some(buf) = self.buffer.as_mut() {
                        buf[..src.len()].copy_from_slice(src);
                        buf[src.len()] = 0;
                    }
                    rec.strcopy = Some(StrCopyCall { max, copied });
                }
            }
        }
        // ⑤ 尾段：[+0xa0] 非空 ⇒ FUN_6f04f1a0 释放并清槽；重排队每例恰一次。
        if let Some(h) = self.ref_slot.take() {
            rec.releases = 1;
            rec.released_ref = Some(h);
        }
        rec.requeues = 1;
        rec
    }

    /// 字体写方 `FUN_6f0c0b40(render, 名, 比例)` 字段面：+0x90=比例、+0xa0
    /// 引用置换（返回被置换的旧值；旧值释放语义未逐句取证——不记释放）。
    pub fn set_font(&mut self, font_ref: u32, scale: f32) -> Option<u32> {
        self.scale = scale;
        self.ref_slot.replace(font_ref)
    }

    /// 色写方 `FUN_6f0bfa30(render, &argb)`：字节拆写 +0x68..+0x6b＝{A,R,G,B}
    /// 序；尾调 vt+0x24（返回尾调次数＝1；槽体未取证只记次数）。
    pub fn set_colour(&mut self, argb: u32) -> u32 {
        self.colour = [
            ((argb >> 24) & 0xff) as u8,
            ((argb >> 16) & 0xff) as u8,
            ((argb >> 8) & 0xff) as u8,
            (argb & 0xff) as u8,
        ];
        1
    }

    /// 缓冲有效串（首字节起至 NUL；缓冲缺席＝`None`）。
    pub fn text(&self) -> Option<&[u8]> {
        let buf = self.buffer.as_ref()?;
        let end = buf.iter().position(|&b| b == 0).unwrap_or(buf.len());
        Some(&buf[..end])
    }
}

impl Default for SimpleRender {
    fn default() -> Self {
        Self::new()
    }
}
