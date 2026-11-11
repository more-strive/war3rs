# E-0139 probe v2 — 渲染域四项聚合：模式链/GL 能力分支/分支选择器/adapter 语义 全量摘要
# 输入: evidence/raw/out-*-e139{a..g}-*.json（7 份，共享桥 Ghidra 12.1.4，subject Game.dll e04d1716）
# 输出: evidence/summaries/e0139-chain-sweep.txt（自足：地址/签名/关键伪码摘录/事实/未决）
# 纪律: 解析 content[].text JSON 与 normalized_result；空结果/isError=未取得证据(显式报出)；双跑同哈希。
import json, glob, sys, hashlib, io

sys.stdout = io.TextIOWrapper(sys.stdout.buffer, encoding="utf-8", errors="replace")

RAWS = sorted(glob.glob("evidence/raw/out-*e139[a-g]-*.json"))
OUT = "evidence/summaries/e0139-chain-sweep.txt"

def sha256(path):
    h = hashlib.sha256()
    with open(path, "rb") as f:
        h.update(f.read())
    return h.hexdigest()

def parse(rec):
    res = rec.get("result") or {}
    for c in res.get("content") or []:
        if c.get("type") == "text":
            try:
                return json.loads(c.get("text", ""))
            except Exception:
                return None
    return None

def nr_of(rec):
    p = parse(rec)
    if isinstance(p, dict):
        return p.get("normalized_result")
    return None

def subj_of(rec):
    p = parse(rec)
    if isinstance(p, dict):
        s = ((p.get("subject") or {}).get("digest") or {}).get("sha256")
        return s
    return None

L = []
L.append("# E-0139 渲染域四项聚合——链路全量摘要（probe_e0139_chain.py v2）")
L.append("")
L.append("## 0. 输入与目标锚")
L.append("")
for r in RAWS:
    L.append(f"- raw: {r} sha256 {sha256(r)}")
subj = None
calls_total = 0
recs = []
for r in RAWS:
    d = json.load(open(r, "r", encoding="utf-8"))
    for rec in d.get("results", []):
        recs.append((r, rec))
        if subj is None:
            subj = subj_of(rec)
        calls_total += 1
L.append(f"- 调用总数: {calls_total}；subject: {subj}（Game.dll 基线 e04d1716...0c3a）")
L.append("- 消费锚: E-0011/E-0012/E-0018/E-0022/E-0106（G1 链既有事实）、E-0131 未决④⑤（S0 分支选择器/参数连线）、E-0005/E-0009/E-0032/E-0127（偏好域 id 0..4）、E-0039（GameMain 门控体 0x27fb0/命令行族 FUN_6f0475a0）、E-0046（CLAMP_TO_EDGE 扩展感知）")
L.append("")

def section_calls(tool_filter):
    L.append(f"## A. {tool_filter} 逐目标结果")
    L.append("")
    for r, rec in recs:
        call = rec.get("call", {})
        tool = call.get("tool")
        if tool != tool_filter:
            continue
        args = call.get("args", {})
        key = args.get("procedure") or args.get("address")
        nr = nr_of(rec)
        if tool == "resolve_containing_procedure":
            if isinstance(nr, dict) and nr.get("found"):
                p = nr.get("procedure", {})
                L.append(f"- {key} -> {p.get('address')} {p.get('name')}")
            else:
                L.append(f"- {key} -> 未命中")
        elif isinstance(nr, list):
            L.append(f"- {key}: {nr}")
        elif nr is None:
            L.append(f"- {key}: !!空结果（未取得证据）")
        else:
            L.append(f"- {key}: {json.dumps(nr, ensure_ascii=False)[:400]}")
    L.append("")

section_calls("procedure_callers")
section_calls("xrefs")
section_calls("resolve_containing_procedure")

L.append("## B. needle 串与数据读档（read_bytes）")
L.append("")
NEEDLES = {}
for r, rec in recs:
    if rec.get("call", {}).get("tool") != "read_bytes":
        continue
    args = rec["call"]["args"]
    nr = nr_of(rec) or {}
    hx = nr.get("bytes_hex", "")
    raw = bytes.fromhex(hx)
    s = raw.split(b"\x00")[0].decode("ascii", "replace")
    NEEDLES[args["address"]] = s
    L.append(f"- {args['address']}: hex[{len(raw)}B]={hx[:192]}…  首串={s!r}")
L.append("")
L.append("## C. 事实链（结论；逐体伪码见 D 节）")
L.append("")
L.append("""### 事实①（候选1：分支选择器+全屏参数结构↔偏好真值连线）——全闭合
- 选择器总装入口 FUN_6f0e2f70(param_1=模式索引, in_EDX, param_2, param_3, param_4, in_ECX=后端种类)（caller=FUN_6f027e20←FUN_6f027fb0=GameMain 门控体 E-0039）：
  param_1==-1→记录指针=0（窗口化）；否则=DAT_6fbc542c+param_1*0x18（全屏记录）。
  DAT_6fb665c4=param_1（选中索引全局）；DAT_6fb665c8=in_ECX；DAT_6fbc5420=设备单例（in_ECX==0→FUN_6f0e8900=CGxDeviceOpenGl 分配器 E-0106；==1→FUN_6f0e85b0 第二后端，callees={0x6f0e80f0,0x6f120628}）。
  然后 **设备虚槽+0xc=总装 FUN_6f0e74e0**(in_EDX,记录指针,param_2,param_3,param_4)——E-0022 的 0x6f95d96c 数据引用=该槽，调用方=本函数（虚调用）。成功尾：Ordinal_469(FUN_6f0e3c10)/FUN_6f0e3790(0xff000000)/FUN_6f0e3770()×2/FUN_6f0e2e90()；失败→虚槽+8(1) 释放返 0。DAT_6fbc5434=in_EDX、DAT_6fbc5438=param_2 留存（FUN_6f0e3050 重启路径复用）。
- **FUN_6f0e3050=重启/再总装路径**：DAT_6fb665c4==-1→虚槽+0xc(DAT_6fbc5434,0) 两参形；否则虚槽+0xc(DAT_6fbc5434,DAT_6fbc542c+DAT_6fb665c4*0x18,DAT_6fbc5438,0,0) 五参形+失败重试循环（FUN_6f155860 间隔）。
- **FUN_6f027e20（GameMain 主运行段步）：窗口化/全屏真旗标=注册表 "Gfx Fullscreen"（Ordinal_423("Warcraft III","Gfx Fullscreen",0,&v) 直读，默认 1）+命令行翻转（FUN_6f0475a0 两态，E-0039 命令行族）**；另有 "Gfx SwTNL"（软 TnL→param_2 使能位）与 "Gfx OpenGL"（后端种类局部，传入链待汇编级确认）。三者均 **非 CPreferencesWar3 79 项表**（E-0005 表外隐藏键）。
- **FUN_6f0278e0=偏好读取器**：FUN_6f023e00 单例→依次 FUN_6f023ed0(0/1/2/4/3)=reswidth/resheight/colordepth/refreshrate/adapter→FUN_6f027960(&out, w,h,bpp,freq,adapter)。
- **FUN_6f027960=最近邻匹配器**：FUN_6f0e3190() 取列表容器 &DAT_6fbc5424；FUN_6f026e90() 后 in_EDX==0→*out=0xffffffff（窗口化）返 1；≠0→遍历记录：**硬谓词 record+0==adapter 偏好值**；距离=(rec.w−reswidth)²+(rec.h−resheight)²+(rec.bpp−colordepth)²(+rec.freq≠0 时 +(rec.freq−refreshrate)²)；最小者胜→*out=索引返 1；无匹配（含 adapter≠0 而枚举恒 0）→返 0=设备开启失败路径。
- **全屏参数结构 +8/+0xc 定案=枚举记录的 w/h 字段**（偏好真值只参与距离匹配，不直接灌入结构）——E-0131 未决④⑤闭合：分支旗标来源="Gfx Fullscreen"+命令行；参数连线=最近邻匹配选中记录。
- 模式记录 0x18B={+0 适配器号(枚举恒 0=主适配器), +4 modeIdx, +8 w, +0xc h, +0x10 bpp, +0x14 freq}；FUN_6f0e5050=记录→设备 this+0x94..0xab 24B 整拷（FUN_6f0e5050(0)=全零复位）；FUN_6f0e4fd0=反向（this+0x94→局部，选项屏回退用）。

### 事实②（候选3：FUN_6f0e8d40 ↔ FUN_6f0e7980 链路核对）——定案：非同链
- **FUN_6f0e8d40=BlizPlay（片头窗）专用链**：唯二调用方 0x6f0e9db0（BlizPlay 启动窗：ShowCursor(0)→8d40(CL=1 24 行表置模式)→CoInitialize→RegisterClassA("BlizPlay")→CreateWindowExA(DAT_6fbc56b4/56b8=桌面基线宽高)→gamma 初始化）与 **0x6f0e9fa0=BlizPlay 收尾**（CoUninitialize→8d40(CL=0 恢复桌面)→ShowCursor(1)）。两者同由 FUN_6f0e94f0 顺序调（94f0←FUN_6f0e3210 引擎初始化总入口 E-0022；94f0 序=Ordinal_506/501 域设置→9db0→9fc0→9fa0）。FUN_6f0e9fc0=BlizPlay 消息泵（GetMessageA 循环至 DAT_6fbc547c≠0=E-0099 退出门对合）。
- **FUN_6f0e7980=主窗设备链**：调用方=总装 74e0/模式重切换 7670/主窗 wndproc 7e50 三者，全在主窗路径。**两链零交集——24 行表（DAT_6fb66aa0）仅 BlizPlay 候选集，主窗全屏走 7980 的 devIdx/modeIdx/EnumDisplaySettingsA 实查**。
- S0 升级判定（RENDER.md 候选3 的下游问题）：S0 全屏试探原型=FUN_6f0e7980（按 devIdx+modeIdx 直查+ChangeDisplaySettingsExA CDS_FULLSCREEN），非 24 行表遍历。

### 事实③（候选2：GL 版本/扩展检测消费分支）——闭合
- FUN_6f0ebb40（GL 扩展面，体级全文在库）：glGetString(0x1f02=GL_VERSION)→sscanf %d.%d→DAT_6fbc5df4=(maj<<16|min)。**DAT_6fbc5df4 全库唯一引用=写点 0x6f0ebb85——静态零比较方（存而不比）**。
- 分支钥匙=四 needle（FUN_6f0ebda0=glGetString(0x1f03) 空格分词逐 token 与 ECX 串 Ordinal_509 大小写不敏感比对）：
  1. "GL_EXT_compiled_vertex_array"（串@0x6f95fa7c）→DAT_6fbc5df8；非零→DAT_6fbc5dfc/0x6fbc5e00=wglGetProcAddress("glLockArraysEXT"/"glUnlockArraysEXT")。**消费端 FUN_6f0f17a0（顶点数组批绘设置，13 参→0x6fbc5f74..5fa4 全局块+FUN_6f0f1370 施加）尾：DAT_6fbc5df8≠0→(*DAT_6fbc5dfc)(0,count)=glLockArraysEXT；读点 0x6f0f18aa/0x6f0f1b65。弱 GL=跳过锁，绘路其余不变**。
  2. "GL_ARB_multitexture"（@0x6f95fac0）→非零→glGetIntegerv(0x84e2)→DAT_6fbc5e04（纹理单元上限）+34 个 wglGetProcAddress ARB 指针（MultiTexCoord{1..4}{d,dv,f,fv,i,iv,s,sv}×4+ActiveTexture+ClientActiveTexture→0x6fbc5e08..0x6fbc5e8c）；==0→**DAT_6fbc5e04=1（单纹理单元降级）**；总装 74e0 另取 this[0x2b]=min(DAT_6fbc5e04,2)（E-0018 对合）。
  3. "GL_EXT_bgra"（@0x6f95fe04）→DAT_6fbc5e90：**存而静态零读点**（读点唯一=写点 0x6f0ebd8b）。
  4. "GL_EXT_texture_edge_clamp"（@0x6f95fe10）→DAT_6fbc5e94：**消费端=FUN_6f0eb600（GL 纹理上传唯一入口，E-0046）读点 0x6f0eb6ba**——E-0046「wrap CLAMP/REPEAT+0x812f CLAMP_TO_EDGE 扩展感知」的能力位真身。
- 相邻观察（非四项）：.rdata 0x6f95fe2x 起有 "Warcraf III"/"d3d9.dll"/"Direct3DCreate9"/"CGxDevic…" 串——动态 D3D9 线索（LoadLibraryA 9 调用方 0x6f0ec530 等，E-0011 未决「动态 D3D 排除」未闭）。

### 事实④（候选4：adapter 偏好项语义）——闭合
- E-0127 已证偏好应用分发 id 0..4 全无动作；本刀定案其消费=启动期读取匹配：FUN_6f0278e0 读 id 3→FUN_6f027960 硬谓词 record+0==adapter。
- 枚举面 FUN_6f0e7b70 写 record+0 恒 0（EnumDisplayDevicesA(NULL,0)=主适配器单设备枚举）→ **adapter=0（默认）匹配主适配器全部模式；adapter≠0 在本枚举面下零匹配→FUN_6f027960 返 0→FUN_6f027e20 走 LAB_6f027f5f 失败路径（FUN_6f0277c0）**。多适配器选择在 1.27 静态面不存在（第二后端 FUN_6f0e85b0 是否带设备枚举未开，见未决②）。

### 事实⑤（模式列表构建面）
- FUN_6f0e3190（列表管理，caller=FUN_6f027960）：in_ECX(kind)≠DAT_6fb665c8 时失效重建（DAT_6fbc5428=0 列表无效位、DAT_6fb665c4=-1）；kind 0→FUN_6f0e7b70（EnumDisplay 模式枚举）+DAT_6fb665c8=0；kind 1→FUN_6f0e8400（未开）+DAT_6fb665c8=1；其他→kind=2 返 0。列表有效（DAT_6fbc5428≠0）→返 &DAT_6fbc5424（容器 {cap,count,数组指针 DAT_6fbc542c,粒度}——与 7b70 的 in_ECX 布局对合，数组数据引用 0x6f9446b0=.data 指针槽）。
- FUN_6f0e7b70（枚举器）：EnumDisplayDevicesA(NULL,0) 取主适配器名→EnumDisplaySettingsA 逐 iModeNum→**FUN_6f0e7b00 过滤谓词**→通过者追加 0x18B 记录 {0,iModeNum,w,h,bpp,freq}，容量按粒度对齐扩（FUN_6f0e3b00/FUN_6f0e2d40）。
- **FUN_6f0e7b00（汇编级）：[ECX+0x68]∈{0x10,0x20} ∧ [ECX+0x6c]≥0x280（JNC 无符号）→接受；ECX=同帧 EnumDisplaySettingsA 的 DEVMODE 缓冲（两处 LEA [EBP-0xa0] 同位移）**。字段名按 Ghidra 本会话 DEVMODEA 注释（dmBitsPerPel@0x68/dmPelsWidth@0x6c/dmPelsHeight@0x70/dmDisplayFrequency@0x78；自洽验证：dmSize=0x9C 恰落此布局）→ 语义=**bpp∈{16,32} 且宽≥640**。
- FUN_6f0e3290（选项屏模式重切换，callers=0x6f295c20〔=COptionsMenu 槽21 0x200 处理器，matrix 行 52 在案〕/0x6f296100/0x6f298630 视频子页面族）：FUN_6f0e4fd0 复制 this+0x94 当前结构→**设备虚槽+0x14=FUN_6f0e7670**（0x6f95d974 槽 5；in_ECX=-1→0=窗口化恢复）→成功则 DAT_6fb665c4=in_ECX。
- FUN_6f0e7670（模式重切换体）：存 this+0x94 当前 5 组→FUN_6f0e7910(恢复桌面)→FUN_6f0e5050(param)→FUN_6f0e7980(param)→FUN_6f0e78b0(GL 重绑)；失败→回退旧结构重试；再失败→ChangeDisplaySettingsExA(0,0,0,0,0)+Ordinal_463("Unable to set graphics mode")+Ordinal_461 弹框+FUN_6f771125 退出（E-0022 两轮重试记载体级证实）；成功→vt+0x1c gamma 重应用（FUN_6f0e5000(1) 读当前值回灌，E-0106 标签订正再证）。
- FUN_6f0e3100（设备释放，caller=FUN_6f027660←0x6f027fb0 门控体/0x6f297d0）：虚槽+0x10→虚槽+8(1)→DAT_6fbc5420=0/5428=0/6fb665c4=-1/6fb665c8=2。
""")

L.append("## D. 逐体伪码/汇编全文（结论依赖摘录）")
L.append("")
for r, rec in recs:
    call = rec.get("call", {})
    tool = call.get("tool")
    if tool not in ("procedure_pseudo_code", "procedure_assembly"):
        continue
    key = call.get("args", {}).get("procedure")
    nr = nr_of(rec)
    L.append(f"### {tool} {key}（raw: {r.split('/')[-1]}）")
    if isinstance(nr, str) and nr:
        L.append("```c" if tool == "procedure_pseudo_code" else "```asm")
        L.append(nr)
        L.append("```")
    else:
        L.append("- !!空结果（未取得证据）")
    L.append("")

L.append("## E. 适用范围与未决")
L.append("")
L.append("""- 适用：Game.dll 1.27.0.52240 静态指令/伪码/数据字节（上述逐址）；调用关系=静态直接调用方与数据引用（虚调用经槽位注明；Ghidra 数据引用覆盖口径内）。
- 不含：运行时行为（真实模式切换时序、弱 GL 机器实测分支、D3D 后端实跑）、FUN_6f026e90 体（EDX 窗口化旗标装载）、FUN_6f0e8400 体（kind 1 后端枚举）。
- 未决：① FUN_6f026e90 体（FUN_6f027960 的 in_EDX 旗标装载方——"Gfx Fullscreen"值如何到达）；② FUN_6f0e85b0 第二后端身份（d3d9.dll/Direct3DCreate9 串与 LoadLibraryA 0x6f0ec530 的连线未证；callees={0x6f0e80f0,0x6f120628} 已锚）；③ FUN_6f0e8400（kind 1 列表构建体）；④ "Gfx OpenGL"/"Gfx SwTNL" 两隐藏键的完整消费链（ECX/EDX 传参汇编级确认）；⑤ DAT_6fbc5df4/GL_VERSION 与 DAT_6fbc5e90/GL_EXT_bgra 存而不比的最终处置（运行期或死代码）；⑥ 0x6f9446b0 .data 指针槽写方；⑦ FUN_6f0e3790(0xff000000)=清屏色传入面（S0 CLEAR_COLOR 占位的证据化入口，体未逐句）。""")
L.append("")

with open(OUT, "w", encoding="utf-8", newline="\n") as f:
    f.write("\n".join(L))
print(f"wrote {OUT}; sha256 {sha256(OUT)}")
