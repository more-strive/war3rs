# -*- coding: utf-8 -*-
r"""E-0281 动画助写邻体与容器选择族（2026-12-16，音频线轮 60 AUDIO-OECAL2-EV
第 2 次续棒上限刀；消费轮 59 沿留接转＝轮 57 沿留④⑤；零桥 capstone＋PE 直读）。

任务面＝六件体级：
  ④ FUN_6f6f1ff0／FUN_6f6f23b0 两动画助写邻体
  ⑤ FUN_6f709c20（F21E0 arg1 域门）／FUN_6f7011a0（随机选择体）／
    FUN_6f6f3a10／FUN_6f6ebeb0（容器族）

查库先行（零 REA job·命中即引用）：
  - R57 定谳A/B：FUN_6f6f1ff0＝F50 caller 恰 1 站 0x6f6f2011／FUN_6f6f23b0＝
    F21E0 宿主 ×2；FUN_6f709c20＝「arg1 域门」；FUN_6f7011a0＝随机选一。
  - e0314 L43＋e0314_models.py L198＋emu 摘要 L246：FUN_6f7011a0 语义模型
    （{value,weight} 步 8·计数≤0→0·SIMD 八路段+标量余段·r=FUN_6f704ee0(1,Σ)
    ·首个累计≥r 者胜）＝本窗体级 join（钳制旗=1→Σ 下限 100 为本窗新面）。
  - e0300 L3241：容量不足先 FUN_6f6f3a10 扩＝本窗 join。
  - e0229 L479：entry[3]==0→FUN_6f6ebeb0(n)＝本窗 join。
  - e0294 L126：Storm!405 0x6f12062e 主路/401 0x6f120628 回落/403 0x6f1205ce
    释放＝容器重分配三 thunk join；e0053 L16：0x6f1205ce=#403/0x6f120628=#401。
  - e0331 L307/L251：0x6f120634=Storm!#501 SStrCopy、0x6f12063a=#503、
    0x6f1206e2=#506 strlen、0x6f120682=Ordinal_509 _strnicmp 折叠。
  真空洞＝六件体级全库零在档＝本窗铺面。

定谳（详见 e0281.md 增补注记 2026-12-16 E0281-ANIMHLP-EV 节）：
  A. FUN_6f6f1ff0＝三段回退播放助写体（64 条 [0x6f6f1ff0,0x6f6f20a3) ret 8·
     SEH·thiscall ecx=控制器 edx=名串 栈{arg1,arg2}）＝F50 精确名→
     F21E0(0,arg1,arg2) 随机→Storm!#501 拷名→#506 取长→扫首 ' '(0x20)/
     '-'(0x2d) 截断（buf 0x104 界·越界 0x6f771d5e）→F21E0(0,arg1,arg2) 再试；
     E8 caller 恰 5 站 {0x6f6f2714∈FUN_6f6f23b0·0x6f74d3ad∈FUN_6f74d2e0·
     0x6f75941a∈FUN_6f7593b0·0x6f759498∈FUN_6f759430·0x6f75c9f0∈FUN_6f75c9b0}
     ·无槽＝非虚。
  B. FUN_6f6f23b0＝全局动画名注册表重建＋'Stand' 注册表播放助写体（240 条
     [0x6f6f23b0,0x6f6f272e) ret 8·SEH）＝惰性初始化 [0x6fbeddbc] bit0 门→
     0x6fbedd9c 带 {capacity,count,data,growto,count2@+0x14,data2@+0x18} 清零
     →FUN_6f706020 取对象→FUN_6f6dd540 计数→FUN_6f6c6190 逐行取名（buf
     0x104）→注册表追加 stride 0x68 {flag=1@+0,名@+4}（扩容 FUN_6f6f38e0/
     FUN_6f6ebe30）→'alternate'@0x6f98a3a0 条件增删（edx 参门·FUN_6f7067a0）→
     'Swim'@0x6fa546e8 条件增删（[ebp+8] 门）→0x6fb6a5b4..0x6fb6a5e0 十静态名
     {Victory,Channel,Hit,Work,Gold,Lumber,Defend,Flesh,Ready,Fourth} 增删→
     F21E0(ctl,'Stand',registry,0,0) 两试（其间第二表 0x6fbeddb0/b4 按
     'Ready'@0x6f989d98 折叠匹配保 flag、非匹配置 0）→F1FF0 兜底；
     E8 caller 恰 0＋无槽＝静态不可达候选（F21E0 宿主×2 站在体）。
  C. FUN_6f709c20＝arg1 注册表域门（95 条 [0x6f709c20,0x6f709d46)·thiscall
     ecx=名串 edx=列表对象·E8 caller 恰 1＝0x6f6f22ae∈FUN_6f6f21e0·无槽）＝
     #501 拷名→FUN_6f819154 规整→列表 B [ebx+0x14]/[ebx+0x18]（stride 0x68
     {flag@0,名@4}·flag=0 跳过）逐名 #501 拷+规整→FUN_6f709ba0(名,条目名)
     任一≠0→返 0；列表 A [ebx+4]/[ebx+8] 同构任一==0→返 0；全过→返 1。
     F21E0 语境＝arg1≠0 才调（eax=0→剔除候选·edx 参＝列表）。
  D. FUN_6f709ba0＝动画名匹配体（47 条 [0x6f709ba0,0x6f709c16)）＝
     FUN_6f705b70(A,B,1)（旗=1 原样比较）非零→返 1；否则 'alternate' 特例链：
     Ordinal_509(B,'alternate',MAX) 匹配→esi=NULL 不匹配→esi='alternateex'@
     0x6fa5025c→Ordinal_509(B,esi,MAX) 非零支 esi 非空→FUN_6f705b70(A,esi,1)
     /零支→FUN_6f705b70(A,'alternate',1)→1/0。FUN_6f705b70＝比较体（旗=0 臂
     双串 #501 拷+FUN_6f819154 规整后比较/旗≠0 原样＝本窗头段转录）。
  E. FUN_6f7011a0＝加权随机选一体（115 条 [0x6f7011a0,0x6f7012f1)·thiscall
     ecx={count@4,data@8}·edx=钳制旗·E8 恰 3 {0x6f6f1c56∈FUN_6f6f19f0·
     0x6f6f232c∈FUN_6f6f21e0（edx=0 无钳制）·0x6f71c808∈FUN_6f71c400（edx=0
     e0314 join）}·无槽）＝count≤0/＜8 跳 SIMD；SIMD 8 路段（weights@条目+4
     步 8·两 paddd 累加器+psrldq 横加）+标量对偶余段→Σ；钳制旗≠0→
     Σ=max(Σ,0x64=100)（cmovl）＝本窗新面；r=FUN_6f704ee0(1,Σ)（e0314 join）；
     首个累计≥r 返条目 value；穷尽返 0＝e0314 语义模型体级 join 闭合。
  F. FUN_6f6f3a10＝容器容量扩缩体（61 条 [0x6f6f3a10,0x6f6f3aab) ret 4·
     thiscall ecx={cap@0,count@4,data@8}·arg=newcap·E8 恰 15 站·无槽）＝
     Storm!#405 0x6f12062e(旧data,newcap*8,TD ObjectChance@0x6fbb338c,-2,0x10)
     重分配→NULL 回落 Storm!#401 0x6f120628 分配+min(count,newcap) 步 8 搬运
     +Storm!#403 0x6f1205ce 释放旧→[obj]=newcap/[obj+8]=newdata（e0294 三
     thunk join·e0300『扩到 0x12』join）。
  G. FUN_6f6ebeb0＝容量规整体（21 条 [0x6f6ebeb0,0x6f6ebeba) ret 4·E8 恰 10
     站·无槽）＝arg＜0x20→上取整 2 幂（and 链·min 1）返回；arg≥0x20→
     [ecx+0xc]=0x20 返 0x20（e0229 join）。
  H. FUN_6f819154＝FF 25 导入桩 jmp [0x6f94e61c]（Storm 导入族·序号未在档＝
     注记；FUN_6f705b70 旗=0 臂/FUN_6f709c20 作用于名串＝规整读法候选）。

用法：python -I evidence/parsers/probe_e0281_animhlp_ev.py [--write|--check]
"""
import hashlib
import os
import struct
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.normpath(os.path.join(HERE, "..", ".."))
sys.path.insert(0, HERE)

try:
    import capstone
except ModuleNotFoundError:
    sys.path.insert(0, os.path.normpath(os.path.join(ROOT, ".local", "pylib")))
    import capstone

from probe_ui_audio_render_tail_static import Image  # noqa: E402

WRITE = "--write" in sys.argv
SUMM = os.path.join(ROOT, "evidence", "summaries", "e0281-animhlp-ev.txt")
GAME_DLL = os.path.join(ROOT, "testdata", "WarcraftIIIFrozenThrone", "Game.dll")
GAME_SHA = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"

LINES = []
CHECKS = []


def w(s=""):
    LINES.append(s)


def check(name, cond, detail=""):
    CHECKS.append((name, bool(cond), detail))


def n(s):
    return s.replace(" ", "")


def pin(img, va, want):
    got = list(img.md.disasm(img.r(va, 16), va))[:1]
    got = n("%s %s" % (got[0].mnemonic, got[0].op_str)) if got else None
    ok = got == n(want)
    check("pin:%08x" % va, ok, "got %r want %r" % (got, n(want)))
    return ok


def u32at(img, va):
    o = img.off(va)
    return struct.unpack_from("<I", img.data, o)[0] if o is not None else None


def cstr(img, va, cap=80):
    o = img.off(va)
    if o is None:
        return b""
    b = img.data[o:o + cap]
    z = b.find(b"\x00")
    return b[:z if z >= 0 else cap]


def e89_census(img, target):
    d = img.data
    _nm, tva, tvs, tra, trs = img.text
    hits = []
    for i in range(tra, tra + trs - 4):
        op = d[i]
        if op in (0xE8, 0xE9):
            rel = struct.unpack_from("<i", d, i + 1)[0]
            if tva + (i - tra) + 5 + rel == target:
                hits.append(tva + (i - tra))
    return hits


def imm32_hits(img, val):
    d = img.data
    hits = []
    i = d.find(struct.pack("<I", val))
    while i >= 0:
        hits.append(i)
        i = d.find(struct.pack("<I", val), i + 1)
    return hits


def imm32_va(img, val):
    out = []
    for o in imm32_hits(img, val):
        for nm, v, vs, ra, rs in img.secs:
            if ra <= o < ra + rs:
                out.append(v + (o - ra))
    return out


def lin(img, va, end):
    d = img.data
    out = []
    while va < end:
        o = img.off(va)
        if o is None:
            break
        try:
            i = next(img.md.disasm(d[o:o + 16], va))
        except StopIteration:
            break
        out.append((va, "%s %s" % (i.mnemonic, i.op_str), i.size))
        va += i.size
    return out


F_1FF0 = 0x6F6F1FF0
F_23B0 = 0x6F6F23B0
F_9C20 = 0x6F709C20
F_9BA0 = 0x6F709BA0
F_11A0 = 0x6F7011A0
F_3A10 = 0x6F6F3A10
F_EBB0 = 0x6F6EBEB0
F_7B70 = 0x6F705B70


def run_s0():
    sha = hashlib.sha256(open(GAME_DLL, "rb").read()).hexdigest()
    ok = sha == GAME_SHA
    check("s0:game_sha", ok, sha)
    w("== S0 Game.dll sha256 门 ==")
    w("  %s＝%s" % (sha, "OK" if ok else "MISMATCH"))


def run_s1(img):
    w("== S1 FUN_6f6f1ff0＝三段回退播放助写体 ==")
    ins = lin(img, F_1FF0, 0x6F6F20A3)
    ok_len = len(ins) == 64 and ins[-1][0] == 0x6F6F209E
    check("s1:len64", ok_len, "len=%d end=%08x" % (len(ins), ins[-1][0]))
    pins = [
        (0x6F6F2011, "call 0x6f6f1f50"),
        (0x6F6F2023, "call 0x6f6f21e0"),
        (0x6F6F2039, "call 0x6f120634"),
        (0x6F6F2045, "call 0x6f1206e2"),
        (0x6F6F2057, "cmp dl, 0x20"),
        (0x6F6F205C, "cmp dl, 0x2d"),
        (0x6F6F2074, "call 0x6f6f21e0"),
        (0x6F6F208C, "cmp ecx, 0x104"),
        (0x6F6F2094, "mov byte ptr [ebp + ecx - 0x108], 0"),
        (0x6F6F209E, "call 0x6f771d5e"),
        (0x6F6F2089, "ret 8"),
    ]
    ok_p = all(pin(img, va, want) for va, want in pins)
    check("s1:body_pins", ok_p, "11 站")
    e8 = e89_census(img, F_1FF0)
    ok_e = e8 == [0x6F6F2714, 0x6F74D3AD, 0x6F75941A, 0x6F759498, 0x6F75C9F0]
    check("s1:e8_five", ok_e, str([hex(x) for x in e8]))
    sl = [v for v in imm32_va(img, F_1FF0) if v and 0x6FA00000 <= v < 0x6FB00000]
    ok_s = sl == []
    check("s1:no_slot", ok_s, str([hex(x) for x in sl]))
    w("  64 条 ret 8·11 站钉＝%s（F50 精确→F21E0(0,arg1,arg2) 随机→#501 拷/"
      "#506 长→首 0x20/0x2d 截断（0x104 界·越界 0x6f771d5e）→F21E0 再试）；"
      "E8 恰 5 站＝%s（0x6f6f2714/0x6f74d3ad/0x6f75941a/0x6f759498/0x6f75c9f0"
      "）；无槽＝%s" % ("OK" if ok_len and ok_p else "MISMATCH",
                        "OK" if ok_e else "MISMATCH", "OK" if ok_s else "MISMATCH"))


def run_s2(img):
    w("== S2 FUN_6f6f23b0＝全局动画名注册表重建＋'Stand' 注册表播放 ==")
    ins = lin(img, F_23B0, 0x6F6F272C)
    ok_len = len(ins) == 240 and ins[-1][0] == 0x6F6F2729
    check("s2:len240", ok_len, "len=%d end=%08x" % (len(ins), ins[-1][0]))
    pins = [
        (0x6F6F23C3, "mov eax, dword ptr [0x6fbeddbc]"),
        (0x6F6F23D4, "test al, 1"),
        (0x6F6F23E5, "push 0x6f94c490"),
        (0x6F6F2454, "call 0x6f706020"),
        (0x6F6F246F, "call 0x6f6dd540"),
        (0x6F6F24A0, "call 0x6f6c6190"),
        (0x6F6F2509, "call 0x6f6f38e0"),
        (0x6F6F2514, "imul eax, ecx, 0x68"),
        (0x6F6F2530, "mov dword ptr [eax], 1"),
        (0x6F6F253A, "call 0x6f120634"),
        (0x6F6F2592, "call 0x6f6ebe30"),
        (0x6F6F25C7, "push 0x6f98a3a0"),
        (0x6F6F25ED, "call 0x6f7067a0"),
        (0x6F6F264E, "push 0x6fa546e8"),
        (0x6F6F2674, "call 0x6f7067a0"),
        (0x6F6F2679, "mov esi, 0x6fb6a5b4"),
        (0x6F6F268F, "cmp esi, 0x6fb6a5e0"),
        (0x6F6F269D, "mov edx, 0x6f98a520"),
        (0x6F6F26A6, "push 0x6fbedd9c"),
        (0x6F6F26AD, "call 0x6f6f21e0"),
        (0x6F6F26CF, "push 0x6f989d98"),
        (0x6F6F26D7, "call 0x6f120682"),
        (0x6F6F26E5, "mov dword ptr [esi + eax], 0"),
        (0x6F6F26EC, "add esi, 0x68"),
        (0x6F6F2702, "call 0x6f6f21e0"),
        (0x6F6F2714, "call 0x6f6f1ff0"),
        (0x6F6F2729, "ret 8"),
    ]
    ok_p = all(pin(img, va, want) for va, want in pins)
    check("s2:body_pins", ok_p, "27 站")
    e8 = e89_census(img, F_23B0)
    sl = [v for v in imm32_va(img, F_23B0) if v and 0x6FA00000 <= v < 0x6FB00000]
    ok_z = e8 == [] and sl == []
    check("s2:no_caller_slot", ok_z, "e8=%d slot=%d" % (len(e8), len(sl)))
    tens = [cstr(img, u32at(img, 0x6FB6A5B4 + 4 * k)) for k in range(10)]
    ok_t = tens == [b"Victory", b"Channel", b"Hit", b"Work", b"Gold", b"Lumber",
                    b"Defend", b"Flesh", b"Ready", b"Fourth"]
    check("s2:ten_statics", ok_t, str(tens))
    ok_str = (cstr(img, 0x6F98A3A0) == b"alternate" and
              cstr(img, 0x6FA546E8) == b"Swim" and
              cstr(img, 0x6F989D98) == b"Ready" and
              cstr(img, 0x6F98A520) == b"Stand" and
              cstr(img, 0x6F989350) == b"Upgrade")
    check("s2:strings", ok_str, "")
    w("  240 条 ret 8·27 站钉＝%s（惰性初始化 [0x6fbeddbc] bit0 门→0x6fbedd9c "
      "带清零→FUN_6f706020/6f6dd540/6f6c6190 逐行名→注册表 stride 0x68 追加"
      "（扩容 0x6f6f38e0/0x6f6ebe30）→'alternate'/'Swim' 条件增删（"
      "FUN_6f7067a0）→十静态名增删→F21E0(ctl,'Stand',registry,0,0) 两试＋"
      "'Ready' 匹配保 flag 非匹配置 0→F1FF0 兜底）；E8 恰 0＋无槽＝%s"
      "（静态不可达候选）；十静态＝%s＝%s"
      % ("OK" if ok_len and ok_p else "MISMATCH", "OK" if ok_z else "MISMATCH",
         tens, "OK" if ok_t and ok_str else "MISMATCH"))


def run_s3(img):
    w("== S3 FUN_6f709c20＝arg1 注册表域门 ==")
    ins = lin(img, F_9C20, 0x6F709D46)
    ok_len = len(ins) == 95 and ins[-1][0] == 0x6F709D45
    check("s3:len95", ok_len, "len=%d end=%08x" % (len(ins), ins[-1][0]))
    pins = [
        (0x6F709C45, "call 0x6f120634"),
        (0x6F709C51, "call 0x6f819154"),
        (0x6F709C56, "mov eax, dword ptr [ebx + 0x14]"),
        (0x6F709C67, "mov eax, dword ptr [ebx + 0x18]"),
        (0x6F709C6A, "cmp dword ptr [esi + eax], 0"),
        (0x6F709C82, "call 0x6f120634"),
        (0x6F709C8E, "call 0x6f819154"),
        (0x6F709C9F, "call 0x6f709ba0"),
        (0x6F709CA6, "jne 0x6f709d33"),
        (0x6F709CAD, "add esi, 0x68"),
        (0x6F709CB8, "mov eax, dword ptr [ebx + 4]"),
        (0x6F709CD0, "mov eax, dword ptr [ebx + 8]"),
        (0x6F709D08, "call 0x6f709ba0"),
        (0x6F709D0F, "je 0x6f709d33"),
        (0x6F709D12, "add edi, 0x68"),
        (0x6F709D1F, "mov eax, 1"),
        (0x6F709D36, "xor eax, eax"),
        (0x6F709D32, "ret"),
    ]
    ok_p = all(pin(img, va, want) for va, want in pins)
    check("s3:body_pins", ok_p, "18 站")
    e8 = e89_census(img, F_9C20)
    ok_e = e8 == [0x6F6F22AE]
    check("s3:e8_one", ok_e, str([hex(x) for x in e8]))
    sl = [v for v in imm32_va(img, F_9C20) if v and 0x6FA00000 <= v < 0x6FB00000]
    ok_s = sl == []
    check("s3:no_slot", ok_s, str([hex(x) for x in sl]))
    g1 = pin(img, 0x6F6F22A5, "mov eax, dword ptr [ebp + 8]")
    g2 = pin(img, 0x6F6F22AE, "call 0x6f709c20")
    g3 = pin(img, 0x6F6F22B5, "je 0x6f6f2311")
    check("s3:gate_ctx", g1 and g2 and g3, "F21E0 门语境 3 站")
    w("  95 条·18 站钉＝%s（#501 拷名→FUN_6f819154 规整→列表 B [ebx+0x14/18]"
      " 任一 FUN_6f709ba0≠0→ret 0／列表 A [ebx+4/8] 任一==0→ret 0／全过 ret 1"
      "·stride 0x68 {flag@0,名@4}）；E8 恰 1＝0x6f6f22ae＝%s·F21E0 门语境 3 站"
      "＝%s（arg1≠0 才调·eax=0 剔除候选）"
      % ("OK" if ok_len and ok_p else "MISMATCH", "OK" if ok_e else "MISMATCH",
         "OK" if g1 and g2 and g3 else "MISMATCH"))


def run_s4(img):
    w("== S4 FUN_6f709ba0＝动画名匹配体（alternate/alternateex 别名链） ==")
    ins = lin(img, F_9BA0, 0x6F709C16)
    ok_len = len(ins) == 47 and ins[-1][0] == 0x6F709C15
    check("s4:len47", ok_len, "len=%d end=%08x" % (len(ins), ins[-1][0]))
    pins = [
        (0x6F709BA2, "push 1"),
        (0x6F709BA8, "call 0x6f705b70"),
        (0x6F709BBF, "push 0x6f98a3a0"),
        (0x6F709BC5, "call 0x6f120682"),
        (0x6F709BD6, "push 0x6fa5025c"),
        (0x6F709BE1, "cmovne esi, eax"),
        (0x6F709BED, "mov esi, 0x6f98a3a0"),
        (0x6F709BFE, "call 0x6f705b70"),
        (0x6F709C12, "xor eax, eax"),
    ]
    ok_p = all(pin(img, va, want) for va, want in pins)
    check("s4:body_pins", ok_p, "9 站")
    ok_s = cstr(img, 0x6FA5025C) == b"alternateex"
    check("s4:altex", ok_s, repr(cstr(img, 0x6FA5025C)))
    h = lin(img, F_7B70, 0x6F705BBF)
    ok_h = len(h) >= 19
    ok_h1 = pin(img, 0x6F705B83, "cmp dword ptr [ebp + 8], 0")
    ok_h2 = pin(img, 0x6F705B9D, "call 0x6f120634")
    ok_h3 = pin(img, 0x6F705BBB, "call 0x6f819154")
    check("s4:7b70_head", ok_h and ok_h1 and ok_h2 and ok_h3, "")
    w("  47 条·9 站钉＝%s（FUN_6f705b70(A,B,1) 原样比较→Ordinal_509(B,"
      "'alternate',MAX) 匹配→esi=NULL/不匹配→esi='alternateex'@0x6fa5025c→"
      "Ordinal_509(B,esi,MAX) 非零支 FUN_6f705b70(A,esi,1)／零支 "
      "FUN_6f705b70(A,'alternate',1)→1/0）；0x6fa5025c='alternateex'＝%s；"
      "FUN_6f705b70 头段＝旗=0 双串 #501 拷+FUN_6f819154 规整后比较/旗≠0 原样"
      "＝%s" % ("OK" if ok_p else "MISMATCH", "OK" if ok_s else "MISMATCH",
                "OK" if ok_h and ok_h1 and ok_h2 and ok_h3 else "MISMATCH"))


def run_s5(img):
    w("== S5 FUN_6f7011a0＝加权随机选一体 ==")
    ins = lin(img, F_11A0, 0x6F7012F1)
    ok_len = len(ins) == 115 and ins[-1][0] == 0x6F7012F0
    check("s5:len115", ok_len, "len=%d end=%08x" % (len(ins), ins[-1][0]))
    pins = [
        (0x6F7011A8, "mov esi, dword ptr [ecx + 4]"),
        (0x6F7011B8, "jle 0x6f70125d"),
        (0x6F7011C1, "jb 0x6f70125d"),
        (0x6F7011CC, "and ecx, 0x80000007"),
        (0x6F7011F6, "movd xmm3, dword ptr [edi + eax*8 + 4]"),
        (0x6F7011E0, "movdqa xmm4, xmm5"),
        (0x6F70121A, "paddd xmm5, xmm3"),
        (0x6F701233, "paddd xmm4, xmm3"),
        (0x6F701243, "psrldq xmm0, 8"),
        (0x6F701259, "movd edx, xmm4"),
        (0x6F701280, "add edi, dword ptr [ecx + eax*8 + 4]"),
        (0x6F701284, "add ebx, dword ptr [ecx + eax*8 + 0xc]"),
        (0x6F7012A3, "cmp dword ptr [ebp - 0x10], 0"),
        (0x6F7012A9, "mov eax, 0x64"),
        (0x6F7012B0, "cmovl edx, eax"),
        (0x6F7012B3, "mov ecx, 1"),
        (0x6F7012B8, "call 0x6f704ee0"),
        (0x6F7012D0, "add edx, dword ptr [ecx]"),
        (0x6F7012D4, "jle 0x6f7012e7"),
        (0x6F7012E7, "mov eax, dword ptr [ebx + eax*8]"),
        (0x6F7012E0, "xor eax, eax"),
    ]
    ok_p = all(pin(img, va, want) for va, want in pins)
    check("s5:body_pins", ok_p, "21 站")
    e8 = e89_census(img, F_11A0)
    ok_e = e8 == [0x6F6F1C56, 0x6F6F232C, 0x6F71C808]
    check("s5:e8_three", ok_e, str([hex(x) for x in e8]))
    sl = [v for v in imm32_va(img, F_11A0) if v and 0x6FA00000 <= v < 0x6FB00000]
    ok_s = sl == []
    check("s5:no_slot", ok_s, str([hex(x) for x in sl]))
    c1 = pin(img, 0x6F6F2327, "xor edx, edx")
    c2 = pin(img, 0x6F6F232C, "call 0x6f7011a0")
    check("s5:f21e0_ctx", c1 and c2, "F21E0 随机选一语境（edx=0 无钳制）")
    w("  115 条·21 站钉＝%s（count [ecx+4]≤0/＜8 跳 SIMD；SIMD 8 路段 "
      "weights@+4 步 8 两 paddd+psrldq 横加＋标量对偶余段→Σ；钳制旗≠0→"
      "Σ=max(Σ,0x64) cmovl＝本窗新面；r=FUN_6f704ee0(1,Σ) e0314 join；首个累计"
      "≥r 返 value／穷尽返 0）；E8 恰 3＝%s（0x6f6f1c56/0x6f6f232c/0x6f71c808·"
      "F21E0 语境 edx=0＝%s）；无槽＝%s"
      % ("OK" if ok_len and ok_p else "MISMATCH", "OK" if ok_e else "MISMATCH",
         "OK" if c1 and c2 else "MISMATCH", "OK" if ok_s else "MISMATCH"))


def run_s6(img):
    w("== S6 FUN_6f6f3a10＝容器容量扩缩体 ==")
    ins = lin(img, F_3A10, 0x6F6F3AAA)
    ok_len = len(ins) == 61 and ins[-1][0] == 0x6F6F3AA7
    check("s6:len61", ok_len, "len=%d end=%08x" % (len(ins), ins[-1][0]))
    pins = [
        (0x6F6F3A23, "lea eax, [esi*8]"),
        (0x6F6F3A2A, "push 0x6fbb338c"),
        (0x6F6F3A31, "mov dword ptr [ebp - 4], ebx"),
        (0x6F6F3A34, "mov dword ptr [ebx], esi"),
        (0x6F6F3A36, "call 0x6f12062e"),
        (0x6F6F3A52, "call 0x6f120628"),
        (0x6F6F3A7E, "mov eax, dword ptr [esi + edi]"),
        (0x6F6F3A83, "mov eax, dword ptr [esi + edi + 4]"),
        (0x6F6F3A9C, "call 0x6f1205ce"),
        (0x6F6F3AA7, "ret 4"),
    ]
    ok_p = all(pin(img, va, want) for va, want in pins)
    check("s6:body_pins", ok_p, "10 站")
    e8 = e89_census(img, F_3A10)
    ok_e = len(e8) == 15
    check("s6:e15", ok_e, "n=%d %s" % (len(e8), [hex(x) for x in e8][:6]))
    sl = [v for v in imm32_va(img, F_3A10) if v and 0x6FA00000 <= v < 0x6FB00000]
    ok_s = sl == []
    check("s6:no_slot", ok_s, str([hex(x) for x in sl]))
    ok_td = cstr(img, 0x6FBB338C) == b".?AUObjectChance@@"
    check("s6:td", ok_td, repr(cstr(img, 0x6FBB338C)))
    j = pin(img, 0x6F72F5D4, "call 0x6f6f3a10")
    check("s6:e0300_join", j, "0x6f72f5d4∈FUN_6f72f580＝e0300 扩到 0x12 join")
    w("  61 条 ret 4·10 站钉＝%s（Storm!#405 0x6f12062e(旧,newcap*8,TD "
      "ObjectChance,-2,0x10) 重分配→NULL 回落 #401 0x6f120628+min 步 8 搬运+"
      "#403 0x6f1205ce 释放→[obj]=newcap/[obj+8]=newdata＝e0294 三 thunk join）；"
      "E8 恰 15 站＝%s（0x6f72f5d4∈FUN_6f72f580＝e0300『扩到 0x12』join 站钉"
      "＝%s）；无槽＝%s"
      % ("OK" if ok_len and ok_p else "MISMATCH", "OK" if ok_e else "MISMATCH",
         "OK" if j else "MISMATCH", "OK" if ok_s and ok_td else "MISMATCH"))


def run_s7(img):
    w("== S7 FUN_6f6ebeb0＝容量规整体 ==")
    ins = lin(img, F_EBB0, 0x6F6EBEE9)
    ok_len = len(ins) == 21 and ins[-1][0] == 0x6F6EBEE6
    check("s7:len21", ok_len, "len=%d end=%08x" % (len(ins), ins[-1][0]))
    pins = [
        (0x6F6EBEB3, "mov eax, dword ptr [ebp + 8]"),
        (0x6F6EBEB6, "cmp eax, 0x20"),
        (0x6F6EBEBB, "lea ecx, [eax - 1]"),
        (0x6F6EBEBE, "and ecx, eax"),
        (0x6F6EBECB, "mov ecx, 1"),
        (0x6F6EBED0, "cmp eax, ecx"),
        (0x6F6EBED2, "cmovb eax, ecx"),
        (0x6F6EBED6, "ret 4"),
        (0x6F6EBED9, "mov dword ptr [ecx + 0xc], 0x20"),
        (0x6F6EBEE6, "ret 4"),
    ]
    ok_p = all(pin(img, va, want) for va, want in pins)
    check("s7:body_pins", ok_p, "10 站")
    e8 = e89_census(img, F_EBB0)
    ok_e = len(e8) == 10
    check("s7:e10", ok_e, "n=%d" % len(e8))
    sl = [v for v in imm32_va(img, F_EBB0) if v and 0x6FA00000 <= v < 0x6FB00000]
    ok_s = sl == []
    check("s7:no_slot", ok_s, str([hex(x) for x in sl]))
    w("  21 条 ret 4·10 站钉＝%s（arg＜0x20→上取整 2 幂（and 链·min 1）／"
      "arg≥0x20→[ecx+0xc]=0x20 返 0x20＝e0229 join）；E8 恰 10 站＝%s；无槽"
      "＝%s" % ("OK" if ok_len and ok_p else "MISMATCH", "OK" if ok_e else "MISMATCH",
                "OK" if ok_s else "MISMATCH"))


def run_s8(img):
    w("== S8 FUN_6f819154 导入桩身份＋在档 join 复核 ==")
    ok_t = pin(img, 0x6F819154, "jmp dword ptr [0x6f94e61c]")
    check("s8:thunk", ok_t, "jmp [0x6f94e61c]")
    ok_405 = pin(img, 0x6F12062E, "jmp dword ptr [0x6f94e67c]")
    check("s8:405_slot", ok_405, "Storm!#405 IAT=0x6f94e67c")
    w("  FUN_6f819154＝FF 25 桩 jmp [0x6f94e61c]＝%s（Storm 导入族·序号未在档"
      "＝注记；FUN_6f705b70 旗=0 臂/FUN_6f709c20 作用于名串＝规整读法候选）；"
      "Storm!#405/#401/#403/#501/#506/#509 六 thunk 在档 join（e0294/e0053/"
      "e0331/R57）＝本窗三容器/三助写体引用全闭环"
      % ("OK" if ok_t else "MISMATCH"))


def main():
    if not WRITE and "--check" not in sys.argv:
        print("usage: probe_e0281_animhlp_ev.py [--write|--check]")
        return 2
    run_s0()
    img = Image(GAME_DLL)
    run_s1(img)
    run_s2(img)
    run_s3(img)
    run_s4(img)
    run_s5(img)
    run_s6(img)
    run_s7(img)
    run_s8(img)
    text = "\n".join(LINES) + "\n"
    reds = [c for c in CHECKS if not c[1]]
    if WRITE:
        with open(SUMM, "w", encoding="utf-8", newline="\n") as f:
            f.write(text)
        print("WROTE %s (%d lines)" % (SUMM, len(LINES)))
    print("checks: %d total, %d red" % (len(CHECKS), len(reds)))
    for c in reds:
        print("RED %s %s" % (c[0], c[2]))
    return 1 if reds else 0


if __name__ == "__main__":
    sys.exit(main())
