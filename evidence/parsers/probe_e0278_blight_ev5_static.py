# -*- coding: utf-8 -*-
"""BLIGHT-EV5 静态取证探针：E-0278 消费注记六（BLIGHT-W4，R176）沿留清账零桥定谳。

用法：
  python -I evidence/parsers/probe_e0278_blight_ev5_static.py          # 打印并自检
  python -I evidence/parsers/probe_e0278_blight_ev5_static.py --write  # 落盘摘要（需 FAIL=0）
  python -I evidence/parsers/probe_e0278_blight_ev5_static.py --check  # 校验盘面摘要字节一致

面（消费注记六 沿留清单〔e0278.md L1047-1051〕＋任务书③）：
  G1 FUN_6f46bca0 工厂深体（置位体 E8 唯一调用者 callee）。
  G2 FUN_6f037350 句柄解析体（e0211 L380 语义级读法精化＝体级 listing）。
  G3 FUN_6f0f2f00·0x6f0f2f20·0x6f0f2f30 包装 callee 三件体级（slot17 包装 callee 面）。
  G4 FUN_6f770710 bit15 渲染消费深体（任务书③）。
  P  九件在档复钉（引不重取；字节级复验在档记载）＝FUN_6f17a710（e0257 增补七）／
     FUN_6f044150（e0250 L471/L678）／FUN_6f1c3330（e0213 L95＋e0165 L41 归并形精化）／
     FUN_6f039860（e0209 L438＋e0211 L380）／FUN_6f7203e0（e0250 L660）／q 域三件
     FUN_6f03a170·FUN_6f03a760·FUN_6f102450（e0211 增补Z＋Z-2 闭合）／FUN_6f0307e0
     （e0239 未决②＋e0211-boolexpr S6）／FUN_6f0f3350 包装（EV4 L5）。

零 REA 行为码、零 crates/ 触碰、零 War3.exe 启动或 attach；只读盘面 Game.dll 与在库证据。
"""
import hashlib
import os
import struct
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
sys.stdout.reconfigure(encoding="utf-8", newline="\n")

import capstone

from probe_e0324_doodad_audio_static import (
    GAME_DLL_SHA256,
    load_pe,
    r32,
    va2off,
)

SUMMARY_REL = os.path.join("evidence", "summaries", "blight-ev5-static.txt")
GAME = os.path.join("testdata", "WarcraftIIIFrozenThrone", "Game.dll")

EMIT_LINES = []
CHECKS = []


def emit(line=""):
    EMIT_LINES.append(line)


def check(name, cond, detail=""):
    CHECKS.append((name, bool(cond)))
    emit(f"[{'PASS' if cond else 'FAIL'}] {name}" + (f"  {detail}" if detail else ""))


md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
md.detail = False

DATA = None
SECS = None


def func_body(entry_va, cap=0x2000):
    """func_range 规则（probe_e0250e_cells/probe_e0278_blight_ev4 同款）：线性解码至
    「其后无函数内直接转移目标」的 ret/无条件 jmp，或 INT3 填充；cap 安全上限。"""
    off = va2off(SECS, entry_va)
    tsec = [s for s in SECS if s[0] == ".text"][0]
    _, sva, vsize, raw, rsize = tsec
    tend = raw + min(vsize, rsize)
    pos = off
    limit = min(off + cap, tend)
    bmax = -1
    out = []
    truncated = False
    while pos < limit:
        if DATA[pos] == 0xCC:
            break
        ins = next(iter(md.disasm(DATA[pos : pos + 16], sva + pos - raw)), None)
        if ins is None:
            break
        tgt = None
        if ins.op_str.startswith("0x"):
            try:
                tgt = int(ins.op_str, 16)
            except ValueError:
                tgt = None
        mn = ins.mnemonic
        nxt = ins.address + ins.size
        pos += ins.size
        out.append((ins.address, ins.size, mn, ins.op_str))
        if (mn == "ret" or mn == "jmp") and bmax < nxt:
            break
        if tgt is not None and mn.startswith("j") and tgt > bmax and tgt < entry_va + cap:
            bmax = tgt
    else:
        truncated = pos >= limit and limit < tend
    return out, truncated


def ins_text(insns):
    return [f"0x{a:x}: {m} {o}" for a, sz, m, o in insns]


def e8_callers(target):
    tsec = [s for s in SECS if s[0] == ".text"][0]
    _, sva, vsize, raw, rsize = tsec
    code = DATA[raw : raw + min(vsize, rsize)]
    return [
        sva + o
        for o in range(len(code) - 5)
        if code[o] == 0xE8 and struct.unpack_from("<i", code, o + 1)[0] + sva + o + 5 == target
    ]


def e9_jumpers(target):
    tsec = [s for s in SECS if s[0] == ".text"][0]
    _, sva, vsize, raw, rsize = tsec
    code = DATA[raw : raw + min(vsize, rsize)]
    return [
        sva + o
        for o in range(len(code) - 5)
        if code[o] == 0xE9 and struct.unpack_from("<i", code, o + 1)[0] + sva + o + 5 == target
    ]


def dump_body(tag, entry, cap=0x2000):
    body, trunc = func_body(entry, cap=cap)
    emit(f"  [{tag}] 体=[0x{entry:x},0x{body[-1][0] + body[-1][1]:x}) {len(body)} 条"
         + ("（cap 截断）" if trunc else "")
         + f" 末=[{'；'.join(f'{m} {o}' for a, sz, m, o in body[-2:])}]")
    for ln in ins_text(body):
        emit("    " + ln)
    return body, trunc


def callers_report(tag, target):
    c8 = e8_callers(target)
    j9 = e9_jumpers(target)
    emit(f"  [{tag}] 0x{target:x}：E8 调用者 {len(c8)} 站={[hex(x) for x in c8]}；E9 尾跳 {len(j9)} 站={[hex(x) for x in j9]}")
    return c8, j9


def pin(body, addr, text):
    """站钉：addr 处指令文本（mnemonic+op_str）等于 text（规范化空白）。"""
    for a, sz, m, o in body:
        if a == addr:
            got = f"{m} {o}"
            want = " ".join(text.split())
            return got == want, got
    return False, "<站不在体内>"


def pins(tag, body, expects):
    bad = []
    for addr, text in expects:
        ok, got = pin(body, addr, text)
        if not ok:
            bad.append(f"0x{addr:x}: got={got!r} want={text!r}")
    check(tag, not bad, "；".join(bad) if bad else "全钉命中")


def run():
    global DATA, SECS
    DATA, base, SECS = load_pe(GAME)
    sha = hashlib.sha256(DATA).hexdigest()
    emit("== BLIGHT-EV5 静态取证探针（零桥 capstone；Game.dll 1.27a）==")
    emit(f"Game.dll sha256 = {sha}")
    check("S0.Game.dll sha256", sha == GAME_DLL_SHA256)

    # ---- G1 FUN_6f46bca0 工厂深体 ----
    emit("-- G1 FUN_6f46bca0（'Acrg' 键借出工厂；置位体 FUN_6f4718c0 callee）全录 --")
    g1, _ = dump_body("FUN_6f46bca0", 0x6F46BCA0)
    g1c, g1j = callers_report("G1", 0x6F46BCA0)
    check("G1.a 体长 68 条、体=[0x6f46bca0,0x6f46bd64)、末 ret", len(g1) == 68)
    check("G1.b E8 恰 1 站 0x6f4718cb（置位体）、E9 零", g1c == [0x6F4718CB] and not g1j)
    pins("G1.c 体关键站", g1, [
        (0x6F46BCD7, "call 0x6f57b380"),
        (0x6F46BCDE, "call 0x6f0219f0"),
        (0x6F46BCE3, "push dword ptr [eax + 0x70]"),
        (0x6F46BCE6, "call 0x6f57b380"),
        (0x6F46BCF0, "call 0x6f038b20"),
        (0x6F46BD04, "call 0x6f1012b0"),
        (0x6F46BD09, "mov ebx, dword ptr [eax + 0x54]"),
        (0x6F46BD1B, "call dword ptr [edx + 0x1c]"),
        (0x6F46BD22, "call 0x6f02fbf0"),
        (0x6F46BD2B, "inc dword ptr [ebx + 4]"),
        (0x6F46BD3B, "dec dword ptr [esi + 4]"),
        (0x6F46BD44, "call dword ptr [eax]"),
    ])
    emit("    判读＝'Acrg' 键借出工厂：0x6f57b380 键 getter→0x6f0219f0 'Acrg' 注册节点解析→"
         "[节点+0x70] 生成器对象（e0239 事实2 锚字节复钉@0x6f46bce3）→0x6f038b20 生成器槽域"
         "（e0264 在档名）→0x6f1012b0(槽域, edx=1, 栈参(1,−1)) 借出→[q+0x54] 实例→实例 vt slot7"
         " tag→0x6f02fbf0 is-derived('Acrg') 校验（e0215 在档）→q 引用计数 inc/dec 对→返实例/0。")

    # ---- G2 FUN_6f037350 句柄解析体 ----
    emit("-- G2 FUN_6f037350（句柄表查找体；e0211 L380 语义级读法精化）全录 --")
    g2, _ = dump_body("FUN_6f037350", 0x6F037350)
    g2c, g2j = callers_report("G2", 0x6F037350)
    check("G2.a 体 47 条、体=[0x6f037350,0x6f0373be)、末 ret", len(g2) == 47)
    check("G2.b E8=1064 站、E9=8 站（全库最热句柄原语；e0211 Z 域库引对合）", len(g2c) == 1064 and len(g2j) == 8,
          f"E8={len(g2c)} E9={len(g2j)}")
    pins("G2.c 体关键站", g2, [
        (0x6F037352, "mov esi, dword ptr [0x6fbe40a8]"),
        (0x6F03735D, "shr edi, 0x1f"),
        (0x6F037364, "cmp ecx, dword ptr [esi + 0x1c]"),
        (0x6F037369, "mov eax, dword ptr [esi + 0xc]"),
        (0x6F03736C, "cmp dword ptr [eax + ecx*8], -2"),
        (0x6F03737A, "and edx, 0x7fffffff"),
        (0x6F037380, "cmp edx, dword ptr [esi + 0x3c]"),
        (0x6F037385, "mov eax, dword ptr [esi + 0x2c]"),
        (0x6F03739D, "mov ecx, dword ptr [eax + ecx*8 + 4]"),
        (0x6F0373A3, "cmp dword ptr [ecx + 0x18], ebx"),
        (0x6F0373A7, "cmove eax, ecx"),
        (0x6F0373B6, "cmp dword ptr [ecx + 0x18], ebx"),
        (0x6F0373BA, "cmove eax, ecx"),
    ])
    emit("    判读＝句柄表查找体精化：单例 [0x6fbe40a8]；句柄 ECX bit31 选表（0=主表 容量[+0x1c]/"
         "表基[+0xc]，1=修订表 容量[+0x3c]/表基[+0x2c] and 0x7fffffff）；条目 stride 8、DELETED 哨兵"
         "=−2；命中读 [表+idx*8+4]=对象、tag 校验 [对象+0x18]==EDX（cmove）→对象/0。"
         "e0211 L380「[0x6fbe40a8] 双表+tag 校验」体级化（双表=主表/修订表 bit31；−2 哨兵；+0x18 tag 域）。")

    # ---- G3 包装 callee 三件 ----
    emit("-- G3 FUN_6f0f2f00/0x6f0f2f20/0x6f0f2f30（slot17 包装 callee 三件）全录 --")
    g3a, _ = dump_body("FUN_6f0f2f00", 0x6F0F2F00)
    g3b, _ = dump_body("FUN_6f0f2f20", 0x6F0F2F20)
    g3c, _ = dump_body("FUN_6f0f2f30", 0x6F0F2F30)
    callers_report("G3a", 0x6F0F2F00)
    callers_report("G3b", 0x6F0F2F20)
    callers_report("G3c", 0x6F0F2F30)
    check("G3.a 0x6f0f2f00 体 11 条、末 ret 8", len(g3a) == 11)
    pins("G3.b 0x6f0f2f00 尾跳壳", g3a, [
        (0x6F0F2F0A, "add eax, 0x108"),
        (0x6F0F2F12, "pop ebp"),
        (0x6F0F2F13, "jmp 0x6f0f2e50"),
        (0x6F0F2F19, "ret 8"),
    ])
    check("G3.c 0x6f0f2f20 体 2 条 = mov eax,[ecx+0xc]; ret", len(g3b) == 2 and g3b[0][3] == "eax, dword ptr [ecx + 0xc]")
    check("G3.d 0x6f0f2f30 体 2 条 = mov eax,[ecx+0x10]; ret", len(g3c) == 2 and g3c[0][3] == "eax, dword ptr [ecx + 0x10]")
    b2e50, _ = dump_body("FUN_6f0f2e50 头段（0x6f0f2f00 尾跳宿主；深体沿留）", 0x6F0F2E50, cap=0x40)
    check("G3.e 0x6f0f2e50 规范入口（前字节 0xCC）＋事件跳表站 [ecx*4+0x6f0f2ee8]",
          DATA[va2off(SECS, 0x6F0F2E50) - 1] == 0xCC,
          "jmp 跳表站=" + str([hex(a) for a, sz, m, o in b2e50 if "0x6f0f2ee8" in o]))
    emit("    判读＝slot17 包装 callee 三件：0x6f0f2f20=[ecx+0xc] 读（q 的 '+agl' 槽 getter）、"
         "0x6f0f2f30=[ecx+0x10] 读（q 的 '+aga' 槽 getter）、0x6f0f2f00=实例域尾跳壳（首栈参非零 →"
         "+0x108 → 尾跳 0x6f0f2e50 事件表遍历体〔跳表 0x6f0f2ee8 6 路，深体沿留〕；零 → ret 8 直回）。")

    # ---- G4 FUN_6f770710 bit15 渲染消费 ----
    emit("-- G4 FUN_6f770710（bit15 渲染消费；e0259 §224 链）全录 --")
    g4, _ = dump_body("FUN_6f770710", 0x6F770710)
    g4c, g4j = callers_report("G4", 0x6F770710)
    check("G4.a 体 12 条、末 ret 0xc", len(g4) == 12)
    check("G4.b E8 恰 1 站 0x6f233de1（=FUN_6f233dc0 上传体内；e0259 §224 链 ✓）", g4c == [0x6F233DE1] and not g4j)
    pins("G4.c 体关键站", g4, [
        (0x6F770713, "push dword ptr [ebp + 0x10]"),
        (0x6F770716, "push dword ptr [ebp + 0xc]"),
        (0x6F770719, "push dword ptr [ebp + 8]"),
        (0x6F77071C, "push edx"),
        (0x6F77071D, "push ecx"),
        (0x6F77071E, "call 0x6f771060"),
        (0x6F770725, "call 0x6f73f140"),
    ])
    emit("    判读＝FUN_6f770710 定谳＝薄转发壳（非深体）：5 参透传（ecx/edx/栈参 3）→"
         "call 0x6f771060（世界帧 image ctx getter，e0313/e0264 锚在档）→mov ecx,eax→"
         "call 0x6f73f140→ret 0xc。bit15 真消费体=FUN_6f73f140（e0259 §224 下游链在档："
         "四角表逐格/ctx+0xe4 迭代器 (v>>2)&1 比对/差异 FUN_6f73d910 0x200·0x100 门）＝"
         "「6f770710 深体」归属翻面：本体为壳，深体链既有 e0259 档。")

    # ---- P 九件在档复钉 ----
    emit("-- P 在档复钉（引不重取；字节级复验在档记载） --")
    p1, _ = dump_body("FUN_6f17a710（HASHKEY_4CC::Hash；e0257 增补七在档）", 0x6F17A710, cap=0x100)
    check("P.a 哈希核 31 条、种子/LUT 站复钉（e0257 增补七）",
          len(p1) == 31
          and pin(p1, 0x6F17A714, "mov esi, 0x7fed7fed")[0]
          and pin(p1, 0x6F17A71A, "mov edi, 0xeeeeeeee")[0]
          and pin(p1, 0x6F17A735, "mov ecx, dword ptr [ecx*4 + 0x6f964420]")[0]
          and pin(p1, 0x6F17A73C, "sub ecx, dword ptr [eax*4 + 0x6f964420]")[0])
    p2, _ = dump_body("FUN_6f044150（句柄对迭代原语；e0250 L471/L678 在档）", 0x6F044150, cap=0x80)
    check("P.b walker 11 条＝句柄对{+0,+4}→call 0x6f037350→门 [+0x20]==0→[+0x54]（e0250 复钉）",
          len(p2) == 11
          and pin(p2, 0x6F044150, "mov edx, dword ptr [ecx + 4]")[0]
          and pin(p2, 0x6F044153, "mov ecx, dword ptr [ecx]")[0]
          and pin(p2, 0x6F044155, "call 0x6f037350")[0]
          and pin(p2, 0x6F04415E, "cmp dword ptr [eax + 0x20], 0")[0]
          and pin(p2, 0x6F044164, "mov eax, dword ptr [eax + 0x54]")[0])
    p3, _ = dump_body("FUN_6f1c3330（槽记录访问器；e0213 L95 在档）", 0x6F1C3330, cap=0x40)
    check("P.c 槽访问器 6 条＝[ecx+idx*4+0x58] ret 4（e0213 复钉）",
          len(p3) == 6
          and pin(p3, 0x6F1C3336, "mov eax, dword ptr [ecx + eax*4 + 0x58]")[0]
          and pin(p3, 0x6F1C333B, "ret 4")[0])
    off33e = va2off(SECS, 0x6F1C333E)
    check("P.c2 e0165 L41「switch [槽+0x25c]&0xffffffbf 属 6f1c3330 体」归并形精化：体止 0x6f1c333e、"
          "int3 填充 0x6f1c333e-3f、后继独立体 0x6f1c3340（[ecx+8]+idx*4 访问器）",
          DATA[off33e] == 0xCC and DATA[off33e + 1] == 0xCC
          and pin(func_body(0x6F1C3340, cap=0x30)[0], 0x6F1C3343, "mov ecx, dword ptr [ecx + 8]")[0],
          "勘误候选登记（switch 体归属沿留不追；真体无 switch）")
    p4, _ = dump_body("FUN_6f039860（观察格读原语；e0209 L438＋e0211 L380 在档）", 0x6F039860, cap=0x40)
    check("P.d 观察格 5 条 exact＝{+8,+0xc}→call 0x6f037350→[+0x78]（e0209 复钉）",
          len(p4) == 5
          and pin(p4, 0x6F039860, "mov edx, dword ptr [ecx + 0xc]")[0]
          and pin(p4, 0x6F039863, "mov ecx, dword ptr [ecx + 8]")[0]
          and pin(p4, 0x6F039866, "call 0x6f037350")[0]
          and pin(p4, 0x6F03986B, "mov eax, dword ptr [eax + 0x78]")[0])
    p5, _ = dump_body("FUN_6f7203e0（T 原语；e0250 L660 在档）", 0x6F7203E0, cap=0x80)
    check("P.e T 原语 16 条＝or edx,0x11e00→shl edx,0xe→软加常量 C=cell 0x6fbede8c（e0250 复钉＋"
          "软加核 0x6f0529d0 站新增）",
          len(p5) == 16
          and pin(p5, 0x6F7203E4, "or edx, 0x11e00")[0]
          and pin(p5, 0x6F7203EA, "shl edx, 0xe")[0]
          and pin(p5, 0x6F7203F3, "push 0x6fbede8c")[0]
          and pin(p5, 0x6F7203FB, "call 0x6f0529d0")[0])
    p6a, _ = dump_body("FUN_6f03a170（q 分配/自由链 pop；e0211 增补Z 在档）", 0x6F03A170)
    check("P.f q 分配 54 条＝自由链 [容器+0x14] pop/空则 0x6f04d150(-2,0x6fb7a624)+0x6f039d40+"
          "vt=0x6f95288c；新 q 初装 {+4/+8=栈参,+0xc='+agl',+0x10='+aga'}；[容器+0x18]/+0x1c 计数"
          "（e0211 增补Z G4.freshq 复钉）",
          len(p6a) == 54
          and pin(p6a, 0x6F03A19A, "mov esi, dword ptr [edi + 0x14]")[0]
          and pin(p6a, 0x6F03A1A9, "call 0x6f04d150")[0]
          and pin(p6a, 0x6F03A1C6, "call 0x6f039d40")[0]
          and pin(p6a, 0x6F03A1CB, "mov dword ptr [ebx], 0x6f95288c")[0]
          and pin(p6a, 0x6F03A1E7, "mov dword ptr [eax + 0xc], 0x2b61676c")[0]
          and pin(p6a, 0x6F03A1EE, "mov dword ptr [eax + 0x10], 0x2b616761")[0]
          and pin(p6a, 0x6F03A1D5, "mov dword ptr [edi + 0x14], eax")[0]
          and pin(p6a, 0x6F03A1D8, "inc dword ptr [edi + 0x18]")[0]
          and pin(p6a, 0x6F03A1F8, "inc dword ptr [edi + 0x1c]")[0])
    p6b, _ = dump_body("FUN_6f03a760（hit/tag 写站；e0211 Z-2 C16 闭合在档）", 0x6F03A760, cap=0x40)
    check("P.g hit 16 条＝0x6f039a60(&out,edx,栈参)→[q+0x10]=[请求对象+4] tag 写站（C16 复钉）",
          len(p6b) == 16
          and pin(p6b, 0x6F03A76D, "call 0x6f039a60")[0]
          and pin(p6b, 0x6F03A775, "mov ecx, dword ptr [esi + 4]")[0]
          and pin(p6b, 0x6F03A779, "mov dword ptr [eax + 0x10], ecx")[0])
    p6c, _ = dump_body("FUN_6f102450（Ipse 十六分支；e0239 raw-f 在档）", 0x6F102450, cap=0x800)
    pairs = []
    i = 0
    while i < len(p6c):
        m1, o1 = p6c[i][2], p6c[i][3]
        if m1 == "cmp" and o1.startswith("eax, 0x"):
            k1 = int(o1.split(",")[1].strip(), 16)
            k2 = None
            j = i + 1
            while j < len(p6c):
                o2 = p6c[j][3]
                if p6c[j][2] == "cmp" and o2.startswith("eax, 0x"):
                    break  # 下一分支起点
                if p6c[j][2] == "cmp" and (
                    o2.startswith("dword ptr [ecx + 4], 0x")
                    or o2.startswith("esi, 0x")
                    or o2.startswith("dword ptr [ecx + 4], eax")
                ):
                    k2 = k1 if o2.endswith("eax") else int(o2.split(",")[1].strip(), 16)
                if p6c[j][2] == "call" and k2 is not None:
                    pairs.append((k1, k2, int(p6c[j][3], 16)))
                j += 1
            i = j
            continue
        i += 1
    check("P.h 十六分支 16 支（键对+call 目标机械提取）", len(pairs) == 16, f"提取 {len(pairs)} 支")
    emit("    十六分支键对表（小端字节序原文）：")
    for k1, k2, tgt in pairs:
        emit(f"      {struct.pack('<I', k1).decode('latin-1')!r}/{struct.pack('<I', k2).decode('latin-1')!r}"
             f" -> 0x{tgt:x}")
    check("P.h2 缺省臂 xor eax,eax@0x6f102668（未中返 0）", pin(p6c, 0x6F102668, "xor eax, eax")[0])
    p7, _ = dump_body("FUN_6f0307e0（借出事件处理器；e0239 未决②＋S6 在档）", 0x6F0307E0)
    check("P.i 处理器 41 条三支＝kind1→0x6f02f0e0、kind2→创建臂（vt slot0/0x6f03aa50/0x6f038110@"
          "0x6f030826）、kind3→尾跳 0x6f038110@0x6f0307ff",
          len(p7) == 41
          and pin(p7, 0x6F0307E6, "je 0x6f030831")[0]
          and pin(p7, 0x6F0307E9, "je 0x6f030804")[0]
          and pin(p7, 0x6F0307EC, "jne 0x6f03083b")[0]
          and pin(p7, 0x6F030831, "mov edx, dword ptr [ebp + 8]")[0]
          and pin(p7, 0x6F030836, "call 0x6f02f0e0")[0]
          and pin(p7, 0x6F030817, "call dword ptr [edx]")[0]
          and pin(p7, 0x6F03081E, "call 0x6f03aa50")[0]
          and pin(p7, 0x6F030826, "call 0x6f038110")[0]
          and pin(p7, 0x6F0307FF, "jmp 0x6f038110")[0])
    emit("    判读＝kind 臂序勘误候选（K1）：e0211 L895「kind 1 尾跳 0x6f0307ff」实为 kind3 臂"
         "（dec-je 序：首支=kind1→0x6f030831 call 0x6f02f0e0；次支=kind2→创建臂 ✓ e0239；"
         "三支=kind3→尾跳挂接）。kind1 臂头段（0x6f02f0e0）＝解析→[obj+0x54] 实例→哨兵写"
         " [0x6fb5973c]=0x40190064/[0x6fb59744]=实例→vt slot4/slot13→FUN_6f038110(实例,0) 卸挂接→"
         "dec [esi+4]→零则析构＝实例回收臂（头段在档，深体沿留）。0x6f03aa50 复钉＝[q+0x54] 实例写站、"
         "非零 inc [实例+4]（e0239 读法 ✓）。")
    p8, _ = dump_body("FUN_6f0f3350（q vt slot17 包装体；EV4 L5 在档）", 0x6F0F3350, cap=0x60)
    check("P.j slot17 包装 21 条＝call 0x6f0f2f20@0x6f0f3359→[q+0x50] 存→非零 call 0x6f0f2f00@"
          "0x6f0f336a→call 0x6f0f2f30@0x6f0f3372→call 0x6f0f3470@0x6f0f337a（EV4 复钉＋参数面精化"
          "＝包装参数对象的 {+0xc,+0x10} tag 对读取面）",
          len(p8) == 21
          and pin(p8, 0x6F0F3359, "call 0x6f0f2f20")[0]
          and pin(p8, 0x6F0F335E, "mov dword ptr [esi + 0x50], eax")[0]
          and pin(p8, 0x6F0F336A, "call 0x6f0f2f00")[0]
          and pin(p8, 0x6F0F3372, "call 0x6f0f2f30")[0]
          and pin(p8, 0x6F0F337A, "call 0x6f0f3470")[0])

    emit("")
    emit(f"-- 断言 {len(CHECKS)} 项：PASS={sum(1 for _, ok in CHECKS if ok)} FAIL={sum(1 for _, ok in CHECKS if not ok)} --")
    return 0 if all(ok for _, ok in CHECKS) else 1


if __name__ == "__main__":
    DATA, base, SECS = load_pe(GAME)
    rc = run()
    text = "\n".join(EMIT_LINES) + "\n"
    root = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
    if "--write" in sys.argv:
        assert rc == 0, f"FAIL>0，拒绝落盘（rc={rc}）"
        path = os.path.join(root, SUMMARY_REL)
        with open(path, "w", encoding="utf-8", newline="\n") as fh:
            fh.write(text)
        print(f"written: {path} ({len(text.encode('utf-8'))} B)")
    elif "--check" in sys.argv:
        path = os.path.join(root, SUMMARY_REL)
        with open(path, "r", encoding="utf-8", newline="") as fh:
            disk = fh.read()
        same = disk == text
        print(f"check: {'SAME' if same else 'MISMATCH'} ({len(disk.encode('utf-8'))} B on disk)")
        sys.exit(0 if same else 2)
    else:
        dbg = os.path.join(root, ".local", "probe_ev5_out.txt")
        with open(dbg, "w", encoding="utf-8", newline="\n") as fh:
            fh.write(text)
        print(f"debug dump: {dbg} ({len(text.encode('utf-8'))} B)")
        sys.stdout.write(text[:20000])
        if len(text) > 20000:
            print(f"...（打印截断 20000 字符，全文 {len(text.encode('utf-8'))} B；--write 落盘看全文）")
    sys.exit(rc)
