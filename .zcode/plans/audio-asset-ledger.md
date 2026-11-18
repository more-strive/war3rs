# 音频与资产装载驱动窗台账（w24）

- 领面（2026-11-18）：主域 audio.rs/资产装载域；全库最低撞面窗。
- 起点：①D1 取证（小班 1~2 job）→ ②D1 消费 ∥ ③D3 消费 → ④D2 → ⑤D5 验收。
- DoD：
  - D1 FUN_6f3327a0 拼装体取证（E-0237 沿留/E-0129 绑定声明①）→ audio 消费
  - D2 单位音效变体枚举取证→消费（E-0129 绑定声明②）
  - D3 光标 skin 消费面半条（E-0130 未决⑤ 余七体在库未逐体，消费其已证面）
  - D4 E-0151 运行期=外部阻塞面，只登记不领，不阻塞判停
  - D5 验收：真档语料锚（PeasantDeath 等）解码→池→播放链路 headless 全绿
- 环境基线：主树 68ce72b9；w24 worktree 同基+testdata Junction；CARGO_TARGET_DIR 独立（w24-target）。
- REA：共享桥热（pid 31348，队列 0）；先查库后取证已完成（e0129/e0237/e0265/e0130/e0155/e0157 grep 在案）。

## 轮次记录

### 轮 1：D1+D2 取证班（E-0280+E-0279 挂号，纯取证零写码）

- **让号实录**：音频选择体初拟号 E-0278，本地提交后落 main 前发现 main 已前移（d1987f4a+b865e266）——b865e266=w25「E-0278 melee 闭包残 25 名 native 体级班」认领注记（22:22 落库，晚于我 w24 建窗、早于我落库）。按先认领保号让号，本班改号 **E-0280**；E-0279 无冲突保留。

- 查号：E-0280/E-0279 全库 grep 零命中（主树 docs/+.zcode/+crates/）。
- job（共享热桥 pid 31348，5 job 全成，subject=Game.dll e04d1716… 逐份断言）：
  - e278a：FUN_6f3327a0 体+callers+info+域串邻域 read_bytes。
  - e279a：批 4 体（6f339390/6f6a1200/6f33def0/6f13faa0）+callers×2。
  - e279b：串搜 UnitAckSounds/SoundInfo/.slk（13 命中，.slk 零命中）。
  - e279c：xrefs×4（UnitAckSounds←0x6f988760+0x6fa50dfc；EnvironmentSounds←代码 0x6f32f579）。
  - e279d：resolve×3+主指针数组 read_bytes（0x6f988698 起 59+ 槽）。
  - e279e：FUN_6f32f570（CSoundManagerI.cpp 出土）+FUN_6f3393e0+callers。
  - 查库零重投：6f32da10/6f31f030/6f33ce60 全体自 e129b raw 复读。
- 探针：evidence/parsers/probe_e279_unit_slk.py v1 → summaries/e279-unit-slk.txt（双跑同哈希 41742803…）。
- 定谳要点：
  - **E-0280**：FUN_6f3327a0=变体选择+名解析体（勘误 e0129「拼装体」）——三模式（flags&4 顺序轮转/flags&1 显式索引越界即败/默认随机 hi32(rand×n) 重试≤11 防 repeat）+count1→0+尾序号记忆 +0x70+Ordinal_501(出柄,表[idx],容量) 名解析；callers 恰=6f32da10+6f339670。
  - **E-0279**：单位音效变体数据源=UI\SoundInfo\UnitAckSounds.slk（15 列，1155 行，FileNames 逗号分隔+DirectoryBase 拼全路径；PeasantWhat×4/PeasantReady×1）；主指针数组 0x6f988698（UnitAckSounds=索引 56）；装载族=CSoundManagerI.cpp；死亡音不在 SoundInfo（走单位数据域）。
- 未决新增：E-0280①（da10 +0x70 save/restore asm 两读法）②（Ordinal_501 语义名沿留③）③（旗标文本→位域映射体）；E-0279①..④（同上详情档）。
- 登记：e0278.md/e0279.md+EVIDENCE 索引两行（计数 273→275）+TRACKS TR-AUDIO 挂号+未归线光标半条认领注记；evidence_index_format 5/5。
- 验证：evidence_index_format 5/5（w24-target 独立）；全量 test 未跑（纯取证零码刀，无行为面）。

