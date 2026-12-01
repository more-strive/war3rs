# 世界渲染 W10 窗（纯取证）：设备态机位／差量门／脏重传／0xa0 注册方／块原点+特殊格谓词

- 开工：2026-12-01。窗=主目录（分支 main），开工基点 HEAD=`697b5fcd`==`origin/main`。
- 身份核对：Game.dll sha256 `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`（实测全同）；ImageBase 0x6f000000。
- 纪律：公共记忆 `war3rs-window-common-prompt` 照做；零 REA job、零 War3.exe 启动、零 attach；设备层只到 GL 调用边界，D3D 派生体不逐；不猜 GL 值；读 asm 式子一律 uc_emu32 真实字节对拍后入档；W8/w44⑧ 勘正候选只引用不重裁。

## 目标

闭 E-0300 增补九 I 节「呈现阻塞首项」I2＋连带 I7／I5／Q4：①投影 pass（FUN_6f737500）与回退绘制（FUN_6f737310）设备状态机位与全 GL 站点（glBlendFunc/glTexEnvi*/glDepthMask/glDepthFunc 等）＋pass 前后 diff＋FUN_6f0e3710 正名；②脏后重传→重绘全序（0x6f743e80 时序、FUN_6f742500 与回退门关系）；③0xa0 槽回退对象注册方（引用扫描＋执行链）；④w44⑧ 两声明输入：块原点写方（块+0x38/+0x3c/+0x40/+0x44）＋特殊格谓词 FUN_6f72d060。产物＝e0300.md 增补十。零行为码、零 crates 改动。

## 证据 ID

E-0300（增补九 I 节＝本窗目标；B2/B9/B10/D/I5/I7/J/K 在库复用；增补十＝本窗产出）；E-0106/E-0212（GL in-library，只引用）；E-0303 勘误·事实⑭设备态极性＋CULL 承载契约（在库参考）；E-0298（顶点 X9/Y10/98304 编码，原点复用）。

## 资源/REA 依赖

- 零 REA job（共享桥冷，队列 16-20，不预热/不停止/不另开冷桥）。全程零桥 capstone：`evidence/parsers/zero_disasm_func.py`（真字节线性反汇编）＋`evidence/parsers/uc_emu32.py`（真实字节执行对拍）。
- 对拍脚本：`evidence/parsers/e0300-w10-stateformula.py`（新建，入仓）。
- 摘要：`evidence/summaries/e0300-w10-statetable-probe.txt`（新建，入仓）。
- 表真值 dump：`.local/w10/dump_tables.py`／`dump_floats.py`／`resolve_iat.py`（外部工作区，不入仓）。

## 方法（对拍——按红线）

六条式子全部以 uc_emu32 真实字节重新导出并与手写模型对拍，双跑同哈希 md5 `718b0f997aef09cd8ecd1a122fbd225c`，PASS=9/FAIL=0：
1. 极性 FUN_6f0ea2a0：`effective=base&~record&(1<<bit)`（114688 点）。
2. alpha 参考 FUN_6f0e5200(mode)=ALPHAREF[mode]（8 点）。
3. 脏矩形并集 FUN_6f0e6bc0：零/负面积→全贴图；否则逐分量 min/min/max/max（7 例）。
4. 类号索引 0x6f737382..0x6f73739d：state[classId+6*bit9]/fmt[classId]（12 点，含 fmt push 读 ESP 修正）。
5. 差量门 FUN_6f0eb3c0：needs_apply=(eff_now!=eff_prev)（定例5+随机4000）。
6. 块原点 FUN_6f73d9f0：+0x38=X/+0x3c=Y 自基格 X9/Y10−98304（4 例字节级）。
对拍过程拦下两处本窗手误（脏并集「未置」伪特判、fmt 读 pre-push ESP）——均改模型不改字节，证明真身。

## 关键结论（详见 e0300.md 增补十）

- 设备态：投影＝{Lighting on,Fog on,LEQUAL,DepthMask ON,CULL on,BACK,MODULATE,blend SRC_ALPHA/ONE_MINUS_SRC_ALPHA+GEQUAL(4/255)}；回退 class4＝同但 **DepthMask OFF**（state=0x8）；class2/3/5 另 ALWAYS+Lighting off。glBlendEquation 未导入→恒 ADD。
- 呈现解锁：I2 证据级解除（全 GL 站点 site+条件+枚举名静态闭合）；像素实值归他机 J6。
- FUN_6f0e3710＝材质槽索引器（slot1 A&D 复位白），非「辅助纹理级」（勘正候选入档）。
- I7：回调 0x6f743e80 在 slot0 上传内部懒触发；脏 0x94 贴图 ↔ 回退门 0xa0 槽表正交。
- I5：注册方＝克隆追加 FUN_6f721e40（唯一调用 FUN_6f721fd0 spawn，链 self ctor 0x6f6bd394）。
- Q4：块原点写方＝构造器 FUN_6f73d9f0（基格索引 (rl+1)*(row*4)+col*4）；特殊格谓词 FUN_6f72d060（bit3 直判 + 三谓词或），被 FUN_6f718400 逐格 gate。

## 未决项（有界）

1. 块+0x40/+0x44（z 最小/最大）写方：ctor/5030/构建体均不写，待定位（不影响 node_uv/block_slot_uv）。
2. I5 首模板槽创建 + entity+0x2d0 shadowIndex 赋值（0x6f6bd394 下游）。
3. 运行期 J6（他机配方，本件零执行）：framebuffer 像素、sampled shadow texel 实值、三谓词体内实值、0xa0 注册时序实值。
4. w44⑧ 勘正候选 1/2 只引用不重裁。
5. BLEND_DST[6]=0x2601/[7]=0x800 异常槽，登记不猜。

## 实现范围

零 `crates/` 行为码、零 crates 改动。文件面增量：`docs/evidence/e0300.md`（追加增补十）、`docs/EVIDENCE.md`（E-0300 索引行增补 token）、`docs/TRACKS.md`（w44⑨ 指针+下一刀）、`.zcode/plans/worldrender-parity-ledger.md`（w44⑨ 节）、`evidence/parsers/e0300-w10-stateformula.py`、`evidence/summaries/e0300-w10-statetable-probe.txt`、`.zcode/plans/worldrender-shadowstate-ev-20261201.md`（本件）。

## 提交站

- 收班提交 `62a6b02fb1db`（7 文件，+587/−2）；`window_stage.py commit` 经临时索引，sentinel clean。
- 推送 `697b5fcd..62a6b02f` 落 `origin/main`；远端读数=本地 HEAD=`62a6b02f`，无 W10 残留。

## 验证结果

- 对拍脚本：EXIT=0，PASS=9/FAIL=0，双跑 stdout md5 同 `718b0f997aef09cd8ecd1a122fbd225c`。
- `cargo test --workspace --test evidence_index_format`：**5 passed／0 failed**（EXIT=0）。
- 取证窗未跑全量（`war3rs.ps1 test`）——零行为码，仅索引格式定向套件。

## 撞面

M9（菜单）／B7（对局）与本窗文件面零交集；M9 动 TR-RENDER（前沿①）而本窗动待取证②，句子不同。共享文档 docs/EVIDENCE.md／docs/TRACKS.md 仅本窗增量。
