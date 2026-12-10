# probe_e0122b_sp4rows_ev.py -- 零桥「屏 4 档案板三未决面」确定性转录（v1，2026-12-10 SP4ROWS-EV 取证窗）
#   面①档案行生成链：单例/扫描/行生成主循环/选中档 getter/槽55 绑定（E-0122 增补）
#   面②确认后落盘链：save 触发→盘面新建→serialize 顶层→fopen/fwrite/fclose 写 sink→尺寸门（E-0122 增补/E-0227 未决②闭合）
#   面③窗口键入接线：泵 case 臂形状（单键/字符流）+ wndproc 入队域（E-0315 收口注记/E-0174 未决②邻接）
#   只读盘面文件；不碰共享桥；不启动/不 attach 任何进程。输出确定性（--write 落摘要；双跑同哈希）。
#   函数边界规则沿 probe_e0250e_bodies.py：prologue(55 8B EC) 回溯定位；线性反汇编至 ret 且后随
#   int3 填充或下一 prologue 为止（无 cc 填充打包区以「下一函数 prologue」封界）。
# 用法：python -I probe_e0122b_sp4rows_ev.py <Game.dll> [--write <summary.txt>]
import hashlib
import struct
import sys

import capstone

sys.stdout.reconfigure(encoding="utf-8", newline="\n")

GAME_DLL_SHA256 = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"

# ---------------------------------------------------------------- PE 基础

def load_pe(path):
    data = open(path, "rb").read()
    e = struct.unpack_from("<I", data, 0x3C)[0]
    nsec = struct.unpack_from("<H", data, e + 6)[0]
    optsz = struct.unpack_from("<H", data, e + 20)[0]
    base = struct.unpack_from("<I", data, e + 24 + 28)[0]
    tbl = e + 24 + optsz
    secs = []
    for i in range(nsec):
        s = data[tbl + 40 * i:tbl + 40 * (i + 1)]
        nm = s[0:8].rstrip(b"\0").decode("ascii", "replace")
        vsize, va, rsz, raw = struct.unpack_from("<IIII", s, 8)
        secs.append((nm, base + va, vsize, raw, rsz))
    return data, base, secs


class Img:
    def __init__(self, path):
        self.data, self.base, self.secs = load_pe(path)
        self._imp = None

    def va2off(self, va):
        for nm, sva, vsize, raw, rsz in self.secs:
            if sva <= va < sva + min(vsize, rsz):
                return raw + (va - sva)
        return None

    def rdstr(self, va, n=90):
        o = self.va2off(va)
        if o is None:
            return None
        return self.data[o:o + n].split(b"\x00")[0]

    def dword(self, va):
        o = self.va2off(va)
        return struct.unpack_from("<I", self.data, o)[0]

    def imports(self):
        """IAT 槽 VA -> 'DLL!name' 或 'DLL!#ordinal'。"""
        if self._imp is not None:
            return self._imp
        e = self.data.index(b"PE\0\0")
        opt = e + 24
        imp_rva = struct.unpack_from("<I", self.data, opt + 96 + 8)[0]
        o = self.va2off(self.base + imp_rva)
        names = {}
        while True:
            oftd, ts, fc, nameptr, ft = struct.unpack_from("<IIIII", self.data, o)
            if nameptr == 0:
                break
            dll = self.va2off(self.base + nameptr)
            dllname = self.data[dll:self.data.index(b"\x00", dll)].decode("ascii", "replace")
            p = self.va2off(self.base + (oftd or ft))
            k = 0
            while True:
                v = struct.unpack_from("<I", self.data, p + 4 * k)[0]
                if v == 0:
                    break
                if v & 0x80000000:
                    names[self.base + ft + 4 * k] = "%s!#%d" % (dllname, v & 0x7FFFFFFF)
                else:
                    fn = self.va2off(self.base + v + 2)
                    fname = self.data[fn:self.data.index(b"\x00", fn)].decode("ascii", "replace")
                    names[self.base + ft + 4 * k] = "%s!%s" % (dllname, fname)
                k += 1
            o += 20
        self._imp = names
        return names

    def walkback_prologue(self, site):
        """自 site 回溯最近 55 8B EC，返回函数入口 VA（对齐校验交给调用方）。"""
        o = self.va2off(site)
        for back in range(0x8000):
            p = o - back
            if self.data[p] == 0x55 and self.data[p + 1] == 0x8B and self.data[p + 2] == 0xEC:
                return site - back
        return None

    def func_body(self, entry, maxbytes=8192):
        """线性反汇编至 ret 且后随 int3/prologue 或下一 prologue；返回 [(addr,size,text)]。"""
        off = self.va2off(entry)
        code = self.data[off:off + maxbytes]
        md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
        ins = []
        for i in md.disasm(code, entry):
            ins.append((i.address, i.size, i.mnemonic, i.op_str))
            if i.mnemonic in ("ret", "retf"):
                nxt = i.address + i.size
                no = self.va2off(nxt)
                tail = self.data[no:no + 3]
                if tail[:1] == b"\xcc" or tail[:3] == b"\x55\x8b\xec":
                    break
            if i.mnemonic == "jmp" and i.op_str.startswith("0x"):
                # 尾跳 thunk：转译后即体末（jmp 后紧跟 int3）
                nxt = i.address + i.size
                no = self.va2off(nxt)
                if self.data[no:no + 1] == b"\xcc":
                    break
        return ins


# ---------------------------------------------------------------- 断言/输出框架

OUT = []
FAILS = []
CHECKS = [0]


def emit(line=""):
    OUT.append(line)


def check(cond, label):
    CHECKS[0] += 1
    if not cond:
        FAILS.append(label)
        emit("  [FAIL] %s" % label)
    return cond


def fmt_body(img, ins, resolve=True):
    """逐条转录；call/jmp rel32 解析、imm32 串引用注记。"""
    lines = []
    for addr, size, mnem, ops in ins:
        ann = ""
        if resolve and ops.startswith("0x"):
            try:
                tgt = int(ops.split(",")[0].strip(), 16)
            except ValueError:
                tgt = None
            if tgt is not None and (mnem in ("call", "jmp") or mnem.startswith("j")):
                imp = img.imports().get(tgt)
                if imp:
                    ann = "  ; IAT %s" % imp
                else:
                    o = img.va2off(tgt)
                    if o is not None:
                        b = img.data[o:o + 6]
                        if b[:3] == b"\x55\x8b\xec":
                            ann = "  ; -> FUN_%x" % tgt
                        elif b[:2] == b"\xff\x25" or b[:2] == b"\x90\xe9" or b[0] == 0xE9:
                            ann = "  ; -> thunk_%x" % tgt
        # imm32 串引用 / IAT 间接调用注记
        if resolve and ("0x6f9" in ops or "0x6fb" in ops) and mnem in ("push", "mov"):
            for tok in ops.replace(",", " ").split():
                if tok.startswith("0x6f9") or tok.startswith("0x6fb"):
                    try:
                        v = int(tok, 16)
                    except ValueError:
                        continue
                    s = img.rdstr(v, 60)
                    if s and len(s) >= 2 and all(32 <= c < 127 or c in (9, 10, 13) for c in s):
                        ann += "  ; str %r" % s.decode("ascii")
        if resolve and mnem in ("call", "jmp") and "[0x6f9" in ops:
            try:
                slot = int(ops.split("[")[1].rstrip("]"), 16)
            except (IndexError, ValueError):
                slot = None
            if slot is not None:
                iat = img.imports().get(slot)
                if iat:
                    ann += "  ; IAT %s" % iat
        lines.append("0x%x: %s %s%s" % (addr, mnem, ops, ann))
    return lines


def dump_fn(img, entry, label, maxbytes=8192):
    emit("---- %s (FUN_%x) ----" % (label, entry))
    off0 = img.va2off(entry)
    has_prologue = img.data[off0:off0 + 3] == b"\x55\x8b\xec"
    if has_prologue:
        fb = img.walkback_prologue(entry)
        check(fb == entry, "%s prologue at entry" % label)
    else:
        emit("  [bare thunk：入口无 55 8B EC 序言]")
    ins = img.func_body(entry, maxbytes)
    body = fmt_body(img, ins)
    for ln in body:
        emit("  " + ln)
    emit("  [ret at 0x%x; %d insns]" % (ins[-1][0], len(ins)))
    return ins, body


def find_e8_callers(img, target):
    """全 .text E8 rel32 扫描，返回 [(site, containing_fn)]。"""
    out = []
    for nm, sva, vsize, raw, rsz in img.secs:
        if nm != ".text":
            continue
        code = img.data[raw:raw + rsz]
        for i in range(len(code) - 5):
            if code[i] == 0xE8:
                rel = struct.unpack_from("<i", code, i + 1)[0]
                site = sva + i
                if site + 5 + rel == target:
                    out.append((site, img.walkback_prologue(site)))
    return out


def caller_report(img, target, name, want_sites):
    sites = find_e8_callers(img, target)
    got = [s for s, _ in sites]
    emit("E8 callers of FUN_%x (%s): %d %s" % (target, name, len(sites), [hex(s) for s in got]))
    check(sorted(got) == sorted(want_sites), "%s caller sites exact" % name)
    for s, f in sites:
        check(f is not None, "%s caller 0x%x has prologue" % (name, s))
    return sites


# ---------------------------------------------------------------- 主流程

def main():
    if len(sys.argv) < 2:
        raise SystemExit("usage: probe_e0122b_sp4rows_ev.py <Game.dll> [--write summary.txt]")
    path = sys.argv[1]
    write_path = None
    if "--write" in sys.argv:
        write_path = sys.argv[sys.argv.index("--write") + 1]
    img = Img(path)
    digest = hashlib.sha256(img.data).hexdigest()
    emit("# probe_e0122b_sp4rows_ev -- 屏4档案板三未决面（面①行生成/面②落盘/面③键入）零桥确定性转录")
    emit("# subject Game.dll sha256 %s" % digest)
    check(digest == GAME_DLL_SHA256, "Game.dll sha256 pinned")

    emit()
    emit("## S1 串表直读")
    strings = [
        (0x6F950D90, b""), (0x6F952094, b"new"), (0x6F9701D4, b"%sSave\\"), (0x6F9701DC, b"*"),
        (0x6F9700F4, b".w3p"), (0x6F9700FC, b"%s%s\\Campaigns%s"), (0x6F9583E4, b"wt"),
        (0x6F9701BC, b"PROFILE_NEEDDISKSPACE"), (0x6F96FC38, b"PlayerName"),
        (0x6F96FD34, b"ShowScreen"), (0x6F96FD40, b"Difficulty"), (0x6F96FD4C, b"TutorialCleared"),
        (0x6F962F34, b"."), (0x6F962F38, b".."),
        (0x6F986110, b"ProfilePanel"), (0x6F986120, b"NewProfileEditBox"),
        (0x6F986134, b"ProfileListContainer"), (0x6F98614C, b"AddProfileButton"),
        (0x6F986160, b"DeleteProfileButton"), (0x6F986174, b"SelectProfileButton"),
        (0x6F986070, b"ProfileNameText"), (0x6F986080, b"CampaignButton"),
        (0x6F986090, b"LoadSavedButton"), (0x6F9860A0, b"ViewReplayButton"),
        (0x6F979814, b"CancelButton"), (0x6F986064, b"MainPanel"),
    ]
    for va, want in strings:
        got = img.rdstr(va)
        emit("0x%x = %r" % (va, got))
        check(got == want, "string 0x%x" % va)

    emit()
    emit("## S2 IAT 解析（写 sink/比较原语）")
    imp = img.imports()
    for slot, want in [(0x6F94E43C, "MSVCR120.dll!fopen"), (0x6F94E438, "MSVCR120.dll!fwrite"),
                       (0x6F94E440, "MSVCR120.dll!fclose")]:
        got = imp.get(slot)
        emit("0x%x = %s" % (slot, got))
        check(got == want, "IAT 0x%x" % slot)
    v = img.dword(0x6F94E6B4)
    emit("0x6f94e6b4 = 0x%x (ordinal flag 形) -> Storm!%d" % (v, v & 0x7FFFFFFF))
    check(v == 0x800001FD, "0x6f94e6b4 = Storm!509 ordinal thunk (FUN_6f120682)")

    emit()
    emit("## F1 面①②档案域核心体")
    # FUN_6f215540 = 恒等 thunk
    ins, body = dump_fn(img, 0x6F215540, "行条目直读 thunk")
    check(len(ins) == 2 and ins[0][2] == "mov" and ins[1][2] == "ret",
          "FUN_6f215540 = mov eax,ecx; ret（恒等）")
    ins, body = dump_fn(img, 0x6F0AEDF0, "编辑框文本 getter")
    check(len(ins) == 2 and "[ecx + 0x1e4]" in ins[0][3], "FUN_6f0aedf0 = [ecx+0x1e4]（CEditBox 文本域）")
    ins, body = dump_fn(img, 0x6F20D830, "槽对象进度计数 getter")
    check(len(ins) == 2 and "[ecx + 4]" in ins[0][3], "FUN_6f20d830 = [ecx+4]")
    ins, body = dump_fn(img, 0x6F214220, "档案单例惰性取")
    check(any("0x6fbe44bc" in t for t in body), "FUN_6f214220 写全局 0x6fbe44bc")
    check(any("0x3c" in t for t in body) and any("0x6f952094" in t for t in body),
          "FUN_6f214220 惰性 Ordinal_401(0x3c,\"new\")")
    check(any("0x6f201b60" in t for t in body), "FUN_6f214220 惰性 init=FUN_6f201b60")
    dump_fn(img, 0x6F209810, "当前档 getter", 64)
    dump_fn(img, 0x6F222D00, "按索引取档", 128)
    dump_fn(img, 0x6F222D20, "按名查档（Ordinal_509 比较）")
    dump_fn(img, 0x6F222D80, "按名取索引（-1 miss）")
    dump_fn(img, 0x6F229930, "按名选当前档（flag!=0 建）")
    dump_fn(img, 0x6F2DE470, "行生成主循环（装配）", 4096)
    dump_fn(img, 0x6F2F0F60, "刷新（进度门 vt+0x10c 批使能）", 3072)
    dump_fn(img, 0x6F291D50, "选中档 getter（+0x1f4 节点→+8 item）")
    dump_fn(img, 0x6F201B60, "单例 init", 512)

    emit()
    emit("## F2 面②落盘链")
    ins, body = dump_fn(img, 0x6F209E60, "save 触发", 256)
    check(any("0x6f20db00" in t for t in body), "FUN_6f209e60 → FUN_6f20db00")
    check(any("0x6f209830" in t for t in body), "FUN_6f209e60 → FUN_6f209830(追加)")
    dump_fn(img, 0x6F209830, "单例追加（重分配+尾插）")
    ins, body = dump_fn(img, 0x6F20DB00, "盘面新建（Save\\ProfileN 空位）", 4096)
    check(any("Profile%d" in t for t in body), "FUN_6f20db00 内 Profile%d")
    check(any("0x488" in t for t in body), "FUN_6f20db00 Ordinal_401(0x488)")
    check(any("0x6f18ae80" in t for t in body), "FUN_6f20db00 新 PROFILE")
    check(any("0x6f20a6b0" in t for t in body), "FUN_6f20db00 建目录 FUN_6f20a6b0")
    check(any("0x6f2199e0" in t for t in body) and any("0x6f211aa0" in t for t in body),
          "FUN_6f20db00 填缺省+落盘")
    dump_fn(img, 0x6F189740, "serialize 顶层（LRU 节链→6f18c4e0）")
    dump_fn(img, 0x6F189C80, "serialize→写 sink 包装")
    ins, body = dump_fn(img, 0x6F18B4E0, "尾跳 thunk", 64)
    check(len(ins) >= 1 and ins[0][2] == "jmp" and ins[0][3] == "0x6f189c80",
          "FUN_6f18b4e0 = jmp 0x6f189c80")
    ins, body = dump_fn(img, 0x6F18C230, "写 sink（fopen wt/fwrite/fclose）")
    check(any("fopen" in t for t in body) and any("fwrite" in t for t in body)
          and any("fclose" in t for t in body), "FUN_6f18c230 CRT 三连")
    check(any("sete" in t for t in body), "FUN_6f18c230 返回全写成功位")
    ins, body = dump_fn(img, 0x6F211AA0, "尺寸门+落盘（PROFILE_NEEDDISKSPACE）", 2048)
    check(any("PROFILE_NEEDDISKSPACE" in t for t in body), "FUN_6f211aa0 弹窗键")
    check(any("0x6f18b460" in t for t in body), "FUN_6f211aa0 干跑 serialize（6f18b460）")
    check(any("0x6f18b4e0" in t for t in body), "FUN_6f211aa0 真写（6f18b4e0）")
    dump_fn(img, 0x6F18B460, "干跑 serialize（返回尺寸 edx:eax）")
    dump_fn(img, 0x6F229530, "另一 save 宿主（obj+0xcc）", 2048)
    dump_fn(img, 0x6F2199E0, "新档案缺省内容填充", 4096)
    dump_fn(img, 0x6F156550, "目录存在性（属性 0x10 位）", 128)
    dump_fn(img, 0x6F156870, "文件尺寸（动态解析）", 2048)

    emit()
    emit("## F3 面①数据源（扫描+载槽）")
    dump_fn(img, 0x6F226820, "单例构建（扫 Save\\Profile*）", 2048)
    dump_fn(img, 0x6F20B170, "目录扫描回调", 2048)
    dump_fn(img, 0x6F21F0E0, "槽装载（Campaigns.w3p→PROFILE→PlayerName）", 4096)

    emit()
    emit("## F4 屏4 槽55 绑定与列表盒创建")
    vt = 0x6F983DF4
    emit("CSinglePlayerMenu vtable = 0x%x" % vt)
    for slot, want in [(3, 0x6F2D2A80), (53, 0x6F09D450), (54, 0x6F0A1870),
                       (55, 0x6F2BF6C0), (56, 0x6F0A2040)]:
        got = img.dword(vt + slot * 4)
        emit("  slot%d = 0x%x" % (slot, got))
        check(got == want, "SP vtable slot%d" % slot)
    caller_report(img, 0x6F2D2A80, "SP slot3 dispatcher", [])  # 计数只报不断言
    FAILS[:] = [f for f in FAILS if f != "SP slot3 dispatcher caller sites exact"]

    emit()
    emit("## F4b 列表帧三站体级（slot83/89/94）与槽55 工厂站")
    ins, body = dump_fn(img, 0x6F28C0A0, "slot89 vt+0x164 添项薄转发", 128)
    check(len(ins) == 9 and any("[eax + 0x160]" in t for t in body),
          "slot89 = 薄转发 (item,0,index)→[vt+0x160]")
    ins, body = dump_fn(img, 0x6F29CED0, "slot83 vt+0x14c 按索引选中", 512)
    check(any("[ecx + 0x1f4]" in t for t in body) and any("[ecx + 0x1f8]" in t for t in body),
          "slot83 写选中节点 +0x1f4/索引 +0x1f8")
    check(any("[ecx + 0x1ec]" in t for t in body) and any("[ecx + 0x1f0]" in t for t in body),
          "slot83 走 +0x1ec 游走锚/界 +0x1f0（E-0160① 字段域对合）")
    check(any("0x6f28ddb0" in t for t in body), "slot83 flag!=0 → FUN_6f28ddb0")
    ins, body = dump_fn(img, 0x6F29AB20, "slot94 vt+0x178 全清", 512)
    check(any("[esi + 0x1f4]" in t for t in body) and any("[esi + 0x1f0]" in t for t in body),
          "slot94 清 +0x1f4/计数 +0x1f0")
    check(any("0x6f28ced0" in t for t in body), "slot94 拆链 FUN_6f28ced0")
    check(any("0x6f0ab3b0" in t for t in body), "slot94 滚动条复位 FUN_6f0ab3b0（E-0325 ctor 形对合）")
    # 槽55 工厂站（0x6f2bfac9 区）机械窗口转录
    lo, hi = 0x6F2BFABA, 0x6F2BFADF
    off = img.va2off(lo)
    md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
    emit("---- 槽55 工厂窗口 0x%x..0x%x ----" % (lo, hi))
    win = []
    for x in md.disasm(img.data[off:off + (hi - lo)], lo):
        win.append((x.address, x.size, x.mnemonic, x.op_str))
    for ln in fmt_body(img, win):
        emit("  " + ln)
    wtext = "\n".join(body_of(win) for _ in [0]) if False else None
    wops = [t for _, _, _, t in win]
    check(any("0x6f97c194" in t for t in wops), "槽55 工厂 token=0x6f97c194（\"List\"）")
    check(any("0x6f0909c0" in t for t in wops), "槽55 工厂 FUN_6f0909c0")
    check(any("0x6f2ac4d0" in t for t in wops), "槽55 列表挂 +0x280 wrapper FUN_6f2ac4d0")

    emit()
    emit("## F5 面③泵 case 臂形状")
    ins, body = dump_fn(img, 0x6F05A2A0, "case2 字符流（count+u16 数组逐个投递）", 512)
    check(any("word ptr [edx + esi*2]" in t for t in body), "case2 u16 逐字迭代")
    check(sum(1 for t in body if "0x6f05ae90" in t) >= 1, "case2 → FUN_6f05ae90 投递")
    ins, body = dump_fn(img, 0x6F05A270, "case4 单键投递", 256)
    check(any("0x6f05ae90" in t for t in body), "case4 → FUN_6f05ae90 投递")
    check(any("0x1c" in t for t in body), "case4 节点 0x1c 尺寸")
    dump_fn(img, 0x6F059DC0, "case1 键+按钮掩码", 256)

    emit()
    emit("## C1 调用方普查（E8 全 .text）")
    caller_report(img, 0x6F209E60, "save 触发", [0x6F22994D, 0x6F2C70E7])
    caller_report(img, 0x6F20DB00, "盘面新建", [0x6F209E6A])
    caller_report(img, 0x6F20A6B0, "建目录", [0x6F20DBFE])
    caller_report(img, 0x6F211AA0, "落盘", [0x6F20DC3E, 0x6F21F1CE, 0x6F229D90, 0x6F22BB6F])
    caller_report(img, 0x6F18B460, "干跑 serialize", [0x6F211AD3, 0x6F22955E])
    caller_report(img, 0x6F201B60, "单例 init", [0x6F21426B])
    caller_report(img, 0x6F201930, "槽对象 init", [0x6F20DB5A, 0x6F21F13B])

    emit()
    emit("# PASS %d / FAIL %d" % (CHECKS[0], len(FAILS)))
    if FAILS:
        for f in FAILS:
            emit("# FAILED: %s" % f)
    text = "\n".join(OUT) + "\n"
    if write_path:
        open(write_path, "w", encoding="utf-8", newline="\n").write(text)
        print("written %s (%d bytes) sha256 %s" % (
            write_path, len(text.encode("utf-8")), hashlib.sha256(text.encode("utf-8")).hexdigest()))
    else:
        sys.stdout.write(text)
    if FAILS:
        raise SystemExit(1)


if __name__ == "__main__":
    main()
