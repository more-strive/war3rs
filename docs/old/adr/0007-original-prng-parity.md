# ADR-0007：原版 1.26 JASS PRNG 逆向定案与 parity 路线

日期：2026-11-03 ｜ 状态：已接受（算法定案；代码 port 为后续独立刀）

## 背景

第 2.2 刀落地时原版算法未逆向，`interp/rng.rs` 以 splitmix64 占位（模块注释
假设档：换 parity 只动 `next_u64`）。§5.5 挂账「原版算法精确 parity 待逆向
ADR」。parity 的真实下游需求：4.3 原版录像库回归（复现原版随机流必须逐位
同算法）、M5 行为保真。对局种子同步入口 = w3g 录像头 0x1E Random Seed 块
（**勘误 2026-11-03（随 w3g 读取器刀）**：种子实在 **GameStartRecord
（0x19）内的 RandomSeed dword**——0x1E 是 ≤1.02 旧 TimeSlot id，初稿误记；
读取器已落地 `w3replay::w3g::parse_seed`，下文 0x1E 字样按此理解）
（本仓 `w3replay` 尚未解析该块）。

2025-08 社区完成逆向：PyJASSPrng（huntergregal，逆向对象 game.dll
**v1.26.0.6401**——与本仓语料同版本），Hive Workshop 帖附真机输出对拍。
本 ADR 落笔前，本仓按其发布描述**独立重实现并对拍真机金标准通过**（见验证）。

## 定案的算法（parity 基准）

状态两件：`seed_bits: u32`（四字节 b3..b0 打包）＋ `current: u32` 加法累加器。
256 字节常数表 `T`（64×u32 小端，附录 A；**查表按字节偏移，存在非对齐读**）。

```text
Step():
  b3,b2,b1,b0 = seed_bits 的四个字节
  i0 = b3-4   若 <0 则 b3+184      // 四字节各以固定步长递减、负回卷：
  i1 = b2-12  若 <0 则 b2+200      //   字节周期 47 / 53 / 59 / 61（全素数）
  i2 = b1-24  若 <0 则 b1+212      //   原始流总周期 lcm = 8,974,009
  i3 = b0-28  若 <0 则 b0+216
  mix = rotl32(u32le(T[i2..i2+4]), 3)
      ^ rotl32(u32le(T[i1..i1+4]), 2)
      ^ u32le(T[i3..i3+4])
      ^ rotl32(u32le(T[i0..i0+4]), 1)
  current = current + mix   (u32 回绕)
  seed_bits = (i0<<24)|(i1<<16)|(i2<<8)|i3
  return current

SetRandomSeed(s):     // s 取 u32
  seed_bits = (s%61)<<2 | (s%59)<<10 | (s%53)<<18 | (((s/47)*17 + s) & 0x3F)<<26
  current = s
  Step()               // 播种后立即步进一次

GetRandomInt(lo,hi):
  lo==hi → lo
  span = |hi-lo|; raw = Step()
  返回 lo + ((raw as u64 * (span+1) as u64) >> 32)   // 乘法移位取高字

GetRandomReal(lo,hi):  // 全程 WC3 soft-float 位运算（截断不进位、次正规清零、
  width = |hi-lo|（f32_sub 语义）        // 无 NaN/Inf 处理）——纯整数可实现
  |width| < f32(0x3456bf95) ≈ 1.09e-4 → 返回 lo
  u = f32_add(((raw & 0x7FFFFF) | 0x3F800000), -1.0f)    // [0,1)
  返回 f32_add(lo, f32_mult(width, u))                   // 恒加原 lo
```

**与本仓现行为的两处语义差**（port 时修正，现为假设档）：

1. `GetRandomInt` 的 lo>hi：原版**不交换**，返回值落在 [lo, lo+span]，可越过
   hi；本仓现为交换后 [hi, lo]。真图 0 调用点（R1O 等惯用法恒 lo<hi），低风险。
2. `GetRandomReal` 的端点：原版 u ∈ [0,1) 且乘加恒用原 lo——lo>hi 时结果
   对称性同样不对称；本仓现交换 lo/hi。

## 决策

1. **算法定案**：上节即 1.26 原版 JASS RNG 语义，自此为 parity 基准；
   MT19937 传闻证伪（该说法出自 WoW 服务端，无 WC3 侧证据），记录在案。
2. **代码 port 是独立刀**（2.2b，不与本 ADR 混提）：文件面
   `interp/rng.rs` + `interp/rng/tests.rs`。现测试全是性质断言（区间/
   确定性/种子复现），无 splitmix64 金标准值——port 后应全数保绿，另按
   附录 B 金标准加回归锁。换算法动 `next_u64` 与 int/real 映射层，
   域分发与 native 面不动。e2e 行为会漂移（R1O 掷骰值不同 → 兵种/
   观测数变化），`dota_map.rs` 不锁具体数值，port 刀内跑全仓确认。
3. **GetRandomReal 分两档**：port 首刀 real 侧维持 IEEE f32 近似（现状，
   真图 ×68 调用点暂无 bit-exact 需求方）；soft-float 三件套
   （f32_add/sub/mult 截断语义，纯整数位运算，§5.5 天然合规）列为
   可选加强项，4.3 前补齐即可。
4. **种子**：无种子默认保持固定 DEFAULT_SEED 惯例（确定性纪律不变）；
   对局真种子 = 录像头 0x1E 块，**w3replay 增种子解析列为 4.3 前置**
   （宿主喂 `SetRandomSeed` 的通道 rng.rs 已留）。
5. **周期继承**：parity 意味接受原始流周期 8,974,009。真图剖面实测
   RNG 消耗远低于此（第二波时段燃料探针全 native 量级 1.35M），一局
   DotA 不触顶；不做「改良」——改良即失 parity。

## 验证

- 独立重实现（本仓侧，按发布描述逐条转写）对拍真机金标准：
  `SetRandomSeed(12345)` → `GetRandomInt(0,1000000)`×3 =
  **189832 / 638801 / 925099**（真机 DisplayTimedTextToPlayer 输出）——精确一致。
- 常数表三源逐字节吻合：PyJASSPrng（Python）/ Frotty JS（帖内 2020 旧档，
  仅作常数证人——其算法骨架 moduli/查表与 1.26 实测不符）/ Tomotz Lua port。
- port 刀验收 = 金标准进 `rng/tests.rs` 回归锁 + 双实例逐位相同 + 种子
  复现 + 真图 e2e 全绿。

## 来源

- PyJASSPrng（huntergregal，含 GetRandomReal soft-float 实现）：
  https://github.com/huntergregal/PyJASSPrng
- Hive Workshop「JASS Prng Reverse Engineered」（2025-08，真机对拍数据）：
  https://www.hiveworkshop.com/threads/jass-prng-reverse-engineered.364064
  （经 Wayback Machine 存档读取）
- w3g 格式描述（v1.18；GameStartRecord 0x19 内 RandomSeed，§4.10/4.12）：https://gist.github.com/bbcallen/d78c3fe03ede6f08914fde94815843ed

## 附录 A：常数表（64×u32 小端 = 256 字节，game.dll v1.26.0.6401）

> PyJASSPrng 仓库的 CONSTANTS_BYTES 尾部另有 13 字节 ASCII 作者署名
> （"hunter gregal"），**不属于游戏数据**，port 时剔除。

```text
0x9927148e 0x08c7aafd 0x1f3ee6d5 0xda55bbf6 0x6a4aa075 0xff97bde8 0x9fbc9bde 0x46a18a81
0x63e30b6e 0x5d6c7a76 0xca69d388 0x25b947c3 0x3fa2ab83 0xba7c41a6 0x0195ace5 0xc109cf7e
0x717062d9 0x0205db8d 0x54ef8724 0x3037d4c6 0x7bcb1bd0 0xecd8e4b8 0xdcadce49 0xc494a913
0x0dae398f 0x0edd5218 0x85f5fa78 0x6dafd258 0x3b53b2a4 0xbe50a551 0x11f42dfc 0xf1169848
0x663ddf86 0x2f2e445e 0x176b0736 0xb64c298b 0xe75f89e2 0xe121a7cd 0xed65c94d 0x239ceefe
0x04b77d33 0x402a9a9e 0xf35b10b3 0x921c7782 0x571e4e20 0x8c067222 0xfb732c67 0xbf0ac259
0x0cf95c79 0x68121a28 0x42193474 0xf884c0b1 0x9d15f038 0x6f3af260 0x91eb90b4 0x61357f1d
0x5603325a 0x932bc5a3 0x434b0f80 0x3ce0a8f7 0x2664d196 0x4fcc45d7 0xb5e9b0c8 0xea31d600
```

## 附录 B：回归金标准

```text
SetRandomSeed(12345);
GetRandomInt(0, 1000000) → 189832
GetRandomInt(0, 1000000) → 638801
GetRandomInt(0, 1000000) → 925099
```
