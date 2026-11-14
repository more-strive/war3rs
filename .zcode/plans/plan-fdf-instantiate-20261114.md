# P0 UI 定义装载→运行时 FrameTree 证据闭合刀（fdf::instantiate）

班次：2026-11-14，本窗。目标二进制：Game.dll `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`（测试内钉值断言沿 fdf_tree_e0116 先例）。

## 任务

把已闭合的静态证据链组装成可验证的装载管线模型：FDF 文档集 → 装载顺序（boot/会话/文件/语句）→ 工厂路由（主表/派生兜底/包装三通道）→ 运行时帧（FrameArena）→ 属性环字段写入 → Layer/Texture/Text/SetPoint 四条运行期消费路径。纯消费零新 REA job。

## 查库结论（命中既有证据，不重复取证）

- E-0019（帧创建管线闭合）：管线总图 .fdf→词法→Frame 语句 intern 类型名→DAT_6fbb9094 查工厂→帧对象→属性处理器写入；六未决全闭（E-0062/0052/0027/0053/0030/0085/0088）。**本刀=该管线的产品化消费**。
- E-0173（GLUE 变体）：boot FUN_6f0280e0@0x6f028260→FUN_6f066bb0（首调 FUN_6f07a930 主表 33→7 派生记录）；派发 FUN_6f07a990 三轮（主表→派生兜底=基型工厂建 IFD、type id=基型→unrecognized）；位域门 0x2→IFD+0x100 装 Glue 工厂；事实④ 派生表 boot 一次、会话头 FUN_6f066590 幂等重建主表先于逐文件 FUN_6f066980。产品面=VariantRegistry（variant_targets.rs）。
- E-0225（工厂机制面）：33 工厂零直调唯一被调=FUN_6f078a00 槽读；+0x48 掩码=构造链逐级 OR own 位（TYPE_CTOR_ROWS）；包装桥接 FUN_6f090750 三通道（GLUE 换装短路→具名模板 FUN_6f092050〔写入侧未证〕→DAT_6fb66230 默认表；真无默认包装=BASE/CONTROL/SIMPLEMESSAGEFRAME）；属性守卫 FUN_6f078700（valB=可重复旗标/seen 位图/fa10 错误面）；bit==32 别名位 0。产品面=factory_targets.rs（resolve_wrap/row_mask/compat_gate/AttrRowCopy/wrapper_at）。
- E-0168（文本链）：Layer 块体 FUN_6f07c640 case 0x1dd UseString/0x1dc UseTexture→scope 查（'/'绝对｜「域/名」复合+父域上爬 FUN_6f078ea0/78ff0）→逐层数组（贴图 this+0x88+layer*0x10 计数+0x8c、字符串 this+0xd8+layer*0x10 计数+0xdc；层号 this+0x74 块首 FUN_6f075c60 写 0..4）；String 语句自动入层（FUN_6f074540，+0x24 非零才推）；装配期 FUN_6f0961f0 逐层遍历（贴图 FUN_6f096610、字符串 FUN_6f095df0 置渲染文本→FUN_6f0c1020 CSimpleRender.cpp:0x1b9）；CTextFrame 创建包装 FUN_6f0a9560（E-0052 未决③ TEXT 项闭合）；装配走查器 FUN_6f095a50（0x6f95a4a0[+0x2c] 分发）。
- E-0085 事实②（四语句块文法）：Layer 值=INT 0..4 | BACKGROUND=0/ARTWORK=2/ARTWORK_OVERLAY=3/HIGHLIGHT=4（产品面=value.rs layer_named/layer_int；语料=引号串承载，e0097④ 值 token 互证）；Layer 块内 Texture/String 直接复用属性处理器 74f80/74540；纹理条目 scope 命中引用复用/未中新对象。
- E-0085 事实④+E-0100（字段写面）：MASK_FACES/MASK_SETTERS（58 setter，attr 字段=「属性名（tN 0xVA…）」格式）；Width/Height 双 setter 归属未逐体=按 Ambiguous 承载不写值。
- E-0073/E-0079/E-0103（属性派发/名/读法族）：ATTR_ENTRIES 170（bit/token/handler/valB/valC）+attr_entries_for_mask（mask&1<<(bit&31) 过滤）+ATTR_TOKEN_NAMES 154 名。
- E-0027/E-0053/E-0088（INHERITS 施加序）：施加先于宿主块属性→同名宿主胜（fdf::apply 已产品化；TreeCompiler.build 产出施加后定义树）。
- E-0222 事实③（SetPoint 写方）：bd8a0 槽=from、锚 id=to、y 零翻转、同 from 后写者胜；施加方四体 FUN_6f095b20/095df0/0964a0/096610（0x1c 节点）；名解析 FUN_6f094fb0 miss=「Error, cannot find frame "%s" to bind point to!」；四层作用域链未决②=Pending。
- E-0116（定义树）：「FDF→帧对象桥接」沿留未决（本刀收口）；cframe/build.rs 既有最薄桥（CFrame 基线双表+Layer 折叠）→本刀升级为工厂路由+属性写+四消费路径，Layer 折叠让位 Layer 语义。

## 证据契约（落点 crates/war3/src/fdf/instantiate.rs + instantiate/{attrs,scope}.rs；测试 tests/fdf_instantiate_e0019.rs）

1. **装载顺序**（E-0173①②④+E-0062）：journal 全序=Boot（主表 33 注册+7 派生建入）→Session（主表幂等重建，派生表不动）→逐帧 Route→FrameNew→属性环。Frame 语句序（FUN_6f07c2b0）：intern 类型名→派发建帧→INHERITS（施加先于属性）→属性环。
2. **工厂路由+包装桥接**（E-0225②③④+E-0173③⑤）：主表命中 type_id=槽位；GLUE 变体=派生兜底基型工厂、type_id=基型、基型掩码位 0x2→Glue 工厂装 IFD+0x100（位 0x8000000→+0x12c 恒 0）；包装=Installed 短路→具名模板（写入侧未证=恒 miss+Pending）→DAT_6fb66230[id]；真无默认包装三型→NoDefaultWrapper（def 作模板；SMF 创建路径未闭=Pending）。
3. **属性环字段写入**（E-0073/0079/0225⑥⑦/0085④）：施加后条目声明序逐属性：名→token→ATTR_ENTRIES 谱系门（row_mask&1<<(bit&31)）→AttrRowCopy 重复守卫（valB=1 允重复〔SetPoint 族〕/违例=fa10 错误面事件）→MaskSetter 匹配（attr 前缀）→ObjectFields 写入（旗标 |= + 值槽直存；Width/Height 双归属=Ambiguous 只记不写；值定型经 value 文法）。未过谱系门=FilteredBySpectrum 事件（原版=建表器不收录+unknown keyword 警告面）。
4. **Layer/Texture/Text 消费**（E-0168①+0085②）：Layer 块→layer_named/layer_int 定层（0..4）写帧 layer 值；UseTexture/UseString→ScopeRegistry 查（绝对/复合+父域上爬〔上爬粒度未逐体=Pending〕）→逐层数组 push；具名 String 元素=scope 登记+自动入层；嵌套 Texture=File 属性+具名登记；装配 assemble() 逐层 0..4 遍历→贴图 FUN_6f096610/字符串 FUN_6f095df0 消费事件（贴图施加字段写未证=Pending 只记事件；字符串消费=TextApplied+resolved 值）。
5. **SetPoint 消费**（E-0222③）：layout.points→SlotQuadEval::from_layout_inputs（from 槽写入/同 from 后写者胜已有）；桥接侧锚名→arena.find_child 解析（FUN_6f094fb0 四层链未证=Pending；miss=错误面事件）。
6. **TEXT 型**：包装表[6]=FUN_6f0a9560 CTextFrame 创建包装路由对合；Text 属性→StringDomain resolve→intern setter（+0x1e8）。

## 验收输入/预期（tests/fdf_instantiate_e0019.rs）

- T1 装载序：boot journal（MainTableRegistered+7 VariantAdded）→begin_session（main_reg_count=2、派生表 len 不变）→帧序事件（Route→FrameNew→Attr*）。
- T2 工厂路由：GLUEBUTTON→DerivedFallback base=BUTTON、glue 装入（BUTTON 掩码 0x17 位 0x2）；TEXT→MainHit wrapper=0x6f0a9560；未知名→Unrecognized（ERR_UNRECOGNIZED 面）；BASE→NoDefaultWrapper。
- T3 合成档属性环+字段写：Height/Width（Ambiguous 只记）/Alpha（Backdrop bit8→0x9c 直存）/重复 Width（valB=0）→DuplicateAttr 事件；SetPoint 重复=允许；未过谱系门（SIMPLEFRAME 型收 Backdrop 类属性）→FilteredBySpectrum。
- T4 Layer/UseString：Layer "BACKGROUND"+UseString scope 命中/父域上爬命中/miss=错误面事件+跳过；assemble→TextApplied 含 resolved 值；贴图→TextureApplied（无字段写）。
- T5 SetPoint：from 槽写入+同 from 后写者胜+锚名 miss=错误面事件；命中=SlotQuadEval anchors 对合。
- T6 真档端到端（War3x.mpq MainMenu.fdf 链）：Definitions→TreeCompiler→instantiate→DialogWar3 帧 find_child 命中+Height 字段/子帧 DialogBackdrop 挂树+名字登记。
- T7 TEXT 帧：Text 属性→intern 0x1e8 写入+StringDomain 解析值。

## 红线

静态解析≠原版运行期行为（vt 双表=基线承载，派生类 vt 值未证不猜）；未证字段 Pending 显式；新对象回指证据 VA/资源字段；不做视觉猜测。不触他窗在途文件（objdb/render/script_runtime/stream_vm）。

## 落码清单（2026-11-14 收刀）

- `crates/war3/src/fdf/instantiate.rs`（+`instantiate/attrs.rs`、`instantiate/scope.rs`）新模块；`fdf/mod.rs` 注册一行。
- `crates/war3/src/fdf/apply.rs`：UseTexture/UseString 免同名合并（E-0168① 逐条 push 语义，SetPoint 先例同款；消费期发现，回归复验绿）。
- `crates/war3/tests/fdf_instantiate_e0019.rs`：8 测（T1 装载序/T2 工厂路由+包装/T3 属性环+字段写+守卫单元面+谱系门/T4 Layer+scope+装配序/T5 SetPoint 后写者胜+锚名两面/T6 真档 MainMenuFrame 端到端/T7 TEXT intern/T8 模板元素登记+自动入层）。
- 登记：e0019.md 消费注记（主）+e0168/e0116/e0173/e0225/e0222 五档追加；EVIDENCE E-0019 开发列（32 字）；TRACKS TR-FDF 刀行。

## 验证结果（冻结 worktree D:/Temp/fdfinst_frozen，HEAD f167bbf2+本刀文件单变量；主树多窗在途 window/loader/mpq 破编译不代修）

- fdf_instantiate_e0019 **8/8**；
- 回归（apply 触及）：fdf_apply_e0053 2/2+fdf_tree_e0116 2/2+fdf_e0010 7/7+fdf_factory_e0225 11/11+fdf_variant_e0173 5/5；
- 回归（同域广面）：fdf_value 6/6+fdf_fields 7/7+fdf_native 4/4+fdf_registry 1/1+framedef_{e0065,e0073,e0079,e0103} 3/1/4/7+frametype 6/6+fdf_dfa 5/5+fdf_frontend 5/5+fdf_inherits 7/7；
- lib 单测 169/169；evidence_index_format 5/5（登记后文档）；
- cargo check -p war3 --all-targets 本刀文件零警告（余警=基线族在档）；rustfmt 六文件 clean；
- 全量 cargo test --workspace --no-fail-fast（冻结树）：154 ok 套件，红集=baseline_corpus_audit（e0130 在档白名单）+render_e0135×3+game_host_chain×2（两族均 WARP 环境面 AdapterUnavailable）；**WARP 配方（PATH 剥 Windows Kits）复跑 game_host 5/5+render_e0135 8/8 全绿——零新红**。

## 沿留（移交）

守卫/同名合并分层裁定（归 fdf::apply 归属窗）；Width/Height 双 setter 逐名归属；this+0x74 初始值；装配锚点/逐层交错序；贴图施加字段写面；scope 域身份源串；RCString 句柄池；具名模板通道写入侧。
