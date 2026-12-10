# RENDER-TXUP-W：纹理上传输入校验与回归刀（E-0135 批次 b，2026-12-10）

## 目标

`render/quad.rs::upload_rgba8_mips`（mip 行布局+上传）现有实现无输入校验：短行切片、
载荷长度不符、非连续/越界层号、尺寸乘法溢出等坏输入死于偶发性 panic（切片越界 /
wgpu 验证 panic）或静默错帧（空链、超长载荷、次级尺寸错）。本刀用自造 RGBA8 字节
复现坏输入失效模式，把校验放进实际上传路径（**创建 GPU 资源之前**），沿用项目
`*Error` 结构化错误风格；同时按 E-0186 把「BLP 文件位布局 → GL 暂存字节 → 当前
WGPU 载荷」三口径写清（**维持现有像素转换契约**，`rgba8_payload` 位复制扩展不动）。

## 证据 ID 与依赖（纯消费，零新 REA job、零 War3.exe、零 attach、零视觉模型）

- E-0135（`docs/evidence/e0135.md`）：S1 契约——映射表 6（mip 链「BLP 头 mip 表
  实有级全传，上限=1+floor(log2(max(w,h)))=FUN_6f7bea60」）、`upload_rgba8_mips`
  256B 行对齐重排、wgpu 30 API 面。
- E-0112（`docs/evidence/e0112.md`）：行变换 FUN_6f0eb9b0 体（32bpp BGRA→RGBA；
  16bpp 支路 nibble 重排）、mip 数 FUN_6f7bea60=floor(log2(max))+1、GL_RGBA
  0x1908+UNSIGNED_BYTE 0x1401 暂存口径。raw：
  `evidence/raw/out-20261111075618-e111a-blp-tail-8fmc.json`（本窗已解析
  `content[].text`+`structuredContent.normalized_result`，items 2/2 succeeded，
  subject=Game.dll sha256 `e04d1716…7b09d0c3a` 与 EVIDENCE 基准身份一致）。
- E-0186（`docs/evidence/e0186.md`）：16bpp 逐位 unpack——每 nibble×0x10 落各字节
  高位半（低半字节恒 0）；零桥字节 dump `evidence/summaries/e0185-etc-zero.txt` §G1
  （FUN_6f0eb9b0 头 0x90 字节在档，32bpp 字节锚 `0f b6 51 03/0f b6 01/c1 e2 08/0b d0/
  83 c1 04/89 16` 本窗复读吻合）。其「开发面注记」（2026-12-10 DEVCOL-WB）明示
  「是否改产品展开式归渲染线归属窗对账」——本窗裁决＝**维持现有位复制契约**（用户令），
  三口径写进 `render/texture.rs` 模块文档。
- E-0057（`docs/evidence/e0057.md`）：文件位布局权威——tag3 `R5<<10|G5<<5|B5`
  （α=8 时 bit15=α.bit7）、tag4 `A4<<12|R4<<8|G4<<4|B4`（A 来自 α 平面 `α>>4`）、
  tag5 `R5<<11|G6<<5|B5`；段长公式 `mip_w×mip_h×(α=8?2:1)`。
- E-0046/E-0051（引用）：GL 内部格式 LUT/解码三形态（消费不重证）。

### E-0186 机械对拍（本窗完成，登记备档）

按「手抄公式须机械对拍」纪律对 raw pseudocode 逐项转录展开
（`normalized_result.items[0].pseudocode`，16bpp 支路）：
`dst = (n15<<4)<<24 | (n3<<4)<<16 | (n7<<4)<<8 | (n11<<4)`，
即 **dst 字节 = [n11<<4, n7<<4, n3<<4, n15<<4]**（nX=u16 第 X 位起 nibble）。
以 E-0057 tag4 布局 n15=A/n11=R/n7=G/n3=B 代入 → **[R<<4, G<<4, B<<4, A<<4]**＝
RGBA 8888 暂存（低半零），与 32bpp 支路输出 [R,G,B,A] 同构，配
GL_RGBA+UNSIGNED_BYTE 自洽。E-0186 登记中「源 nibble=[A|B|G|R]」标注与该展开
不匹配（按其布局代出 BGRA 暂存）——**字节道结论 [R<<4,G<<4,B<<4,A<<4] 正确，
源布局标注系手抄勘误**（源应为 A|R|G|B）；属证据档文字勘正面，本窗不改证据档，
留文档窗增补（未决项）。

## 三口径定案（写进 texture.rs 模块文档；像素转换契约维持不变）

1. **文件位布局**（E-0057）：tag3/4/5 u16 位段如上；解码器 `blp::decode_palette_mip`
   转录同构（blp/mod.rs:477 查表 + :491 α 位段）。
2. **GL 暂存字节**（E-0112/E-0186 + 本窗机械对拍）：引擎上传前统一展开 8bit/道
   RGBA 暂存；16bpp 支路＝nibble×0x10（低半零）：0xF→0xF0。
3. **当前 WGPU 载荷**（E-0135 映射表 3–5，本刀维持）：位复制扩展
   rep4=v*0x11 / rep5=v<<3|v>>2 / rep6=v<<2|v>>4：0xF→0xFF。与引擎暂存展开非同式
   ——wgpu 无 RGBA4/RGB5_A1/RGB5 打包格式，位复制=wgpu 侧确定性选择（GL 驱动
   读回行为未证＝E-0135 未决⑥沿留，动态面归 harness）；非本刀改面。

## 调用方盘点与窗口归属（错误传播决策依据）

`upload_rgba8_mips` 生产调用方 4 处＋测试 8 件：
| 调用方 | 域 | 现状 |
|---|---|---|
| `runtime_host/world.rs:182`（present_hud 纹理重传） | 对局线 host 域 | 他域，本窗不动 |
| `bin/game_client/headless.rs:164` | game_client 无头入口 | 他域，本窗不动 |
| `bin/game_client/windowed.rs:391` | game_client 窗口入口 | 他域，本窗不动 |
| `menuflow/window.rs:978`（菜单窗合成纹理缓存） | 菜单线窗呈现 | 菜单线窗在途（runtime.rs 同域他窗改），本窗不动 |
| 测试 8 件（render_e0135/font_pixels_e0235/frameui_e0216/game_hud_render_e0209/game_host_chain_e0212_e0209/render_direct_e0216/frameui_texture_e0223/menu_lmcreate_widgets_e0325） | 各自域 | 他域测试，本窗不动 |

**决策**：写集限 render/texture.rs、render/quad.rs、本域测试——**不改签名**。
`upload_rgba8_mips` 原签名保持（现有调用方全部零改动编译），内部改走统一校验门
（GPU 资源创建前），坏输入从「偶发 panic/静默错帧」变「携带结构化错误的受控 panic
（附 `{e:?}` 诊断）」；新增 `upload_rgba8_mips_checked -> Result<Texture, UploadError>`
为结构化错误传播入口，供上述调用方**归属窗后续迁移**（迁移未决，登记）。
四生产调用方现均传 `[(0, rgba8_payload 产物)]` 单级精确载荷，行为零变化。

## 复现登记（自造字节 → 当前实现实际结局）

临时件 `crates/war3/tests/render_upload_repro_tmp.rs`（收刀删除），WARP
DeviceType::Cpu 门（沿 render_e0135 口径），catch_unwind 逐类记录：

| # | 输入（自造 RGBA8） | 期望（新契约） | 当前实现实际结局 |
|---|---|---|---|
| ① | 8×2 level0 载荷 32B（缺半，行 32B 非 256 对齐→重排分支） | ByteCountMismatch{expected:64,actual:32} | panic「range end index 64 out of range」（切片越界，create_texture 之后） |
| ② | 64×1 载荷 128B（行 256 对齐→直传分支） | ByteCountMismatch{expected:256,actual:128} | wgpu write_texture 验证 panic（缓冲不足） |
| ③ | 8×2 载荷 64+8B 超长 | ByteCountMismatch{expected:64,actual:72} | **静默接受**（超 8B 忽略） |
| ④ | [(0,64B),(2,8B)] 非连续层号 | LevelNotContiguous{expected_level:1,actual_level:2} | wgpu 验证 panic（层 2 越出 2 级纹理；层 1 未写） |
| ⑤ | [(40,4B)] @1×1（越界移位面） | LevelBeyondCap{level:40,cap:1} | debug panic「attempt to shift right with overflow」 |
| ⑥ | 空链 [] | EmptyMipChain | **静默产出** mip_level_count=1 未写纹理 |
| ⑦ | 0×4 零维 | ZeroDimension{width:0,height:4} | wgpu create_texture 验证 panic |
| ⑧ | 0xFFFFFFFF×0xFFFFFFFF（尺寸乘法溢出面） | DimTooLarge | wgpu create_texture 验证 panic——维超限先于循环乘法，`quad.rs` `w*4` 溢出面被遮蔽（实测修订：预期触发点为 create_texture，非乘法 panic） |
| ⑨ | [(0,64B),(1,32B)] 次级尺寸错（L1 应 4×1=16B） | ByteCountMismatch{level:1,expected:16,actual:32} | **静默错帧**（只上传前 16B，无任何错误） |
| ⑩ | [(0,64B),(1,16B),(2,8B)] 合法链（对照） | Ok（mip_level_count=3） | 存活 ✓ |

（实际运行输出见「验证结果」节。）

## 实现范围（写集）

- `crates/war3/src/render/texture.rs`：模块文档三口径段（E-0186 对拍）＋陈旧公式
  注记勘正（`×0x21/×0x41` 系 e0135 已勘误旧稿残留，实际代码=移位拼接式）；新增
  校验纯函数 `validate_mip_chain(width,height,mips)`＋`UploadError` 新五型
  （ZeroDimension/EmptyMipChain/LevelNotContiguous/LevelBeyondCap/DimTooLarge；
  长度不符复用 ByteCountMismatch）。像素转换函数零改动。
- `crates/war3/src/render/quad.rs`：`upload_rgba8_mips_checked`（校验→create_texture
  →逐级 write_texture，校验不过不建任何 GPU 资源）；`upload_rgba8_mips` 原签名
  薄壳（走同一校验门，Err→受控 panic 带结构化诊断）。逐级写入路径本身零语义变化
  （256B 对齐/直传两分支保持）。**契约增补**：上传 USAGE 增 `COPY_SRC`
  （TEXTURE_BINDING | COPY_DST | COPY_SRC）——逐级 copy read back 验收需要
  （E-0135 原契约为 TEXTURE_BINDING | COPY_DST；采样/上传语义零变化，登记于此）。
- `crates/war3/tests/render_upload_mips_e0135b.rs`（新，本域定向测试）。
- 删除临时复现件 `render_upload_repro_tmp.rs`（收刀）。

## 验收输入与预期（新契约）

- 纯校验层（无 GPU）：①②③⑤⑥⑦⑧⑨ 各错误型逐条断言（含 256 对齐/非对齐两分支
  的合法载荷通过）；层号连续性、cap=FUN_6f7bea60。
- WARP 层（DeviceType::Cpu 硬门）：非方形多级 mip 链 8×2 三级（行非对齐分支）与
  64×2 两级（行 256 对齐分支）逐级 copy read back 逐字节对拍（自造字节每级独立
  图案）；checked 路径坏输入返回 Err 且不 panic；legacy 壳坏输入受控 panic
  （catch_unwind + 消息含结构化诊断）；合法链对照。
- 同域回归：`render_e0135` 全绿（legacy 签名零变化证明）。

## 未决项

1. E-0186 证据档「源 nibble 布局」文字勘正——归文档窗增补（本窗不改证据档）。
2. 四生产调用方迁移 `upload_rgba8_mips_checked`（结构化错误上浮）——归各归属窗
   （runtime_host/game_client/menuflow），本窗零接触。
3. wgpu 设备级限制（max_texture_dimension 等）失败面仍由 wgpu 验证承载——设备
   相关，不映射进 UploadError（本刀登记口径）。
4. GL 暂存展开与 WGPU 位复制承载的读回差异动态面——E-0135 未决⑥沿留（归 harness）。

## 验证结果

**全量未跑（多窗口令）**；以下均为本窗定向套件实际输出（工具链
`D:\c-migrated`，bash 前置真身 PATH）。

复现实测（临时件对旧实现，`.local/render-upload-e0135b/repro-before.log`）：

```
REPRO[short_row_unaligned] PANIC：range end index 64 out of range for slice of length 32
REPRO[short_row_aligned] PANIC：wgpu error: Validation Error
REPRO[overlong_payload] 无 panic：静默接受（原 64B 之外 8B 被忽略）
REPRO[level_gap] PANIC：wgpu error: Validation Error
REPRO[level_shift_overflow] PANIC：attempt to shift right with overflow
REPRO[empty_chain] 无 panic：静默产出 mip_level_count=1 未写纹理
REPRO[zero_dim] PANIC：wgpu error: Validation Error
REPRO[dim_mult_overflow] PANIC：wgpu error: Validation Error
REPRO[level1_wrong_size] 无 panic：静默接受（只上传前 16B）
REPRO[valid_chain_control] 无 panic：存活 mip_level_count=3
test result: ok. 1 passed; 0 failed（复现件自身捕获断言全过）
```

新契约套件（`cargo test -p war3 --test render_upload_mips_e0135b`，EXIT=0）：

```
test result: ok. 8 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 3.55s
```

同域回归＋消费面回归（EXIT=0）：

```
render_e0135：        test result: ok. 9 passed; 0 failed; … finished in 1.75s
render_direct_e0216： test result: ok. 21 passed; 0 failed; … finished in 1.26s
```

触及面检查：

```
cargo check -p war3 --lib → EXIT=0（校验门落码前后各一遍，终遍
.local/render-upload-e0135b/check-lib-final.log）
rustfmt（工具链真身）三文件过；texture.rs CRLF 保持、quad.rs/新测试件 LF
与改前一致；git diff --check 干净。
```

其他域调用方核对（零改动）：四生产站＋八测试件全部传单级精确载荷
（rgba8_payload/装配缓存三元组），legacy 门对它们行为零变化
（render_direct_e0216 21/21 实证消费面）；逐站扫描记录见本记录
「调用方盘点」节。

## 提交

- 提交前哨兵：`SENTINEL: clean (index == HEAD tree)`。
- `python -I scripts/window_stage.py commit`，只圈本窗四文件：
  `crates/war3/src/render/texture.rs`、`crates/war3/src/render/quad.rs`、
  `crates/war3/tests/render_upload_mips_e0135b.rs`、
  `.zcode/plans/render-upload-guard-e0135b-w.md`。
- 临时复现件 `render_upload_repro_tmp.rs` 已删除（收刀清理，失效模式实测
  输出留存本记录与本目录 repro-before.log）。
- files changed 回读：见 git show --stat 输出（提交后核对无他窗卷入）。
