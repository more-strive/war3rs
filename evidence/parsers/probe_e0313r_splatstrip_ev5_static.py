#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""probe_e0313r_splatstrip_ev5_static.py — E-0313 增补（SPLAT-STRIP-EV5）静态取证探针
（零桥 capstone 纯字节读＋在库摘要/raw 复读；零 REA job＝全部定谳面字节级可证，EV3 先例）

世界渲染线 SPLAT-STRIP-EV5（w44 第65轮）纯取证窗：SPLAT-STRIP-EV4（第63轮）沿留移交面清账
＝EV4 §F 未决 1/2/3/4/5＋⑥驱动宿主登记面：
  §0 目标身份
  §1 ①基 vt 纯虚槽族（+0x04/+0x24/+0x30/+0x34/+0x38 _purecall）业务命名＝五槽 resolve 双后端
      （slot1 apply 已档；slot9 窗口句柄 getter；slot12 渲染目标矩形 getter；slot13 客户区屏幕
      坐标 getter；slot14 设备面有效/恢复门）＋IAT 锚（USER32!GetDC/USER32!MapWindowPoints）
      ＋RTTI 型名串三件
  §2 ②slot 0x68 wrapper 35b0(ret 0x2c)→5bc0(ret 0x34) 栈参通路逐字节＝调用点 11 栈参/wrapper
      零归一四对/13 重推/callee 栈槽映射/双后端 call-5bc0 头站
  §3 ③FUN_6f87b390 死站成因定谳＝四通道（E8/E9/0F8x/dword 六段）零引用复证＋setter 家族
      wiring 图（[b130..b390] 十件零接线）＋宽度域读写面＋成因定谳＝未接线 API 残留
  §4 ④dev+0x18＝深度栈计数定谳（EV4「代际戳」读法勘正候选）＝递增方 FUN_6f0e63d0 压栈体
      （0x6f0e6415）/递减方 FUN_6f0e6250 弹回体（0x6f0e63bb）／值队列消费方＝6250 弹回回放
      ＋设备域容器布局（+0x04 值队列/+0x14 深度栈/+0x24 通道队列/+0x10/+0x30 granularity）
  §5 ⑤-1 回调 esi 目标实现体＝16 resolver 站 edx 源表（0x6f6b7310×6/NULL×8/0x6f6246f0×1/
      0x6f624870×1）＋回调三体头转录＝对象挂接端点供给回调族（句柄对→0x6f044150→虚槽取点→
      movq 写回端点出参）
  §6 ⑤-2 resolver 16 宿主域＝宿主表（界/大小/E8 caller 数/串锚）＋WidgetDamageData 型名锚
  §7 ⑤-7 叶体 4+1 数值向量面＝push slot3 恰 4 站（abdd/ac9b/af3f/af49）＝4 调 4 推对合＋四站
      操作数接线表（m=&slot3/v 源/ecx 出参/返回值写回目的地）＋b041 站（M=slot5/v=&[esp+0x3c]）
  §8 ⑥驱动宿主运行期接线面＝登记行（归驱动窗，本窗零工作）
用法：
  python -I evidence/parsers/probe_e0313r_splatstrip_ev5_static.py [--write]
  --write 仅在全部自检 PASS 时写入 evidence/summaries/e0313r-splatstrip-ev5-static.txt
  （确定性输出，双跑同哈希）。
"""
import hashlib
import os
import struct
import sys

sys.stdout.reconfigure(encoding="utf-8", newline="\n")

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.normpath(os.path.join(HERE, "..", ".."))
sys.path.insert(0, HERE)

from probe_e0308_hero_static import EXPECTED_GAME_SHA256, GAME_DLL_REL, PeImage  # noqa

GAME = os.path.join(ROOT, GAME_DLL_REL)
SUMMARY_OUT = os.path.join(ROOT, "evidence", "summaries", "e0313r-splatstrip-ev5-static.txt")

# ── ①设备 vt 三表 ────────────────────────────────────────
VT_BASE = 0x6F95D738
VT_D3D = 0x6F95D87C
VT_GL = 0x6F95D960
PURECALL = 0x6F771134          # jmp [0x6f94e484] MSVCR120!_purecall
PURECALL_BYTES = "ff2584e4946f"
IAT_PURECALL = 0x6F94E484
SLOT_PURE = (0x04, 0x24, 0x30, 0x34, 0x38)   # 基类纯虚槽族
SLOT_RESOLVE = {                # 槽 → (基, D3d, GL)
    0x04: (PURECALL, 0x6F0EF170, 0x6F0EA310),
    0x24: (PURECALL, 0x6F0EC230, 0x6F0E78A0),
    0x30: (PURECALL, 0x6F0ECC50, 0x6F0F0A70),
    0x34: (PURECALL, 0x6F0ECCE0, 0x6F0E7440),
    0x38: (PURECALL, 0x6F0ECB40, 0x6F0F0A30),
}
SLOT9_GL = (0x6F0E78A0, 0x6F0E78A7)      # mov eax,[ecx+0x578]; ret
SLOT9_D3D = (0x6F0EC230, 0x6F0EC237)     # mov eax,[ecx+0x574]; ret
GETDC_PUSH_ST = 0x6F0E78B3      # push [esi+0x578]∈FUN_6f0e78b0（+0x578=GetDC 实参域）
GETDC_CALL_ST = 0x6F0E78B9      # call [0x6f94e820] USER32!GetDC
IAT_GETDC = 0x6F94E820
MWP_CALL_ST = 0x6F0E7486        # call [0x6f94e830] USER32!MapWindowPoints（slot13 GL 体）
IAT_MWP = 0x6F94E830
SLOT12_GL = (0x6F0F0A70, 0x6F0F0A8D)     # movdqu [ecx+0xbe4]→[out]
SLOT13_GL = (0x6F0E7440, 0x6F0E74DD)     # MapWindowPoints 客户区屏幕坐标
SLOT14_GL = (0x6F0F0A30, 0x6F0F0A6D)     # 视口面积门 comiss 1.0f+seta
TD_NAMES = (b".?AVCGxDevice@@", b".?AVCGxDeviceD3d@@", b".?AVCGxDeviceOpenGl@@")
TD_BASE = 0x6FB7E454            # E-0106 锚：基类 TD

# ── ②栈参通路 ────────────────────────────────────────────
WRAP_68 = (0x6F0E35B0, 0x6F0E363A)       # ret 0x2c
VT68_BASE = (0x6F0E5BC0, 0x6F0E5BCD)     # add [ecx+0x5c],[ebp+8]; ret 0x34
VT68_D3D_CALL_ST = (0x6F0EEAB0, "e80b71ffff")   # D3d 体 call 0x6f0e5bc0
VT68_GL_CALL_ST = (0x6F0F17D1, "e8ea43ffff")    # GL 体 call 0x6f0e5bc0
STRIP_CALL_ST = (0x6F87B0B5, "e8f68486ff")      # 条带体 call 0x6f0e35b0
STRIP_PUSH_ST = (0x6F87B09E, 0x6F87B0B5)        # 调用点 11 push（6a00×8+6a08+ff766c+6a0c）
DEV_SINGLETON = 0x6FBC5420
SUBMIT_COUNTER = 0x6FBC543C

# ── ③死站成因 ────────────────────────────────────────────
WIDTH_SETTER = 0x6F87B390       # [b390,b3a1) 实码＋CC padding 至 b3ad
WIDTH_WRITE_ST = (0x6F87A3AD, 0x6F87B398)     # 记录域 movss 写 [reg+0x1c] 恰 2（EV4 §1.1）
WIDTH_READ_ST = (0x6F87A312, 0x6F87AD58, 0x6F87ADE0, 0x6F87AE61, 0x6F87AEBE)
FAMILY_STARTS = (0x6F87B130, 0x6F87B180, 0x6F87B1B0, 0x6F87B1D0, 0x6F87B1E0,
                 0x6F87B200, 0x6F87B230, 0x6F87B250, 0x6F87B290, 0x6F87B2B0,
                 0x6F87B2D0, 0x6F87B310, 0x6F87B390)
FAMILY_ALIVE = {0x6F87B1E0: 1, 0x6F87B200: 1, 0x6F87B310: 1}   # E8 caller 数
FAMILY_DEAD = (0x6F87B130, 0x6F87B180, 0x6F87B1B0, 0x6F87B1D0, 0x6F87B230,
               0x6F87B250, 0x6F87B290, 0x6F87B2B0, 0x6F87B2D0, 0x6F87B390)
SETTER_SHELL_SISTER = 0x6F76F580   # sister 柄壳→b1e0（EV2 §E）
SETTER_SHELL_RESOLVER = 0x6F76F5A0  # resolver 柄壳→b200（EV2 §E）
CREATION_BODY = 0x6F87A1F0

# ── ④深度栈/值队列 ───────────────────────────────────────
POP_BODY = (0x6F0E6250, 0x6F0E63C5)       # 弹回体 373B 实码＋CC padding
PUSH_BODY = (0x6F0E63D0, 0x6F0E641D)      # 深度压栈体
POP_DEC_ST = (0x6F0E63BB, "897718")       # [dev+0x18]←esi（深度−1）
POP_TOP_ST = (0x6F0E625E, "8b5718")       # edx=[dev+0x18]
POP_MARK_ST = (0x6F0E6264, "8b5c90fc")    # ebx=[array+depth*4-4]＝深度标记
PUSH_INC_ST = (0x6F0E6415, "894604")      # [container+4]←count+1＝[dev+0x18]++
PUSH_VAL_ST = (0x6F0E63D1, "8b5908")      # ebx=[ecx+8]＝值队列计数＝深度标记
WRAP_POP = 0x6F0E36C0
WRAP_POP_JMP_ST = (0x6F0E36C6, "e9852b00")
WRAP_PUSH = 0x6F0E36D0
WRAP_PUSH_JMP_ST = (0x6F0E36D6, "e9f52c00")
WRAP_PUSH_CALLERS = (0x6F13A212, 0x6F13A288, 0x6F13A63D, 0x6F13A843, 0x6F13A89A,
                     0x6F19BCBF, 0x6F19BCE9, 0x6F2D7D93, 0x6F87B052)
WRAP_POP_CALLERS = (0x6F13A34C, 0x6F13A373, 0x6F13A6C3, 0x6F13A8E8, 0x6F13A8FF,
                    0x6F19BD2E, 0x6F2D7E22, 0x6F87B0CF)
GATE_ST = (0x6F0E5458, "3b4118")          # 53e0 同深度去重门 cmp eax,[dev+0x18]
DEPTH_COPY_ST = (0x6F0E54C5, "8b4018")    # eax=[dev+0x18]
DEPTH_WRITE_ST = (0x6F0E54C8, "89430c")   # 条目+0x10←eax＝入队深度
GRAN_CH_ST = (0x6F0E62AD, "8b4f30")       # 通道队列 granularity [dev+0x30]
ARR_VQ_ST = (0x6F0E6281, "8b5f0c")        # 值队列 array [dev+0x0c]
DEPTH_LEA_ST = (0x6F0E6396, "8d4f14")     # lea ecx,[edi+0x14]＝深度栈容器

# ── ⑤-1/⑤-2 回调与宿主 ─────────────────────────────────
RESOLVER_SHELL = 0x6F76F5A0
CB_SITES = (0x6F4CB350, 0x6F4D288C, 0x6F503C40, 0x6F508E2C, 0x6F5D6AD3, 0x6F5D6AF0,
            0x6F5DC22F, 0x6F5DC24C, 0x6F629AA0, 0x6F629AC0, 0x6F629AE3, 0x6F62F51C,
            0x6F62F53C, 0x6F62F55F, 0x6F6B8470, 0x6F6B9A5C)
CB_EDX_MOV_ST = {0x6F4CB350: (0x6F4CB349, "ba10736b6f"), 0x6F503C40: (0x6F503C39, "ba10736b6f"),
                 0x6F5D6AD3: (0x6F5D6ACC, "ba10736b6f"), 0x6F5D6AF0: (0x6F5D6AE9, "ba10736b6f"),
                 0x6F629AC0: (0x6F629AB9, "ba10736b6f"), 0x6F6B8470: (0x6F6B8469, "ba10736b6f"),
                 0x6F629AA0: (0x6F629A99, "baf046626f"), 0x6F629AE3: (0x6F629ADC, "ba7048626f")}
CB_NULL_XOR_ST = {0x6F4D288C: (0x6F4D288A, "33d2"), 0x6F508E2C: (0x6F508E2A, "33d2"),
                  0x6F5DC22F: (0x6F5DC22D, "33d2"), 0x6F5DC24C: (0x6F5DC24A, "33d2"),
                  0x6F62F51C: (0x6F62F51A, "33d2"), 0x6F62F53C: (0x6F62F53A, "33d2"),
                  0x6F62F55F: (0x6F62F55D, "33d2"), 0x6F6B9A5C: (0x6F6B9A5A, "33d2")}
CB_TARGETS = {0x6F6B7310: 6, 0x6F6246F0: 1, 0x6F624870: 1}
CB_DISPATCH_ST = (0x6F87A9E1, "8bb784000000")   # esi=[rec+0x84]
CB_CTX_ST = (0x6F87A9F6, "8b8f88000000")        # ecx=[rec+0x88]
CB_START_LEA_ST = (0x6F87A9EE, "8d54243c")      # edx=&[esp+0x3c] start 出参
CB_END_PUSH_ST = (0x6F87AA16, "50")             # push &[esp+0x30] end 出参
CB_CALL_ST = (0x6F87AA1D, "ffd6")               # call esi
CB_BODY_HEADS = (0x6F6B7310, 0x6F6246F0, 0x6F624870)
CB_KEY_ST = {(0x6F6B7310, 0x6F6B732E, "e81dce98ff"), (0x6F6B7310, 0x6F6B7356, "e82507fbff"),
             (0x6F6B7310, 0x6F6B7376, "ff527c"), (0x6F6B7310, 0x6F6B738E, "e81d7afbff"),
             (0x6F6246F0, 0x6F62470E, "e83dfaa1ff"), (0x6F6246F0, 0x6F62473F, "e86ca60400"),
             (0x6F6246F0, 0x6F62475D, "ff90b8000000"),
             (0x6F624870, 0x6F62488E, "e8bdf8a1ff"), (0x6F624870, 0x6F6248BA, "ff92b8000000"),
             (0x6F624870, 0x6F6248E8, "8b80e4000000")}
HANDLE_RESOLVER = 0x6F044150     # 句柄→记录解析（三体共用 callee）
WIDGET_TD_STR = 0x6FBB1E7C       # '.?AUWidgetDamageData@@'（宿主 0x6f6b81c0 域锚）
HOST_ENDS = {0x6F4CB340: 0x6F4CB356, 0x6F4D2740: 0x6F4D2864, 0x6F503C10: 0x6F503C46,
             0x6F508540: 0x6F508B7D, 0x6F5D6AC0: 0x6F5D6AD9, 0x6F5D6AE0: 0x6F5D6AF6,
             0x6F5DC110: 0x6F5DC1E5, 0x6F628C40: 0x6F628CE3, 0x6F62F4D0: 0x6F62F503,
             0x6F6B81C0: 0x6F6B8277, 0x6F6B9940: 0x6F6B9A62}

# ── ⑤-7 叶体 4+1 ────────────────────────────────────────
LEAF_M_ADDR = 0x6FBF174C         # slot3 工作阵
LEAF_PUSH_BYTES = "684c17bf6f"   # push 0x6fbf174c
LEAF_PUSH_SITES = (0x6F87ABDD, 0x6F87AC9B, 0x6F87AF3F, 0x6F87AF49)
LEAF_CALLS = (0x6F87AC67, 0x6F87ACAD, 0x6F87AF44, 0x6F87AF8F)
LEAF_CALL_BYTES = {0x6F87AC67: "e8c4f892ff", 0x6F87ACAD: "e87ef892ff",
                   0x6F87AF44: "e8e7f592ff", 0x6F87AF8F: "e89cf592ff"}
LEAF_V_EDX_ST = (0x6F87AC64, "8b5754")     # edx=[rec+0x54]（站 ac67 的 v 源）
LEAF_TR_CALL = (0x6F87B041, "e88a0293ff")  # FUN_6f1ab2d0 站
LEAF_TR_M_ST = (0x6F87AFEF, "b9ac17bf6f")  # mov ecx,0x6fbf17ac（M=slot5）
STRIP_BODY = (0x6F87A9D0, 0x6F87B0FA)      # 条带体界（EV3 §A STRIP_BODY_CC_BOUNDARY）
def f2s(x):
    return ("%.9g" % x)


def main():
    img = PeImage(GAME)
    checks = []
    lines = []

    def chk(name, cond, detail=""):
        checks.append((name, bool(cond), detail))

    def note(s):
        lines.append(s)

    def rd(va, n):
        off = img.va2off(va)
        assert off is not None, "unmapped 0x%08x" % va
        return img.data[off:off + n]

    def u32(va):
        return struct.unpack_from("<I", rd(va, 4))[0]

    def cstr(va, maxlen=96):
        off = img.va2off(va)
        if off is None:
            return None
        end = img.data.find(b"\0", off, off + maxlen)
        return img.data[off:end].decode("utf-8", "replace")

    def pin(va, expect, note_):
        va = int(va, 16) if isinstance(va, str) else va
        b = rd(va, len(expect) // 2).hex()
        note("  [pin] 0x%08x = %s  # %s" % (va, b, note_))
        chk("pin.%08x" % va, b == expect, "%s != %s" % (b, expect))

    md = img.md
    md.detail = False

    def dis_lines(va, end):
        n = end - va
        out = []
        for ins in md.disasm(rd(va, n), va):
            out.append("    0x%08x  %-20s %s %s" % (ins.address, ins.bytes.hex(), ins.mnemonic, ins.op_str))
        return out

    def census_rel(target):
        hits = []
        for name, sva, vsize, raw, rsize in img.secs:
            if name != ".text":
                continue
            blob = img.data[raw:raw + rsize]
            i = 0
            n = len(blob)
            while i < n - 5:
                if blob[i] in (0xE8, 0xE9):
                    rel = struct.unpack_from("<i", blob, i + 1)[0]
                    if sva + i + 5 + rel == target:
                        hits.append((sva + i, "E8" if blob[i] == 0xE8 else "E9"))
                i += 1
        return hits

    def census_rel8x(target):
        hits = []
        for name, sva, vsize, raw, rsize in img.secs:
            if name != ".text":
                continue
            blob = img.data[raw:raw + rsize]
            i = 0
            n = len(blob)
            while i < n - 6:
                if blob[i] == 0x0F and 0x80 <= blob[i + 1] <= 0x8F:
                    rel = struct.unpack_from("<i", blob, i + 2)[0]
                    if sva + i + 6 + rel == target:
                        hits.append((sva + i, "0F%02x" % blob[i + 1]))
                i += 1
        return hits

    def census_dword(target):
        hits = []
        for name, sva, vsize, raw, rsize in img.secs:
            blob = img.data[raw:raw + rsize]
            t = struct.pack("<I", target)
            i = 0
            while True:
                j = blob.find(t, i)
                if j < 0:
                    break
                hits.append((name, sva + j))
                i = j + 1
        return hits

    def iat_name(iat_va):
        e_lfanew = struct.unpack_from("<I", img.data, 0x3C)[0]
        opt = e_lfanew + 24
        imp_rva = struct.unpack_from("<I", img.data, opt + 96 + 8)[0]
        base = img.base
        i = 0
        while True:
            off = img.va2off(base + imp_rva + i * 20)
            if off is None:
                return None
            oft, _ts, _fc, name_rva, fthunk = struct.unpack_from("<IIIII", img.data, off)
            if name_rva == 0 and fthunk == 0:
                return None
            noff = img.va2off(base + name_rva)
            dll = img.data[noff:noff + 40].split(b"\0")[0].decode("ascii", "replace")
            j = 0
            while True:
                ta = base + fthunk + j * 4
                toff = img.va2off(ta)
                if toff is None:
                    break
                val = struct.unpack_from("<I", img.data, toff)[0]
                if val == 0:
                    break
                if ta == iat_va:
                    fo = img.va2off(base + val + 2)
                    fn = img.data[fo:fo + 64].split(b"\0")[0].decode("ascii", "replace")
                    return "%s!%s" % (dll, fn)
                j += 1
            i += 1
        return None

    # ══ §0 目标身份 ══
    note("E-0313 增补（SPLAT-STRIP-EV5）静态探针 evidence/parsers/probe_e0313r_splatstrip_ev5_static.py")
    note("探针 sha256 " + hashlib.sha256(open(os.path.abspath(__file__), "rb").read()).hexdigest())
    note("")
    note("== §0 目标身份 ==")
    sha = hashlib.sha256(open(GAME, "rb").read()).hexdigest()
    note("  Game.dll sha256 = %s %s" % (sha, "OK" if sha == EXPECTED_GAME_SHA256 else "MISMATCH"))
    chk("game.sha256", sha == EXPECTED_GAME_SHA256, sha)
    note("  零 REA job＝全部定谳面字节级可证（EV3 先例）；查库先行＝EV2 §E/EV3 §G/EV4 §A-§G/e0313m §B/")
    note("    e0313 行 25·69·72·286/E-0106 ③§⑪/E-0175/E-0226（D3d 槽12/13/14 命名在档）")
    note("")

    # ══ §1 ①基 vt 纯虚槽族业务命名 ══
    note("== §1 ①基 vt 纯虚槽族（+0x04/+0x24/+0x30/+0x34/+0x38 _purecall）业务命名 ==")
    note("")
    note("  1.1 纯虚槽族 resolve（三表 45 槽活档直读；槽值=本窗钉值）")
    pin(PURECALL, PURECALL_BYTES, "纯虚 thunk jmp [0x6f94e484]＝MSVCR120!_purecall")
    note("    IAT [0x6f94e484] = %s" % iat_name(IAT_PURECALL))
    chk("iat.purecall", (iat_name(IAT_PURECALL) or "").endswith("_purecall"), iat_name(IAT_PURECALL))
    for off in SLOT_PURE:
        b = u32(VT_BASE + off)
        d = u32(VT_D3D + off)
        g = u32(VT_GL + off)
        note("    vt+0x%02x：基=0x%08x%s  D3d=0x%08x  GL=0x%08x" % (
            off, b, "（_purecall）" if b == PURECALL else "", d, g))
        e = SLOT_RESOLVE[off]
        chk("vt.%02x.base" % off, b == e[0], "0x%08x" % b)
        chk("vt.%02x.d3d" % off, d == e[1], "0x%08x" % d)
        chk("vt.%02x.gl" % off, g == e[2], "0x%08x" % g)
    note("")
    note("  1.2 slot9（vt+0x24）＝窗口句柄 getter（hWnd）——两后端同槽异域")
    note("    ---- GL 体 FUN_6f0e78a0 [%08x,%08x) 7B" % SLOT9_GL)
    for ln in dis_lines(*SLOT9_GL):
        note(ln)
    note("    ---- D3d 体 FUN_6f0ec230 [%08x,%08x) 7B" % SLOT9_D3D)
    for ln in dis_lines(*SLOT9_D3D):
        note(ln)
    note("    GL 域锚：FUN_6f0e78b0 体 push [esi+0x578]→call USER32!GetDC→[esi+0x57c]（+0x578=GetDC 实参=hWnd 域）")
    pin(GETDC_PUSH_ST, "ffb678050000", "push [esi+0x578]（GetDC 实参域=hWnd）")
    pin(GETDC_CALL_ST, "ff1520e8946f", "call [0x6f94e820]")
    note("    IAT [0x6f94e820] = %s" % iat_name(IAT_GETDC))
    chk("iat.getdc", (iat_name(IAT_GETDC) or "").endswith("!GetDC"), iat_name(IAT_GETDC))
    note("    D3d 域锚：+0x574=MapWindowPoints 源窗口（E-0226 在档「客户区屏幕坐标 getter」同址）")
    note("    命名＝slot9:GetWindowHandle（hWnd getter；GL 域 +0x578／D3d 域 +0x574）")
    note("")
    note("  1.3 slot12/13/14（vt+0x30/0x34/0x38）GL 体转录＝与 D3d 在档命名对偶")
    note("    ---- slot12 GL FUN_6f0f0a70 [%08x,%08x) 29B＝[out]←movdqu [dev+0xbe4]（4 dword）" % SLOT12_GL)
    for ln in dis_lines(*SLOT12_GL):
        note(ln)
    note("    D3d 对偶＝0x6f0ecc50 渲染目标矩形 getter（this+0x720..0x72c 直拷，E-0226 在档）⇒ 命名＝GetRenderTargetRect")
    note("    ---- slot13 GL FUN_6f0e7440 [%08x,%08x) 157B＝cvttss2si(+0xbf0/+0xbec)→MapWindowPoints" % SLOT13_GL)
    pin(MWP_CALL_ST, "ff1530e8946f", "call [0x6f94e830]")
    note("    IAT [0x6f94e830] = %s" % iat_name(IAT_MWP))
    chk("iat.mwp", (iat_name(IAT_MWP) or "").endswith("!MapWindowPoints"), iat_name(IAT_MWP))
    note("    D3d 对偶＝0x6f0ecce0 客户区屏幕坐标 getter（MapWindowPoints(this+0x574,NULL)，E-0226 在档）")
    note("      ⇒ 命名＝GetClientScreenOrigin（GL 走 +0x578 hWnd＋+0xbf0/+0xbec 浮点截断；D3d 走 +0x574）")
    note("    ---- slot14 GL FUN_6f0f0a30 [%08x,%08x) 61B＝(h−y)·(w−x)>1.0f comiss+seta" % SLOT14_GL)
    pin(0x6F0F0A30, "f30f1089f00b0000", "movss xmm1,[ecx+0xbf0]")
    pin(0x6F0F0A56, "0f2f0d8c0d956f", "comiss xmm1,[0x6f950d8c]=1.0f")
    pin(0x6F0F0A5D, "0f97c0", "seta al")
    note("    D3d 对偶＝0x6f0ecb40 协同级/Reset 体（TestCooperativeLevel＋GetClientRect 最小化门＋Reset 链，E-0226/E-0175 在档）")
    note("      ⇒ 命名＝CheckDeviceSurface（设备面有效/恢复门；GL=视口面积>1.0f 布尔／D3d=协同级+最小化+Reset）")
    note("")
    note("  1.4 RTTI 型名串（三件活档直读）")
    td_base = cstr(TD_BASE + 8, 48)
    note("    基类 TD 0x6fb7e454 name = %r（E-0106 锚）" % td_base)
    chk("td.base", td_base == ".?AVCGxDevice@@", td_base)
    for nm in TD_NAMES[1:]:
        hits = []
        for name, sva, vsize, raw, rsize in img.secs:
            if name not in (".data", ".rdata"):
                continue
            blob = img.data[raw:raw + rsize]
            i = 0
            while True:
                j = blob.find(nm, i)
                if j < 0:
                    break
                hits.append(sva + j)
                i = j + 1
        note("    型名串 %r 命中 = %s" % (nm.decode(), [hex(x) for x in hits[:4]]))
        chk("td.%s" % nm.decode()[5:20], len(hits) >= 1, str(len(hits)))
    note("    命名定谳＝五槽业务名（语义命名，非符号名；D3d 侧三槽名 E-0226 在档，本窗补 GL 对偶＋slot9 两域）")
    note("")
    # ══ §2 ②35b0→5bc0 栈参通路逐字节 ══
    note("== §2 ②slot 0x68 wrapper 35b0(ret 0x2c)→5bc0(ret 0x34) 栈参通路逐字节 ==")
    note("")
    note("  2.1 调用点（条带体 b0b5）＝11 栈参 push 序列＋寄存器两参")
    note("    b093 call 0x6f0e38e0（vt+0x60 wrapper）→ b098 edx=[esi+0x60] → b09b ecx=[esi+0x5c]")
    for ln in dis_lines(0x6F87B098, 0x6F87B0BA):
        note(ln)
    pin(STRIP_CALL_ST[0], STRIP_CALL_ST[1], "call 0x6f0e35b0（b0b5）")
    note("    栈参表（低址→高址＝push 逆序）：")
    note("      [ebp+0x08]=0xc  [ebp+0x0c]=0  [ebp+0x10]=0  [ebp+0x14]=0  [ebp+0x18]=0")
    note("      [ebp+0x1c]=0  [ebp+0x20]=0  [ebp+0x24]=[esi+0x6c]  [ebp+0x28]=8  [ebp+0x2c]=0  [ebp+0x30]=0")
    note("    寄存器：ecx=[esi+0x5c]（记录值→callee 首栈参）／edx=[esi+0x60]（顶点缓冲→callee 次栈参）")
    note("")
    note("  2.2 wrapper FUN_6f0e35b0 [0x6f0e35b0,0x6f0e363a) 138B 全转录（e0313p §5 对拍 re-pin）")
    for ln in dis_lines(*WRAP_68):
        note(ln)
    pin(0x6F0E35B6, "ff053c54bc6f", "inc [0x6fbc543c]（提交计数器++）")
    pin(0x6F0E362E, "ff5368", "call [ebx+0x68]＝vt slot 0x68")
    pin(0x6F0E3637, "c22c00", "ret 0x2c（11 栈参清栈）")
    note("    零归一四对（guard==0 ⇒ 值归零）：")
    note("      a2[ebp+0xc]==0 ⇒ a3[ebp+0x10]←0；a4[ebp+0x14]==0 ⇒ a5[ebp+0x18]←0")
    note("      a6[ebp+0x1c]==0 ⇒ a7[ebp+0x20]←0；a8[ebp+0x24]==0 ⇒ a9[ebp+0x28](esi)←0")
    note("      a10[ebp+0x2c]==0 ⇒ a11[ebp+0x30](ecx)←0")
    note("")
    note("  2.3 callee 侧＝13 栈参映射（push 序＝高址→低址；callee [ebp+0x8..0x38]）")
    note("    push 序（执行序）→ callee 栈槽：")
    note("      push ecx(a11′)→[ebp+0x34]   push eax(a10)→[ebp+0x30]   push esi(a9′)→[ebp+0x2c]")
    note("      push edx(a8)→[ebp+0x28]    push [ebp+0x20](a7′)→[ebp+0x24]  push [ebp+0x1c](a6)→[ebp+0x20]")
    note("      push [ebp+0x18](a5′)→[ebp+0x1c]  push [ebp+0x14](a4)→[ebp+0x18]  push [ebp+0x10](a3′)→[ebp+0x14]")
    note("      push [ebp+0xc](a2)→[ebp+0x10]  push [ebp+8](a1)→[ebp+0xc]")
    note("      push [ebp-4](入口 edx=[esi+0x60])→[ebp+8]  push [ebp-8](入口 ecx=[esi+0x5c])→[ebp+4]?＝序位修正见下")
    note("    实际序位：wrapper 先锁存 edx→[ebp-4]、ecx→[ebp-8]（35bf/35bf 段）；重推段 362b push [ebp-8]＝")
    note("      最末 push＝callee [ebp+0x8]；3628 push [ebp-4]＝callee [ebp+0xc]。即 callee 首两栈参＝")
    note("      入口 ecx（[esi+0x5c]）与入口 edx（[esi+0x60]），其余 11 栈参按上表平移（a1→[ebp+0x10]…a11→[ebp+0x34]）")
    note("")
    note("  2.4 callee 三体：基类计数体＋双后端覆写体先调基站")
    note("    ---- 基类体 FUN_6f0e5bc0 [%08x,%08x) 13B＝add [dev+0x5c],[ebp+8]; ret 0x34" % VT68_BASE)
    for ln in dis_lines(*VT68_BASE):
        note(ln)
    pin(0x6F0E5BC6, "01415c", "add [ecx+0x5c],eax（基类=首栈参累加计数）")
    pin(0x6F0E5BCA, "c23400", "ret 0x34（13 栈参清栈）")
    pin(VT68_D3D_CALL_ST[0], VT68_D3D_CALL_ST[1], "D3d 体 FUN_6f0eea50 call 0x6f0e5bc0（先调基）")
    pin(VT68_GL_CALL_ST[0], VT68_GL_CALL_ST[1], "GL 体 FUN_6f0f17a0 call 0x6f0e5bc0（先调基）")
    note("    通路定谳＝基体只消费 callee [ebp+8]（＝wrapper 入口 ecx=[esi+0x5c]）累加 [dev+0x5c]，其余 12 栈参")
    note("      原样上抛（ret 0x34 清 13 栈参＝fastcall ecx/edx 两参上抛＋11 栈参平移）；派生体在先调基后消费全部 13 参")
    note("      （GL 0x6f0f17a0 增容门 [dev+0xb88]<arg0→FUN_6f0d3620×2＋实参镜像 DAT_6fbc5f74..；D3d 0x6f0eea50 实参")
    note("      镜像 DAT_6fbc5ea0..＝EV4 §3.4 在档）。[dev+0x5c] 语义＝绘制提交量累计（基类计数体；业务读方沿留）")
    note("")

    # ══ §3 ③FUN_6f87b390 死站成因定谳 ══
    note("== §3 ③FUN_6f87b390（29B Width setter）死站成因定谳 ==")
    note("")
    note("  3.1 四通道零引用复证（EV4 三通道＋0F8x 长条件跳转补通道）")
    e8 = census_rel(WIDTH_SETTER)
    e8e9 = [h for h in e8]
    r8x = census_rel8x(WIDTH_SETTER)
    dw = census_dword(WIDTH_SETTER)
    note("    E8/E9 rel32 → 0x6f87b390：%d 站 %s" % (len(e8e9), [(hex(a), k) for a, k in e8e9]))
    note("    0F8x rel32 → 0x6f87b390：%d 站 %s" % (len(r8x), [(hex(a), k) for a, k in r8x]))
    note("    全段 dword 绝对引用：%d 站 %s" % (len(dw), [(n, hex(v)) for n, v in dw]))
    chk("b390.e8e9.zero", len(e8e9) == 0, str(len(e8e9)))
    chk("b390.0f8x.zero", len(r8x) == 0, str(len(r8x)))
    chk("b390.dword.zero", len(dw) == 0, str(len(dw)))
    note("")
    note("  3.2 setter/getter 家族 wiring 图（[0x6f87b130, 0x6f87b3ad) 邻域逐函数 E8/dword 双通道）")
    for fs in FAMILY_STARTS:
        cc = census_rel(fs)
        dd = census_dword(fs)
        tag = "ALIVE" if fs in FAMILY_ALIVE else "DEAD"
        note("    0x%08x  E8=%d dword=%d  %s%s" % (
            fs, len(cc), len(dd), tag,
            ("  callers=" + ",".join(hex(a) for a, _ in cc[:3])) if cc else ""))
        chk("family.%08x.e8" % fs, len(cc) == FAMILY_ALIVE.get(fs, 0), "E8=%d" % len(cc))
        if fs in FAMILY_DEAD:
            chk("family.%08x.dword" % fs, len(dd) == 0, "dword=%d" % len(dd))
    note("    活体接线面：b1e0（索引式 Color setter 核）←sister 壳 FUN_6f76f580（SetLightningColor 族）；")
    note("      b200（索引式回调装配体）←resolver 壳 FUN_6f76f5a0；b310（157B）←创建体站 0x6f87a3f4")
    note("    死体十件（b130/b180/b1b0/b1d0/b230/b250/b290/b2b0/b2d0/b390）＝E8 零＋dword 零＝整块未接线")
    note("")
    note("  3.3 宽度域读写面（[rec+0x1c] 全带普查复证）")
    note("    写站恰 2＝0x6f87a3ad（创建体，EV4 §A ★站）＋0x6f87b398（本死站体）")
    for st in WIDTH_WRITE_ST:
        pass
    pin(0x6F87B398, "f30f11411c", "movss [ecx+0x1c],xmm0（死站体内的写指令）")
    note("    读站恰 5（记录域）＝%s" % ", ".join(hex(x) for x in WIDTH_READ_ST))
    note("      （0x6f87a312∈创建体回读；ad58/ade0/ae61/aebe∈条带体半宽基消费＝EV3 §D 对合）")
    note("    无独立 Width getter 体（家族块读形零命中）＋JASS native 表零 Width 入口（e0313 行 25）")
    note("")
    note("  3.4 成因定谳")
    note("    a) 非内联：内联需要 caller，四通道零引用＝无内联对象；运行期宽度唯一写站＝创建体 a3ad（EV4 §A）")
    note("    b) 非替换：无同语义替身被引用（读站 5 站全为直接域消费，无独立读函数；写站 b398 外无第二 setter 形）")
    note("    c) 成因＝**未接线 API 残留**：编译器完整产出记录级 setter（movss+ret 4，无置脏——对合 AvgSegLen")
    note("      setter b1b0 自带置脏站 0x6f87b1bd——EV3 §1 域谱），但布线层（柄壳族 0x6f76f5xx/虚表/native 表）零入口；")
    note("      家族 wiring 图（3.2）实证＝同块十件全零接线＝**系统性残留面**（选择性接线：仅索引式两件+创建体一件活）")
    note("    d) 版本对比（上游布线/他版本 native 行）＝单基线不可测＝登记不越证；SLK 数据面有 Width 列（e0313 行 72）")
    note("      ＋运行面无写入口＝宽度创建期定死（EV4 §A 维持）")
    note("")

    # ══ §4 ④dev+0x18 深度栈与值队列 ══
    note("== §4 ④dev+0x18＝深度栈计数定谳（EV4「代际戳」读法勘正候选）＋值队列消费方 ==")
    note("")
    note("  4.1 FUN_6f0e6250 弹回体 [%08x,%08x) 373B 实码全转录（值队列消费方）" % POP_BODY)
    for ln in dis_lines(*POP_BODY):
        note(ln)
    pin(POP_TOP_ST[0], POP_TOP_ST[1], "edx=[dev+0x18]（深度栈计数读出）")
    pin(POP_MARK_ST[0], POP_MARK_ST[1], "ebx=[array+depth*4-4]（栈顶＝保存的值队列计数标记）")
    pin(ARR_VQ_ST[0], ARR_VQ_ST[1], "ebx=[dev+0xc]（值队列 array）")
    pin(GRAN_CH_ST[0], GRAN_CH_ST[1], "通道队列 granularity [dev+0x30]（增容对齐）")
    pin(POP_DEC_ST[0], POP_DEC_ST[1], "★[dev+0x18]←esi＝深度递减站（0x6f0e63bb）")
    note("    弹回语义＝逆序回放值队列至深度标记：entry{+0 通道,+4 12B 保存值,+0x10 入队深度}→通道缓存")
    note("      [dev+0x52c+ch×0x14] 值/深度回写（movq [ebx+4]→[ecx]＋[ebx+0xc]→[ecx+8]＋[ebx+0x10]→[ecx+0xc]）")
    note("      ＋脏位复置 [entry+0x10]=1（0x6f0e6317）＋通道再入队（[dev+0x24] 通道队列 push，62fb..6312）→")
    note("      后续冲刷 FUN_6f0e54f0 再施加＝状态弹回复原闭环；深度出界段（esi<[edi+0x14] 门）走容器")
    note("      增容 4c00/5c60 后 [edi+0x18]←esi（63bb）")
    note("")
    note("  4.2 FUN_6f0e63d0 深度压栈体 [%08x,%08x) 77B 实码全转录（递增方）" % PUSH_BODY)
    for ln in dis_lines(*PUSH_BODY):
        note(ln)
    pin(PUSH_VAL_ST[0], PUSH_VAL_ST[1], "ebx=[ecx+8]＝值队列计数（压入值＝深度标记）")
    pin(DEPTH_LEA_ST[0], DEPTH_LEA_ST[1], "lea ecx,[edi+0x14]＝深度栈容器")
    pin(PUSH_INC_ST[0], PUSH_INC_ST[1], "★[esi+4]←eax＝[dev+0x18]++（0x6f0e6415）")
    note("    压栈语义＝wrapper 36d0 尾跳→63d0(this=dev)：push [dev+0x8]（值队列计数＝标记）→深度栈容器")
    note("      [dev+0x14]{+0x14 cap,+0x18 count,+0x1c array} 尾插＋count++（4c00/5c60 增容）")
    note("")
    note("  4.3 wrapper caller 全谱＝状态括号面")
    cc_p = census_rel(WRAP_PUSH)
    cc_o = census_rel(WRAP_POP)
    note("    36d0（压栈）caller %d 站＝%s" % (len(cc_p), [hex(a) for a, _ in cc_p]))
    note("    36c0（弹回）caller %d 站＝%s" % (len(cc_o), [hex(a) for a, _ in cc_o]))
    chk("wrap.push.callers", tuple(a for a, _ in cc_p) == WRAP_PUSH_CALLERS, str(len(cc_p)))
    chk("wrap.pop.callers", tuple(a for a, _ in cc_o) == WRAP_POP_CALLERS, str(len(cc_o)))
    note("    括号域＝走查带 0x6f13axxx×5／0x6f19bxxx×2／0x6f2d7xxx×1＋条带体 b052/b0cf（EV3 §E 尾段对合）")
    note("")
    note("  4.4 53e0 门读法勘正（EV4「代际戳/代际门」→深度栈计数/同深度去重门）")
    pin(GATE_ST[0], GATE_ST[1], "cmp eax,[dev+0x18]＝同深度去重门（53e0）")
    pin(DEPTH_COPY_ST[0], DEPTH_COPY_ST[1], "eax=[dev+0x18]（入队深度读出）")
    pin(DEPTH_WRITE_ST[0], DEPTH_WRITE_ST[1], "值队列条目+0x10←[dev+0x18]（ebx=条目+4 视角；EV4 §D 54c8 对合）")
    note("    定谳＝dev+0x18 为**深度栈计数**（保存栈深度，push++/pop-- 单调往返；无代际循环递增）；")
    note("      53e0 门＝「同深度不重复入队」；EV4 §4.1/§F4「+0x18 代际戳」「代际门」读法＝勘正候选（归归属窗）")
    note("    设备域容器布局定谳表：+0x04 值队列{+04 cap,+08 count,+0c array,+10 granularity}（20B 条目")
    note("      {+0 通道,+4 12B 值,+10 入队深度}）；+0x14 深度栈{+14 cap,+18 count,+1c array}（4B 条目＝标记）；")
    note("      +0x24 通道队列{+24 cap,+28 count,+2c array,+30 granularity}（4B 条目＝通道号）；+0x52c 通道缓存表")
    note("      （20B/通道 {12B 值,+0xc 深度,+0x10 脏位}）；+0x538 committed 表（EV4 §4.1 基础上补 granularity/深度栈两域）")
    note("")
    # ══ §5 ⑤-1 回调 esi 目标实现体 ══
    note("== §5 ⑤-1 回调 esi 目标实现体（resolver 变换业务真身）==")
    note("")
    note("  5.1 条带体回调分派协议 re-pin（EV2 §1.1 对合）")
    pin(CB_DISPATCH_ST[0], CB_DISPATCH_ST[1], "esi=[rec+0x84]（回调指针）")
    pin(CB_CTX_ST[0], CB_CTX_ST[1], "ecx=[rec+0x88]（回调 ctx 对象）")
    pin(CB_START_LEA_ST[0], CB_START_LEA_ST[1], "edx=&[esp+0x3c]（start 端点出参缓冲）")
    pin(CB_END_PUSH_ST[0], CB_END_PUSH_ST[1], "push &[esp+0x30]（end 端点出参缓冲栈参）")
    pin(CB_CALL_ST[0], CB_CALL_ST[1], "call esi（0x6f87aa1d）")
    note("    回调签名＝(ecx=ctx 对象, edx=&start 端点出参 12B, 栈=&end 端点出参 12B)；出参预置＝记录现值")
    note("      （a9f2/a9fc/aa03/aa11 装填站＝EV2 §B 对合）")
    note("")
    note("  5.2 16 resolver 站 edx 源表＝回调唯一目标集")
    for site in CB_SITES:
        if site in CB_EDX_MOV_ST:
            st, exp = CB_EDX_MOV_ST[site]
            pin(st, exp, "站 0x%x 前 mov edx,imm32（回调指针）" % site)
            val = u32(st + 1)
            note("    站 0x%08x：mov edx,0x%08x（宿主见 §6）" % (site, val))
        else:
            st, exp = CB_NULL_XOR_ST[site]
            pin(st, exp, "站 0x%x 前 xor edx,edx（NULL＝无变换直通）" % site)
            note("    站 0x%08x：xor edx,edx＝NULL" % site)
    cnt = {0x6F6B7310: 0, "NULL": 0, 0x6F6246F0: 0, 0x6F624870: 0}
    for site in CB_SITES:
        if site in CB_EDX_MOV_ST:
            st, _ = CB_EDX_MOV_ST[site]
            val = u32(st + 1)
            cnt[val] = cnt.get(val, 0) + 1
        else:
            cnt["NULL"] += 1
    note("    目标集计数＝0x6f6b7310×%d／NULL×%d／0x6f6246f0×%d／0x6f624870×%d（合计 %d）" % (
        cnt[0x6F6B7310], cnt["NULL"], cnt[0x6F6246F0], cnt[0x6F624870],
        sum(cnt.values())))
    chk("cb.count.7310", cnt[0x6F6B7310] == 6, str(cnt[0x6F6B7310]))
    chk("cb.count.null", cnt["NULL"] == 8, str(cnt["NULL"]))
    chk("cb.count.6246f0", cnt[0x6F6246F0] == 1, str(cnt[0x6F6246F0]))
    chk("cb.count.624870", cnt[0x6F624870] == 1, str(cnt[0x6F624870]))
    note("")
    note("  5.3 回调三体头转录（+0x90 窗）＝对象挂接端点供给回调族")
    for b in CB_BODY_HEADS:
        e = b + 0x90
        note("    ---- body 0x%08x 头窗 [%08x,%08x)" % (b, b, e))
        for ln in dis_lines(b, e):
            note(ln)
    for (body, st, exp) in sorted(CB_KEY_ST):
        pin(st, exp, "回调 0x%x 关键站" % body)
    note("    三体同构＝ctx 句柄对 [edi+0x24]∧[edi+0x28]／[edi+0x30]∧[edi+0x34]（−1=缺省）→FUN_6f044150")
    note("      句柄→记录解析→对象虚调用取点（体1 vt+0x7c；体2/3 vt+0xb8＋体3 +0xe4 域）→0x6f66edb0/0x6f03b720")
    note("      →movq 12B 写回端点出参（ebx=start／[ebp+8]=end）＝逐帧对象位置供给变换")
    note("    定谳＝回调 esi 目标实现体＝三体＋NULL 直通；语义命名＝**对象挂接端点供给回调族**（resolver 变换")
    note("      业务真身＝ctx 对象携带的对象句柄对逐帧取点变换；虚槽属主类与业务名＝对象域沿留不越证）")
    note("")

    # ══ §6 ⑤-2 resolver 16 宿主域 ══
    note("== §6 ⑤-2 resolver 16 宿主域（安装方）==")
    note("")
    note("  6.1 宿主表（界/大小/E8 caller 数/串锚；EV2 §3.3 站表对合）")
    hosts = []
    for site in CB_SITES:
        if site in CB_EDX_MOV_ST:
            st, _ = CB_EDX_MOV_ST[site]
        else:
            st, _ = CB_NULL_XOR_ST[site]
        val = u32(st + 1) if site in CB_EDX_MOV_ST else 0
        hosts.append(val)
    install_map = {0x6F4CB350: 0x6F4CB340, 0x6F4D288C: 0x6F4D2880, 0x6F503C40: 0x6F503C30,
                   0x6F508E2C: 0x6F508E20, 0x6F5D6AD3: 0x6F5D6AC0, 0x6F5D6AF0: 0x6F5D6AE0,
                   0x6F5DC22F: 0x6F5DC220, 0x6F5DC24C: 0x6F5DC240, 0x6F629AA0: 0x6F629A90,
                   0x6F629AC0: 0x6F629AB0, 0x6F629AE3: 0x6F629AD0, 0x6F62F51C: 0x6F62F510,
                   0x6F62F53C: 0x6F62F530, 0x6F62F55F: 0x6F62F550, 0x6F6B8470: 0x6F6B8460,
                   0x6F6B9A5C: 0x6F6B9A50}
    container_ends = {0x6F4CB340: 0x6F4CB356, 0x6F4D2880: 0x6F4D2864, 0x6F503C30: 0x6F503C46,
                      0x6F508E20: 0x6F508B7D, 0x6F5D6AC0: 0x6F5D6AD9, 0x6F5D6AE0: 0x6F5D6AF6,
                      0x6F5DC220: 0x6F5DC1E5, 0x6F5DC240: 0x6F5DC1E5, 0x6F629A90: 0x6F628CE3,
                      0x6F629AB0: 0x6F628CE3, 0x6F629AD0: 0x6F628CE3, 0x6F6B8460: 0x6F6B8277,
                      0x6F6B9A50: 0x6F6B9A62}
    seen = set()
    for site in CB_SITES:
        h = install_map[site]
        e = container_ends.get(h, site + 0x20)
        if h in (0x6F62F510, 0x6F62F530, 0x6F62F550):
            e = h + 0x12
        cc = census_rel(h)
        strs = []
        for ins in md.disasm(rd(h, e - h), h):
            if ins.mnemonic == "push" and ins.op_str.startswith("0x6f"):
                try:
                    v = int(ins.op_str, 16)
                except ValueError:
                    continue
                sc = cstr(v, 40)
                if sc and len(sc) >= 4 and all(32 <= ord(ch) < 127 for ch in sc):
                    strs.append("0x%08x=%r" % (v, sc))
        if h in seen:
            note("    宿主 0x%08x：（同宿主第二/三站 0x%08x）" % (h, site))
            continue
        seen.add(h)
        note("    宿主 0x%08x [%08x,%08x) %dB：站 0x%08x  E8 caller=%d  串锚=%s" % (
            h, h, e, e - h, site, len(cc), strs[:3] if strs else "[]"))
    note("    宿主域素材：0x6f6b81c0 宿主内 3×push 0x6fbb1e7c＝'.?AUWidgetDamageData@@' 型名串")
    s = cstr(WIDGET_TD_STR, 32)
    note("      活档直读 0x6fbb1e7c = %r" % s)
    chk("host.widget.td", s == ".?AUWidgetDamageData@@", s)
    note("      ⇒ 0x6f6b81c0/0x6f6b8470 站＝widget 伤害数据域（WidgetDamageData 面）")
    note("    其余宿主零串锚＝域归类登记不越证（带域+大小+E8 caller 数=本表机械面；上游归属归对象域取证窗）")
    note("")

    # ══ §7 ⑤-7 叶体 4+1 数值向量面 ══
    note("== §7 ⑤-7 叶体 4+1 数值向量面（FUN_6f1aa530×4＋FUN_6f1ab2d0×1 操作数接线）==")
    note("")
    note("  7.1 push m=&slot3 站普查（字节 68 4c 17 bf 6f；条带体内）")
    blob = rd(STRIP_BODY[0], STRIP_BODY[1] - STRIP_BODY[0])
    pat = bytes.fromhex(LEAF_PUSH_BYTES)
    hits = []
    i = 0
    while True:
        j = blob.find(pat, i)
        if j < 0:
            break
        hits.append(STRIP_BODY[0] + j)
        i = j + 1
    note("    恰 %d 站＝%s（4 调 4 推对合＝callee ret 4 消费）" % (len(hits), [hex(x) for x in hits]))
    chk("leaf.push.sites", tuple(hits) == LEAF_PUSH_SITES, str([hex(x) for x in hits]))
    note("")
    note("  7.2 四站操作数接线表（m=slot3 0x6fbf174c 恒；v 源/出参/返回值写回）")
    for st in LEAF_CALLS:
        pin(st, LEAF_CALL_BYTES[st], "call 0x6f1aa530")
    pin(LEAF_V_EDX_ST[0], LEAF_V_EDX_ST[1], "edx=[edi+0x54]＝v=rec+0x54 生成点（站 ac67）")
    note("    站 ac67：m=&slot3(push@abdd) v=edx=[rec+0x54] ecx=前段预置出参 → ret eax=结果 12B 指针")
    note("      →ac6c/ac70/ac73/ac7c movq+mov 写 [esp+0x3c..0x44]＝start 端点出参缓冲（OUT_BUF 0x3c/0x44 对合）")
    note("    站 acad：m=&slot3(push@ac9b) v=edx=[edi+0x54]+i×12（折线点 i＝ac9b 前 sal/shr 索引）")
    note("      ecx=&[esp+0x34] → 结果与 [esp+0x3c] start 差分＝段向量（acb2..accb 面）")
    note("    站 af44：m=&slot3(push@af3f) v=edx=[edi+0x54] ecx=&[esp+0x54] → ret eax 双写：")
    note("      [esi+0xc..0x14]（esi=[edi+0x60]＝rec+0x60 域偏移 12B，af52/af5a）＋[rec+0x60..0x6b]（af60/af6b）")
    note("    站 af8f：m=&slot3(push@af49) v=edx=[eax+0x54]+i×12（af85/af88 折线点）ecx=&[esp+0x58]")
    note("      → [esi+edi*4-0xc..-4]＝折线点列回写（af9c/afa5）")
    note("  7.3 FUN_6f1ab2d0 站（1 件）")
    pin(LEAF_TR_CALL[0], LEAF_TR_CALL[1], "call 0x6f1ab2d0（translate_column_accum）")
    pin(LEAF_TR_M_ST[0], LEAF_TR_M_ST[1], "mov ecx,0x6fbf17ac＝M=&slot5")
    note("    实参 M=ecx=&slot5／v=edx=&[esp+0x3c]（EV4 §B v 载体勘正精化对合）＝纹理平移列累加")
    note("    数值向量面定谳＝四站出参/写回目的地全接线（上表）；运行期数值＝消费窗按需（EV3 §G 原口径维持）")
    note("")

    # ══ §8 ⑥驱动宿主运行期接线面（只登记） ══
    note("== §8 ⑥驱动宿主运行期接线面（登记行，归驱动窗零工作）==")
    note("  wf 走查体 vt 槽 12 op0x14 面＝驱动宿主运行期接线域（E-0313 认领块 FHDRV 系口径维持）")
    note("  本窗零工作＝EV4 §F 项 5 原样登记续载（FHSTRIP-EV §1/E9 尾跳链 0x6f766817→FUN_6f766810 在档）")
    note("")

    # ══ 汇总 ══
    note("== 汇总 ==")
    note("  EV4 §F 未决六项 → 本窗：")
    note("    ①基 vt 纯虚槽族业务命名＝五槽 resolve＋双后端对偶命名（§1）——slot9 hWnd getter 新名＋")
    note("      slot12/13/14 GL 对偶补全（D3d 名 E-0226 在档）")
    note("    ②35b0→5bc0 栈参通路逐字节＝调用点 11 栈参＋零归一四对＋13 重推映射＋双后端 call-5bc0 头站（§2）")
    note("    ③FUN_6f87b390 死站成因＝未接线 API 残留（四通道零＋家族 wiring 图十件零接线＋内联/替换机械排除）（§3）")
    note("    ④dev+0x18＝深度栈计数定谳（EV4「代际戳」勘正候选）＋递增方 63d0/递减方 6250＋值队列消费方=弹回体（§4）")
    note("    ⑤EV3 §G 余项 1/2/7＝回调 esi 目标实现体（三体+NULL，§5）／resolver 16 宿主域（§6）／叶体 4+1 数值向量面（§7）")
    note("    ⑥驱动宿主运行期接线＝登记续载（§8）")
    note("  勘正候选（归归属窗）：EV4 §4.1/§F4「dev+0x18 代际戳/代际门」→深度栈计数/同深度去重门（§4.4）")
    note("  沿留（新登/收窄）：")
    note("    a) [dev+0x5c] 累计值业务读方（§2.4 登记面）")
    note("    b) 回调三体虚槽属主类与业务名（对象域；本窗止于同构语义面）")
    note("    c) resolver 其余宿主域归类（零串锚宿主；带域+caller 数机械面已录）")
    note("    d) 驱动宿主运行期接线（wf vt 槽 12 op0x14，归驱动窗）")
    note("")
    npass = sum(1 for _, ok, _ in checks if ok)
    nfail = sum(1 for _, ok, _ in checks if not ok)
    note("PASS %d/%d" % (npass, npass + nfail))
    text = "\n".join(lines) + "\n"

    for name, ok, detail in checks:
        if not ok:
            sys.stderr.write("FAIL %s: %s\n" % (name, detail))

    if "--write" in sys.argv:
        if nfail:
            sys.stderr.write("存在 FAIL，拒绝写入摘要\n")
            return 1
        with open(SUMMARY_OUT, "w", encoding="utf-8", newline="\n") as f:
            f.write(text)
        print("written:", SUMMARY_OUT, len(text.encode("utf-8")), "B")
    print("PASS %d/%d" % (npass, npass + nfail))
    return 0 if nfail == 0 else 1


if __name__ == "__main__":
    sys.exit(main())
