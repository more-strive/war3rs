#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""E-0279b 增补探针（AUDIO-EV2 纯取证窗 2026-12-09）：单位死亡音源闭合＋12-03 死亡链勘误＋E-0280① 执行台向量。

四问（查库先行：12-03 尾项窗已闭 E-0279②③④/34 站表/遍历体/拼接体、E-0283 已闭旗标表+da10 asm；
本班只铺真空洞——死亡音真源与 +0x70 极性的执行级向量，零 REA job、零进程启动）：
  Q1 静态：FUN_6f765130 魔数分派表（SND 臂＝add ecx,4 跳「X」交 4 字符码）→
     FUN_6f33b210 AnimLookups 解析器（首字符类别门→FUN_6f04f160 首 4 字节键→
     FUN_6f3329f0 查 0x6fbe6094 表→节点+0x1c SoundLabel→FUN_6f33b890）；
     表静态初始化 FUN_6f008d30（vtable 0x6f989900/FUN_6f316d20）+装载体 FUN_6f32f2c0
     （AnimLookups 路径、X1=码/X2=SoundLabel、节点{+4 哈希,+0x1c 标签}）；
     触发侧 FUN_6f12ec90→FUN_6f77c280→FUN_6f77cdd0→[model+0xcc](名,&pos)；
     每体事件回调安装 FUN_6f186d30（7 直调方，4 站 edx=0x6f765130）。
  Q2 语料：修正 EVTS 节点遍历（incl+0x50 名头+KEVT 子块步进）→全 3286 .mdx 普查
     TTTX 码形→AnimLookups.SoundLabel→AnimSounds.SoundName 联查（死亡钉 5 枚）。
  Q3 执行台 A：FUN_6f32da10 全体（真字节+桩替身）V1–V10——+0x70 save/restore 极性
     （提交≠0 恢复旧序号/==0 保持新序号+FUN_6f335520），三模式/越界/零变体/
     SCALEPRIORITY 加序号/master 门，全部真 RNG 真字节执行。
  Q4 执行台 B：真静态初始化+真 FUN_6f32f2c0 装载+真 FUN_6f33b210 消费端到端——
     4 钉码（每桶一枚）命中捕获 SoundLabel，缺席码 miss，M 首字类别门执行级反证。

钉值纪律：本件全部期望值机械引用真实字节/真实语料/真实执行读数（先跑后钉，
与在档 e0279 增补⑤「6f653150 死亡音链」读法的勘误关系见 Q1 勘误注记段）；
消费窗零 REA job；不启动任何进程（unicorn 为指令语义器）。
用法：python -I probe_e0279b_sndx_deathchain.py [--write]
摘要：evidence/summaries/e0279b-sndx-deathchain.txt（--write；自检全过才写；
     无时间戳/无环境值，双跑同 sha256）。
"""
import hashlib
import os
import re
import struct
import sys

sys.stdout.reconfigure(encoding="utf-8", newline="\n")
HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.normpath(os.path.join(HERE, "..", ".."))
sys.path.insert(0, HERE)
from probe_ui_audio_render_tail_static import Image, DIGEST, DLL, pe_imports  # noqa: E402
from probe_e0130_mpq_effective import Arch  # noqa: E402

WRITE = "--write" in sys.argv
SUMM = os.path.join(ROOT, "evidence", "summaries", "e0279b-sndx-deathchain.txt")
GAME = os.path.join(ROOT, "testdata", "WarcraftIIIFrozenThrone")
out = []
CHECKS = []


def w(s=""):
    out.append(s)


def check(name, cond, detail=""):
    CHECKS.append((name, bool(cond)))
    if not cond:
        print("FAIL: %s %s" % (name, detail))


def dis(img, va, count, maxbytes=None):
    return [(i.address, i.mnemonic, i.op_str, i.bytes.hex()) for i in img.dis(va, count, (maxbytes or count * 15))]


_NORM = re.compile(r"(dword|byte|word|ptr|\s+)")


def norm(s):
    return _NORM.sub("", s)


def find(d, addr, mnem=None, opsub=None):
    """断言辅助：在 dump 行里找 (addr[,mnem][,op 子串])；op 双侧 norm（抹尺寸前缀/空格）。"""
    for a, m, o, _hx in d:
        if a != addr:
            continue
        if mnem is not None and m != mnem:
            continue
        if opsub is not None and norm(opsub) not in norm(o):
            continue
        return True
    return False


# ---------------------------------------------------------------- S1 静态分派表
def s1_dispatch():
    img = Image(DLL)
    check("s0:sha256", hashlib.sha256(img.data).hexdigest() == DIGEST)
    d = dis(img, 0x6F765130, 4)
    check("s1:6f765130-prologue",
          find(d, 0x6F765130, "push", "ebp") and find(d, 0x6F765135, "and", "eax,0xffffff"),
          str(d[:2]))
    tab = [(0x6F76513A, 0x4C5053, "SPL"), (0x6F765152, 0x545046, "FPT"),
           (0x6F76516A, 0x444E53, "SND"), (0x6F765181, 0x4E5053, "SPN"),
           (0x6F765191, 0x524255, "UBR"), (0x6F7651B7, 0x46524D, "MRF"),
           (0x6F7651C7, 0x44524D, "MRD")]
    ok = True
    for va, imm, tag in tab:
        dd = dis(img, va, 1)
        ok = ok and find(dd, va, "cmp", "%x" % imm)
        ok = ok and img.cstr(va + 1, 4)[:3] == tag
    check("s1:magic-table-7", ok)
    # SND 臂：push 0; push 0; add ecx,4; call 0x6f33b210（add ecx,4＝跳「SNDX」交码）
    d = dis(img, 0x6F765171, 3)
    arm = find(d, 0x6F765171, "push", "0") and find(d, 0x6F765173, "push", "0") and \
        find(d, 0x6F765175, "add", "ecx,4")
    jmp = dis(img, 0x6F765178, 1)
    arm = arm and jmp and jmp[0][1] == "call" and int(jmp[0][2], 16) == 0x6F33B210
    check("s1:snd-arm-skipX", arm, str(d))
    # 分派指纹＝「and eax,0xffffff」后 12 字节内跟「cmp eax,3字符ASCII+NUL」——
    # （剥 tag 字节习语全库常见，指纹条件才是魔数分派族的全谱）
    hits = []
    i = img.data.find(b"\x25\xff\xff\xff\x00", img.text[3], img.text[3] + img.text[4])
    while i >= 0:
        va = img.text[1] + (i - img.text[3])
        and_at = None
        for st in range(11, -1, -1):
            ins = img.dis(va - st, 1, 20)
            if ins and ins[0].address <= va < ins[0].address + ins[0].size and \
                    ins[0].mnemonic == "and":
                and_at = ins[0].address
                break
        if and_at is not None:
            for ins in img.dis(and_at, 14, 48):
                if ins.mnemonic == "cmp" and any(
                        op.type == 2 and (op.imm >> 24) == 0 and
                        all(0x20 <= ((op.imm >> s) & 0xFF) <= 0x7E for s in (0, 8, 16))
                        for op in ins.operands):
                    hits.append(and_at)
                    break
                if ins.address > and_at + 12:
                    break
        i = img.data.find(b"\x25\xff\xff\xff\x00", i + 1, img.text[3] + img.text[4])
    check("s1:and-mask-sites-2", hits == [0x6F765135, 0x6F76C6F2], ",".join(hex(x) for x in hits))
    d = dis(img, 0x6F76C6F0, 10)
    b2 = find(d, 0x6F76C6F7, "cmp", "0x444e53") and find(d, 0x6F76C702, "add", "ecx,4") and \
        find(d, 0x6F76C705, "call", "0x6f33b210") and find(d, 0x6F76C70A, "ret", "4")
    check("s1:second-site-body", b2)
    refs = img.imm_refs(0x6F76C6F0)
    check("s1:second-site-installer",
          refs == [(0x6F76C8FB, "mov edx, 0x6f76c6f0")], str(refs))
    refs = img.imm_refs(0x6F765130)
    check("s1:dispatch-refs-20", len(refs) == 20, str(len(refs)))
    return img


# ------------------------------------------------- S1b FUN_6f33b210/6f3329f0 静态
def s1b_resolver(img):
    d = dis(img, 0x6F33B210, 90)
    pins = [
        (0x6F33B224, "mov", "esi,ecx"),          # esi=名（调用方已 add ecx,4）
        (0x6F33B241, "mov", "cl,byte[esi]"),      # 首字符
        (0x6F33B243, "mov", "eax,[0x6fb694a4]"),  # 类别门字
        (0x6F33B248, "cmp", "cl,0x46"),           # F→&0x10
        (0x6F33B251, "cmp", "cl,0x41"),           # A→bit31
        (0x6F33B25A, "cmp", "cl,0x4d"),           # M→&0x40
        (0x6F33B263, "cmp", "cl,0x4b"),           # K→&0x40
        (0x6F33B26C, "mov", "ecx,esi"),
        (0x6F33B26E, "call", "0x6f04f160"),       # 首 4 字节键
        (0x6F33B273, "push", "0x6fbe61e0"),
        (0x6F33B279, "mov", "ecx,0x6fbe6094"),    # AnimLookups 表宿主
        (0x6F33B27E, "call", "0x6f3329f0"),
        (0x6F33B287, "je", "0x6f33b22d"),         # miss→返 0
        (0x6F33B28F, "call", "0x6f13faa0"),       # 请求 ctor
        (0x6F33B2AB, "mov", "[ebp-0x90],2"),      # kind=2
        (0x6F33B2C0, "mov", "ecx,[esi+0x1c]"),    # 节点+0x1c＝SoundLabel
        (0x6F33B2C3, "call", "0x6f33b890"),       # 通道门→播放核
        (0x6F33B2D7, "ret", "8"),
    ]
    ok = all(find(d, a, m, o.replace(" ", "")) for a, m, o in pins)
    check("s1b:6f33b210-body-pins", ok)
    d = dis(img, 0x6F3329F0, 30)
    pins = [
        (0x6F3329F6, "mov", "eax,[esi+0x24]"),    # 掩码
        (0x6F3329FE, "mov", "edx,[ebp+8]"),       # 栈参=哈希
        (0x6F332A06, "mov", "eax,[esi+0x1c]"),    # 桶基
        (0x6F332A0C, "mov", "eax,[esi+8]"),       # 桶+8＝首节点
        (0x6F332A13, "cmp", "[eax+4],edx"),       # 节点+4＝哈希键
    ]
    ok = all(find(d, a, m, o.replace(" ", "")) for a, m, o in pins)
    check("s1b:6f3329f0-body-pins", ok)
    d = dis(img, 0x6F04F160, 20)
    ok = find(d, 0x6F04F170, "mov", "cl,[edx+esi]") and find(d, 0x6F04F181, "shl", "eax,8") and \
        find(d, 0x6F04F186, "cmp", "edx,4")
    check("s1b:6f04f160-first4key", ok)
    # 静态初始化 FUN_6f008d30：ctor+虚表+atexit
    d = dis(img, 0x6F008D30, 8)
    ok = find(d, 0x6F008D30, "mov", "ecx,0x6fbe6094") and find(d, 0x6F008D35, "call", "0x6f316d20") and \
        find(d, 0x6F008D3F, "mov", "[0x6fbe6094],0x6f989900")
    check("s1b:static-init-animlookups", ok)
    # 装载体 FUN_6f32f2c0：路径串/列序/节点字段
    d = dis(img, 0x6F32F2C0, 60)
    ok = find(d, 0x6F32F2C9, "mov", "ecx,0x6f98915c") and \
        img.cstr(0x6F98915C) == "UI\\SoundInfo\\AnimLookups" and \
        find(d, 0x6F32F325, "call", "0x6f04f160") and \
        find(d, 0x6F32F32E, "mov", "ecx,0x6fbe6094") and \
        find(d, 0x6F32F336, "call", "0x6f32d290") and \
        find(d, 0x6F32F34A, "mov", "[edi+4],ebx") and \
        find(d, 0x6F32F355, "mov", "[edi+0x1c],eax")
    check("s1b:loader-6f32f2c0", ok)
    imp_ok = img.r(0x6F120688, 6).hex() == "ff25b8e6946f"  # jmp [0x6f94e6b8]
    check("s1b:label-intern-storm507", imp_ok,
          img.r(0x6F120688, 6).hex())  # 槽=Storm!#507 串拷（E-0304 名表四导入钉）


# ------------------------------------------------- S1c 触发侧/安装侧/勘误素材
def s1c_firing(img):
    d = dis(img, 0x6F12EC90, 12)
    ok = find(d, 0x6F12EC9C, "mov", "ecx,[esi+0x98]") and find(d, 0x6F12ECA6, "add", "edx,0x5c") and \
        find(d, 0x6F12ECA9, "call", "0x6f77c280")
    check("s1c:peranim-fire-entry", ok)
    d = dis(img, 0x6F77C280, 30)
    ok = find(d, 0x6F77C2B5, "call", "0x6f77cdd0") and find(d, 0x6F77C2BA, "add", "edi,0xdc") and \
        find(d, 0x6F77C28F, "mov", "esi,[ebx+0x44]")
    check("s1c:record-loop", ok)
    d = dis(img, 0x6F77CDD0, 150)
    ok = find(d, 0x6F77CDF1, "test", "byte[edi+0x54],8") and \
        find(d, 0x6F77CF1F, "push", "[edi+0xd0]") and \
        find(d, 0x6F77CF25, "mov", "eax,[edi+0xcc]") and \
        find(d, 0x6F77CF2B, "call", "eax")
    check("s1c:callback-invocation", ok)
    d = dis(img, 0x6F7782C0, 10)
    ok = find(d, 0x6F7782C3, "test", "byte[ecx+0x54],0x80") and \
        find(d, 0x6F7782CC, "mov", "[ecx+0xcc],edx") and find(d, 0x6F7782D2, "mov", "[ecx+0xd0],eax")
    check("s1c:callback-setter", ok)
    callers = img.find_calls(0x6F186D30)
    expect = [0x6F0A3AF3, 0x6F33DF0C, 0x6F33DF5D, 0x6F4D0EBF, 0x6F63CDD1, 0x6F673CA4, 0x6F6A5B3F]
    check("s1c:setter-callers-7", callers == expect, ",".join(hex(x) for x in callers))
    edx_sites = [a for a, t in img.imm_refs(0x6F765130) if t.startswith("mov edx")]
    check("s1c:edx-6f765130-sites-4",
          sorted(edx_sites) == sorted([0x6F33DF56, 0x6F63CDCC, 0x6F673C9F, 0x6F6A5B3A]),
          ",".join("%08x %s" % r for r in img.imm_refs(0x6F765130) if r[0] in edx_sites))
    # 勘误素材：12-03 增补⑤ 所录「链中站」的逐站定性——三者为叶单例取表器
    # （体仅调 6f18e390+各自标签注册器；相互零调用；结果作为 6f6a0b10 尾调 6f33def0 的栈参）
    getset = {0x6F6A7730: 0x6F6A73E0, 0x6F6A7760: 0x6F6A74C0, 0x6F6A7700: 0x6F6A6F50}
    ok = True
    for va, reg in getset.items():
        d = dis(img, va, 8)
        ok = ok and any(a == va and m == "mov" and o.startswith("eax, dword ptr [0x6fbed14") for a, m, o, _ in d)
        callees = set(int(o, 16) for a, m, o, _hx in d if m == "call")
        ok = ok and callees == {0x6F18E390, reg}
    check("s1c:singleton-getter-leaf", ok)  # 叶性⇒三者互不为被调
    d = dis(img, 0x6F6A0B10, 45)
    ok = find(d, 0x6F6A0B46, "push", "eax") and find(d, 0x6F6A0B47, "call", "0x6f6a7730") and \
        find(d, 0x6F6A0B4C, "push", "eax") and find(d, 0x6F6A0B4D, "call", "0x6f6a7760") and \
        find(d, 0x6F6A0B52, "push", "eax") and find(d, 0x6F6A0B53, "call", "0x6f6a7700") and \
        find(d, 0x6F6A0B5F, "call", "0x6f33def0")
    check("s1c:getters-as-argchain", ok)
    d = dis(img, 0x6F33DEF0, 20)
    ok = find(d, 0x6F33DF02, "call", "0x6f186a90") and find(d, 0x6F33DF0C, "call", "0x6f186d30") and \
        find(d, 0x6F33DF16, "call", "0x6f3393e0") and find(d, 0x6F33DF1D, "ret", "0x18")
    check("s1c:6f33def0-content-tail", ok)
    d = dis(img, 0x6F187220, 4)
    ok = find(d, 0x6F187220, "mov", "ecx,[ecx+0x20]") and find(d, 0x6F187225, "jne", "0x6f134be0")
    check("s1c:6f187220-nullgate", ok)


# ------------------------------------------------- S1d 单位音组域（ack 组合件）
def s1d_ack_domain(img):
    names = [img.cstr(img.u32(0x6FB696B4 + 4 * k)) for k in range(10)]
    check("s1d:ack-suffix-table",
          names == ["What", "Pissed", "Yes", "YesAttack", "Ready", "Warcry",
                    "UnderAttackSound", "TownAttackSound", "AllyUnderAttackSound",
                    "AllyTownUnderAttackSound"], str(names))
    check("s1d:ack-builder-callers",
          img.find_calls(0x6F33DED0) == [0x6F33BE0C] and
          img.find_calls(0x6F326240) == [0x6F33BDC0],
          str(img.find_calls(0x6F33DED0)))
    bcb0 = img.find_calls(0x6F33BCB0)
    check("s1d:ack-player-callers-6",
          len(bcb0) == 6 and all(0x6F6735C0 <= img.host_entry(s, 0x2000) <= 0x6F673800 for s in bcb0),
          ",".join(hex(x) for x in bcb0))
    d = dis(img, 0x6F33BDF3, 1)
    check("s1d:ack-suffix-load", find(d, 0x6F33BDF3, "mov", "edx,[ebx*4+0x6fb696b4]"), str(d))
    check("s1d:doodad-deathSnd-key",
          img.cstr(0x6FA4DC34) == "deathSnd" and img.cstr(0x6FA4DC24) == "pathTexDeath" and
          img.cstr(0x6FA4DC40) == "texID", img.cstr(0x6FA4DC34))
    check("s1d:unit-unitSound-key",
          img.cstr(0x6FA4E270) == "unitSound" and
          any(a == 0x6F6938E1 for a, _t in img.imm_refs(0x6FA4E270)), img.cstr(0x6FA4E270))


# ---------------------------------------------------------------- S2 语料普查
KEVT = 0x5456454B


def evt_names(data):
    """EVTS 节点遍历（修正形）：节点=[incl u32][名 0x50][objid][parent][flags]
    （头 0x60）+子块；KEVT 子块=tag+count+gseq+count*u32。"""
    out = []
    if data[:4] != b"MDLX":
        return out
    pos = 4
    while pos + 8 <= len(data):
        tag = data[pos:pos + 4]
        n = struct.unpack_from("<I", data, pos + 4)[0]
        if tag == b"EVTS":
            p = pos + 8
            end = p + n
            while p + 0x60 <= end:
                struct.unpack_from("<I", data, p)[0]
                out.append(data[p + 4:p + 0x54].split(b"\0")[0].decode("latin1"))
                q = p + 0x60
                while q + 12 <= end and struct.unpack_from("<I", data, q)[0] == KEVT:
                    cnt = struct.unpack_from("<I", data, q + 4)[0]
                    q += 12 + 4 * cnt
                p = q
        pos += 8 + n
    return out


def slk_rows(data):
    text = data.decode("latin-1")
    rows = {}
    cx = cy = 0
    for m in re.finditer(r'^C;X(\d+)(?:;Y(\d+))?;K(.*?)\r?$', text, re.M):
        if m.group(2) is not None:
            cy = int(m.group(2))
        cx = int(m.group(1))
        rows.setdefault(cy, {})[cx] = m.group(3).rstrip("\r")
    return rows


def unq(v):
    v = v.strip()
    if len(v) >= 2 and v[0] == '"' and v[-1] == '"':
        v = v[1:-1]
    return v


def s2_corpus(wlines):
    archs = [Arch(a, k, os.path.join(GAME, a)) for a, k in
             (("War3.mpq", 0), ("War3x.mpq", 1), ("War3Patch.mpq", 8))]
    names = set()
    for a in archs:
        lf, _err = a.read_file(b"(listfile)")
        if lf:
            names.update(ln.strip() for ln in lf.decode("latin-1").splitlines() if ln.strip())
    mdx = sorted(n for n in names if n.lower().endswith(".mdx"))

    def read(name):
        for a in archs[::-1]:
            data, _err = a.read_file(name)
            if data is not None:
                return data
        return None

    def table_rows(path):
        data = read(path)
        if data is None:
            return {}, 0, None
        rows = slk_rows(data)
        return rows, len(rows) - 1, data

    al_rows, al_n, _ = table_rows(b"UI\\SoundInfo\\AnimLookups.slk")
    look, dup = {}, []
    for y, r in sorted(al_rows.items()):
        if y == 1:
            continue
        k = unq(r.get(1, ""))
        if not k:
            continue
        if k in look:
            dup.append(k)
        look[k] = unq(r.get(2, ""))
    hdr = [unq(v) for v in al_rows.get(1, {}).values()]
    an_rows, an_n, _ = table_rows(b"UI\\SoundInfo\\AnimSounds.slk")
    snds = {unq(r.get(1, "")) for y, r in an_rows.items() if y != 1 and unq(r.get(1, ""))}
    check("s2:animlookups-shape",
          hdr == ["AnimSoundEvent", "SoundLabel", "InBeta"] and al_n == 613 and
          len(look) == 612 and len(dup) == 1, "%s %d %d %d" % (hdr, al_n, len(look), len(dup)))
    check("s2:animsounds-shape", an_n == 593 and len(snds) == 593, "%d %d" % (an_n, len(snds)))
    w("AnimLookups 表头=%s 数据行=%d 独立码=%d 重复码=%d（%s）" % (hdr, al_n, len(look), len(dup), dup))
    w("AnimSounds 数据行=%d 独立标签=%d" % (an_n, len(snds)))
    per_model, nread = {}, 0
    shape = {"TTTX": 0, "other": 0}
    tags, join = {}, {}
    for m in mdx:
        data = read(m.encode("latin-1"))
        if data is None:
            continue
        nread += 1
        ev = evt_names(data)
        if ev:
            per_model[m.lower()] = ev
        for e in ev:
            if len(e) == 8 and e[3] == "X" and e[:3].isalpha() and e[:3].isupper():
                shape["TTTX"] += 1
                tags[e[:3]] = tags.get(e[:3], 0) + 1
                hit = look.get(e[4:])
                j = "%s-hit" % e[:3] if hit else "%s-miss" % e[:3]
                join[j] = join.get(j, 0) + 1
                if e[:3] == "SND":
                    j2 = "SND-label-in-AnimSounds" if hit in snds else "SND-label-NOT-in-AnimSounds"
                    join[j2] = join.get(j2, 0) + 1
            else:
                shape["other"] += 1
    check("s2:models-read", nread == 3286 and len(per_model) == 953, "%d %d" % (nread, len(per_model)))
    check("s2:tttx-names-887", shape["TTTX"] == 887, str(shape))
    check("s2:tag-census", tags == {"SND": 863, "SPN": 8, "MRF": 6, "MRD": 6, "FPT": 4}, str(tags))
    check("s2:snd-join",
          join.get("SND-hit") == 849 and join.get("SND-miss") == 14 and
          join.get("SND-label-in-AnimSounds") == 847 and
          join.get("SND-label-NOT-in-AnimSounds") == 16, str(join))
    check("s2:other-tags-miss",
          join.get("SPN-miss") == 8 and join.get("MRF-miss") == 6 and
          join.get("MRD-miss") == 6 and join.get("FPT-miss") == 4, str(join))
    pins = [("DPES", "PeasantDeath"), ("DFOO", "FootmanDeath"), ("DACO", "AcolyteDeath"),
            ("DCEN", "CentaurDeath"), ("MDCL", "DeathCoilMissile")]
    ok = all(look.get(c) == lab and lab in snds for c, lab in pins)
    check("s2:death-pins", ok, str([(c, look.get(c)) for c, _ in pins]))
    peasant = per_model.get(r"units\human\peasant\peasant.mdx")
    check("s2:peasant-evts",
          peasant == ["SNDXDPES", "FPTxFBL1", "FPTxFBR1", "SPLxHBL1", "SPLxHBS2",
                      "SPLxHBS0", "SNDXAREP", "SPNxHBP0"], str(peasant))
    units_sndx = sum(1 for m, ev in per_model.items()
                     if m.startswith("units\\") and any(e[:4] == "SNDX" for e in ev))
    check("s2:units-with-sndx-281", units_sndx == 281, str(units_sndx))
    w("模型：listfile .mdx=%d 全读=%d 带 EVTS=%d；TTTX 形名=%d（%s）其他形=%d" % (
        len(mdx), nread, len(per_model), shape["TTTX"], tags, shape["other"]))
    w("SND 码联查：命中=%d 未中=%d；命中中落 AnimSounds=%d 不落=%d（余落其余 SoundInfo 表域）" % (
        join.get("SND-hit"), join.get("SND-miss"),
        join.get("SND-label-in-AnimSounds"), join.get("SND-label-NOT-in-AnimSounds")))
    w("单位模型带 SNDX 码=%d；死亡钉：%s" % (units_sndx,
      "；".join("%s→%s" % (c, look.get(c)) for c, _ in pins)))
    w("Peasant.mdx EVTS=%s" % peasant)
    return bool(CHECKS) and all(ok for _n, ok in CHECKS)


# ------------------------------------------------- S3 执行台 A：da10 全体向量
def s3_bench_a(wlines):
    import uc_emu32 as U
    from uc_emu32 import xr
    EAXr, ECXr, EDXr = xr.UC_X86_REG_EAX, xr.UC_X86_REG_ECX, xr.UC_X86_REG_EDX
    check("s3:emu-selftest", U.selftest(DLL) is True)
    N4 = [b"PeasantDeath1.wav", b"PeasantDeath2.wav", b"PeasantDeath3.wav", b"PeasantDeath4.wav"]

    class Rig:
        def __init__(self, master=True):
            self.m = U.Machine(DLL)
            m = self.m
            m.w32(0x6FB694A4, 0x00000008 if master else 0x00000000)
            self.logs, self.submits, self.deoa, self.s520 = [], [], [], []
            self.resolve_ret = 1
            self.picker = m.alloc(0x80)
            self.submit_ret = 0x777
            logobj, logvt = m.alloc(8), m.alloc(0x20)
            m.w32(logobj, logvt)
            m.w32(0x6FB69490, logobj)
            stub = m.alloc(16)
            m.w(stub, b"\xc3" * 16)
            m.w32(logvt + 0xC, stub)
            m.add_func_hook(stub, self.h_log)
            m.add_func_hook(0x6F3262E0, self.h_resolve)
            m.add_func_hook(0x6F31FB60, lambda mm, ab: (0, 1))
            m.add_func_hook(0x6F771125, lambda mm, ab: (0, mm.mu.reg_read(EAXr)))
            m.add_func_hook(0x6F7716BA, self.h_memset)
            m.add_func_hook(0x6F144E30, self.h_submit)
            m.add_func_hook(0x6F33DEA0, self.h_deoa)
            m.add_func_hook(0x6F335520, self.h_520)
            m.set_import(("Storm.dll", "#501"), self.h_strcpy)

        def h_log(self, mm, ab):
            self.logs.append(cstr_e(mm, mm.r32(ab + 8)).decode("latin1"))
            return 0, 0

        def h_resolve(self, mm, ab):
            mm.w32(mm.mu.reg_read(EDXr), self.resolve_ret)
            return 1, self.picker

        def h_memset(self, mm, ab):
            dst, val, n = mm.r32(ab, 3)
            mm.w(dst, bytes([val & 0xFF]) * n)
            return 3, dst

        def h_strcpy(self, mm, ab):
            dst, src, mx = mm.r32(ab, 3)
            s = cstr_e(mm, src)[:mx - 1] + b"\0"
            mm.w(dst, s)
            return 3, len(s) - 1

        def h_submit(self, mm, ab):
            a = mm.r32(ab, 12)
            self.submits.append({"name": cstr_e(mm, mm.mu.reg_read(ECXr)).decode("latin1"),
                                 "prio": a[2], "args": a})
            return 12, self.submit_ret

        def h_deoa(self, mm, ab):
            self.deoa.append(mm.mu.reg_read(ECXr))
            return 0, 0

        def h_520(self, mm, ab):
            self.s520.append(cstr_e(mm, mm.mu.reg_read(ECXr)).decode("latin1"))
            return 0, 0

    def cstr_e(mm, p, n=300):
        b = mm.r(p, n)
        z = b.find(b"\0")
        return b[:z if z >= 0 else n]

    def putstr(mm, s):
        p = mm.alloc(len(s) + 1)
        mm.w(p, s + b"\0")
        return p

    def run(flags=0, count=4, last=2, names=N4, submit_ret=0x777, index=0,
            seed=0x69707365, snd=True, picker_flags=0x1083, prio=1000, master=True):
        r = Rig(master=master)
        m = r.m
        r.submit_ret = submit_ret
        p = r.picker
        tbl = m.alloc(4 * max(count, 1))
        for i, nm in enumerate(names):
            m.w32(tbl + 4 * i, putstr(m, nm))
        m.w32(p + 0x20, count)
        m.w32(p + 0x24, tbl)
        m.w32(p + 0x2C, 127)
        m.wf(p + 0x30, 1.0)
        m.wf(p + 0x34, 0.1)
        m.w32(p + 0x38, prio)
        m.w32(p + 0x3C, 11)
        m.w32(p + 0x40, picker_flags)
        m.w32(p + 0x70, last & 0xFFFFFFFF)
        m.w32(0x6FBE610C, seed)
        m.w32(0x6FBE6110, 0)
        label = putstr(m, b"PeasantDeath")
        s = m.alloc(0x20)
        if snd:
            m.w32(s, 2)
            m.wf(s + 4, 1.0, 2.0, 3.0)
        else:
            s = 0
        o = m.alloc(4)
        m.w32(o, 0xDEADBEEF)
        eax, _esp = m.call(0x6F32DA10, args=(flags, o, index, 0xAAAA, 0xBBBB, 0),
                           ecx=label, edx=s)
        la = m.r32(p + 0x70)
        return {"ret": eax, "out": m.r32(o),
                "last": la - (1 << 32) if la & 0x80000000 else la,
                "logs": r.logs, "deoa": r.deoa, "s520": r.s520,
                "subs": r.submits}

    V = {}
    V[1] = run()
    check("s3:V1-random-restore",
          V[1]["ret"] == 0 and V[1]["out"] == 0 and V[1]["last"] == 2 and
          len(V[1]["subs"]) == 1 and V[1]["subs"][0]["name"] == "PeasantDeath1.wav" and
          V[1]["logs"] == [], str(V[1]))
    V[2] = run(submit_ret=0)
    check("s3:V2-submit0-keep",
          V[2]["last"] == 0 and V[2]["deoa"] == [0] and V[2]["s520"] == ["PeasantDeath"] and
          len(V[2]["subs"]) == 1, str(V[2]))
    V[3] = run(flags=4, last=3, submit_ret=4)
    check("s3:V3-seq-limit4-restore",
          V[3]["subs"][0]["name"] == "PeasantDeath1.wav" and V[3]["out"] == 0 and
          V[3]["last"] == 3, str(V[3]))
    V[4] = run(flags=1, index=1, last=2)
    check("s3:V4-explicit",
          V[4]["subs"][0]["name"] == "PeasantDeath2.wav" and V[4]["out"] == 1 and
          V[4]["last"] == 2, str(V[4]))
    V[5] = run(flags=1, index=4, last=2)
    check("s3:V5-explicit-overflow",
          V[5]["ret"] == 4 and V[5]["out"] == 0xFFFFFFFF and V[5]["last"] == -1 and
          V[5]["logs"] == ["can't choose filename for sound label, aborting"] and
          V[5]["subs"] == [], str(V[5]))
    V[6] = run(count=1, last=0, names=N4[:1])
    check("s3:V6-count1",
          V[6]["subs"][0]["name"] == "PeasantDeath1.wav" and V[6]["out"] == 0 and
          V[6]["last"] == 0, str(V[6]))
    V[7] = run(count=0, last=-1, names=[])
    check("s3:V7-count0",
          V[7]["ret"] == 4 and V[7]["out"] == 0xFFFFFFFF and V[7]["last"] == -1 and
          V[7]["logs"] == ["can't choose filename for sound label, aborting"] and
          V[7]["subs"] == [], str(V[7]))
    V[8] = run(snd=False)
    check("s3:V8-nosnd",
          len(V[8]["subs"]) == 1 and V[8]["subs"][0]["name"] == "PeasantDeath1.wav" and
          V[8]["last"] == 2, str(V[8]))
    V[9] = run(master=False)
    check("s3:V9-master-gate",
          V[9]["ret"] == 4 and V[9]["subs"] == [] and
          V[9]["logs"] == ["master sounds disabled, aborting"], str(V[9]))
    V[10] = run(flags=1, index=2, picker_flags=0x401, last=5)
    check("s3:V10-scalepriority",
          V[10]["subs"][0]["name"] == "PeasantDeath3.wav" and
          V[10]["subs"][0]["prio"] == 1002 and V[10]["out"] == 2 and V[10]["last"] == 5,
          str(V[10]))
    w("执行台 A（FUN_6f32da10 真字节+桩替身；真 RNG 种子 0x69707365）V1–V10：")
    w("  V1 随机 count4 last2 提交≠0：出柄=0、+0x70 恢复旧值 2、提交名=%s" % V[1]["subs"][0]["name"])
    w("  V2 同形提交==0：+0x70 保持新序号 0、FUN_6f335520 收「PeasantDeath」、6f33dea0 收 0")
    w("  V3 顺序 last3 提交==4（槽上限错）：名=第 1 变体、出柄=4、+0x70 恢复 3")
    w("  V4 显式 idx1：名=第 2 变体、出柄=1、提交≠0 恢复 last=2")
    w("  V5 显式 idx4≥count：ret=4、出柄=-1、+0x70=-1、「can't choose filename」、零提交")
    w("  V6 count1：不抽 RNG 直取 0；V7 count0：ret=4 出柄=-1 同 V5 日志")
    w("  V8 无位置向量（2D 路）：照常提交；V9 bit3 清：master 门 ret=4 零提交")
    w("  V10 WANT3D|SCALEPRIORITY 显式 idx2 last5：提交优先级=1000+2=1002、出柄=2、恢复 5")
    return all(ok for _n, ok in CHECKS)


# ------------------------------------------------- S4 执行台 B：真装载+真消费端到端
def s4_bench_b(wlines):
    import uc_emu32 as U
    from uc_emu32 import xr
    EAXr, ECXr, EDXr, EIPr, ESPr = (xr.UC_X86_REG_EAX, xr.UC_X86_REG_ECX, xr.UC_X86_REG_EDX,
                                    xr.UC_X86_REG_EIP, xr.UC_X86_REG_ESP)
    m = U.Machine(DLL)
    mu = m.mu

    def cstr_e(mm, p, n=300):
        b = mm.r(p, n)
        z = b.find(b"\0")
        return b[:z if z >= 0 else n]

    def putstr(mm, s):
        if isinstance(s, str):
            s = s.encode("latin-1")
        p = mm.alloc(len(s) + 1)
        mm.w(p, s + b"\0")
        return p

    m.w32(0x6FB694A4, 0x00000008)
    m.add_func_hook(0x6F771125, lambda mm, ab: (0, mm.mu.reg_read(EAXr)))
    m.add_func_hook(0x6F77121F, lambda mm, ab: (1, 0))
    m.add_site_hook(0x6F008B8B, lambda mm: mm.mu.reg_write(EIPr, 0x6F008B8C))
    m.add_site_hook(0x6F008D4E, lambda mm: mm.mu.reg_write(EIPr, 0x6F008D4F))

    def s_alloc(mm, ab):
        return 4, mm.alloc(mm.r32(ab))

    def s_realloc(mm, ab):
        _old, n = mm.r32(ab), mm.r32(ab + 4)
        if n > 0x1000000:
            n = 0x1000
        return 5, mm.alloc(n)

    m.set_import(("Storm.dll", "#401"), s_alloc)
    m.set_import(("Storm.dll", "#403"), lambda mm, ab: (4, 0))
    m.set_import(("Storm.dll", "#405"), s_realloc)

    def fnv(mm, ab):
        h = 0x811C9DC5
        for c in cstr_e(mm, mm.r32(ab)):
            h = ((h ^ c) * 0x01000193) & 0xFFFFFFFF
        return 1, h

    m.set_import(("Storm.dll", "#590"), fnv)

    def strdup(mm, ab):
        s = cstr_e(mm, mm.r32(ab))[:mm.r32(ab + 8)]
        p = mm.alloc(len(s) + 1)
        mm.w(p, s + b"\0")
        return 3, p

    m.set_import(("Storm.dll", "#507"), strdup)

    def h_memset(mm, ab):
        dst, val, n = mm.r32(ab, 3)
        mm.w(dst, bytes([val & 0xFF]) * n)
        return 0, dst

    m.set_import(("MSVCR120.dll", "memset"), h_memset)
    check("s4:pool-init", m.call(0x6F008B70)[0] == 0)
    check("s4:table-init", m.call(0x6F008D30)[0] == 0)
    dbvt, db = m.alloc(0x40), m.alloc(0x20)
    m.w32(db, dbvt)
    cells, nrows = {}, [0]

    def mk(fn):
        p = m.alloc(16)
        m.w(p, b"\xc3" * 16)
        m.add_func_hook(p, fn)
        return p

    def h_count(mm, ab):
        return 0, nrows[0]

    def h_cell(mm, ab):
        c = cells.get((mm.mu.reg_read(EDXr), mm.r32(ab)))
        if c is None:
            return 2, 0
        p = mm.alloc(8)
        mm.w(p, c)
        return 2, p

    m.w32(dbvt + 0x10, mk(h_count))
    m.w32(dbvt + 0x14, mk(h_cell))
    m.add_func_hook(0x6F17C020, lambda mm, ab: (0, db))
    m.add_func_hook(0x6F17BC30, lambda mm, ab: (0, 1))
    ROWS = [("DPES", "PeasantDeath"), ("DCEN", "CentaurDeath"),
            ("MDCL", "DeathCoilMissile"), ("DKNI", "KnightDeath")]

    def cell_str(s):
        return b"S\x00\x00\x00" + struct.pack("<I", putstr(m, s))

    for i, (code, label) in enumerate(ROWS):
        cells[(i + 1, 0)] = cell_str(code)
        cells[(i + 1, 1)] = cell_str(label)
    nrows[0] = len(ROWS) + 1
    check("s4:real-loader", m.call(0x6F32F2C0, ecx=0xDEAD)[0] == 1)
    check("s4:table-shaped", m.r32(0x6FBE6094 + 0x24) == 3 and m.r32(0x6FBE6094 + 0x1C) != 0,
          "mask=%d" % m.r32(0x6FBE6094 + 0x24))
    rec = []
    m.add_func_hook(0x6F33B890, lambda mm, ab:
                    rec.append(cstr_e(mm, mm.mu.reg_read(ECXr)).decode("latin1")) or (4, 0))
    pos = m.alloc(12)
    m.w(pos, b"\x00" * 12)

    def probe_code(code):
        rec.clear()
        m.call(0x6F33B210, args=(0, 0), ecx=putstr(m, code), edx=pos)
        return rec[0] if rec else None

    got = {}
    for code, want in ROWS:
        if code == "MDCL":
            continue  # M 首字类别门在 bit3-only 下先验拒
        got[code] = probe_code(code)
    for code, want in ROWS:
        if code == "MDCL":
            continue
        check("s4:dispatch-%s" % code, got[code] == want, "%s→%s" % (code, got[code]))
    check("s4:mcat-gate-bit3only", probe_code("MDCL") is None, "MDCL gate")
    m.w32(0x6FB694A4, 0x80000058)
    got["MDCL"] = probe_code("MDCL")
    check("s4:dispatch-MDCL", got["MDCL"] == "DeathCoilMissile", str(got["MDCL"]))
    for code in ("ZZZZ", "DACO"):
        check("s4:miss-%s" % code, probe_code(code) is None, code)
    w("执行台 B（真 6f008b70 池初始化+真 6f008d30 表初始化+真 6f32f2c0 装载[合成 DB 4 行]"
      "+真 6f33b210 消费）：")
    w("  4 钉码（每桶一枚）→捕获：%s" % "；".join("%s→%s" % (c, got[c]) for c, _ in ROWS))
    w("  ZZZZ/DACO（表外）miss；M 首字 MDCL 在仅 bit3 时被类别门拒（0x80000058 门开→命中）")
    return all(ok for _n, ok in CHECKS)


def main():
    img = s1_dispatch()
    s1b_resolver(img)
    s1c_firing(img)
    s1d_ack_domain(img)
    ok_static = all(ok for _n, ok in CHECKS)
    ok_corpus = s2_corpus(out)
    s3_bench_a(out)
    s4_bench_b(out)
    ok_all = all(ok for _n, ok in CHECKS)
    w("")
    w("自检 %d/%d PASS；静态段=%s 语料段=%s" % (
        sum(1 for _n, ok in CHECKS if ok), len(CHECKS), ok_static, ok_corpus))
    w("结论：")
    w("  ① 单位死亡音标签源＝模型 EVTS 事件对象名 SNDX+4 字符码：装载期经内容回调")
    w("    FUN_6f765130 'SND' 臂（add ecx,4 跳 SNDX）→FUN_6f33b210→AnimLookups 表")
    w("    （FUN_6f32f2c0 装载 X1 码→X2 SoundLabel）→FUN_6f33b890→FUN_6f32da10 播放核；")
    w("    运行期每体事件 FUN_6f12ec90→6f77c280→6f77cdd0→[model+0xcc](名,&pos)。")
    w("  ② 语料：953 模型带 EVTS，887 个 TTTX 形名（SND 863/SPN 8/MRF 6/MRD 6/FPT 4）；")
    w("    SND 码 863 中 AnimLookups 命中 849（14 缺席）、其中 847 落 AnimSounds、16 落其余表。")
    w("  ③ 勘误 E-0279 增补⑤（12-03）「死亡音链 6f653150→…→6f33def0」：链形不成立——")
    w("    6f6a7730/60/00 为互不调用的 AnimKind/AnimSub/AnimAttach 单例取表器；6f33def0=")
    w("    内容装载尾（6f186a90 内容安装+6f186d30 回调安装+6f3393e0 替换纹理），非音频提交；")
    w("    该链实为 CUnit vt+0x88 模型态设体（E-0264 增补⑤已正名），与死亡音播放无关。")
    w("  ④ E-0280①（da10 +0x70）在 E-0283 事实② asm 裁决之上补执行向量 V1–V10（极性/三模式/")
    w("    越界/零变体/SCALEPRIORITY/master 门全按真实字节执行复核）。")
    w("适用范围：静态字节＋合成台执行＋真档语料普查；运行期听感归 TR-HARNESS。")
    text = "\n".join(out) + "\n"
    if WRITE:
        if not ok_all:
            print("SELFTEST FAIL — 拒写摘要")
            raise SystemExit(1)
        with open(SUMM, "w", encoding="utf-8", newline="\n") as f:
            f.write(text)
        print("wrote %s sha256=%s" % (SUMM, hashlib.sha256(text.encode()).hexdigest()))
    else:
        sys.stdout.write(text)
    print("checks %d/%d" % (sum(1 for _n, ok in CHECKS if ok), len(CHECKS)))
    raise SystemExit(0 if ok_all else 1)


if __name__ == "__main__":
    main()
