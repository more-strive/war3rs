# E-0142 probe v1 — E-0139 残项尾刀：第二后端身份+选择器接线残线 全量摘要
# 输入: evidence/raw/out-*e142{a,b,c}-*.json（3 份，共享桥 Ghidra 12.1.4，subject Game.dll e04d1716）
# 输出: evidence/summaries/e0142-backend-tail.txt（自足：事实链+逐体伪码/汇编全文+未决；双跑同哈希）
import json, glob, sys, hashlib, io

sys.stdout = io.TextIOWrapper(sys.stdout.buffer, encoding="utf-8", errors="replace")

RAWS = sorted(glob.glob("evidence/raw/out-*e142[a-c]-*.json"))
OUT = "evidence/summaries/e0142-backend-tail.txt"

def sha256(p):
    h = hashlib.sha256()
    with open(p, "rb") as f:
        h.update(f.read())
    return h.hexdigest()

def nr_of(rec):
    res = rec.get("result") or {}
    for c in res.get("content") or []:
        if c.get("type") == "text":
            try:
                return json.loads(c.get("text", "")).get("normalized_result")
            except Exception:
                return None
    return None

recs = []
subj = None
L = []
L.append("# E-0142 E-0139 残项尾刀——第二后端身份+选择器接线 全量摘要（probe_e0142_backend.py v1）")
L.append("")
for r in RAWS:
    L.append(f"- raw: {r} sha256 {sha256(r)}")
    d = json.load(open(r, "r", encoding="utf-8"))
    for rec in d.get("results", []):
        recs.append(rec)
        if subj is None:
            p = None
            try:
                p = json.loads((rec.get("result") or {}).get("content", [{}])[0].get("text", ""))
                subj = ((p.get("subject") or {}).get("digest") or {}).get("sha256")
            except Exception:
                pass
L.append(f"- subject: {subj}（Game.dll 基线 e04d1716...0c3a）；调用总数 {len(recs)}")
L.append("- 消费锚: E-0139（本刀全部未决①②③④⑦）、E-0011（动态 D3D 排除未决）、E-0039（九项命令行开关表：0=d3d/1=opengl/2=swtnl/3=classic/4=datadir/5=loadfile/6=gametype/7=fullscreen/8=window）、E-0018（DAT_6fbc5450 输入回调=总装入参）、E-0137（环形队列 0x6fbdaa38 邻接全局）、E-0106（CGxDevice 基表 45 槽/0x6f95d960 CGxDeviceOpenGl vtable）")
L.append("")
L.append("""## 事实链（结论；逐体全文见后节）

### 事实A（E-0139 未决②收口）——第二后端=CGxDeviceD3d，D3D9 运行时动态装载链全闭合
- **FUN_6f0e85b0=CGxDeviceD3d 工厂**：Ordinal_401(0x1ef8, "CGxDeviceD3d\\\\CGxDeviceD3d.cpp", 0x5c)（断言串直名类；对象 0x1ef8B vs GL 0xbfcB）→FUN_6f0e80f0=CGxDeviceD3d 构造器（写 `CGxDeviceD3d::vftable`；0x1ef8/4=0x7bd 项初始化清单在伪码）。
- **FUN_6f0e8900=CGxDeviceOpenGl 工厂（对照）**：Ordinal_401(0xbfc, "CGxDeviceOpenGL\\\\CGxDeviceOpenGl.cpp", 9)→FUN_6f0e8630（E-0106 构造锚对合）。
- **FUN_6f0ec530=D3D9 动态装载体**：`LoadLibraryA("d3d9.dll")`（串@0x6f95fe3c）→`GetProcAddress("Direct3DCreate9")`（串@0x6f95fe48）→`Direct3DCreate9(0x20=D3D_SDK_VERSION)`→接口指针出参；失败→FUN_6f0ec7d0（释放）返 0。callers={0x6f0e8350, **0x6f0e8400**, 0x6f0ec240}。
- **FUN_6f0e8400（E-0139 未决③收口）=kind 1 模式列表构建=IDirect3D9 枚举**：FUN_6f0ec530 拉起 D3D9→遍历格式表 **DAT_6f95d930={0x16,0x17,0x18}**（实读字节=**D3DFMT_X8R8G8B8/R5G6B5/X1R5G5B5**）→接口虚槽 **+0x1c=IDirect3D9::EnumAdapterModes**(0,0,fmt,modeIdx,&D3DDISPLAYMODE)（IUnknown 3 槽+RegisterSoftwareDevice@0xc/GetAdapterCount@0x10/GetAdapterIdentifier@0x14/GetAdapterModeCount@0x18/EnumAdapterModes@0x1c 槽位对合）→过滤 Format∈{0x16,0x17,0x18}∧宽>0x27f(640)→bpp 映射 0x16→0x20(32)/0x17→0x10(16)/0x18→0xf(15)→追加 **同构 0x18B 记录 {0=适配器 0, modeIdx, w, h, {bpp, freq}}**（与 kind 0 GDI 枚举 FUN_6f0e7b70 记录布局全同）→尾 FUN_6f0ec7d0 释放 D3D9。
- **E-0011「动态加载 D3D 路径未排除」未决正面闭合：存在完整 D3D9 动态后端**（静态导入仍零 d3d——D3D8 预设证伪维持）。

### 事实B（E-0139 未决④收口+重大定案）——后端选择器真身：**默认后端=CGxDeviceD3d，GL 为选配**
- FUN_6f027e20 汇编级全解码（键名串字节钉死：0x6f950b94="Warcraft III"/0x6f951d28="Gfx Fullscreen"/0x6f951d38="Gfx SwTNL"/0x6f951d44="Gfx OpenGL"）：
  - **全屏旗标 [EBP-4]**：默认 1；`-fullscreen`(开关 7)→1；`-window`(开关 8)→覆盖 0；"Gfx Fullscreen" 注册表值（0x6f12061c=Ordinal_423 直读）为基。
  - **SwTNL 位 ESI**：默认 1；`-swtnl`(开关 2) 或 "Gfx SwTNL"≠0→0。
  - **后端种类 EDI**：**默认 1（=CGxDeviceD3d）**；`-opengl`(开关 1) 或 "Gfx OpenGL"≠0→0（=GL）；`-d3d`(开关 0)→强制回 1。
- 装配点 0x6f027f00-13：`FUN_6f0e2f70([EBP-8]=模式索引, ESI, 0, DAT_6fb592f0)`，**ECX=EDI（后端种类）、EDX=0x6f153710（输入回调）**——E-0139 的 in_EDX=in_DAT_6fbc5434 留存值=该回调指针。
- **FUN_6f0278e0 汇编（E-0139 未决①收口）**：入口 `MOV EDI,EDX; MOV EBX,ECX`——全屏旗标存 EDI、后端种类存 EBX 贯穿偏好读取（FUN_6f023ed0 id 0/1/2/4/3 序）转发至 FUN_6f027960（其 in_EDX=全屏旗标）→匹配器窗口化分支（E-0139 事实①）接线闭环。
- **FUN_6f026e90（E-0139 未决①附带定身）=模式缓存重建器**：遍历枚举记录按 `"%d %d %d %d"`(w,h,bpp,adapter) 生成键串→TSHashTable<ModeCache,HASHKEY_STRI>（vtable 符号在体；**build-server 路径串 "D:\\\\BuildServer\\\\3\\\\work-git\\\\warcraft3-repository\\\\Storm\\\\H\\\\stpl.h":0xad7/0xad8 定源**）；miss→追加 0x1cB 缓存记录；hit→**保留 |freq−75| 更小者**（0x4b=75 目标刷新率锚）。caller 唯一=FUN_6f027960。
- **架构定案（RENDER.md 方向档消费）**：原版设备层=**CGxDevice 接口（E-0106 基表 45 槽）+ 双实现（CGxDeviceD3d 默认 / CGxDeviceOpenGL 选配）+ 模式列表双源（D3D9 EnumAdapterModes / GDI EnumDisplaySettings）同构 0x18B 记录**——「状态层+可替换后端」方向与原版同构；但「映射对象=GL 固定管线语义」前提需修正为「CGxDevice 语义为主面、GL/D3D9 双实现互证」（ADR-0002 修订决策归用户）。

### 事实C（E-0139 未决⑦收口）——清屏色传入面
- FUN_6f0e3790(param_1)（111B 小体）=**设备虚槽 15（vt+0x3c）单参转发**；callers={FUN_6f0e2f70(0xff000000), FUN_6f0e3050(0xff000000)}——**清屏色=0xff000000（不透明黑）经后端虚槽 15 施加**。E-0131 未决③ S0 CLEAR_COLOR 黑占位的证据锚成立（GL 后端槽 15 落 0x6f95d960+0x3c）。

### 事实D（附带）——输入回调真身
- **FUN_6f153710=LRESULT 消息分发前端**（5037 字符伪码在案）：按消息号 in_EDX 分支（5=WM_SIZE 态/6=WM_ACTIVATE/0x10=WM_CLOSE→FUN_6f153650/0x1c=WM_ACTIVATEAPP/0x7e/0x10d…），写 DAT_6fbdaa1c/6fbdaa30（E-0137 环形队列 0x6fbdaa38 邻接全局）。=E-0018「DAT_6fbc5450=param_1 输入回调」的真身、E-0139 in_EDX 留存值语义闭合；逐消息深解归泵面窗（E-0137/E-0117 域）。
""")
L.append("## 逐体结果全文")
L.append("")
for rec in recs:
    call = rec.get("call", {})
    tool = call.get("tool")
    args = call.get("args", {})
    key = args.get("procedure") or args.get("address") or args.get("pattern")
    nr = nr_of(rec)
    if tool == "read_bytes":
        raw = bytes.fromhex((nr or {}).get("bytes_hex", ""))
        s = raw.split(b"\x00")[0].decode("ascii", "replace")
        L.append(f"- read_bytes {key}: 首串={s!r} hex[{len(raw)}B]={(nr or {}).get('bytes_hex','')}")
    elif tool == "search_strings":
        vals = nr if isinstance(nr, list) else [nr]
        L.append(f"- search_strings {key!r}: {json.dumps(vals, ensure_ascii=False)[:300]}")
    elif tool == "procedure_callers":
        L.append(f"- callers {key}: {nr}")
    elif isinstance(nr, str) and nr:
        L.append(f"### {tool} {key}")
        L.append("```c" if tool == "procedure_pseudo_code" else "```asm")
        L.append(nr)
        L.append("```")
    else:
        L.append(f"- {tool} {key}: !!空结果（未取得证据）")
    L.append("")
L.append("""## 适用范围与未决
- 适用：静态指令/伪码/数据字节（上述逐址）；调用关系=直接调用方+数据引用。
- 不含：CGxDeviceD3d 后端逐槽实现（0x1ef8B 对象布局/虚表全貌/D3D9 状态机）、FUN_6f0ec7d0 释放体、0x6f0e8350/0x6f0ec240（另两个 FUN_6f0ec530 caller——D3D9 的非常规使用面嫌疑）、FUN_6f153710 逐消息语义、模式缓存持久化（TSHashTable 写盘面）。
- 未决：① CGxDeviceD3d vtable 地址与槽位对照（GL 表 0x6f95d960 的 D3D 对偶）；② 0x6f0e8350/0x6f0ec240 身份；③ FUN_6f153710 逐消息表（归泵面窗）；④ DAT_6f95d930 格式表是否在其他上下文复用；⑤ "Gfx*" 三键的写入方（原版是否曾写这些键=历史版本残留嫌疑）。""")
L.append("")

with open(OUT, "w", encoding="utf-8", newline="\n") as f:
    f.write("\n".join(L))
print(f"wrote {OUT}; sha256 {sha256(OUT)}")
