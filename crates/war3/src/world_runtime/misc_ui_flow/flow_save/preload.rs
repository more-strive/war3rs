//! 对局流程·预载（条目转义/末值/生成脚本/落盘与 PreloadState；2026-12-11 自 `flow_save.rs` 外移）。

use super::*;

/// `PreloadGenEnd` 条目转义（写支 `FUN_6f2124e0` 转义内环字节转录，E-0221 摘要 S16）：
/// 源界 `min(len, [`[`PRELOAD_ENTRY_SRC_CAP`]`])`；目的位 `>`[`PRELOAD_ENTRY_DEST_GUARD`]`
/// 停（可完成终止于 0x103 的转义对）；唯一转义种类 `\`→`\\`。
pub fn escape_preload_entry(src: &[u8]) -> Vec<u8> {
    let limit = src.len().min(PRELOAD_ENTRY_SRC_CAP);
    let mut out = Vec::with_capacity(PRELOAD_ENTRY_SRC_CAP);
    let mut dest = 0usize;
    for &b in &src[..limit] {
        if dest > PRELOAD_ENTRY_DEST_GUARD {
            break;
        }
        out.push(b);
        dest += 1;
        if b == b'\\' {
            out.push(b'\\');
            dest += 1;
        }
    }
    out
}

/// `PreloadGenEnd` 尾行数值链（2026-12-07 消费窗字节定谳）。
///
/// 机械链（Game.dll 本窗零桥反汇编，与 E-0221 探针断言交叉）：
/// - conv `0x6f1550b0`：`A = t + [`[`PRELOAD_END_EPOCH_BIAS`]`]`（64 位无溢出），
///   conv(t) = `A × [`[`PRELOAD_END_TICK_SCALE`]`]`；
/// - `FUN_6f216050`：`diff = conv(now) − conv(start)`（偏置在差中精确相消）→
///   `_aulldiv` **无符号** ÷ 10^7 → 商低 dword（`0x6f212644` 存 EAX）；
/// - writer 管线 `0x6f212858..`：`cvtdq2pd → addsd [`[`PRELOAD_END_U32_FIX`]` 修正]
///   → cvtpd2ps → divss [`[`PRELOAD_END_SCALE`]`=1000.0f] → cvtps2pd`。
///
/// ×10^7 与 ÷10^7 相消 ⇒ 商 = `now − start` 恰好还原，**写入值 = u32(毫秒差) ÷ 1000
/// ＝经过秒数**。E-0221 摘要 S14「u32(d×10^7)/1000」为漏除 ÷10^7 的误建模（勘误
/// 候选①归取证窗复核）；回绕形状（now < start，无符号除负差）由本函数逐字节复现。
pub fn preload_end_value(now_tick: u32, start_tick: u32) -> f64 {
    let conv = |t: u32| {
        ((t as u64).wrapping_add(PRELOAD_END_EPOCH_BIAS)).wrapping_mul(PRELOAD_END_TICK_SCALE)
    };
    let diff = conv(now_tick).wrapping_sub(conv(start_tick));
    let eax = (diff / PRELOAD_END_TICK_SCALE) as u32;
    let signed = eax as i32;
    let mut v = signed as f64; // cvtdq2pd
    if signed < 0 {
        v += PRELOAD_END_U32_FIX; // addsd 修正表（[0x6f9517c0] = {0.0, 2^32}）
    }
    let scaled = v as f32; // cvtpd2ps
    let divided = scaled / PRELOAD_END_SCALE; // divss [0x6f95668c] = 1000.0f
    divided as f64 // cvtps2pd（vsprintf 变参）
}

/// 尾行数值格式化（MSVC `vsprintf "%.01f"`＝precision 1；E-0221 摘要 S5 字节）。
///
/// 未决：二进制精确 x.x5 tie 的舍入方向（MSVCR120 half-away vs half-even）未对拍
/// ——非 tie 向量已全覆盖，tie 方向归真机（交接任务记录未决 2）。
fn format_preload_end_value(value: f64) -> String {
    format!("{:.1}", value)
}

/// `PreloadGenEnd` 完整文件字节（E-0221 2026-12-07 增补＝摘要 S5 组成；条目序＝
/// `PreloadState::requests` 入队 FIFO 原样；空表照写骨架）。
///
/// 逐写模型＝Storm!548「格式文本＋通道 CRLF」：
/// 头行（串内 LF＋CRLF）｜逐条（转义后条目＋CRLF）｜PreloadEnd 行（＋CRLF）｜
/// 收尾行（串内三 LF＋CRLF）。
pub fn build_preload_gen_script(entries: &[&str], end_value: f64) -> String {
    let (item_head, item_tail) = PRELOAD_GEN_ITEM_FMT
        .split_once("%s")
        .expect("条目格式串含 %s 占位（0x6f970d04）");
    let mut out = String::from(PRELOAD_GEN_HEADER);
    out.push_str(PRELOAD_GEN_CHANNEL_EOL);
    for entry in entries {
        out.push_str(item_head);
        // 转义环按字节产 ASCII/原字节；`Preload` 实参为 JASS 串（UTF-8），逐字节
        // 透传与原版逐字节strcpy/写语义一致。
        out.push_str(&String::from_utf8_lossy(&escape_preload_entry(
            entry.as_bytes(),
        )));
        out.push_str(item_tail);
        out.push_str(PRELOAD_GEN_CHANNEL_EOL);
    }
    out.push_str(&PRELOAD_GEN_END_FMT.replace("%.01f", &format_preload_end_value(end_value)));
    out.push_str(PRELOAD_GEN_CHANNEL_EOL);
    out.push_str(PRELOAD_GEN_FOOTER);
    out.push_str(PRELOAD_GEN_CHANNEL_EOL);
    out
}

/// `PreloadGenEnd` 落盘的产品安全边界拒或盘面 I/O 失败。
#[derive(Debug)]
pub enum PreloadGenWriteError {
    /// 产品安全边界拒（[`preload_gen_path_ok`] 未过；不落盘）。
    PathEscape,
    /// 盘面 I/O 失败（原版对应惰性开盘失败→黑洞态形状：写弃、档不建）。
    Io(std::io::Error),
}

/// 产品安全边界（**显式登记，非原版行为**）：复用 `0x6f1e2580` 检查器
/// （[`path_is_safe`]，拒 `..`/`:`）＋ 起始分隔符拒（根相对/UNC 逃逸）。
///
/// 原版透传面（Storm `0x150297b0`：盘符/含反斜杠→CWD 相对、缺省 exe 目录前缀）
/// 允许任意路径成分——其动态半边＝运行期沿留（U-M3）；产品不越界落盘，透传语义
/// 在 `gen_filename` 原样保留（重放登记项）。
pub fn preload_gen_path_ok(filename: &str) -> bool {
    path_is_safe(filename) && !filename.starts_with('\\') && !filename.starts_with('/')
}

/// `PreloadGenEnd` 宿主落盘交界（Storm!542 建档→548 缓冲写→545 flush→541 关档的
/// 产品面）：目标＝`dir.join(filename)`，`std::fs::write` 清零重写已有文件
/// （CreateFileA `CREATE_ALWAYS` 截断同面）。
///
/// **目标根由宿主显式给定**（生产接线点＝预载输出目录；不接原版 exe 目录/CWD——
/// U-M3 动态半边运行期沿留）。测试用受控临时目录，不触原版安装目录。
pub fn write_preload_gen_file(
    dir: &Path,
    filename: &str,
    contents: &str,
) -> Result<usize, PreloadGenWriteError> {
    if !preload_gen_path_ok(filename) {
        return Err(PreloadGenWriteError::PathEscape);
    }
    std::fs::write(dir.join(filename), contents.as_bytes()).map_err(PreloadGenWriteError::Io)?;
    Ok(contents.len())
}

/// 预载域（`CPreloadManager` 内存队列＋`PreloadFiles` 生成——AddRequest FIFO/
/// 查重与写支字节按 E-0221 事实③＋2026-12-07 增补落码）。
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PreloadState {
    /// 管理器请求队列（AddRequest FIFO 序，大小写敏感内容查重命中不入队）。
    /// 两条入队通道：JASS `Preload` native（后缀门过者入队，E-0328 §5.3）与
    /// Storm!268 开档成功回调（**无后缀门**——S5 样例 `.w3m` 条目即此通道；
    /// 回调面产品未接＝登记未决，直入本模型面承载该通道条目）。
    pub requests: Vec<String>,
    /// 被 `Preload` 后缀门拒绝的路径数。
    pub rejected: u32,
    /// 预载管理器超时槽 `[mgr+0x10]`（ms）的最近一次写入——`PreloadStart`（立即数
    /// `0x3a98`）、`PreloadEnd`、`PreloadEndEx`（`0`）**写同一槽，后写覆盖**（读盘
    /// `0x6f1f2183`/`0x6f1f207a`/`0x6f1f20ad` 三处均 `mov [reg+0x10], …`；E-0328 增补一
    /// 静态摘录 S3-b）。M2-W 首版拆成两字段，已并为单一真相。
    pub timeout_ms: Option<i32>,
    /// `PreloadRefresh` 向公共尾传的 `4`。
    pub refresh_passed: Option<i32>,
    /// AddRequest 查重命中跳过数（intern 等值→Storm!508 大小写敏感内容等值；
    /// 命中整条跳过、序不变——E-0221 事实③/摘要 S17）。
    pub gen_dedup_skips: u32,
    /// 空名两道门早退数（`0x6f1f211e`/`0x6f1f2122`；盘面零动作——native 返回面
    /// 观察点）。
    pub gen_empty_name_rejects: u32,
    /// `[mgr+0xC]`：`PreloadGenStart` 存的 GetTickCount 读数（`0x6f1f2148` 取时站；
    /// 0 初值＝「End 无 Start」确定性形状——写支数值=now/1000）。
    pub gen_start_tick: u32,
    /// `PreloadGenEnd(filename)` 生成的完整文件字节（宿主落盘接口
    /// [`write_preload_gen_file`] 的输入；E-0221 2026-12-07 增补 S5 组成）。
    pub generated_script: Option<String>,
    /// `PreloadGenEnd` 文件名实参（原样——原版透传面的重放登记项）。
    pub gen_filename: Option<String>,
}

impl PreloadState {
    /// `Preload(path)`：按后缀分流（`.mdx`/`.mdl` 与 `.blp`/`.tga`）后入队；
    /// 查重命中（大小写敏感内容等值）跳过不入队（`gen_dedup_skips` 计数）。
    ///
    /// 返回值＝后缀门结果（AddRequest 返回值语义未取证——沿留任务记录未决 8）。
    pub fn preload(&mut self, path: &str) -> bool {
        let lower = path.to_ascii_lowercase();
        let known = lower.ends_with(".mdx")
            || lower.ends_with(".mdl")
            || lower.ends_with(".blp")
            || lower.ends_with(".tga");
        if known {
            if self.requests.iter().any(|r| r == path) {
                self.gen_dedup_skips += 1;
            } else {
                self.requests.push(path.to_string());
            }
        } else {
            self.rejected += 1;
        }
        known
    }

    /// `PreloadStart`：`[mgr+0x10] = 0x3a98`（立即数，15000 ms）。
    pub fn preload_start(&mut self) {
        self.timeout_ms = Some(PRELOAD_DEFAULT_TIMEOUT_MS);
    }

    /// `PreloadEnd(timeout)`：`[mgr+0x10] = 0x6f7712e0(timeout * 1000.0f)`（E-0328
    /// 增补一：`0x6f1f2069` 起 `mulss [0x6f95668c]`——**SSE IEEE 乘法**，再经
    /// [`crt_float_to_u32_bits`]；不走软浮点。真字节 `PRE-01..11`：`0.029f → 29`、
    /// `3.3f → 3300`，截断式软浮点乘会各少 1——M2-W 首版建模有误，已按真字节改正）。
    pub fn preload_end(&mut self, timeout_sec: f32) {
        self.timeout_ms = Some(crt_float_to_u32_bits(timeout_sec * PRELOAD_END_SCALE) as i32);
    }

    /// `PreloadEndEx`：`[mgr+0x10] = 0`（立即数）后迭代收尾。
    pub fn preload_end_ex(&mut self) {
        self.timeout_ms = Some(0);
    }

    /// `PreloadRefresh`：传 `4`。
    pub fn preload_refresh(&mut self) {
        self.refresh_passed = Some(4);
    }

    /// `PreloadGenClear`：清请求列表（原版 clear 无尾指针复位=沿留任务记录未决 5；
    /// Vec 模型不复现悬挂）。
    pub fn preload_gen_clear(&mut self) {
        self.requests.clear();
    }

    /// `PreloadGenStart`：取时站存 `[mgr+0xC]`（`0x6f1f2148` GetTickCount→
    /// `mov [esi+0xc]`；`now_tick`＝`TickExecCore::set_preload_clock_ms` 注入钟）。
    pub fn preload_gen_start(&mut self, now_tick: u32) {
        self.gen_start_tick = now_tick;
    }

    /// `PreloadGenEnd(filename)`（`0x6f1f2110`＋写支 `FUN_6f2124e0`）：空名两道门
    /// 早退（不建文件不写）；否则按 [`build_preload_gen_script`] 生成完整文件字节
    /// （`now_tick`＝写支取时站 `0x6f212632` 的注入钟读数）。
    ///
    /// 机械序注记：空名门先于写支取时站——空名早退不消费 `now_tick`。
    /// 落盘本身归宿主 [`write_preload_gen_file`]（交界不含盘面）。
    pub fn preload_gen_end(&mut self, filename: &str, now_tick: u32) {
        if filename.is_empty() {
            self.gen_empty_name_rejects += 1;
            return;
        }
        let value = preload_end_value(now_tick, self.gen_start_tick);
        let entries: Vec<&str> = self.requests.iter().map(String::as_str).collect();
        self.generated_script = Some(build_preload_gen_script(&entries, value));
        self.gen_filename = Some(filename.to_string());
    }
}
