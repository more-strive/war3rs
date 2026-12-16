//! 中键拖拽滚屏管理器 CDragScrollManager（[CGameUI+0x250]）全生命周期契约模型
//! （E-0340 增补二十六 C①–C⑩／二十七 C⑪–C⑮／二十八 C⑯–C⑱ 消费，
//! DRAGSCROLL-W 2026-12-16；消费窗零 REA job）。
//!
//! # 定位
//!
//! 0x8c 字节管理器五态机：启动 [`DragScrollManager::start`]（FUN_6f3739e0：
//! 已拖拽先停→top 槽门隐 UI 层→捕获视基块/旋转向量→反投影取捕获块基→置
//! +0x84=1）→移动置标 [`DragScrollManager::mark_advance`]（FUN_6f37a1d0：
//! +0x88=1）→每帧提交 [`DragScrollManager::commit_frame`]（FUN_6f37c520：
//! 反投影新世界点→rot−(new−base) 目标→边界投影+地形→相机提交→回写两份
//! 捕获→清标记）→停用 [`DragScrollManager::stop`]（FUN_6f373650：恢复 UI
//! 层→+0x84=0）→谓词 [`DragScrollManager::is_dragging`]（FUN_6f374ae0）。
//! 反投影核=[`unproject_to_plane`]（FUN_6f3747f0 纯函数转录）＋
//! [`ndc_normalize`]（FUN_6f36c900）。slot3 分派（FUN_6f39fcd0）以
//! `game_input::modes::DRAG_SCROLL_MODE_ARMS` 单源 join（INPUT-W3 落，零
//! 复制）；中键停用臂／转发门／拖拽启动门／vt 11 槽（0x6f98bee0）随本模块。
//!
//! # 证据锚
//!
//! - `docs/evidence/e0340.md` 增补二十六 C①–C⑩（R335 CAM-EDGE-EV）／
//!   二十七 C⑪–C⑮（R336 CAM-EDGE-EV2B）／二十八 C⑯–C⑱（R339 CAM-EDGE-EV2，
//!   「CDragScrollManager 全生命周期 100% 静态闭合」）／二十九 C⑲（R346
//!   转发链与启动触发站）；
//! - 在库 raw（体级权威面）：`evidence/raw/out-20261214085825-ev58-c-…json`
//!   （FUN_6f3739e0 [07][08]、FUN_6f0b74c0 [25]、vt read_bytes [36]）、
//!   `out-20261214085410-ev58-b-…json`（FUN_6f37a1d0/6f373650/6f39fcd0/
//!   6f3a4fa0/6f3a5da0＋FUN_6f3747f0 伪码 [40]）、
//!   `out-20261214090204-ev58-d-…json`（slot7/9/10＋FUN_6f36c900 [11]＋
//!   FUN_6f0b73b0 [12]）、`out-20261212101949-cam-ev3-b1-umh3.json`
//!   （FUN_6f37c520 [01][03][05]）、`out-20261113172227-e0193d-…json`
//!   （ctor 引用面）；
//! - 摘要：`evidence/summaries/cam-edge-ev-20261214.txt`（31/31，S8/S9）、
//!   `cam-edge-ev2b-20261214.txt`（50/50，S2/S5）、`cam-edge-ev2-20261214.txt`
//!   （135/135，S5/S6/S12）；
//! - join＝`game_input::modes::DRAG_SCROLL_MODE_ARMS`（slot3 四臂单源）、
//!   `game_input::handler_stack::DRAGSCROLL_MGR_FIELD`（0x250 同值）、
//!   [`super::cam_mgr::FN_POSITION`]（FUN_6f346440 同址）、
//!   `game_hud::frame_slot14::layer::GLOBAL_TOP_SLOT_VA`（0x6fbb_a0d0 同址）、
//!   [`super::edge_pan_drive::drive_va::FN_DRAG_GATE`]（FUN_6f374ae0 同址）。
//!
//! # 机械转录
//!
//! 体级逐句自 raw 伪码/汇编转录；未逐体被调方（视基捕获 FUN_6f0d2370／旋转
//! 读出 FUN_6f3431c0／边界投影+九点地形高 FUN_6f341a70／投影链预备
//! FUN_6f0a2780·FUN_6f0d0af0·FUN_6f0e3a00·FUN_6f0e3910／UI 层隐·恢复
//! FUN_6f0b73b0·FUN_6f0b74c0／相机提交 FUN_6f346440）＝[`DragScrollHost`]
//! 显式闭包承载，不猜体级。数值向量＝手算二元精确值（2 的幂系数）。
//!
//! # UNPROVEN 边界（沿留不猜补）
//!
//! 1. FUN_6f0d2370／FUN_6f3431c0／FUN_6f341a70 未逐体（U1）——闭包签名按
//!    调用形状（出参指针语义）承载。
//! 2. FUN_6f0b73b0／FUN_6f0b74c0 的 this 链（ECX 源）未钉（U3）——闭包只
//!    承载 (4) 参数形与 top 槽门序。
//! 3. z 平面源＝启动参数 dword@[e+0x24] 位型 f32（触发站传 &[e+0x1c]，
//!    R346 C⑲）；slot14 构造臂对该字的填装语义未逐（U4）——显式输入。
//! 4. 产品接线沿留（U5）：产品无 slot14 信号流/GameInputPump 挂接（R349
//!    沿留）＋FUN_6f0d2370 未逐体＝光标下世界坐标输入无法构造——本模块
//!    不接 game_client，接线归后续窗（触发站静态闭在档）。
//! 5. mgr 初值面未逐（U8）——BSS 零态承载（ctor FUN_6f371660 细节=e0193d
//!    在库引用，任务书令不做）。
//! 6. 消费期勘误候选两件（登记不回改原文）：①增补二十六 C④ 文面 v 分子
//!    「my−[wf+0x134]」与 raw 伪码「my−[wf+0x12c]（300=0x12c）」不符＝以
//!    raw 为准；②任务书 ①e「FUN_6f37c520 标记为 0→返 0」与 raw 伪码
//!    「未拖拽→0；标记 0→零写入返 1」不符＝以 raw 为准。

// ===== VA 常量带（E-0340 增补二十六/二十七/二十八；raw 体级对拍锚） =====

/// 函数与站址带（模块名 `drag_va` 避让 `edge_pan::va`/`drive_va` glob 重导出
/// 同名冲突——先例同型）。
pub mod drag_va {
    /// `FUN_6f371660`＝CDragScrollManager ctor（0x8cB；e0193d 在库引用，
    /// E8 唯一 caller 0x6f34af1b=CGameUI ctor）。
    pub const FN_CTOR: u32 = 0x6f37_1660;
    /// `FUN_6f3739e0`＝拖拽启动体（217B [0x6f3739e0,0x6f373ab8)）。
    pub const FN_START: u32 = 0x6f37_39e0;
    /// `FUN_6f37a1d0`＝推进置标（28B）。
    pub const FN_MARK_ADVANCE: u32 = 0x6f37_a1d0;
    /// `FUN_6f374ae0`＝进行旗谓词（7B `mov eax,[ecx+0x84]; ret`）。
    pub const FN_IS_DRAGGING: u32 = 0x6f37_4ae0;
    /// `FUN_6f373650`＝停用体（50B）。
    pub const FN_STOP: u32 = 0x6f37_3650;
    /// `FUN_6f37c520`＝每帧提交（310B [0x6f37c520,0x6f37c655)）。
    pub const FN_COMMIT: u32 = 0x6f37_c520;
    /// `FUN_6f3747f0`＝屏→世界反投影核（549B）。
    pub const FN_UNPROJECT: u32 = 0x6f37_47f0;
    /// `FUN_6f36c900`＝NDC 归一（视口域四字宿主）。
    pub const FN_NDC: u32 = 0x6f36_c900;
    /// `FUN_6f34f3a0`＝CGameUI getter(1,0)（E-0219 在档）。
    pub const FN_CGAMEUI_GETTER: u32 = 0x6f34_f3a0;
    /// `FUN_6f34da20`＝[CGameUI+0x254] 相机管理器 getter（[`super::cam_mgr`]
    /// 同值 join）。
    pub const FN_CAM_MGR_GETTER: u32 = 0x6f34_da20;
    /// `FUN_6f0d2370`＝视基捕获（→mgr+0xc；未逐体 U1）。
    pub const FN_CAPTURE_VIEW_BASE: u32 = 0x6f0d_2370;
    /// `FUN_6f3431c0`＝旋转向量读出（→mgr+0x6c；未逐体 U1，E-0254 事实E join）。
    pub const FN_READ_ROTATION: u32 = 0x6f34_31c0;
    /// `FUN_6f341a70`＝边界投影+九点地形高（未逐体 U1）。
    pub const FN_PROJECT_TERRAIN: u32 = 0x6f34_1a70;
    /// `FUN_6f346440`＝相机提交（[`super::cam_mgr::FN_POSITION`] 同址；体在库
    /// cam-ev3-b1 [01]，超界→[wf+0x38c]=1 脏旗）。
    pub const FN_CAMERA_COMMIT: u32 = 0x6f34_6440;
    /// `FUN_6f0b73b0(4)`＝UI 层隐（param 4→[+0x870] 门→+0x884 stride6×4 子层
    /// 族；this 链 U3）。
    pub const FN_UI_HIDE: u32 = 0x6f0b_73b0;
    /// `FUN_6f0b74c0(4)`＝UI 层恢复（同形族；FUN_6f057a90(this,1.0f) 子层臂）。
    pub const FN_UI_RESTORE: u32 = 0x6f0b_74c0;
    /// `FUN_6f391fa0`＝[game+0x250] 管理器取用（12B：CALL FUN_6f398520;
    /// MOV EAX,[EAX+0x250]; RET——增补二十六 C① 在档）。
    pub const FN_MGR_FETCH: u32 = 0x6f39_1fa0;
    /// `FUN_6f34f760`＝相机栈顶 peek（字节钉=C⑲；空栈返 0）。
    pub const FN_CAM_STACK_PEEK: u32 = 0x6f34_f760;
    /// `FUN_6f356e50`＝模式清理/恢复（C⑩/C⑪ 尾站）。
    pub const FN_MODE_RESTORE: u32 = 0x6f35_6e50;
    /// `FUN_6f27cb00`＝备用时长复位（slot10 取消槽尾站；[`super::edge_pan`]
    /// 原语 join）。
    pub const FN_BACKUP_RESET: u32 = 0x6f27_cb00;

    /// 启动体 caller E8 恰 4（cam-edge-ev 摘要 S8；C③）。
    pub const START_CALLERS: [u32; 4] = [
        0x6f37_6d56, // ∈FUN_6f376d00 模态恢复臂（增补十五 join）
        0x6f3a_68c6, // ∈FUN_6f3a62a0（0x1a0068 臂宿主，C⑪）
        0x6f3a_6a30, // ∈FUN_6f3a6a00（0x1a0068 臂 ==2 支）
        0x6f3a_7078, // ∈FUN_6f3a6af0（C⑪）
    ];
    /// 停用体 caller E8 恰 6（S8；C⑤）。
    pub const STOP_CALLERS: [u32; 6] = [
        0x6f37_39f3, // ∈FUN_6f3739e0 启动体自调
        0x6f39_08df, // ∈FUN_6f390890 slot10 取消槽（C⑧）
        0x6f3a_0f77, // ∈FUN_6f3a0f50（0x1a0065 臂）
        0x6f3a_4fb6, // ∈FUN_6f3a4fa0（c9 中键停用臂）
        0x6f3a_5dc7, // ∈FUN_6f3a5da0（0x1a0064 臂）
        0x6f3a_6a40, // ∈FUN_6f3a6a00（0x1a0068 臂）
    ];
    /// 推进置标唯一 caller（S8/S9；∈FUN_6f368160 slot16 体界内）。
    pub const MARK_CALLER: u32 = 0x6f36_81a1;
    /// 每帧提交唯一 caller（cam-ev3-b1 [03]＝ev59e-a 1:1；∈FUN_6f368480
    /// CWorldFrameWar3 slot11 鼠标状态更新臂）。
    pub const COMMIT_CALLER: u32 = 0x6f36_8597;
    /// 进行旗谓词 callers 恰 5（cam-edge-ev2 摘要 S5/S9）。
    pub const PREDICATE_CALLERS: [u32; 5] = [
        0x6f27_d4fe, // ∈FUN_6f27d450 平移施加（edge_pan 四臂 OR 门链臂四）
        0x6f34_3eaf, // ∈FUN_6f343dd0 滚动事件臂门六（edge_pan_drive GATE6）
        0x6f37_6d23, // ∈FUN_6f376d00 模态恢复臂
        0x6f3a_6896, // ∈FUN_6f3a62a0（C⑬ 门）
        0x6f3a_7040, // ∈FUN_6f3a6af0（C⑬ 门）
    ];
    /// mgr 置 +0x84=1 写站（`c7 87 84 00 00 00 01 00 00 00`；S9）。
    pub const ST_FLAG_SET: u32 = 0x6f37_3aa2;
    /// 提交体 +0x88 读站（`83 bf 88 00 00 00 00`＝disp32 形；R335/R336 disp8
    /// 扫描漏网站，C⑯勘正）。
    pub const ST_ADVANCE_READ: u32 = 0x6f37_c539;
    /// 提交体 +0x88 清零站（`mov dword ptr [edi+0x88],0`；C⑯）。
    pub const ST_ADVANCE_CLEAR: u32 = 0x6f37_c641;
    /// 启动体反投影调用后 z 源站语义锚（param+8=&[e+0x1c]+8=e+0x24；C⑲）。
    pub const START_Z_SOURCE_OFF: u32 = 0x24;
}

/// CDragScrollMode vtable（`0x6f98bee0`）11 槽全表（ev58-c [36] read_bytes
/// 64B；增补二十六 C⑧）。
pub mod vt_slot {
    /// slot0＝AddRef 形。
    pub const SLOT0_ADDREF: u32 = 0x6f03_1fb0;
    /// slot1＝dtor 族。
    pub const SLOT1_DTOR: u32 = 0x6f34_cb60;
    pub const SLOT2: u32 = 0x6f05_6af0;
    /// slot3＝事件臂（FUN_6f39fcd0）。
    pub const SLOT3_EVENT: u32 = 0x6f39_fcd0;
    pub const SLOT4: u32 = 0x6f05_62e0;
    pub const SLOT5: u32 = 0x6f05_6300;
    pub const SLOT6: u32 = 0x6f35_0ba0;
    /// slot7＝56B 返 0 空桩（FUN_6f39c9e0，ev58-d [05]）。
    pub const SLOT7_STUB: u32 = 0x6f39_c9e0;
    pub const SLOT8: u32 = 0x6f35_0100;
    /// slot9＝小地图旗域（FUN_6f38bb80，[wf+0x1c0] 翻转+光标对）。
    pub const SLOT9_MINIMAP_FLAG: u32 = 0x6f38_bb80;
    /// slot10＝取消槽（FUN_6f390890，停拖拽+备用时长复位）。
    pub const SLOT10_CANCEL: u32 = 0x6f39_0890;
    /// slot12 位＝CSignalMode vt 基邻（0x6fa868ec；+0x30 起＝CSignalMode vt，
    /// C⑧）。
    pub const SLOT12_CSIGNAL_VT: u32 = 0x6fa8_68ec;
}

/// 管理器域偏移（增补二十六 C②＋C④ 站序；0x8c=0xc+0x60+0xc+0xc+0x4+0x4）。
pub mod field {
    /// +0xc＝捕获视基块（近块 4×vec3，FUN_6f0d2370 目标）。
    pub const VIEW_BASE_BLOCK: u32 = 0x0c;
    /// +0x3c＝远块 4×vec3（FUN_6f3747f0 双线性第二块）。
    pub const FAR_BLOCK: u32 = 0x3c;
    /// +0x6c..+0x74＝捕获旋转向量（FUN_6f3431c0）。
    pub const CAPTURED_ROT: u32 = 0x6c;
    /// +0x78..+0x84＝捕获块基（FUN_6f3747f0 出参 vec3）。
    pub const CAPTURED_BASE: u32 = 0x78;
    /// +0x84＝拖拽进行旗。
    pub const DRAGGING: u32 = 0x84;
    /// +0x88＝推进标记。
    pub const ADVANCE: u32 = 0x88;
    /// 管理器分配尺寸（Ordinal_401(0x8c,"CGameUI.cpp",0x1db)，C⑱）。
    pub const MGR_ALLOC_BYTES: u32 = 0x8c;
    /// [CGameUI] 管理器槽。
    pub const CGAMEUI_FIELD: u32 = 0x250;
}

/// 体长钉（raw procedure_info；测试侧 raw 文本扫描对拍；模块名 `drag_body_len`
/// 避让 `edge_pan::body_len` glob 重导出同名冲突）。
pub mod drag_body_len {
    pub const START: usize = 217;
    pub const MARK_ADVANCE: usize = 28;
    pub const IS_DRAGGING: usize = 7;
    pub const STOP: usize = 50;
    pub const COMMIT: usize = 310;
    pub const UNPROJECT: usize = 549;
    pub const SLOT3_DISPATCH: usize = 77;
    pub const C9_ARM: usize = 62;
    pub const RELEASE_ARM: usize = 78;
}

/// 站字节钉（C2/C4/C6；测试侧 PE 直读对拍）。
///
/// - `FUN_6f374ae0` 7B 全体；
/// - `FUN_6f37a1d0` 28B 全体（raw ev58-b [05] 汇编转录）；
/// - 置旗/读标/清标三站。
pub mod station_bytes {
    /// `FUN_6f374ae0`＝`mov eax,[ecx+0x84]; ret`（cam-edge-ev2 摘要 S5）。
    pub const IS_DRAGGING_7B: [u8; 7] = [0x8b, 0x81, 0x84, 0x00, 0x00, 0x00, 0xc3];
    /// `FUN_6f37a1d0` 28B（CMP/JNZ/XOR/RET/MOV/RET）。
    pub const MARK_ADVANCE_28B: [u8; 28] = [
        0x83, 0xb9, 0x84, 0x00, 0x00, 0x00, 0x00, 0x75, 0x03, 0x33, 0xc0, 0xc3, 0xc7, 0x81, 0x88,
        0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0xb8, 0x01, 0x00, 0x00, 0x00, 0xc3,
    ];
    /// 0x6f373aa2＝`mov dword ptr [edi+0x84],1`（10B；S9）。
    pub const FLAG_SET_10B: [u8; 10] = [0xc7, 0x87, 0x84, 0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00];
    /// 0x6f37c539＝`cmp dword ptr [edi+0x88],0`（7B disp32 形；C⑯）。
    pub const ADVANCE_READ_7B: [u8; 7] = [0x83, 0xbf, 0x88, 0x00, 0x00, 0x00, 0x00];
    /// 0x6f37c641＝`mov dword ptr [edi+0x88],0`（10B 标准编码；C⑯ 指令文）。
    pub const ADVANCE_CLEAR_10B: [u8; 10] =
        [0xc7, 0x87, 0x88, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00];
    /// vt `0x6f98bee0` 64B 字节档（ev58-c [36] bytes_hex 逐字节转录）。
    pub const VT_64B: [u8; 64] = [
        0xb0, 0x1f, 0x03, 0x6f, 0x60, 0xcb, 0x34, 0x6f, 0xf0, 0x6a, 0x05, 0x6f, 0xd0, 0xfc, 0x39,
        0x6f, 0xe0, 0x62, 0x05, 0x6f, 0x00, 0x63, 0x05, 0x6f, 0xa0, 0x0b, 0x35, 0x6f, 0xe0, 0xc9,
        0x39, 0x6f, 0x00, 0x01, 0x35, 0x6f, 0x80, 0xbb, 0x38, 0x6f, 0x90, 0x08, 0x39, 0x6f, 0xec,
        0x68, 0xa8, 0x6f, 0xb0, 0x1f, 0x03, 0x6f, 0x20, 0xcc, 0x34, 0x6f, 0xf0, 0x6a, 0x05, 0x6f,
        0x20, 0x09, 0x3a, 0x6f,
    ];
}

// ===== 几何纯函数（FUN_6f36c900／FUN_6f3747f0 转录） =====

/// 视口域四字（FUN_6f36c900 宿主 [h+0x130/0x138/0x12c/0x134]；业务名未证，
/// 按轴序承载）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ViewportRect {
    /// `[h+0x130]`（u 分子/分母基准）。
    pub x0: f32,
    /// `[h+0x138]`。
    pub x1: f32,
    /// `[h+0x12c]`（300=0x12c；v 分子基准——C④ 文面笔误勘误候选①）。
    pub y0: f32,
    /// `[h+0x134]`。
    pub y1: f32,
}

/// `FUN_6f36c900`（ev58-d [11] 伪码逐式）：u=(mx−x0)/(x1−x0)、
/// v=(my−y0)/(y1−y0)。
pub fn ndc_normalize(rect: &ViewportRect, mx: f32, my: f32) -> (f32, f32) {
    let u = (mx - rect.x0) / (rect.x1 - rect.x0);
    let v = (my - rect.y0) / (rect.y1 - rect.y0);
    (u, v)
}

/// 引擎 lerp 形＝a+(b−a)·t（FUN_6f3747f0 伪码两文字序同型）。
pub fn lerp_f32(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

/// 4 角 vec3 块（捕获视基块/远块共用；角序按 FUN_6f3747f0 站序：
/// (u,v)＝c0=(0,0)、c1=(0,1)、c2=(1,1)、c3=(1,0)，即
/// P(u,v)=lerp(lerp(c0,c1,v), lerp(c3,c2,v), u) 逐通道）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ViewQuadBlock {
    /// 角 vec3 四个（布局序 = 块基 +0/+0xc/+0x18/+0x24）。
    pub corners: [[f32; 3]; 4],
}

impl Default for ViewQuadBlock {
    fn default() -> Self {
        Self {
            corners: [[0.0; 3]; 4],
        }
    }
}

impl ViewQuadBlock {
    /// 两段双线性插值（通道先 v 后 u；站序=C④/raw [40]）。
    pub fn point(&self, u: f32, v: f32) -> [f32; 3] {
        let c = &self.corners;
        let mut out = [0.0f32; 3];
        for k in 0..3 {
            let e0 = lerp_f32(c[0][k], c[1][k], v); // u=0 侧
            let e1 = lerp_f32(c[3][k], c[2][k], v); // u=1 侧（c3→c2）
            out[k] = lerp_f32(e0, e1, u);
        }
        out
    }
}

/// 捕获视基块整体（+0xc..+0x6b＝近块 4×vec3＋远块 4×vec3；FUN_6f0d2370 单
/// 调用单基指针，C②/C④）。
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct FrustumCapture {
    /// 近块（+0xc）。
    pub near: ViewQuadBlock,
    /// 远块（+0x3c）。
    pub far: ViewQuadBlock,
}

/// `FUN_6f3747f0`（549B；ev58-b [40] 伪码逐式）：视锥四角块双线性→
/// t=(z−Nz)/(Fz−Nz)→out=N+t·(F−N)，out.z=z（按住期间推进语义的几何承载＝
/// 捕获视锥下的鼠标射线与 z 平面交点）。
pub fn unproject_to_plane(
    near: &ViewQuadBlock,
    far: &ViewQuadBlock,
    u: f32,
    v: f32,
    z_plane: f32,
) -> [f32; 3] {
    let n = near.point(u, v);
    let f = far.point(u, v);
    let t = (z_plane - n[2]) / (f[2] - n[2]);
    [lerp_f32(n[0], f[0], t), lerp_f32(n[1], f[1], t), z_plane]
}

// ===== slot3 分派（单源 join＝game_input::modes） =====

/// slot3 四臂 join（FUN_6f39fcd0 77B；ev58-b [08][09]）：`[e+8]`→臂体，
/// 他码 None（返 0 形）。表单源=`game_input::modes::DRAG_SCROLL_MODE_ARMS`
/// （INPUT-W3 R146 落；INPUT-EV3 Q1 逐项），本模块零复制。
pub fn slot3_dispatch(code: u32) -> Option<u32> {
    crate::game_input::modes::dispatch_mode_arm(
        crate::game_input::modes::ModeKind::DragScroll,
        code,
    )
}

/// 转发门（三容器共享核：FUN_6f3a6a00/6f3a5da0/6f3a0f50；C⑲/[11]）：
/// `[e+0x28]∈{1,4}`→停拖拽→相机栈 peek→`[[cam]+0xc](e)` 转发→模式清理。
pub fn forward_gate(button: u32) -> bool {
    button == 1 || button == 4
}

/// 拖拽启动门（仅 0x1a0068 臂 ==2 支；C⑲）：`[e+0x28]==2`→
/// FUN_6f3739e0(&[e+0x1c])。
pub fn drag_trigger_gate(button: u32) -> bool {
    button == MIDDLE_BUTTON
}

/// 中键位（`[e+0x14]==2`／`[e+0x28]==2`；C⑩/C⑲）。
pub const MIDDLE_BUTTON: u32 = 2;

// ===== 管理器状态模型（0x8cB 镜像；BSS 零态承载 U8） =====

/// CDragScrollManager 状态（域偏移=[`field`]；显式输入不造宿主）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DragScrollManager {
    /// +0xc..+0x6b 捕获视基块（近/远两 4 角块）。
    pub frustum: FrustumCapture,
    /// +0x6c..+0x74 捕获旋转向量。
    pub captured_rot: [f32; 3],
    /// +0x78..0x84 捕获块基（启动时反投影世界点；提交后=新世界点）。
    pub captured_base: [f32; 3],
    /// +0x84 拖拽进行旗。
    pub dragging: bool,
    /// +0x88 推进标记。
    pub advance: bool,
}

impl Default for DragScrollManager {
    /// BSS 零态（ctor 清零域未逐＝U8 登记）。
    fn default() -> Self {
        Self {
            frustum: FrustumCapture::default(),
            captured_rot: [0.0; 3],
            captured_base: [0.0; 3],
            dragging: false,
            advance: false,
        }
    }
}

/// 宿主读数与未逐体被调方（显式闭包承载——U1/U2/U3；闭包=Box 所有权承载
/// 模型层回调，非宿主指针语义）。
pub struct DragScrollHost<'a> {
    /// `DAT_6fbba0d0` 全局当前 top 槽运行期读数（0=空；UI 层隐/恢复门）。
    pub top_slot: u32,
    /// `FUN_6f0b73b0(4)`（启动隐层）。
    pub hide_ui_layers: Box<dyn FnMut(u32) + 'a>,
    /// `FUN_6f0b74c0(4)`（停用恢复层）。
    pub restore_ui_layers: Box<dyn FnMut(u32) + 'a>,
    /// 投影链预备形状闭包（FUN_6f34f3a0→FUN_6f0a2780→FUN_6f0d0af0 恒等
    /// 4×4 init→FUN_6f0e3a00 基 A→FUN_6f0e3910 投影影子→FUN_6f34da20；
    /// U2）。
    pub prepare_projection: Box<dyn FnMut() + 'a>,
    /// `FUN_6f0d2370(→mgr+0xc)` 视基捕获（U1）。
    pub capture_view_base: Box<dyn FnMut(&mut FrustumCapture) + 'a>,
    /// `FUN_6f3431c0(→mgr+0x6c)` 旋转读出（U1）。
    pub read_rotation: Box<dyn FnMut(&mut [f32; 3]) + 'a>,
    /// `DAT_6fbb9e04/08` 鼠标缓存读数（FUN_6f3747f0 体内读，显式承载）。
    pub mouse_xy: (f32, f32),
    /// FUN_6f36c900 宿主域四字（[h+0x130/0x138/0x12c/0x134]）。
    pub viewport: ViewportRect,
    /// `FUN_6f341a70` 边界投影+九点地形高（U1）。
    pub project_terrain: Box<dyn FnMut([f32; 3]) -> [f32; 3] + 'a>,
    /// `FUN_6f346440` 相机提交（体在库 cam-ev3-b1 [01]）。
    pub camera_commit: Box<dyn FnMut([f32; 3]) + 'a>,
}

/// 启动步记录（步序=C2；引擎恒返 1）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct StartRecord {
    /// 已在拖拽→先走停用体（FUN_6f373650 分支）。
    pub stopped_previous: bool,
    /// top 槽非空→FUN_6f0b73b0(4)（隐层分支）。
    pub ui_hidden: bool,
    /// 捕获旋转向量（→+0x6c）。
    pub captured_rot: [f32; 3],
    /// 捕获块基＝反投影世界点（→+0x78）。
    pub captured_base: [f32; 3],
    /// z 平面（启动参数 dword@[e+0x24] 位型 f32；U4）。
    pub z_plane: f32,
}

impl DragScrollManager {
    /// `FUN_6f3739e0`（217B；C2 逐句）。
    pub fn start(&mut self, host: &mut DragScrollHost<'_>, z_plane: f32) -> StartRecord {
        let stopped_previous = if self.dragging {
            self.stop(host);
            true
        } else {
            false
        };
        let ui_hidden = if host.top_slot != 0 {
            (host.hide_ui_layers)(4);
            true
        } else {
            false
        };
        (host.prepare_projection)();
        (host.capture_view_base)(&mut self.frustum);
        (host.read_rotation)(&mut self.captured_rot);
        let (u, v) = ndc_normalize(&host.viewport, host.mouse_xy.0, host.mouse_xy.1);
        let base = unproject_to_plane(&self.frustum.near, &self.frustum.far, u, v, z_plane);
        self.captured_base = base;
        self.dragging = true; // 写站 0x6f373aa2
        StartRecord {
            stopped_previous,
            ui_hidden,
            captured_rot: self.captured_rot,
            captured_base: base,
            z_plane,
        }
    }

    /// `FUN_6f373650`（50B；C5）：未拖拽→false；top 槽非空→恢复层；清旗→
    /// true（引擎返 1）。
    pub fn stop(&mut self, host: &mut DragScrollHost<'_>) -> bool {
        if !self.dragging {
            return false;
        }
        if host.top_slot != 0 {
            (host.restore_ui_layers)(4);
        }
        self.dragging = false;
        true
    }

    /// `FUN_6f37a1d0`（28B；C3）：未拖拽→false；置 +0x88=1→true。
    pub fn mark_advance(&mut self) -> bool {
        if !self.dragging {
            return false;
        }
        self.advance = true;
        true
    }

    /// `FUN_6f374ae0`（7B；C4）＝[+0x84]。
    pub fn is_dragging(&self) -> bool {
        self.dragging
    }

    /// `FUN_6f37c520`（310B；C6）：未拖拽→`NotDragging`（引擎返 0）；标记
    /// 0→`IdleFlagUntouched`（引擎返 1、零写入——任务书 ①e 返值出入②以
    /// raw 为准）；标记 1→反投影新世界点→rot−(new−base) 目标→边界投影+
    /// 地形→相机提交→base←new、rot←投影→清标记→`Committed`（引擎返 1）。
    pub fn commit_frame(&mut self, host: &mut DragScrollHost<'_>) -> CommitOutcome {
        if !self.dragging {
            return CommitOutcome::NotDragging;
        }
        if !self.advance {
            return CommitOutcome::IdleFlagUntouched;
        }
        let z_plane = self.captured_base[2];
        let (u, v) = ndc_normalize(&host.viewport, host.mouse_xy.0, host.mouse_xy.1);
        let new_world = unproject_to_plane(&self.frustum.near, &self.frustum.far, u, v, z_plane);
        let raw_target = [
            self.captured_rot[0] - (new_world[0] - self.captured_base[0]),
            self.captured_rot[1] - (new_world[1] - self.captured_base[1]),
            self.captured_rot[2] - (new_world[2] - self.captured_base[2]),
        ];
        let projected = (host.project_terrain)(raw_target);
        (host.camera_commit)(projected);
        self.captured_base = new_world;
        self.captured_rot = projected;
        self.advance = false; // 写站 0x6f37c641
        CommitOutcome::Committed(CommitRecord {
            new_world,
            raw_target,
            projected,
        })
    }
}

/// 提交步结果（`CommitOutcome::Committed` 载荷）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CommitRecord {
    /// 反投影新世界点（base←此）。
    pub new_world: [f32; 3],
    /// 投影前目标＝rot−(new−base)。
    pub raw_target: [f32; 3],
    /// 边界投影+地形后目标（rot←此；camera_commit 入参）。
    pub projected: [f32; 3],
}

/// `FUN_6f37c520` 返回面（引擎返值：`NotDragging`=0，余=1）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum CommitOutcome {
    /// [+0x84]==0（返 0）。
    NotDragging,
    /// 拖拽中∧标记 0＝零写入（返 1）。
    IdleFlagUntouched,
    /// 提交步执行（返 1）。
    Committed(CommitRecord),
}

// ===== 事件臂模型（C⑩/C⑪/C⑧ slot9/slot10） =====

/// 中键停用臂记录（`FUN_6f3a4fa0` 62B；C⑩）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MiddleStopArmRecord {
    /// `[e+0x14]==2` 命中（他键→引擎返 0）。
    pub button_hit: bool,
    /// FUN_6f373650 停用（非零才走恢复）。
    pub stopped: bool,
    /// 停用非零→FUN_6f398520→FUN_6f356e50 模态恢复。
    pub mode_restore: bool,
}

/// c9 中键停用臂（FUN_6f391fa0 取 mgr→停用→非零→模态恢复→返 1；他键返 0）。
pub fn middle_button_stop_arm(
    mgr: &mut DragScrollManager,
    host: &mut DragScrollHost<'_>,
    button: u32,
) -> MiddleStopArmRecord {
    if button != MIDDLE_BUTTON {
        return MiddleStopArmRecord {
            button_hit: false,
            stopped: false,
            mode_restore: false,
        };
    }
    let stopped = mgr.stop(host);
    MiddleStopArmRecord {
        button_hit: true,
        stopped,
        mode_restore: stopped,
    }
}

/// slot10 取消槽记录（`FUN_6f390890`；C⑧ ev58-d [07]）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Slot10CancelRecord {
    /// `[wf+0x1c0]=0`→FUN_6f3697c0→FUN_6f36c240→`[wf+0x1c4]=1`（wf 域旗面
    /// 恒写——归 worldframe 宿主窗，本模型只记旗面）。
    pub wf_f1c0_cleared: bool,
    pub wf_f1c4_set: bool,
    /// FUN_6f391fa0→FUN_6f373650 停拖拽。
    pub stopped: bool,
    /// FUN_6f27cb00 备用时长复位（尾站）。
    pub backup_duration_reset: bool,
}

/// slot10 取消槽（引擎步序：wf 旗面→光标对→wf f1c4→mgr 取→停拖拽→备用
/// 时长复位；wf 旗面按伪码恒写承载）。
pub fn slot10_cancel(
    mgr: &mut DragScrollManager,
    host: &mut DragScrollHost<'_>,
) -> Slot10CancelRecord {
    let stopped = mgr.stop(host);
    Slot10CancelRecord {
        wf_f1c0_cleared: true,
        wf_f1c4_set: true,
        stopped,
        backup_duration_reset: true,
    }
}

/// slot9 小地图旗域步序（`FUN_6f38bb80`；C⑧ ev58-d [06] 逐句——wf 域归
/// worldframe 宿主窗，形状承载不执行）。
pub const SLOT9_STEPS: [&str; 6] = [
    "FUN_6f34f3a0()=CGameUI",
    "wf=[g+0x3bc]",
    "FUN_6f372df0()",
    "[wf+0x1c0]=0",
    "FUN_6f369810(1,0,0); FUN_6f36d230(0,0,0)",
    "[wf+0x1c0]=1; 返 1",
];

/// slot7 返 0 空桩（`FUN_6f39c9e0` 56B；C⑧ ev58-d [05]）。
pub const SLOT7_RETURNS: u32 = 0;
