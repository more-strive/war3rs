/// 槽55 装载体 `FUN_6f2bd430`（= overrides 表 Loading 槽55 行；体
/// 1448B 单段 43 块 0x6f2bd430..0x6f2bd9d7）。
pub const SLOT55_VA: u32 = 0x6f2b_d430;
pub const SLOT55_BODY_BYTES: u32 = 1448;
/// `+0x1e4` 自定义装载屏资产在场旗标（近战路=0/自定义战役路=1）。
pub const OFF_CUSTOM_PRESENT: u32 = 0x1e4;
/// 旗标写方会话查询 `FUN_6f76e060(0,0,0)!=0` →（装载屏路径缓冲
/// local_3e24<0 且 local_3e20[0]==0）?0:1 → this+0x1e4。
pub const CUSTOM_PRESENT_WRITER: u32 = 0x6f76_e060;

// —— CLoadingPlayerSlot 数组带全链（E-0165 §B2 指定空洞闭合） ——
/// 数组带构造体 `FUN_6f2eb0a0`（4365 字符伪码：玩家清点 FUN_6f1c8400×N
/// （N=*(DAT_6fbe4238+0x9c)）+槽清点 FUN_6f1c3330(0..0xc)+观察者计数
/// → FUN_6f090b00(0x20) → 旧数组释放（+0x1c4）→ 扩容 → 逐槽构造）。
///
/// **唯一生产站（E-0287 增补 E 事实㉑，R200 生产接线）**＝CLoading ctor
/// 近战路门臂 0x6f2bd92b（`glue::loadingpump::{BAND_GATE_READ,
/// BAND_CTOR_CALL, OBSERVER_REG_CALL}` 三锚；产品接线入口＝
/// `glue::loadingpump::attach_band_filled_gated`）。
pub const BAND_CTOR: u32 = 0x6f2e_b0a0;
/// CGameState 槽记录 getter（装载屏槽带行初值显示面读源；E-0287 增补 E ③
/// 链定谳）＝`[GS+0x58+i*4]`（i=槽号 0..0xc）。
pub const GS_SLOT_GETTER: u32 = 0x6f1c_3330;
/// CGameState 槽表基偏移（stride 4；getter 单参）。
pub const GS_SLOT_TABLE_OFF: u32 = 0x58;
/// 观察者计数 `FUN_6f039860`（raw e0165-a/摘要=0x6f039860，与 E-0196/
/// E-0213 观察者族同址互证；e0165.md 正文「6f039660」为笔误——勘误候选）。
pub const OBSERVER_COUNT: u32 = 0x6f03_9860;
/// CLoadingPlayerSlot ctor `FUN_6f2a7bb0`（CFrame 基
/// `FUN_6f0a0b80(p,0,0)` + 双写 vftable）。
pub const PLAYER_SLOT_CTOR: u32 = 0x6f2a_7bb0;
/// `CLoadingPlayerSlot::vftable`。
pub const PLAYER_SLOT_VT: u32 = 0x6f98_3570;
/// 容器扩容原语 `FUN_6f2df750`（Ordinal_405 realloc 尝试→Ordinal_401
/// 分配回退→min(old,new) 指针拷贝→Ordinal_403 释放旧）。
pub const CONTAINER_GROW: u32 = 0x6f2d_f750;
/// 扩容余量：新容量 = count+0xc。
pub const GROW_SLACK: u32 = 0xc;
/// new[] tag 串 `.PAVCLoadingPlayerSlot@@`（三 tag 位点 0x6f2df767/782/7c0
/// 同函数）。
pub const RTTI_TAG_VA: usize = 0x6fb8_9d48;
pub const RTTI_TAG: &str = ".PAVCLoadingPlayerSlot@@";
/// 消费体 `FUN_6f2e7960`（槽11 每帧第二被调；`+0x1e4==0` 门）。
pub const CONSUMER_EVERY_FRAME: u32 = 0x6f2e_7960;
/// 就绪高亮体 `FUN_6f2e8b10(1)`（体未取，E-0165 未决⑥）。
pub const READY_HIGHLIGHT: u32 = 0x6f2e_8b10;

// —— 字段四件套+1（E-0064 字段面至此全部有名，E-0165 §B2 定名） ——
/// `+0x1c0` 槽数。
pub const OFF_SLOT_COUNT: u32 = 0x1c0;
/// `+0x1c4` 数组（CLoadingPlayerSlot* 容器；dtor 槽1 0x6f2ae0c0 与
/// 删除析构 0x6f2ab620 均按 tag 释放）。
pub const OFF_SLOT_ARRAY: u32 = 0x1c4;
/// `+0x1cc` ready 游标（消费体尾部游标=计数清空驱动）。
pub const OFF_READY_CURSOR: u32 = 0x1cc;
/// `+0x1d4` ready 计数。
pub const OFF_READY_COUNT: u32 = 0x1d4;
/// `+0x1d8` ready 字节流（dtor 释放 tag 'E_'）。
pub const OFF_READY_STREAM: u32 = 0x1d8;
/// 槽对象玩家 id 域（消费体：ready 字节流 [i] 与 [+0x1c4][j]+0x178 匹配）。
pub const SLOT_PLAYER_ID: u32 = 0x178;

// —— 拆除族 ——
/// CLoading 删除析构 `FUN_6f2ab620`（两 tag 释放+FUN_6f7c02e0 计时器
/// 注销+基析构）。
pub const CLOADING_DTOR_DEL: u32 = 0x6f2a_b620;
/// 持有者删除析构 `FUN_6f2ad1e0`。
pub const HOLDER_DTOR_DEL: u32 = 0x6f2a_d1e0;
/// 持有者清空体 `FUN_6f2b1190`。
pub const HOLDER_CLEAR: u32 = 0x6f2b_1190;
/// 两个 23B 数组删除小体（REA 未建函数、零桥字节定案：
/// `mov eax,[ecx+8]; test; jz; push 0; push -2; push tag; push eax;
/// call 0x6f1205ce`——vector deleting dtor 形）。
pub const ARRAY_DELETE_THUNKS: [u32; 2] = [0x6f2a_9780, 0x6f2a_9de0];
