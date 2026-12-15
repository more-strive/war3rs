//! 贴花名注册表（`TSHashTable<CSplatKeys>`）＋`Splats\SplatData` 装载＋SPL/FPT 臂音频切片
//! （E-0279 增补⑯② × 增补⑰ × 增补⑪ × E-0293① × 增补㉑ × 增补㉒ × E-0221 增补
//! AUDIO-EV11 × 增补㉓；AUDIO-W4 消费窗、AUDIO-W5 扩容重分布升级窗（均 2026-12-10）、
//! AUDIO-W11 同名重复向量族消费窗、AUDIO-W12 折叠定谳/Name 唯一性消费窗（均
//! 2026-12-12，注记级零行为）、AUDIO-W13 折叠对齐落码窗（2026-12-12＝引擎真值哈希
//! Storm!590 normalize 前置＋名门 fold 两面 gate 落码，消费注记十四）、AUDIO-W14
//! count 面注记对齐窗（2026-12-12，注记级零行为，消费注记十五）、AUDIO-W15 缺省
//! 支面注记消费窗（2026-12-12，注记级零行为＝负缓存承载注记＋Water 标签递归作名
//! 面未承载登记，消费注记十六）、AUDIO-SPLAT-W FPT 使能门真值来源接线窗（2026-12-15
//! ＝E-0134④ 增补 AUDIO-EV14/16 消费：[`FptGate`] 值形承载＋旗=0 臂门检位置对齐）。
//!
//! ① 定位：SPL/FPT 事件臂（`FUN_6f7646d0`）以贴花名查询注册表取 `CSplatKeys` 节点，
//!    经 ext2（Sound 侧）判读送解析器 `FUN_6f33b210` 查 AnimLookups 标签——水面足迹
//!    族（AWBS/AWST）即此链。本模块交付：注册表行为面（含扩容重分布＋衰减缓存触发
//!    建模）、SplatData 列映射勘正承载、臂音频切片可调入口（按「已触发事件」语义；
//!    装载模型不点火）。
//! ② 证据锚：`docs/evidence/e0279.md` 增补⑯②（宿主/节点/列映射勘正/缺省支/执行台①
//!    T1–T4）＋增补⑰（扩容重分布体 `FUN_6f765b80` dump＋触发定谳＋模型向量 v1–v5）
//!    ＋增补㉑（同名重复向量族 V6–V10＋甲面三通道机械闭合＝零查找支/查询双门定谳；
//!    `evidence/summaries/e0279i-audio-ev9.txt` 自检 60/60，sha256 `711be98e…`，
//!    验收向量＝摘要 L17–21）＋增补㉒（Ordinal_509 折叠定谳＋SplatData Name 唯一性
//!    闭＝折叠向量族 W1–W5；`evidence/summaries/e0279j-audio-ev10.txt` 自检 47/47，
//!    sha256 `9e0f1fec…`；消费注记十三/勘误注记二＝AUDIO-W12 承载）＋增补⑪（臂音频
//!    门/缺省节点）＋`evidence/summaries/e0279d-audio-ev4.txt`
//!    （135/135，sha256 `f129e03f…`）＋`evidence/summaries/e0279e-audio-ev5.txt`
//!    （51/51，sha256 `0d527aaa…`；v1–v5 验收向量＝摘要 L11–15）与
//!    `evidence/summaries/e0279c-audio-ev3.txt`（174/174，`f429af34…`）＋
//!    `docs/evidence/e0293.md` 事实①（节点域归属/RTTI/缺省节点）。真档：
//!    `Splats\SplatData.slk`（War3x.mpq）。
//! ③ 机械转录：哈希＝**Storm!590 引擎真值**（E-0221 增补 AUDIO-EV11 ① 位精确转录；
//!    AUDIO-W13 起即注册表哈希＝[`storm590_hash`]）：normalize 前置（逐字节 a-z→大写
//!    ＋'/'→'\'＋首 NUL 截停＝strlen 语义＋`cmp esi,0x3ff/jae` 1023 字符封顶）＋
//!    Jenkins 族核 `0x1503ba80` 闭形（a=b=0x9e3779b9/c=c_init=0＝`push 0` 隐藏第三参；
//!    12 字节块循环＋mix 九轮移位序 c>>13/a<<8/b>>13/c>>12/a<<16/b>>5/c>>3/a<<10/
//!    b>>15 先减后异或＋c+=原长＋尾 rem∈0..11 跳转表〔rem9/10/11 c 车移位 8/16/24
//!    ＝本体变体；rem0 无早退直落终混〕；返回 c 车＝edi；三模型 759 向量互证）。fnv1
//!    ＝**执行台 bench #590 替身锚存留**（勘误注记二：T2/T3/T4 核「节点 `+8`＝
//!    `fnv(名)`」系桩环境管路面事实〔哈希函数为模型参数〕，非引擎真值；AUDIO-W13
//!    起产品行为零引用，仅替身钉值/差面对照锚）。查询/插入哈希先行站＝`Ordinal_590`
//!    （0x6f76a428/0x6f76979c）；名门＝`Ordinal_509`→MSVCR120!_strnicmp 大小写折叠
//!    （不折叠斜杠，E-0058；AUDIO-W13 落码 [`strnicmp_fold_eq`]；名门第三参 count＝
//!    `0x7fffffff` 常量仅装载〔增补㉓①②：实参装配段 0x6f76a445..a44e＝段内零长度
//!    计算指令，上限恒不可达＝比较边界由 NUL 截停决定〕）；
//!    查询＝惰建早退→`哈希 & 掩码`→桶链扫描**双门**＝节点 `+8` 哈希相等
//!    （[`QUERY_HASH_GATE_SITE`]@0x6f76a442）∧名串 `Ordinal_509` 相等
//!    （[`QUERY_NAME_GATE_SITE`]@0x6f76a44f/452；增补㉑①/V10 定谳——勘正旧读
//!    「仅哈希」；**增补㉒① 折叠定谳**＝名门 `Ordinal_509`→MSVCR120!_strnicmp
//!    大小写不敏感折叠＋哈希门 normalize 亦折叠，产品按精确等值＝注册读法，见④）；
//!    `GetOrAdd`＝
//!    惰建（4 桶/掩码 3）→保桶探测（触发→重算 idx）→头插桶链；`GetOrCreate`＝哈希
//!    先行（[`GET_OR_CREATE_CALL_ORDINAL590_SITE`]@0x6f76979c）→**无条件** GetOrAdd
//!    （[`GET_OR_CREATE_CALL_GET_OR_ADD_SITE`]@0x6f7697ac，入口到调用站零条件转移＝
//!    **零查找支**：每次必探测、必建新节点头插——增补㉑①，勘正旧「同名命中早退」）；
//!    写方缺省支＝四域 0＋
//!    ext1="SUCK"/ext2="NULL" 注册在查询名下（**缺省节点 intern 名＝被查名**＝增补
//!    ㉔① ⑥intern 尾；注册后查询双门恒命中＋`+0x3c`=0 不就绪＝**负缓存**〔增补
//!    ㉔②：arm 命中后不再重解析、同名词重复 arm 不增殖节点；承载注记见
//!    [`SplatKeysRegistry::write_default`]〕）；ext 双 5 字符（`Ordinal_501(..,5)`＋
//!    装载拼装体 `strncpy cap 5`）；ext2 判读＝首 4 字节 dword 与 `'NULL'` 比较
//!    （`cmp [esi+0x35],'NULL'`）。扩容重分布＝`FUN_6f765b80`（增补⑰② thiscall
//!    `[esp+8]`=新桶数）：loop1 逐旧桶弹头（bucket.+8 锚槽自推进＝头出序）→栈上
//!    局部链尾插→resize `FUN_6f76be60`（容量不足按粒度对齐 `FUN_6f76ade0`＝
//!    Storm!405 thunk 0x6f12062e realloc(旧基,param×12,…)，成功即 realloc 内部释放
//!    旧块；失败回落 Storm!401 thunk 0x6f120628 新分配＋逐桶拷贝＋Storm!403 thunk
//!    0x6f1205ce 释放旧块——旧数组块零显式 free、扩容全程零节点释放；新桶区初始化
//!    {0xdddddddd,self+4,~self+4}→loop2 规范化 {0xc,self+4,~self+4}＝行为面同
//!    新空桶）→掩码:=param−1→loop3 弹局部链头→`hash&新掩码`→新桶尾插＝**保序搬运**
//!    （全局序＝局部链序＝逐旧桶头出序＝工厂头插 walk 序）；触发＝`FUN_6f7690b0`
//!    （增补⑰③ 字节级）：mask≥0x1fff→ret0 **永不扩容**（8192 桶封顶）＋衰减缓存
//!    累积器（每探测先 cache≤3→0／≥4→−3，再沿桶链逐节点 +1，cache>13 即扩容〔13 不
//!    触发〕，触发前 cache:=0；实参＝mask×2+2；返 1→GetOrAdd 重算 idx）；插入序
//!    双形态（增补⑰④）＝工厂 `FUN_6f767db0` 头插／grow loop3 尾插——同桶相对序经
//!    扩容保持。
//! ④ 未决边界（不补猜）：
//!    - ~~扩容重分布体未 dump~~＝**增补⑰ 已闭**（体 dump＋逐指令转录＋语义定谳＋
//!      模型向量 v1–v5＝本模块验收向量）。沿留（不越证）：体界外伴随段
//!      0x6f765d34..0x6f 排水环入口未定谳（静态零外部入站）；`FUN_6f767470` 惰建
//!      规范站（live 桶 bucket.+0==0xc 前置写入体）未 dump；`FUN_6f76ade0` shrink
//!      路径粒度细节；真机运行期面归 TR-HARNESS。
//!    - ~~HASHKEY_STRI 比较策略未证~~＝**增补㉑①/V10 已闭**：查询双门＝哈希∧
//!      `Ordinal_509` 名串（0x6f76a442/44f/452 字节钉；V10 同名异串碰撞对双门 miss
//!      向量）。~~Ordinal_509 折叠与否未单独验证~~＝**增补㉒① 已闭（折叠定谳）**：
//!      名门＝`Ordinal_509`→thunk 0x6f120682→IAT 0x6f94e6b4→Storm!#509→
//!      MSVCR120!_strnicmp（IAT 槽 0x150412c0）**大小写不敏感折叠**（E-0058 终裁
//!      复验）；哈希门亦折叠（Storm!#590 normalize＋核，见③）。~~折叠行为对齐不
//!      启动~~＝**AUDIO-W13 已落码（消费注记十四）**：哈希门 normalize 前置
//!      （[`storm590_hash`]，E-0221 增补① 位精确转录）＋名门 fold（
//!      [`strnicmp_fold_eq`]）两面同改（W5）达成＝**引擎读法承载**（W1/W2 大小写
//!      直对命中；真值向量族＝验收向量）。~~名门第三参 count 取值未转录~~＝
//!      **增补㉓①② 已闭（AUDIO-W14 注记对齐）**：count＝`0x7fffffff`（INT32_MAX）
//!      恒常量**仅装载**（实参装配段 0x6f76a445..a44e＝段内零长度计算指令＝不派生
//!      自串长、不停退）＞normalize 封顶域 0x400＝上限恒不可达＝比较边界由 NUL
//!      截停决定——**等值域＝双串折叠全等（含长度相等）＝字节级定谳**；本实现
//!      [`strnicmp_fold_eq`]（长度相等∧逐字节 ASCII 折叠等）恰为该等值域承载＝
//!      零行为对齐；截停类跨长度查询交叉面（insert 1024 查询 1023）＝增补㉓② X4
//!      已闭（位置 1023 NUL 截停拒＝双门链终裁一致）。沿留（不补猜）：非 ASCII
//!      折叠域未证不猜（语料名全 ASCII）；~~写方缺省支（SUCK/NULL 节点）同名交互
//!      未取证~~＝**增补㉔ 已闭（AUDIO-EV13）＋AUDIO-W15 注记对齐**（负缓存承载
//!      注记＝[`SplatKeysRegistry::write_default`]；Water 标签递归作名面＝臂尾
//!      二查**未承载登记**见 [`splat_audio_label`]）；引擎执行级归 TR-HARNESS。
//!    - **四 dword 域语义未定谳**（E-0293 未决3：interval 对/ARGB 对字段名）——
//!      [`SplatKeysRegistry::write_loaded`] 以显式入参承载，装载侧真实取值归
//!      内容文件解析（未领）。
//!    - ~~FPT 使能门 `FUN_6f76e7d0` 真体条件未证~~＝**AUDIO-SPLAT-W 已闭（E-0134④
//!      增补 AUDIO-EV14①③④＋EV16③④）**：门真值＝该格覆载类型记录
//!      `AGILE_TYPE_DATA`（fourCC 注册表查询体 `FUN_6f7274a0`）`+0x124` 管理对象/
//!      句柄域**非零**（[`FptGate`] 值形）；门检位置＝装载体头段**旗=0 臂**（站
//!      0x6f76476b，查询前；旗=1 臂 `0x6f76475a jmp 0x6f764783` 直落查询＝越门，
//!      [`FptGate`] 承载）；门关退出＝零送达**返 1**（站 0x6f764aac mov eax,1，与
//!      `+0x3c` 未就绪 xor eax,eax 返 0 两出口分立）；SPL 不检门。就绪门/NULL 门
//!      双败序未证（本实现先就绪门）。
//!    - 事件名→贴花名的裁剪归分派器 `FUN_6f765130`（执行台以已裁名直调臂，
//!      `e0279c_bench_events.py` L139）；本模块入口收已裁名。

use crate::slk::parse_slk;

use super::animlookups::{parser_gate_open, AnimLookups};
use super::SoundInfoError;

// ===== 宿主/节点布局（增补⑯②＋E-0293①） =====

/// 注册表宿主 `0x6fbee0d4`（`TSHashTable<CSplatKeys,HASHKEY_STRI>`，RTTI 定谳）。
pub const REGISTRY_HOST: u32 = 0x6fbe_e0d4;
/// 宿主虚表（构造写 `[host+0]`）。
pub const HOST_VTABLE: u32 = 0x6fa5_a8e0;
/// 节点（`CSplatKeys`）虚表（RTTI `.?AUCSplatKeys@@`）。
pub const NODE_VTABLE: u32 = 0x6fa5_a8d0;
/// 节点哈希域偏移（`+8`；引擎真值＝Storm!590 [`storm590_hash`]，AUDIO-W13 起；旧
/// 「执行台核＝`fnv(名)`」＝bench #590 替身桩面，勘误注记二）。
pub const NODE_HASH_OFFSET: u32 = 0x8;
/// 节点 intern 名偏移（`+0x1c`；Storm `#507`）。
pub const NODE_NAME_OFFSET: u32 = 0x1c;
/// 节点四 dword 域偏移（`+0x20..+0x2c`；内容文件解析，E-0293①）。
pub const NODE_FIELDS_OFFSET: u32 = 0x20;
/// 节点 ext1（Water 侧）偏移（`+0x30`）。
pub const NODE_EXT1_OFFSET: u32 = 0x30;
/// 节点 ext2（Sound 侧）偏移（`+0x35`；臂音频门读此域）。
pub const NODE_EXT2_OFFSET: u32 = 0x35;
/// 节点记录 dword 偏移（`+0x3c`；0＝未就绪，臂返 0）。
pub const NODE_RECORD_OFFSET: u32 = 0x3c;
/// ext 宽度（`Ordinal_501(+0x30,ext1,5)`／`strncpy cap 5`）。
pub const EXT_CAP: usize = 5;

/// 装载记录 Water 列槽（`+0x74`；写方消费站 `0x6F763214`）。
pub const RECORD_WATER_SLOT: u32 = 0x74;
/// 装载记录 Sound 列槽（`+0x78`；写方消费站 `0x6F7631FE`）。**列映射勘正**
/// （增补⑯②）：SplatData 型 Sound→`+0x78`、Water→`+0x74` 各单槽——勘正增补⑪
/// 「Sound→0x74/0x78 双槽」读法（列映射体 edx→call→store 错位一格的解析伪影；
/// 与语料 hdr col29=Water/col30=Sound 互证）。
pub const RECORD_SOUND_SLOT: u32 = 0x78;

/// 缺省节点 ext1 串（Water 侧缺省，`0x6fa5a900`）。
pub const DEFAULT_WATER_EXT: &str = "SUCK";
/// 缺省节点 ext2 串（Sound 侧缺省，`0x6fa5a8f8`；恰为语料 Sound 众数）。
pub const DEFAULT_SOUND_EXT: &str = "NULL";

// ===== 机制体地址（增补⑯②） =====

/// 查询体 `FUN_6f76a410`（两调用站全在 SPL/FPT 臂）。
pub const FN_QUERY: u32 = 0x6f76_a410;
/// GetOrAdd `FUN_6f7682d0`（惰建→保桶→节点工厂→头插）。
pub const FN_GET_OR_ADD: u32 = 0x6f76_82d0;
/// GetOrCreate `FUN_6f769790`（哈希+intern；stpl.h 0xad7/0xad8）。
pub const FN_GET_OR_CREATE: u32 = 0x6f76_9790;
/// 写方 `FUN_6f762ef0`（成功段建节点+四域+双 ext+记录；miss 支缺省节点）。
pub const FN_WRITER: u32 = 0x6f76_2ef0;
/// 宿主惰建 `FUN_6f765610`（0x7cB 分配＋开 `Splats\SplatData`＋列映射）。
pub const FN_LAZY_HOST: u32 = 0x6f76_5610;
/// 惰建桶体 `FUN_6f767470`（4 桶/掩码 3）。
pub const FN_LAZY_BUCKETS: u32 = 0x6f76_7470;
/// 保桶体 `FUN_6f7690b0`（触发面）。
pub const FN_RESERVE: u32 = 0x6f76_90b0;
/// 扩容重分布体 `FUN_6f765b80`（实参 `mask×2+2`＝新桶数；增补⑰ 已 dump＋语义定谳——
/// 建模见 [`SplatKeysRegistry::reserve_probe`]／[`SplatKeysRegistry::grow`] 私有体重分布）。
pub const FN_GROW: u32 = 0x6f76_5b80;
/// resize 包装体 `FUN_6f76be60`（{+0 容量,+4 计数,+8 基,+0xc 粒度}；增补⑰②）。
pub const FN_RESIZE: u32 = 0x6f76_be60;
/// 桶形 cell 清空助手 `FUN_6f76cdf0`（锚槽 cell.+8 自推进弹头；增补⑰② callee）。
pub const FN_CELL_CLEAR: u32 = 0x6f76_cdf0;
/// 容量扩真身 `FUN_6f76ade0`（Storm!405 thunk 0x6f12062e realloc；失败回落
/// Storm!401 0x6f120628＋拷贝＋Storm!403 0x6f1205ce；增补⑰②）。
pub const FN_CAPACITY_GROW: u32 = 0x6f76_ade0;
/// 节点工厂 `FUN_6f767db0`（`Ordinal_401(0x40+名长)`）。
pub const FN_NODE_FACTORY: u32 = 0x6f76_7db0;
/// 列映射体 `FUN_6f766dc0`（SplatData/SpawnData 型三列族）。
pub const FN_COLUMN_MAPPER: u32 = 0x6f76_6dc0;
/// UberSplatData 列映射体 `FUN_6f766f90`（Sound→+0x58、EndA→+0x54——
/// 勘正增补⑪「0x54/0x58 双槽」；常量承载在 [`crate::world_runtime::fx_env::image_splat`]）。
pub const FN_UBER_COLUMN_MAPPER: u32 = 0x6f76_6f90;
/// 装载拼装体 `FUN_6f75f7f0`（ext1←Water 容器/ext2←Sound 容器，`strncpy cap 5`）。
pub const FN_ASSEMBLER: u32 = 0x6f75_f7f0;
/// 写方消费站包装 `0x6f17c1a0`（读记录槽）。
pub const FN_SLOT_WRAPPER: u32 = 0x6f17_c1a0;
/// `.slk`/`.db` 拼接开库体 `FUN_6f17c020`。
pub const FN_DB_OPEN: u32 = 0x6f17_c020;
/// `Splats\SplatData` 库名串 VA（无扩展名基串）。
pub const SPLATDATA_DBNAME_VA: u32 = 0x6fa5_a8b8;
/// `Splats\UberSplatData` 库名串 VA。
pub const UBERSPLATDATA_DBNAME_VA: u32 = 0x6fa5_2eac;
/// 静态初始化器（构造双通道其一）`0x6f018070`。
pub const FN_STATIC_CTOR: u32 = 0x6f01_8070;
/// CRT 动态初始化器（构造双通道其二）`0x6f94d090`。
pub const FN_CRT_CTOR: u32 = 0x6f94_d090;

// ===== 同名重复定谳站址（增补㉑①；AUDIO-W11 消费） =====

/// GetOrCreate 哈希先行站（`CALL Ordinal_590`@`0x6f76979c`；增补㉑①）。
pub const GET_OR_CREATE_CALL_ORDINAL590_SITE: u32 = 0x6f76_979c;
/// GetOrCreate 无条件 GetOrAdd 调用站（`CALL FUN_6f7682d0`@`0x6f7697ac`；入口到站
/// 零条件转移＝**零查找支**——同名重复必建新节点；增补㉑①。`FUN_6f7682d0` E8 全库
/// 直调站恰 3 之一，余 {0x6f76336b, 0x6f76973f}）。
pub const GET_OR_CREATE_CALL_GET_OR_ADD_SITE: u32 = 0x6f76_97ac;
/// 查询哈希门站（`cmp [节点+8],哈希`@`0x6f76a442`；增补㉑①/V10 双门第一验证）。
pub const QUERY_HASH_GATE_SITE: u32 = 0x6f76_a442;
/// 查询名门站（`Ordinal_509(节点+0x1c,名,0x7fffffff)` 调用@`0x6f76a44f/452`；双门
/// 第二验证——同名异串哈希碰撞拒；**增补㉒① 折叠定谳**＝`Ordinal_509`→MSVCR120!
/// _strnicmp 大小写不敏感折叠〔E-0058〕；**AUDIO-W13 已两面落码＝引擎读法承载**
/// （消费注记十四）；名门第三参 count＝`0x7fffffff` 常量仅装载（实参装配段
/// 0x6f76a445..a44e＝增补㉓①②，上限恒不可达＝NUL 截停定界＝全串折叠等值字节级
/// 定谳））。
pub const QUERY_NAME_GATE_SITE: u32 = 0x6f76_a44f;

// ===== Storm!590 引擎真值哈希链站址（E-0221 增补 AUDIO-EV11①③；AUDIO-W13 落码） =====

/// Storm.dll 导出序基（`ord_base=101`/`nfuncs=814`；E-0033/E-0058 同值）。
pub const STORM_EXPORT_ORDINAL_BASE: u32 = 101;
/// Game.dll 名门 thunk VA（`ff25b4e6946f`＝jmp [0x6f94e6b4]→Storm!#509；E-0275 同值）。
pub const STORM_NAME_THUNK: u32 = 0x6f12_0682;
/// Game.dll 哈希 thunk VA（`ff25c0e6946f`＝jmp [0x6f94e6c0]→Storm!#590；E-0221 事实④）。
pub const STORM_HASH_THUNK: u32 = 0x6f12_0694;
/// Storm!#590 导出 VA（normalize＋哈希核复合体；`#508→0x1503a640` 毗邻）。
pub const STORM_ORDINAL_590: u32 = 0x1503_aad0;
/// Storm!#509 导出 VA（名门包装：双非空断言→CALL [`STORM_STRNICMP_IAT`]→ret 0xc）。
pub const STORM_ORDINAL_509: u32 = 0x1503_a680;
/// 哈希核 VA（195 指令 `[0x1503ba80,0x1503bc76)`；导出面零引用·Storm!590 单站直调）。
pub const STORM_HASH_CORE: u32 = 0x1503_ba80;
/// MSVCR120!_strnicmp IAT 槽（Storm.dll；strncmp 毗邻槽 0x150412c4）。
pub const STORM_STRNICMP_IAT: u32 = 0x1504_12c0;
/// normalize 截停界（`cmp esi,0x3ff/jae`＝1023 字符封顶、buf[1023]=NUL、缓冲 0x400）。
pub const STORM_NORMALIZE_CAP: usize = 0x3ff;
/// 核车道初值（a=b=`0x9e3779b9`@0x1503ba97/ba9c；c=c_init=0＝`push 0`@0x1503ab2a）。
pub const STORM_CORE_GOLDEN: u32 = 0x9e37_79b9;

// ===== SPL/FPT 臂（增补⑪） =====

/// SPL/FPT 臂 `FUN_6f7646d0`（ECX＝已裁贴花名，执行台直调形）。
pub const FN_ARM: u32 = 0x6f76_46d0;
/// 事件分派器 `FUN_6f765130`（魔数表 SPL/FPT→臂）。
pub const FN_DISPATCHER: u32 = 0x6f76_5130;
/// FPT 使能门 `FUN_6f76e7d0`（真体条件未证——显式输入承载）。
pub const FN_FPT_GATE: u32 = 0x6f76_e7d0;
/// 解析器 `FUN_6f33b210`（臂尾 `0x6f764aa4` 站；ECX=节点+0x35）。
pub const FN_RESOLVER: u32 = 0x6f33_b210;

// ===== 桶参与触发（增补⑯②＋增补⑰③＋执行台 T2/T4） =====

/// 惰建桶数（掩码 3；T2 `t2:lazy-grow`）。
pub const BUCKET_COUNT_INITIAL: usize = 4;
/// 衰减缓存累积触发阈（`FUN_6f7690b0`：cache>13 即扩容，`cmp 0xd/ja`@0x6f7690fa，
/// 13 不触发）。**勘正**（增补⑰③⑥）：增补⑯② 旧读「链深阈值 13」精化为衰减累积器
/// 语义——缓存≠单桶链深；单探针阈＝探前链长 ≥14（v4）。
pub const GROW_CACHE_THRESHOLD: u32 = 13;
/// 衰减步长（每次探测 `cache≤3→0`／`≥4→−3`；`cmp 3/jbe`@0x6f7690cb）。
pub const PROBE_CACHE_DECAY: u32 = 3;
/// 掩码上限（`0x1fff`＝8192 桶；`cmp 0x1fff/jb`@0x6f7690b9 封顶门——mask≥0x1fff
/// 永不扩容，与 AnimLookups 族 `FUN_6f327470` 同口径）。
pub const MASK_CAP: u32 = 0x1fff;
/// 扩容新桶数公式（`mask×2+2`＝`LEA EAX,[EDI*2+2]`@0x6f769118；增补⑰③）。
pub const GROW_NEW_BUCKETS: fn(usize) -> usize = |n| n * 2 + 2;
/// 保桶体扩容调用站（E8 全库直调站恰 1＝0x6f769129；增补⑰③）。
pub const RESERVE_GROW_CALL_SITE: u32 = 0x6f76_9129;
/// 封顶门站（`cmp 0x1fff/jb`＝mask≥0x1fff→ret0；增补⑰③）。
pub const RESERVE_CAP_GATE: u32 = 0x6f76_90b9;
/// 衰减站（`cmp 3/jbe`＝cache≤3→0／≥4→−3；增补⑰③）。
pub const RESERVE_DECAY_STATION: u32 = 0x6f76_90cb;
/// 累积阈站（`cmp 0xd/ja`＝cache>13 即扩容；增补⑰③）。
pub const RESERVE_THRESHOLD_STATION: u32 = 0x6f76_90fa;

// ===== 真档语料（本窗核：War3x.mpq 覆盖序读取） =====

/// `Splats\SplatData.slk` 覆盖序路径。
pub const SPLAT_DATA_PATH: &str = "Splats\\SplatData.slk";
/// 胜出档（War3x.mpq；本窗直读实测）。
pub const SPLAT_DATA_ARCHIVE: &str = "War3x.mpq";
/// 胜出档 sha256（58314B）。
pub const SPLAT_DATA_SHA256: &str =
    "81129f0561581068742af79868cf19b5c2e8e45eb581b5ba926dbb3c7f02823d";
/// 数据行数（141；Sound 列 {NULL 114, AWBS 13, AWST 13, INIT 1}＝带音 26 条全水面足迹族）。
pub const SPLAT_DATA_ROWS: usize = 141;
/// 表头列序勘正互证：col29=Water、col30=Sound。
pub const SPLAT_DATA_HDR_WATER_COL: usize = 29;
pub const SPLAT_DATA_HDR_SOUND_COL: usize = 30;

/// FNV 32 位哈希＝**执行台 bench #590 替身锚存留**（勘误注记二：非引擎真值）。
/// 执行台 T2/T3/T4 核「节点 `+8`＝`fnv(名)`」系桩环境管路面事实（哈希函数为模型
/// 参数；增补㉒① 桩面在档标注「fnv 替身」）。基 `0x811c9dc5`、每字节**先异或后乘**
/// `0x01000193`＝`(h^byte)×0x01000193`（增补⑰⑥「`fnv1` 名＝项目内名」）。**AUDIO-W13
/// 起注册表哈希＝[`storm590_hash`] 引擎真值，本函数产品行为零引用**——仅存留为
/// 替身钉值/差面对照锚（T2/T3/T4 桩面钉值；引擎差面＝`fnv1("N0000")=0x1735d401`
/// ≠引擎 `0xE0318022` 等，E-0221 增补②）。语料名全 ASCII——非 ASCII 字节形未证
/// 不猜。
pub fn fnv1(name: &str) -> u32 {
    let mut h = 0x811c_9dc5u32;
    for &b in name.as_bytes() {
        h = (h ^ u32::from(b)).wrapping_mul(0x0100_0193);
    }
    h
}

/// Storm!590 normalize（E-0221 增补① 位精确转录，48 指令体语义）：逐字节 **a-z→大写**
/// （`lea ecx,[eax-0x61]/cmp 0x19/ja→sub 0x20`）→**`'/'→'\'`**（`cmp 0x2f` cmove
/// `0x5c`）→**首 NUL 截停**（`movzx/test/je`＝strlen 语义）→**[`STORM_NORMALIZE_CAP`]
/// 截停**（`cmp esi,0x3ff/jae`＝1023 字符封顶、buf[1023]=NUL）。返回折叠后字节序列
/// （`Vec<u8>`＝引擎按字节处理无 UTF-8 概念；1023 字节截断可切多字节字符，保真按
/// 字节）。非 ASCII 字节原样通过（折叠只触及 ASCII 域＝单字节，UTF-8 形不破坏）。
pub fn storm590_normalize(name: &str) -> Vec<u8> {
    let mut out = Vec::with_capacity(name.len().min(STORM_NORMALIZE_CAP));
    for &b in name.as_bytes() {
        if out.len() >= STORM_NORMALIZE_CAP || b == 0 {
            break;
        }
        out.push(match b {
            b'a'..=b'z' => b - 0x20,
            b'/' => b'\\',
            _ => b,
        });
    }
    out
}

/// Jenkins 族核 mix 九轮（E-0221 增补① 闭形；`先减后异或`：`a-=c; a-=b; a^=c>>13`
/// 序；移位序 `c>>13/a<<8/b>>13/c>>12/a<<16/b>>5/c>>3/a<<10/b>>15`＝lookup2 族原始
/// 移位形〔非 rotate〕；全 wrapping＝u32 环绕）。
fn storm590_mix(a: &mut u32, b: &mut u32, c: &mut u32) {
    *a = (*a).wrapping_sub(*c).wrapping_sub(*b);
    *a ^= *c >> 13;
    *b = (*b).wrapping_sub(*c).wrapping_sub(*a);
    *b ^= (*a) << 8;
    *c = (*c).wrapping_sub(*a).wrapping_sub(*b);
    *c ^= (*b) >> 13;
    *a = (*a).wrapping_sub(*c).wrapping_sub(*b);
    *a ^= *c >> 12;
    *b = (*b).wrapping_sub(*c).wrapping_sub(*a);
    *b ^= (*a) << 16;
    *c = (*c).wrapping_sub(*a).wrapping_sub(*b);
    *c ^= (*b) >> 5;
    *a = (*a).wrapping_sub(*c).wrapping_sub(*b);
    *a ^= *c >> 3;
    *b = (*b).wrapping_sub(*c).wrapping_sub(*a);
    *b ^= (*a) << 10;
    *c = (*c).wrapping_sub(*a).wrapping_sub(*b);
    *c ^= (*b) >> 15;
}

/// Storm!590 哈希核闭形（E-0221 增补① `[0x1503ba80,0x1503bc76)` 195 指令位精确转
/// 录的公式级承载；三模型 759 向量互证）：入参＝normalize 折叠后字节。a=b=
/// [`STORM_CORE_GOLDEN`]、c=c_init=0（导出路径 `push 0` 隐藏第三参恒 0）；len≥12
/// 主路＝12 字节块循环（三 u32 车道字节级 `u32le`：k0→a/b/c 车）→**c+=原长**→
/// 尾 rem∈0..11 字节车道（a 车移位 0/8/16/24·b 车同·**c 车移位 8/16/24＝本体变体
/// 钉**，与 lookup2.c 经典 0/8/16 不同；rem=0 无早退直落终混）→终 mix（同九轮无
/// k0 加）→返回 **c 车**（`mov eax,edi`）。
fn storm590_core(n: &[u8]) -> u32 {
    let length = n.len();
    let mut a = STORM_CORE_GOLDEN;
    let mut b = STORM_CORE_GOLDEN;
    let mut c = 0u32; // c_init=0（push 0 @0x1503ab2a）
    let mut p = 0usize;
    let mut rem = length;
    while rem >= 12 {
        a = a.wrapping_add(u32::from_le_bytes(
            n[p..p + 4].try_into().expect("12 字节块界内"),
        ));
        b = b.wrapping_add(u32::from_le_bytes(
            n[p + 4..p + 8].try_into().expect("12 字节块界内"),
        ));
        c = c.wrapping_add(u32::from_le_bytes(
            n[p + 8..p + 12].try_into().expect("12 字节块界内"),
        ));
        storm590_mix(&mut a, &mut b, &mut c);
        p += 12;
        rem -= 12;
    }
    c = c.wrapping_add(length as u32); // c+=原长 @0x1503bb9d（主慢两路同值）
    for i in 0..rem {
        let byte = u32::from(n[p + i]);
        if i < 4 {
            a = a.wrapping_add(byte << (8 * i as u32));
        } else if i < 8 {
            b = b.wrapping_add(byte << (8 * (i - 4) as u32));
        } else {
            // c 车尾字节移位 8/16/24＝本体变体（E-0221 增补① 跳转表臂 @0x1503bbae..bc0）。
            c = c.wrapping_add(byte << (8 * (i - 8) as u32 + 8));
        }
    }
    storm590_mix(&mut a, &mut b, &mut c);
    c
}

/// Storm!590 引擎真值哈希（normalize 前置＋核；查询/插入双面同一函数：查询站
/// `0x6f76a428`/插入站 `0x6f76979c` 均 `CALL Ordinal_590`＝[`STORM_ORDINAL_590`]）。
/// 验收向量＝E-0221 增补② 真值向量族（套件 `audio_splatkeys_e0279` 机械锚：
/// N0000→`e0318022`/空串→`bd49d10d`/rem 0..24 全臂/截断类 `'m'*1023=2492016f` 等）。
pub fn storm590_hash(name: &str) -> u32 {
    storm590_core(&storm590_normalize(name))
}

/// 名门折叠等值（`Ordinal_509`→MSVCR120!_strnicmp；AUDIO-W13 落码）：**ASCII 大小
/// 写不敏感、斜杠敏感**（'/'≠'\'＝W3 名门拒面）。全串折叠等值承载＝**增补㉓② 字节级
/// 定谳（AUDIO-W14 注记对齐）**：名门第三参 count＝`0x7fffffff` 常量仅装载（实参装
/// 配段 0x6f76a445..a44e＝`push 0x7fffffff`，段内零长度计算指令＝不派生自串长、不停
/// 退）＞normalize 封顶域 0x400＝上限恒不可达＝比较边界由 NUL 截停决定——等值域＝
/// 双串折叠全等（含长度相等）；本实现（长度相等∧逐字节折叠等）即该等值域承载；截停
/// 类跨长度查询（insert 1024 查询 1023）＝X4 NUL 截停拒面已闭＝双门链终裁一致。非
/// ASCII 折叠域未证不猜（语料全 ASCII）。
fn strnicmp_fold_eq(node_name: &str, query_name: &str) -> bool {
    let a = node_name.as_bytes();
    let b = query_name.as_bytes();
    a.len() == b.len()
        && a.iter()
            .zip(b.iter())
            .all(|(x, y)| x.to_ascii_lowercase() == y.to_ascii_lowercase())
}

/// 保桶衰减算术（`FUN_6f7690b0` `cmp 3/jbe`@[`RESERVE_DECAY_STATION`]，增补⑰③⑤）：
/// `cache≤3→0`／`≥4→−3`。独立纯函数＝v5 衰减表向量直探面（空桶探针＝先衰减后累加
/// 0 节点、空链不触发）。
pub fn probe_cache_decay(cache: u32) -> u32 {
    if cache <= PROBE_CACHE_DECAY {
        0
    } else {
        cache - PROBE_CACHE_DECAY
    }
}

/// ext 5 字符承载（`Ordinal_501(..,5)`／装载拼装体 `strncpy cap 5`——超长截断）。
pub fn ext_cap5(value: &str) -> String {
    let bytes = value.as_bytes();
    if bytes.len() <= EXT_CAP {
        return value.to_string();
    }
    String::from_utf8_lossy(&bytes[..EXT_CAP]).into_owned()
}

/// ext2 音频缺席判读（`cmp [esi+0x35],'NULL'`——首 4 字节 dword 比较）。
fn sound_ext_is_null(ext2: &str) -> bool {
    let b = ext2.as_bytes();
    b.len() >= 4 && &b[..4] == &b"NULL"[..]
}

/// 一条注册表节点（`CSplatKeys` 消费面形；域偏移见常量族）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SplatKeysNode {
    /// `+0x1c` intern 名（Storm `#507`）。
    pub name: String,
    /// `+8` 哈希（[`storm590_hash`]＝Storm!590 引擎真值，AUDIO-W13 起；节点存 intern
    /// 原名＋normalize 前置哈希＝插入站 0x6f76979c→0x6f7697b3 [节点+8]:=哈希）。
    pub hash: u32,
    /// `+0x20..+0x2c` 四 dword（内容文件解析——**字段语义未定谳**，E-0293 未决3；
    /// 本模块以显式入参承载）。
    pub fields: [u32; 4],
    /// `+0x30` ext1（Water 侧，≤5 字节；缺省 "SUCK"）。
    pub ext1: String,
    /// `+0x35` ext2（Sound 侧，≤5 字节；缺省 "NULL"；臂音频门读此域）。
    pub ext2: String,
    /// `+0x3c` 记录 dword（0＝未就绪：臂返 0、不送解析器）。
    pub record: u32,
}

/// 贴花名注册表（`TSHashTable<CSplatKeys>` 行为面：惰建/GetOrAdd 头插/查询/写方两支/
/// 扩容重分布＋衰减缓存触发——增补⑰ 建模）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SplatKeysRegistry {
    /// 插入序节点。
    nodes: Vec<SplatKeysNode>,
    /// 逐桶链（头＝最近插入；桶数恒配合掩码 `len-1`）。
    chains: Vec<Vec<u32>>,
    /// 掩码 -1＝未惰建（查询早退，T2 `t2:empty-query-0`）。
    lazy: bool,
    /// 衰减缓存累积器（`FUN_6f7690b0` 内部 cell：≤3→0/≥4→−3、逐节点 +1、>13 触发、
    /// 触发前清 0——增补⑰③；跨 GetOrAdd 探测持久）。
    probe_cache: u32,
    /// 每次扩容的新桶数序（`FUN_6f765b80` 实参历史；[`Self::grow_requests`]＝长度）。
    grow_log: Vec<usize>,
}

impl Default for SplatKeysRegistry {
    fn default() -> Self {
        Self::new()
    }
}

impl SplatKeysRegistry {
    /// 新表＝掩码 -1 惰建态（构造双通道产物消费面：宿主域清空即此形）。
    pub fn new() -> Self {
        Self {
            nodes: Vec::new(),
            chains: Vec::new(),
            lazy: true,
            probe_cache: 0,
            grow_log: Vec::new(),
        }
    }

    /// 惰建（`FUN_6f767470`：4 桶/掩码 3；T2 `t2:lazy-grow`）。
    fn ensure_buckets(&mut self) {
        if self.lazy {
            self.chains = vec![Vec::new(); BUCKET_COUNT_INITIAL];
            self.lazy = false;
        }
    }

    /// 掩码（`len-1`；惰建态无掩码）。
    pub fn mask(&self) -> Option<u32> {
        if self.lazy {
            None
        } else {
            Some((self.chains.len() - 1) as u32)
        }
    }

    /// 桶数。
    pub fn bucket_count(&self) -> usize {
        self.chains.len()
    }

    /// 扩容次数（触发＝衰减缓存累积器，见 [`GROW_CACHE_THRESHOLD`]／[`MASK_CAP`]；
    /// 每次触发执行 [`FN_GROW`] 重分布——增补⑰ 建模，不再「只计数不重分布」）。
    pub fn grow_requests(&self) -> usize {
        self.grow_log.len()
    }

    /// 扩容新桶数序（[`GROW_NEW_BUCKETS`] 实参历史；v1 封顶梯观测面）。
    pub fn grow_log(&self) -> &[usize] {
        &self.grow_log
    }

    /// 衰减缓存累积器现值（`FUN_6f7690b0` 内部 cell；v2 `cache==1`／v4 观测面）。
    pub fn probe_cache(&self) -> u32 {
        self.probe_cache
    }

    /// 节点数。
    pub fn node_count(&self) -> usize {
        self.nodes.len()
    }

    /// 最深桶链（保桶触发观测面）。
    pub fn max_chain_depth(&self) -> usize {
        self.chains.iter().map(Vec::len).max().unwrap_or(0)
    }

    /// 桶链走查（`(hash, name)` 链序；T4「桶链走查总数=节点数」观测面）。
    pub fn chain_walk(&self) -> Vec<(u32, &str)> {
        let mut out = Vec::new();
        for chain in &self.chains {
            for &i in chain {
                let n = &self.nodes[i as usize];
                out.push((n.hash, n.name.as_str()));
            }
        }
        out
    }

    /// 单桶链 walk 序（头→尾＝头插 walk 序；扩容重分布保序观测面——增补⑰⑤ v2/v3；
    /// `bucket` 越界或惰建态＝空链）。
    pub fn bucket_chain(&self, bucket: usize) -> Vec<&str> {
        match self.chains.get(bucket) {
            Some(c) => c
                .iter()
                .map(|&i| self.nodes[i as usize].name.as_str())
                .collect(),
            None => Vec::new(),
        }
    }

    /// 保桶探测（`FUN_6f7690b0` 字节级转录，增补⑰③；GetOrAdd 每次未命中探测调用
    /// 一次，触发返 1→GetOrAdd 重算 idx）：封顶门 mask≥0x1fff→ret0 永不扩容
    /// （[`RESERVE_CAP_GATE`]）→衰减（≤3→0/≥4→−3，[`RESERVE_DECAY_STATION`]）→
    /// 沿桶链逐节点 +1、cache>13 即扩容（[`RESERVE_THRESHOLD_STATION`]，13 不触发）→
    /// 触发前 cache:=0＋扩容 [`FN_GROW`](`mask×2+2`)（调用站 [`RESERVE_GROW_CALL_SITE`]）。
    /// `bucket` 须 < 桶数（引擎 idx=hash&mask 恒在界内）；惰建态（掩码 -1）引擎不可达
    /// （GetOrAdd `FUN_6f7682d0` 先惰建 `FUN_6f767470` 再探）——防御性返 false。
    pub fn reserve_probe(&mut self, bucket: usize) -> bool {
        if self.mask().map_or(true, |m| m >= MASK_CAP) {
            return false;
        }
        self.probe_cache = probe_cache_decay(self.probe_cache);
        let mut grew = false;
        for _ in 0..self.chains[bucket].len() {
            self.probe_cache += 1;
            if self.probe_cache > GROW_CACHE_THRESHOLD {
                grew = true;
                break;
            }
        }
        if grew {
            self.probe_cache = 0;
            // 扩容实参＝mask×2+2＝新桶数（LEA EAX,[EDI*2+2]@0x6f769118，EDI=mask；
            // 勘正旧读「2n+2 之 n=桶数」——增补⑰③：n=掩码，mask 3→8 桶非 10）。
            let new_count = GROW_NEW_BUCKETS(self.mask().unwrap_or(0) as usize);
            self.grow(new_count);
        }
        grew
    }

    /// 扩容重分布（`FUN_6f765b80` 逐指令转录行为面，增补⑰②；thiscall `[esp+8]`=
    /// 新桶数）：loop1 逐旧桶弹头（bucket.+8 锚槽自推进＝头出序）→栈上局部链尾插→
    /// resize [`FN_RESIZE`]（容量不足按粒度对齐 [`FN_CAPACITY_GROW`]＝Storm!405
    /// realloc——成功即 realloc 内部释放旧块，失败回落 Storm!401 新分配＋逐桶拷贝＋
    /// Storm!403 释放旧块；旧数组块零显式 free、**扩容全程零节点释放**；新桶区初始化
    /// {0xdddddddd,self+4,~self+4}→loop2 规范化 {0xc,self+4,~self+4}＝行为面同新
    /// 空桶）→掩码:=param−1→loop3 弹局部链头→`hash&新掩码`→新桶尾插＝**保序搬运**
    /// （全局序＝局部链序＝逐旧桶头出序＝工厂头插 walk 序；同桶相对序经扩容保持，
    /// 增补⑰④）。
    fn grow(&mut self, new_count: usize) {
        // loop1：逐旧桶弹头→局部链尾插（drain 序＝链 walk 序＝头出序）。
        let mut local = Vec::with_capacity(self.nodes.len());
        for chain in &mut self.chains {
            local.extend(chain.drain(..));
        }
        // resize＋loop2：新桶区（引擎 fresh {0xdddddddd,…}→规范化 {0xc,…}＝空桶）。
        self.chains = vec![Vec::new(); new_count];
        self.grow_log.push(new_count);
        let new_mask = new_count - 1;
        // loop3：弹局部链头（锚槽自推进）→hash&新掩码→新桶尾插（保序搬运）。
        for idx in local {
            let hash = self.nodes[idx as usize].hash as usize;
            self.chains[hash & new_mask].push(idx);
        }
    }

    /// 查询（`FUN_6f76a410`：惰建早退 `None`→`Ordinal_590` 哈希（0x6f76a428＝
    /// [`storm590_hash`]）→`哈希 & 掩码`→链扫**双门**＝节点 `+8` 哈希相等
    /// （[`QUERY_HASH_GATE_SITE`]@0x6f76a442）∧名串 `Ordinal_509` 折叠相等
    /// （[`QUERY_NAME_GATE_SITE`]@0x6f76a44f/452＝[`strnicmp_fold_eq`]）→命中返链头
    /// 最新（头插序首个双门过节点）／链尽 `None`。**AUDIO-W13 折叠对齐落码**（E-0221
    /// 增补① 真值转录＋增补㉒① 折叠定谳两面 gate＝W5 两面同改；消费注记十四）＝
    /// **引擎读法承载**：哈希门 normalize 前置（大小写+斜杠折叠）＋名门 strnicmp
    /// 大小写折叠（斜杠敏感）。W1/W2 大小写直对＝命中（注册读法旧 miss 面消解）；
    /// W3 斜杠变体＝哈希门过∧名门拒＝miss；真实语料（纯大写数字，增补㉒②）零折叠
    /// 别名＝行为对真实语料零差。
    pub fn query(&self, name: &str) -> Option<&SplatKeysNode> {
        if self.lazy {
            return None;
        }
        let hash = storm590_hash(name);
        let chain = &self.chains[(hash as usize) & (self.chains.len() - 1)];
        chain
            .iter()
            .copied()
            .find(|&i| {
                let node = &self.nodes[i as usize];
                // 双门（0x6f76a442 哈希门 ∧ 0x6f76a44f 名门 Ordinal_509 折叠）。
                node.hash == hash && strnicmp_fold_eq(&node.name, name)
            })
            .map(|i| &self.nodes[i as usize])
    }

    /// GetOrCreate（`FUN_6f769790` 哈希先行＋**无条件** `FUN_6f7682d0` GetOrAdd：
    /// 惰建→保桶探测（触发→重算 idx）→节点工厂→头插桶链）。**零查找支**（增补㉑①：
    /// 0x6f769799 push 名→0x6f76979c `CALL Ordinal_590`→0x6f7697ac `CALL
    /// FUN_6f7682d0` 入口到调用站零条件转移；raw 面 CMP 全谱恰掩码门一条、工厂体内
    /// 零比较指令）＝每次必探测、必建新节点头插——同名重复＝链上多节点共存、查询取
    /// 链头最新、旧节点滞留链上查询不可达（V6–V8；AUDIO-W11 删旧「同名命中早退」段
    /// ＝消费注记六 甲 勘正落地）。**删早退段真实语料安全性＝增补㉒② 确认**：
    /// SplatData.slk 141 行 Name 列 exact/upper-fold/normalize-fold 三读法全零重复＋
    /// 纯大写数字字符集（折叠读法亦无别名）＝**真实语料同名可达性＝零**——装载期
    /// 141 行 write_loaded 恰建 141 节点、零同名链，V6–V8 同名向量系模型区分面
    /// 非语料触发面。
    fn get_or_create(&mut self, name: &str) -> usize {
        let hash = storm590_hash(name);
        self.ensure_buckets();
        let mut bucket = (hash as usize) & (self.chains.len() - 1);
        // 保桶探测（调用站 0x6f769129）：返 1→GetOrAdd 重算 idx（增补⑰③）。
        if self.reserve_probe(bucket) {
            bucket = (hash as usize) & (self.chains.len() - 1);
        }
        let idx = self.nodes.len() as u32;
        self.nodes.push(SplatKeysNode {
            name: name.to_string(),
            hash,
            fields: [0; 4],
            ext1: String::new(),
            ext2: String::new(),
            record: 0,
        });
        self.chains[bucket].insert(0, idx);
        idx as usize
    }

    /// 节点访问（插入下标）。
    pub fn node(&self, idx: usize) -> Option<&SplatKeysNode> {
        self.nodes.get(idx)
    }

    /// 节点可变访问（插入下标；写方参数面）。
    pub fn node_mut(&mut self, idx: usize) -> Option<&mut SplatKeysNode> {
        self.nodes.get_mut(idx)
    }

    /// 写方成功段参数面（`FUN_6f762ef0`：GetOrCreate 建节点＋四 dword＋双 ext＋记录；
    /// 同名重复＝新节点共存、无就地覆写——旧节点携旧记录滞留链上查询不可达，增补㉑①
    /// V8；四 dword 的装载侧真实取值＝内容文件解析（E-0293 未决3 未领），显式入参承载）。
    pub fn write_loaded(
        &mut self,
        name: &str,
        fields: [u32; 4],
        record: u32,
        water_ext: &str,
        sound_ext: &str,
    ) -> usize {
        let idx = self.get_or_create(name);
        if let Some(node) = self.nodes.get_mut(idx) {
            node.fields = fields;
            node.record = record;
            node.ext1 = ext_cap5(water_ext);
            node.ext2 = ext_cap5(sound_ext);
        }
        idx
    }

    /// 写方缺省支（`FUN_6f762ef0` miss：四域 0＋记录 0＋ext1="SUCK"/ext2="NULL"
    /// 注册在查询名下；T3 `t3:default-node`）。**负缓存承载**（增补㉔②/D1，
    /// AUDIO-W15 注记对齐零行为）：缺省节点 intern 名＝被查名（增补㉔① ⑥intern
    /// 尾＝#507 strdup 支恒走＝本实现 [`Self::get_or_create`] `name.to_string()`
    /// 同形）→注册后 [`Self::query`] 双门恒命中、`record`=0 不就绪＝负缓存可观测
    /// 面（二问不再重解析）；臂流面「命中跳解析＝同名词重复 arm 不增殖节点」系臂
    /// 接线域＝产品未接线归 game_client 接线窗。缺省节点按被查名各一枚非单例（D3）
    /// ＋哈希门先行不干扰既有节点命中（D4）＝本实现查询双门同形承载；语料可达面＝
    /// Water="NULL"×2（FWR0/FWR1）可达／SUCK 不可达（增补㉔③）。
    pub fn write_default(&mut self, name: &str) -> usize {
        let idx = self.get_or_create(name);
        if let Some(node) = self.nodes.get_mut(idx) {
            node.fields = [0; 4];
            node.record = 0;
            node.ext1 = DEFAULT_WATER_EXT.to_string();
            node.ext2 = DEFAULT_SOUND_EXT.to_string();
        }
        idx
    }
}

/// 一条 `Splats\SplatData.slk` 行的消费面（Name 键＋Water/Sound 列 cap5 承载）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SplatDataRow {
    /// Name 列（注册表键；列映射体对 Name 列无槽写＝注册表键）。
    pub name: String,
    /// Water 列（→装载记录 `+0x74`→节点 ext1；cap5）。
    pub water_ext: String,
    /// Sound 列（→装载记录 `+0x78`→节点 ext2；cap5；"NULL"＝无音效变体）。
    pub sound_ext: String,
}

/// `Splats\SplatData.slk` 表（列名寻址；行序保留）。
#[derive(Debug, Clone, Default)]
pub struct SplatDataTable {
    rows: Vec<SplatDataRow>,
}

fn cell(doc: &crate::slk::SlkDoc<'_>, col: Option<usize>, row: usize) -> String {
    col.and_then(|c| doc.cell(c, row))
        .map(|c| String::from_utf8_lossy(c.value).into_owned())
        .unwrap_or_default()
}

impl SplatDataTable {
    /// 从档字节装载（列名寻址：Name 必备，Water/Sound 缺列＝空串；Name 空行跳过）。
    pub fn from_slk_bytes(bytes: &[u8]) -> Result<Self, SoundInfoError> {
        let doc = parse_slk(bytes).map_err(|e| SoundInfoError::Slk(e.to_string()))?;
        let (max_row, max_col) = doc.extent();
        let col_of = |name: &str| -> Option<usize> {
            (0..max_col).find(|&c| {
                doc.cell(c, 0)
                    .map(|v| String::from_utf8_lossy(v.value).eq_ignore_ascii_case(name))
                    .unwrap_or(false)
            })
        };
        let name_col = col_of("Name");
        let water_col = col_of("Water");
        let sound_col = col_of("Sound");
        if name_col.is_none() {
            return Err(SoundInfoError::MissingColumns("Name".to_string()));
        }
        let mut rows = Vec::new();
        for r in 1..=max_row {
            let name = cell(&doc, name_col, r);
            if name.is_empty() {
                continue;
            }
            rows.push(SplatDataRow {
                water_ext: ext_cap5(&cell(&doc, water_col, r)),
                sound_ext: ext_cap5(&cell(&doc, sound_col, r)),
                name,
            });
        }
        Ok(Self { rows })
    }

    /// 行数。
    pub fn len(&self) -> usize {
        self.rows.len()
    }

    /// 空表。
    pub fn is_empty(&self) -> bool {
        self.rows.is_empty()
    }

    /// 行清单（装载序）。
    pub fn rows(&self) -> &[SplatDataRow] {
        &self.rows
    }

    /// 按名取行。
    pub fn row(&self, name: &str) -> Option<&SplatDataRow> {
        self.rows.iter().find(|r| r.name == name)
    }
}

/// FPT 臂头段使能态载体（AUDIO-SPLAT-W 落码；E-0134④ 增补 AUDIO-EV14①③④＋
/// EV16③④）。
///
/// 引擎两件：**臂支旗**＝装载体头段旗 `[ebp-0x44]`，`1 ⟺ FUN_6f76e630({x,y,z})≠0 ∧
/// 可行走覆载高度>贴图 z`（comiss+jbe 站 0x6f76473c/740，≤ 含 NaN/无序→0）；**门
/// 真值**＝`FUN_6f76e7d0`（13B 蹦床，装载体站 0x6f76476b＝消费者全引擎唯一）→
/// `FUN_6f72e520`（格索引−1 早退返 0→商/余分解）→`FUN_6f72e560`（商/余界门→格
/// 记录 rec+0xc 位 2 清〔变体旗〕→rec'+8 低 nibble→[terrain+0xf4] 16B id 表）→
/// `FUN_6f7274a0`（AGILE_TYPE_DATA 类型注册表查询体，fourCC 键）→
/// **[AGILE_TYPE_DATA+0x124] 非零**＝门开（管理对象/句柄域；E-0134④ SPN 支同
/// offset 对合）。头段使能判定＝旗=1 越门直落查询（`0x6f76475a jmp 0x6f764783`
/// 站级钉）；旗=0 臂 FPT 须门开否则零送达返 1；SPL 不检门。产品不挂地形引擎，
/// 两件均由调用方显式供给（接线归 game_client 窗）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FptGate {
    /// 臂支旗 `[ebp-0x44]`（可行走覆载高度>贴图 z；旗=1 越门）。
    pub arm_branch_flag: bool,
    /// 门真值原值＝覆载类型记录 `AGILE_TYPE_DATA` `+0x124` 域（管理对象/句柄域；
    /// 非零＝门开）。
    pub record_mgmt_field: u32,
}

impl FptGate {
    /// 头段使能判定：旗=1 越门；旗=0 须门真值非零（E-0134④ 增补 AUDIO-EV14①③）。
    pub const fn passes(self) -> bool {
        self.arm_branch_flag || self.record_mgmt_field != 0
    }
}

/// SPL/FPT 事件族（分派器 `FUN_6f765130` 魔数臂；FPT 臂头段旗=0 臂另有使能门）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SplatEventKind {
    /// `SPL` 臂。
    Spl,
    /// `FPT` 臂（头段旗=0 臂过 `FUN_6f76e7d0` 使能门；旗=1 越门＝[`FptGate`]）。
    Fpt,
}

/// 一次臂音频切片的产物（门序即枚举序；命中标签交既有 `AudioDirector` 播放入口）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SplatAudioOutcome<'a> {
    /// 命中：AnimLookups 标签（如 AWBS→"BigWaterStep"）。
    Label(&'a str),
    /// FPT 使能门关（头段旗=0 臂 `FUN_6f76e7d0` 门关＝[`FptGate::record_mgmt_field`]
    /// 为 0）→引擎零送达**返 1**（站 0x6f764aac mov eax,1，E-0134④ 增补 AUDIO-EV14①；
    /// 与 [`SplatAudioOutcome::NodeNotReady`]〔`+0x3c` 未就绪返 0〕两出口分立）。
    FptGateClosed,
    /// 注册表查询 miss（惰建早退/异名/同名异串哈希碰撞〔双门拒，增补㉑① V10〕；
    /// `FUN_6f76a410` 返 0）。
    NoNode,
    /// 节点未就绪（`+0x3c==0`→臂返 0；缺省支节点即此形＝负缓存可观测出口〔注册后
    /// 二问恒命中即此返＝增补㉔② D1，AUDIO-W15 注记〕）。
    NodeNotReady,
    /// 音频扩展缺席（ext2 首 4 字节=="NULL"→零调用解析器）。
    SoundExtNull,
    /// 解析器首字类别门拒（`'A'` 需位字 bit7 等；执行台「位字 0x7f→AWBS 拒」）。
    ParserGateRejected,
    /// AnimLookups 表外码（调而未送达；执行台 INIT 形）。
    UnknownCode,
}

/// SPL/FPT 臂音频切片（`FUN_6f7646d0` 尾消费面：查询→就绪门→"NULL" 门→首字门→查表）。
///
/// **头段使能判定（AUDIO-SPLAT-W 落码；E-0134④ 增补 AUDIO-EV14①③ 站级）**：旗=1
/// 臂 `0x6f76475a jmp 0x6f764783` 直落查询＝**越门**；旗=0 臂 FPT 须过 `FUN_6f76e7d0`
/// 门（站 0x6f76476b，查询前）门关退出＝零送达返 1（站 0x6f764aac）；SPL 不检门——
/// [`FptGate`] 以臂支旗＋门真值二件承载该判定。
///
/// **Water 标签递归作名面＝未承载登记**（增补㉔②，AUDIO-W15 注记级零行为）：引擎
/// 臂尾就绪后另有臂支旗门（`[ebp-0x44]`，行级触发条件已定谳＝可行走覆载高度>贴图
/// z〔E-0134④ 增补 AUDIO-EV14①；NaN/无序→0〕）→ext1 空检→**查询#2＝Water 标签
/// （ext1）作名**→parser#2→`+0x3c` 门#2→几何→"NULL" 门→送达（ext2 从不作名查询；
/// 缺省 ext 字面值可经标签递归成为注册名＝D5/D6——语料可达面 Water="NULL"×2
/// FWR0/FWR1、SUCK 不可达＝增补㉔③）。本实现止于首查节点 ext2 判读（二查承接的
/// 递归查询域/臂尾几何面仍未取证不造；臂支旗输入已由 [`FptGate`] 承载）＝登记零
/// 承载零行为；臂流接线归 game_client 接线窗。
///
/// 入参：注册表、AnimLookups 表、事件族、**已裁贴花名**（分派器产物）、显式类别位字
/// （`DAT_6fb694a4`）、FPT 臂头段使能态（[`FptGate`]＝臂支旗〔可行走覆载高度>贴图 z〕
/// ＋门真值〔覆载类型记录 `AGILE_TYPE_DATA` `+0x124` 域，非零＝开〕；两件均由地形域
/// 调用方显式供给）。**三门分立**：解析器首字门复用 [`parser_gate_open`]；b890 通道
/// 门与播放总门归 `animlookups::channel_gate`／`AudioDirector`（不合并）。装载期
/// **不调用**（禁止遍播贴花音）。
pub fn splat_audio_label<'a>(
    registry: &'a SplatKeysRegistry,
    table: &'a AnimLookups,
    kind: SplatEventKind,
    decal_name: &str,
    word: u32,
    fpt_gate: FptGate,
) -> SplatAudioOutcome<'a> {
    // 头段使能判定（站序 0x6f76476b < 0x6f764783 push esi＝查询前；旗=1 越门＝
    // [`FptGate::passes`]；SPL 不进此门）。
    if kind == SplatEventKind::Fpt && !fpt_gate.passes() {
        return SplatAudioOutcome::FptGateClosed;
    }
    let Some(node) = registry.query(decal_name) else {
        return SplatAudioOutcome::NoNode;
    };
    if node.record == 0 {
        return SplatAudioOutcome::NodeNotReady;
    }
    if sound_ext_is_null(&node.ext2) {
        return SplatAudioOutcome::SoundExtNull;
    }
    let code = node.ext2.as_bytes();
    let first = code.first().copied().unwrap_or(b'\0');
    if !parser_gate_open(first, word) {
        return SplatAudioOutcome::ParserGateRejected;
    }
    let code = &node.ext2;
    match table.lookup(code) {
        Some(label) => SplatAudioOutcome::Label(label),
        None => SplatAudioOutcome::UnknownCode,
    }
}
