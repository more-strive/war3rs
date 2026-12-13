# probe_e0298_ovl_bucket_engine.py v1 -- E-0298 增补（OVL-BUCKET-EV 2026-12-13）零桥引擎探针：
#   覆盖桶 16 泛滥根因取证的引擎侧钉值（零 REA job；只读盘面 Game.dll，零桥 capstone+字节直读）。
# 面向问题（R295 沿留移交①②）：
#   [A] FUN_6f7250b0 gate 透传字节级定谳——E-0298 四期事实 O「gate=1=仅 plane0 折叠」
#       与 R290 ev30-b 伪码（param_4 透传）矛盾，本探针以指令流定谳（勘误候选实锤）。
#   [B] FUN_6f7178d0 覆盖环调用站字节（gate 实参=第 4 参）。
#   [C] E8/E9 双码 caller 普查（5 目标）＋站点宿主解析（55 8B EC 回溯＋线性落点校验）。
#   [D] 桶表 DAT_6fa58108／类表 DAT_6fa58158（各 20×u32）PE 直读对拍 R295 ev31-c 钉值。
#   [E] FUN_6f7251e0＝桶→纹理启动器（同双表按桶值第二消费）体级钉。
#   [F] FUN_6f74e120（覆盖网格写方宿主）caller 谱带域＋blight 核带零命中断言（②域界）。
# 用法: python -I probe_e0298_ovl_bucket_engine.py [--write]
# 输出确定性：固定站点/固定算法；双跑同 sha256。不读语料资产，不触共享桥。
import hashlib
import struct
import sys

import capstone

sys.stdout.reconfigure(encoding="utf-8")

GAME = r"D:\code\GameCode\war3rs\testdata\WarcraftIIIFrozenThrone\Game.dll"
SUMMARY = r"D:\code\GameCode\war3rs\evidence\summaries\e0298-ovl-bucket-engine.txt"

# 钉值（R295 ev31-c 零桥钉值转引；本探针 PE 直读复核）
BUCKET_TABLE_PIN = [0, 4, 3, 13, 2, 10, 8, 1, 5, 16, 15, 19, 14, 18, 17, 7, 2, 9, 6, 21]
CLASS_TABLE_PIN = [0] * 16 + [2, 1, 1, 1]

FUN_6F7250B0 = 0x6F7250B0  # 桶判别（ctx+0x17c dword 版；E-0252 事实②3）
FUN_6F726960 = 0x6F726960  # 覆盖字节读方（4 平面折叠；E-0298 事实⑦）
FUN_6F7178D0 = 0x6F7178D0  # 地面重建/覆盖显示 mesh（E-0249 事实E）
FUN_6F725150 = 0x6F725150  # 桶判别脏区版（ctx+0x1ac 字节网格）
FUN_6F737A70 = 0x6F737A70  # 覆盖网格写方（E-0252 事实②1）
FUN_6F74E120 = 0x6F74E120  # 写方宿主 1（footprint 域族；E-0298 事实⑧）
FUN_6F712F50 = 0x6F712F50  # 计数装配（写方宿主 2；E-0252 事实②2）
FUN_6F7251E0 = 0x6F7251E0  # 桶→纹理启动器（本窗新登记）
FUN_6F703460 = 0x6F703460  # 纯色纹理填参（E-0252 勘正1）
BLIGHT_BAND = (0x6F472160, 0x6F473200)  # SetBlightLoc 核/FUN_6f473180 tile 核带（E-0278）


def pe_sections(data):
    e = struct.unpack_from("<I", data, 0x3C)[0]
    assert data[e:e + 4] == b"PE\0\0"
    nsec = struct.unpack_from("<H", data, e + 6)[0]
    optsz = struct.unpack_from("<H", data, e + 20)[0]
    base = struct.unpack_from("<I", data, e + 24 + 28)[0]
    tbl = e + 24 + optsz
    secs = []
    for i in range(nsec):
        s = data[tbl + 40 * i:tbl + 40 * (i + 1)]
        name = s[0:8].rstrip(b"\0").decode("ascii", "replace")
        vsize, va, rsize, raw = struct.unpack_from("<IIII", s, 8)
        chars = struct.unpack_from("<I", s, 36)[0]
        secs.append((name, base + va, vsize, raw, rsize, chars))
    return base, secs


def va2off(secs, va):
    for name, sva, vsize, raw, rsize, chars in secs:
        if sva <= va < sva + min(vsize, rsize):
            return raw + (va - sva)
    raise SystemExit("VA 0x%x 不在任何节内" % va)


def disasm(data, secs, start_va, nbytes):
    off = va2off(secs, start_va)
    md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
    out = []
    for ins in md.disasm(data[off:off + nbytes], start_va):
        out.append((ins.address, ins.size, ins.mnemonic, ins.op_str, ins.bytes))
        if ins.mnemonic == "ret":
            break
    return out


def prologue_host(data, secs, site):
    """55 8B EC 回溯＋线性落点恰站校验（zero_disasm_func.py --site 同法）。"""
    off = va2off(secs, site)
    lo = max(0, off - 0x8000)
    i = data.rfind(b"\x55\x8b\xec", lo, off)
    md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
    while i >= lo:
        start_va = site - (off - i)
        cur = start_va
        ok = False
        for ins in md.disasm(data[i:i + (off - i) + 64], start_va):
            if ins.mnemonic == "ret":
                ok = False
                break
            cur = ins.address + ins.size
            if ins.address >= site:
                ok = ins.address == site
                break
        if ok:
            return start_va
        i = data.rfind(b"\x55\x8b\xec", lo, i)
    return None


def scan_callers(data, secs, targets):
    """可执行节 E8/E9 rel32 穷举（zero_scan_callers.py 同法；伪影由消费方断言剔除）。"""
    hits = {t: [] for t in targets}
    for name, va, vsize, raw, rsize, chars in secs:
        if not chars & 0x20000000:
            continue
        n = min(vsize, rsize)
        buf = data[raw:raw + n]
        for op, kind in ((0xE8, "call"), (0xE9, "jmp")):
            start = 0
            while True:
                i = buf.find(bytes([op]), start)
                if i < 0 or i + 5 > n:
                    break
                start = i + 1
                rel = struct.unpack_from("<i", buf, i + 1)[0]
                tgt = va + i + 5 + rel
                if tgt in hits:
                    hits[tgt].append((va + i, kind, name))
    return hits


def read_u32s(data, secs, va, count):
    off = va2off(secs, va)
    return list(struct.unpack_from("<%dI" % count, data, off))


def main():
    lines = []
    ok = True

    def check(cond, msg):
        nonlocal ok
        if not cond:
            ok = False
        lines.append(("PASS " if cond else "FAIL ") + msg)

    data = open(GAME, "rb").read()
    game_sha = hashlib.sha256(data).hexdigest()
    base, secs = pe_sections(data)
    lines.append("Game.dll sha256=%s ImageBase=0x%08x" % (game_sha, base))
    check(game_sha == "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a",
          "目标身份 Game.dll e04d1716…0c3a")

    # ── [A] FUN_6f7250b0 gate 透传定谳 ──
    ins = disasm(data, secs, FUN_6F7250B0, 0x20)
    head = [(m, o) for _, _, m, o, _ in ins[:6]]
    # 期望序：push ebp/mov ebp,esp/push esi/push [ebp+0x14]/mov esi,ecx/push [ebp+0xc]
    check(head[0] == ("push", "ebp") and head[1] == ("mov", "ebp, esp"),
          "A1 FUN_6f7250b0 序言 push ebp;mov ebp,esp")
    check(head[3] == ("push", "dword ptr [ebp + 0x14]"),
          "A2 FUN_6f7250b0 第一压栈=[ebp+0x14]（param_4=gate 位）")
    # call 站解目标
    call_ins = [x for x in disasm(data, secs, FUN_6F7250B0, 0x30) if x[2] == "call"]
    check(len(call_ins) == 1 and call_ins[0][3] == "0x6f726960",
          "A3 FUN_6f7250b0 唯一 call=0x6f726960；gate 实参=压栈序末位=param_4")
    lines.append("  A4 定谳：FUN_6f726960(x=[ebp+8], y=[ebp+0xc], gate=[ebp+0x14]=param_4)"
                 "——param_3=[ebp+0x10] 全函数零读；E-0298 四期事实 O「gate=1=仅 plane0 折叠」"
                 "叙述勘误候选实锤（其自录 asm「PUSH -1;PUSH 1;」即 gate=−1）")

    # ── [B] FUN_6f7178d0 覆盖环调用站 ──
    site = 0x6F717A70
    off = va2off(secs, site)
    pre = data[off - 6:off]
    rel = struct.unpack_from("<i", data, off + 1)[0]
    tgt = site + 5 + rel
    lines.append("B1 调用站 0x6f717a70 前置字节=%s call 目标=0x%x"
                 % (pre.hex(" "), tgt))
    check(pre == bytes.fromhex("6a ff 6a 01 53 56"),
          "B2 调用站前置=6A FF 6A 01 53 56（指令序 PUSH -1;PUSH 1;PUSH EBX;PUSH ESI）")
    check(tgt == FUN_6F7250B0, "B3 调用站目标=FUN_6f7250b0；gate 实参=−1=0xffffffff=全四平面折叠")
    lines.append("  B4 定谳：装载期首建（FUN_6f715bd0 站 0x6f76eb48，先于 ctx+0x824 置位"
                 "〔WRES-EV §1 站 0x6f76ec05〕）走 ctx+0x17c dword 支，折叠=全四平面")
    ins2 = disasm(data, secs, 0x6F717A63, 0x30)
    dirty_call = [x for x in ins2 if x[2] == "call" and x[3] == "0x6f725150"]
    check(len(dirty_call) == 1 and dirty_call[0][0] == 0x6F717A63 + 0x0,
          "B5 同环 0x6f717a63=FUN_6f725150 脏区支（ctx+0x824≠0 装载后活支）")

    # ── [C] caller 普查＋宿主解析 ──
    targets = [FUN_6F7250B0, FUN_6F726960, FUN_6F725150, FUN_6F737A70, FUN_6F74E120, FUN_6F7251E0]
    hits = scan_callers(data, secs, targets)
    expect = {
        FUN_6F7250B0: [0x6F717A70, 0x6F7251F8],
        FUN_6F726960: [0x6F712FDE, 0x6F7250BF, 0x6F73A33A, 0x6F741BB1, 0x6F741BF4],
        FUN_6F725150: [0x6F717A63],
        FUN_6F737A70: [0x6F713044, 0x6F74E344],
    }
    for t, exp in expect.items():
        got = [a for a, k, n in hits[t]]
        check(got == exp, "C1 E8/E9 普查 0x%x=%s" % (t, [hex(a) for a in got]))
    lines.append("  C2 0x6f726960 五站宿主={FUN_6f712f50 计数装配, FUN_6f7250b0, FUN_6f73a290"
                 "（wpm 存档导出 gate=3，E-0298 事实⑦）, FUN_6f741980×2（cliff 角 nibble，"
                 "E-0298 事实④ xrefs 读方对合）}")
    f74e = [(hex(a), k, hex(prologue_host(data, secs, a) or 0)) for a, k, n in hits[FUN_6F74E120]]
    lines.append("  C3 FUN_6f74e120 E8 全谱 %d 站（宿主）：%s" % (len(f74e), f74e))
    hosts74e = sorted({prologue_host(data, secs, a) for a, k, n in hits[FUN_6F74E120]})
    check(all(0x6F74D000 <= h < 0x6F75F000 for h in hosts74e),
          "C4 FUN_6f74e120 全部宿主落于 0x6f74d5..0x6f75e2 带（footprint 域族；业务名未定谳=沿留）")
    blight_hits = [a for a, k, n in hits[FUN_6F74E120]
                   if BLIGHT_BAND[0] <= a < BLIGHT_BAND[1]]
    check(not blight_hits, "C5 blight 核带 0x6f472160..0x6f473200 零命中"
                           "（SetBlightLoc/Rect→FUN_6f472160/6f472530→FUN_6f473180 tile 核，"
                           "E-0278 增补 JGAP-EV；blight→覆盖网格直连=静态负结论）")
    h251e0 = sorted(prologue_host(data, secs, a) for a, k, n in hits[FUN_6F7251E0])
    lines.append("  C6 FUN_6f7251e0 callers 宿主=%s" % [hex(h) for h in h251e0])

    # ── [D] 双表直读对拍 ──
    bt = read_u32s(data, secs, 0x6FA58108, 20)
    ct = read_u32s(data, secs, 0x6FA58158, 20)
    check(bt == BUCKET_TABLE_PIN, "D1 桶表 DAT_6fa58108==R295 ev31-c 钉值 %s" % bt)
    check(ct == CLASS_TABLE_PIN, "D2 类表 DAT_6fa58158==R295 ev31-c 钉值 %s" % ct)

    # ── [E] FUN_6f7251e0 桶→纹理启动器 ──
    ins3 = disasm(data, secs, FUN_6F7251E0, 0x44)
    ops = [(m, o) for _, _, m, o, _ in ins3]
    check(("push", "dword ptr [ebp + 0x14]") == ops[3],
          "E1 FUN_6f7251e0 gate 透传=param_4（同 FUN_6f7250b0 形）")
    idx_tables = [o for m, o in ops if "0x6fa58158" in o or "0x6fa58108" in o]
    check(any("*4 + 0x6fa58158" in o for o in idx_tables)
          and any("*4 + 0x6fa58108" in o for o in idx_tables),
          "E2 同双表按【桶值】索引（[eax*4+表]）＝第二消费形；FUN_6f703460(桶表值,类表值)")
    check(any(m == "call" and o == "0x6f703460" for m, o in ops),
          "E3 FUN_6f7251e0→FUN_6f703460 纯色纹理填参（E-0252 勘正1）")
    lines.append("  E4 定谳：bucket16 → (桶表[16]=2→色 0x00ff0000 红, 类表[16]=2→α 0xc0 75%)；"
                 "bucket 0..15 → 类 0＝黑@α0x40 25%（R295 ③ 对合复核）")

    # ── [F] 汇总段 ──
    lines.append("F1 引擎根因链（装载期）：w3e→角点记录 ctx+0xe4（E-0298 事实②）→覆盖网格"
                 " ctx+0x17c 装载期零填充（事实⑧ xrefs 穷尽级负结论）→首建覆盖环读全零网格→"
                 "逐子格 bucket=−1→覆盖 mesh 空桶组。引擎覆盖桶面＝运行期戳记域"
                 "（FUN_6f737a70 恰两站写方：FUN_6f712f50 计数装配∈FUN_6f74e120 footprint"
                 "＋FUN_6f74e120 本体 20 站 caller 全谱 0x6f74d5..0x6f75e2 带）。"
                 "origin 归一步骤在覆盖域不存在（w3e 角点数据不入覆盖网格——E-0249 R6 证伪维持）。")
    lines.append("F2 二次勘误候选：WRES-EV §2「装载后重建走 FUN_6f725150 脏区版（消费面仍"
                 " plane0）」——FUN_6f725150 直读 ctx+0x1ac 字节网格（E-0249 事实E），无折叠"
                 "无平面语义；其写方谱=本窗未逐（沿留）。")
    verdict = "ALL PASS" if ok else "HAS FAIL"
    lines.append("verdict=%s probes=17" % verdict)
    text = "\n".join(lines) + "\n"

    if "--write" in sys.argv[1:]:
        old = open(SUMMARY, "rb").read() if __import__("os").path.exists(SUMMARY) else None
        with open(SUMMARY, "wb") as f:
            f.write(text.encode("utf-8"))
        print("written", SUMMARY)
    print(text, end="")
    h = hashlib.sha256(text.encode("utf-8")).hexdigest()
    print("summary sha256=%s" % h)
    if not ok:
        sys.exit(1)


if __name__ == "__main__":
    main()
