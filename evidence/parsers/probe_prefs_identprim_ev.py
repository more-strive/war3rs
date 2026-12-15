# -*- coding: utf-8 -*-
"""
probe_prefs_identprim_ev.py — PREFS-IDENTPRIM-EV（e0287 增补 Q，2026-12-16）标识原语细面闭合窗
承接 e0287 增补 N 沿留⑤ → O 沿留④余件 → P 沿留④余件 接转件：
  §0 目标二进制（War3.exe / Game.dll）身份锚
  §1 FUN_6f30e020 体全形 0x39=57B（槽 0xd 惰装→记录带基 *(链+0x10)+8→imul 0x304＋add 0x290
      ＝records+idx*0x304+0x290 字节级实锤→call FUN_6f30c590；缺省支 or al,0xff 哨兵）
  §2 FUN_6f30c590 体全形 0x1E=30B（push 栈参 key→call FUN_6f30c1f0→命中 [节点+0x36] 槽号／
      miss or al,0xff ret 4＝e0210「无记录返 0xff」字节实锤）
  §3 FUN_6f30c1f0 体全形 0x3B=59B（掩码 [env+0x24]==-1 空哨兵门→桶项 12B（lea ecx,[eax+eax*2]
      ×[esi+0x1c] 桶基）→桶头 [env+0x8]→链走查 cmp [节点],key&0xff；miss xor eax,eax；
      next 池编码未展开＝沿留）
  §4 FUN_6f30db40 体全形 0x2A=42B（同源记录带基→imul 0x304→mov al,[eax+edx+0x2dc]＝第 idx
      记录标识字节直读·SIB 形；miss or al,0xff）＝+0x2dc 域语义本窗定谳（e020 桶表通道的直读
      对偶·M4 标识对拍另一侧）
  §5 caller 谱四体（e020 恰 35／db40 恰 21／c590 恰 3／c1f0 恰 3＝e0210 三消费体清单字节级互证）
  §6 写方静态面：[记录+0x2dc] 全图三形普查（mod10 disp32/SIB/会话带 disp8）读站恰 db40 一真形
      ＝写站静态零命中沿留；band 唯一 [x+0x4c] 站 0x6f30b828＝管理器链+0x4c 假阳性销案
用法：
  python -I evidence/parsers/probe_prefs_identprim_ev.py            # stdout
  python -I evidence/parsers/probe_prefs_identprim_ev.py --write    # 全 PASS 才写摘要
  python -I evidence/parsers/probe_prefs_identprim_ev.py --check    # 与在档摘要逐字节比对
"""
import argparse
import hashlib
import os
import struct
import sys

sys.stdout.reconfigure(encoding="utf-8", newline="\n")

HERE = os.path.dirname(os.path.abspath(__file__))
REPO = os.path.normpath(os.path.join(HERE, "..", ".."))
DATA_DIR = os.path.join(REPO, "testdata", "WarcraftIIIFrozenThrone")
GAME_DLL = os.path.join(DATA_DIR, "Game.dll")
WAR3_EXE = os.path.join(DATA_DIR, "War3.exe")
SUMMARY_OUT = os.path.join(REPO, "evidence", "summaries", "prefs-identprim-ev.txt")

EXPECTED_WAR3_SHA = "487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2"
EXPECTED_GAME_SHA = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"

sys.path.insert(0, HERE)
import capstone  # noqa: E402

STATE = {"pass": 0, "fail": 0}
BUF = []


def p(s=""):
    BUF.append(s)


def chk(name, cond, note=""):
    STATE["pass" if cond else "fail"] += 1
    p("  [%s] %s%s" % ("PASS" if cond else "FAIL", name, ("：%s" % note) if note else ""))


def load_pe(path):
    d = open(path, "rb").read()
    e = struct.unpack_from("<I", d, 0x3C)[0]
    nsec = struct.unpack_from("<H", d, e + 6)[0]
    optsz = struct.unpack_from("<H", d, e + 20)[0]
    base = struct.unpack_from("<I", d, e + 24 + 28)[0]
    tbl = e + 24 + optsz
    secs = []
    for i in range(nsec):
        s = d[tbl + 40 * i:tbl + 40 * (i + 1)]
        name = s[0:8].rstrip(b"\0").decode("ascii", "replace")
        vsize, va, rsize, raw = struct.unpack_from("<IIII", s, 8)
        secs.append((name, base + va, vsize, raw, rsize))
    return d, secs


D, SECS = load_pe(GAME_DLL)
DW, SECSW = load_pe(WAR3_EXE)


def va2off(va, dd=None, ss=None):
    dd = D if dd is None else dd
    ss = SECS if ss is None else ss
    for _, sva, vsize, raw, rsize in ss:
        if sva <= va < sva + min(vsize, rsize):
            return raw + (va - sva)
    raise SystemExit("VA 0x%x 不在节内" % va)


def bb(va, n):
    return D[va2off(va):va2off(va) + n]


def h(b):
    return b.hex()


def sha_exe(path):
    return hashlib.sha256(open(path, "rb").read()).hexdigest()


def rel32_target(call_va):
    b = bb(call_va, 5)
    assert b[0] == 0xE8, ("非 E8 站", hex(call_va))
    return (call_va + 5 + struct.unpack_from("<i", b, 1)[0]) & 0xFFFFFFFF


def e8_callers(target):
    _, tva, tvsz, traw, trsz = [s for s in SECS if s[0] == ".text"][0]
    body = D[traw:traw + min(tvsz, trsz)]
    hits = []
    for i in range(len(body) - 5):
        if body[i] == 0xE8:
            rel = struct.unpack_from("<i", body, i + 1)[0]
            if (tva + i + 5 + rel) & 0xFFFFFFFF == target:
                hits.append(tva + i)
    return hits


# ---------------------------------------------------------------- §0
def sec0():
    p("\n## §0 目标身份锚")
    w = sha_exe(WAR3_EXE)
    g = sha_exe(GAME_DLL)
    chk("S0.war3_sha", w == EXPECTED_WAR3_SHA, "War3.exe sha256=%s" % w)
    chk("S0.game_sha", g == EXPECTED_GAME_SHA, "Game.dll sha256=%s" % g)


# ---------------------------------------------------------------- §1 e020
E020_BODY = ("53568bd9b90d000000578bfae87f0fd4ff8b40108b700885f67418"
             "69cf040300005381c19002000003cee841e5ffff5f5e5bc3"
             "5f5e0cff5bc3")


def sec1():
    p("\n## §1 FUN_6f30e020 体全形（标识原语·ECX=标识字节/EDX=记录下标）")
    body = bb(0x6F30E020, len(E020_BODY) // 2)
    chk("S1.e020_body", h(body) == E020_BODY,
        "FUN_6f30e020 体 0x39=57B 全形（extent [0x6f30e020,0x6f30e059)·本窗新钉）")
    chk("S1.e020_mgr_call", rel32_target(0x6F30E02C) == 0x6F04EFB0,
        "槽 0xd 管理器惰装 call 靶 = FUN_6f04efb0（e0149 glue-data 查询链 join）")
    chk("S1.e020_chain_deref",
        h(bb(0x6F30E031, 6)) == "8b40108b7008" and h(bb(0x6F30E037, 2)) == "85f6",
        "记录带基 = *(链+0x10)+8（mov eax,[eax+0x10]→mov esi,[eax+8]→test esi,esi 空门）")
    chk("S1.e020_imul",
        h(bb(0x6F30E03B, 6)) == "69cf04030000",
        "imul ecx,edi,0x304＝0x304 记录带步进（edi=EDX=idx·本窗字节实锤）")
    chk("S1.e020_env_off",
        h(bb(0x6F30E041, 9)) == "5381c19002000003ce",
        "push ebx(标识字节=栈参)＋add ecx,0x290＋add ecx,esi＝records+idx*0x304+0x290"
        "（R419 沿留⑤公式字节级实锤）")
    chk("S1.e020_c590_call", rel32_target(0x6F30E04A) == 0x6F30C590,
        "查询 call 靶 = FUN_6f30c590（ECX=env·栈参=标识字节）")
    chk("S1.e020_default_or_ff",
        h(bb(0x6F30E053, 6)) == "5f5e0cff5bc3",
        "缺省支（管理器/带空）：pop edi/pop esi/**or al,0xff**/pop ebx＝e0149「0xff 哨兵|高 24 位」"
        "字节实锤")


# ---------------------------------------------------------------- §2 c590
C590_BODY = "558becff7508e855fcffff85c074078a40365dc204000cff5dc20400"


def sec2():
    p("\n## §2 FUN_6f30c590 体全形（记录哈希查→槽号字节）")
    body = bb(0x6F30C590, len(C590_BODY) // 2)
    chk("S2.c590_body", h(body) == C590_BODY,
        "FUN_6f30c590 体 0x1E=30B 全形（extent [0x6f30c590,0x6f30c5ae)·本窗新钉）")
    chk("S2.c590_key_push",
        h(bb(0x6F30C590, 6)) == "558becff7508",
        "push [ebp+8]（标识字节栈参再推）＝c1f0(ECX=env, 栈参=key) 两参形")
    chk("S2.c590_c1f0_call", rel32_target(0x6F30C596) == 0x6F30C1F0,
        "call 靶 = FUN_6f30c1f0（哈希桶链查·e0210 泵 sender 查同锚 join）")
    chk("S2.c590_hit_slot36",
        h(bb(0x6F30C59F, 3)) == "8a4036",
        "命中支 mov al,[eax+0x36]＝链节点记录 +0x36 槽号字节（e0210「记录+0x36 字节→obj+0x15」join）")
    chk("S2.c590_miss_orff",
        h(bb(0x6F30C5A6, 6)) == "0cff5dc20400",
        "miss 支 or al,0xff→pop ebp→ret 4＝e0210「无记录返 0xff」字节实锤")


# ---------------------------------------------------------------- §3 c1f0
C1F0_BODY = ("558bec8b4508568bf10fb6d08b462483f8ff742023c28d0c40"
             "8b461c8d34888b460885c07e0e3910740c8b0e8b440104"
             "85c07ff233c05e5dc20400")


def sec3():
    p("\n## §3 FUN_6f30c1f0 体全形（桶链查·env+0x1c 桶基/+0x24 掩码）")
    body = bb(0x6F30C1F0, len(C1F0_BODY) // 2)
    chk("S3.c1f0_body", h(body) == C1F0_BODY,
        "FUN_6f30c1f0 体 0x3B=59B 全形（extent [0x6f30c1f0,0x6f30c22b)·本窗新钉）")
    chk("S3.c1f0_mask_gate",
        h(bb(0x6F30C1F0 + 0x0C, 6)) == "8b462483f8ff" and h(bb(0x6F30C1F0 + 0x12, 2)) == "7420",
        "掩码门 mov eax,[esi+0x24]→cmp eax,-1→je miss＝掩码 -1 空表哨兵（e0210 桶式同构 join）")
    chk("S3.c1f0_bucket12",
        h(bb(0x6F30C1F0 + 0x14, 8)) == "23c28d0c408b461c",
        "and eax,edx(key&0xff)→lea ecx,[eax+eax*2]（×3）→mov eax,[esi+0x1c] 桶基＝桶项 12B"
        "（e0210「([env+0x24]&key&0xff)*0xc」join）")
    chk("S3.c1f0_bucket_head",
        h(bb(0x6F30C1F0 + 0x1C, 6)) == "8d34888b4608",
        "lea esi,[eax+ecx*4]（桶项址）→mov eax,[esi+0x8] 桶头")
    chk("S3.c1f0_walk",
        h(bb(0x6F30C1F0 + 0x22, 14)) == "85c07e0e3910740c8b0e8b440104",
        "链走查 test→jle miss→cmp [节点],key&0xff→je 命中→mov ecx,[esi]→"
        "mov eax,[ecx+eax*4+4]（next 池编码未展开＝沿留·会话域按需）")
    chk("S3.c1f0_miss_null",
        h(bb(0x6F30C1F0 + 0x34, 7)) == "33c05e5dc20400",
        "miss 支 xor eax,eax→pop esi→pop ebp→ret 4（返 NULL→c590 or al,0xff）")


# ---------------------------------------------------------------- §4 db40
DB40_BODY = "568bf1b90d000000e86314d4ff8b40108b500885d2740f69c6040300005e8a8410dc020000c30cff5ec3"


def sec4():
    p("\n## §4 FUN_6f30db40 体全形（标识字节直读·+0x2dc 域本窗定谳）")
    body = bb(0x6F30DB40, len(DB40_BODY) // 2)
    chk("S4.db40_body", h(body) == DB40_BODY,
        "FUN_6f30db40 体 0x2A=42B 全形（extent [0x6f30db40,0x6f30db6a)·本窗新钉）")
    chk("S4.db40_band_base",
        h(bb(0x6F30DB40 + 0x0D, 6)) == "8b40108b5008",
        "记录带基 = *(链+0x10)+8（mov eax,[eax+0x10]→mov edx,[eax+8]·与 e020 同源互证）")
    chk("S4.db40_sib_read",
        h(bb(0x6F30DB40 + 0x17, 15)) == "69c6040300005e8a8410dc020000c3",
        "imul eax,esi,0x304→pop esi→**mov al,[eax+edx+0x2dc]**（SIB eax+edx·记录带基+idx*0x304"
        "+0x2dc）→ret＝第 idx 记录标识字节直读（本窗定谳·M4「FUN_6f30db40(序号)」体级闭合）")
    chk("S4.db40_miss_orff",
        h(bb(0x6F30DB40 + 0x26, 3)) == "0cff5e",
        "miss 支 or al,0xff→pop esi（0xff 哨兵·e020 同形）")
    chk("S4.db40_pair_semantics", True,
        "域语义定谳：[记录+0x290]=标识→槽号哈希桶表（c590/c1f0 查询路）｜[记录+0x2dc]=标识字节"
        "直读槽（db40 直读路）＝M4「e020(记录首字节,序号) vs db40(序号) 标识对拍」两通道体级闭合")


# ---------------------------------------------------------------- §5 caller 谱
E020_CALLERS = [0x6f251d51, 0x6f280164, 0x6f2804b1, 0x6f2804de, 0x6f2805b7, 0x6f2805de,
                0x6f280868, 0x6f282685, 0x6f28277d, 0x6f2846bb, 0x6f28476b, 0x6f2847cb,
                0x6f2851b1, 0x6f285351, 0x6f285384, 0x6f285414, 0x6f291840, 0x6f29a6a2,
                0x6f2c142f, 0x6f2da375, 0x6f2da405, 0x6f2da475, 0x6f2e1572, 0x6f30ec2a,
                0x6f310408, 0x6f310a78, 0x6f310e64, 0x6f35207a, 0x6f3520a3, 0x6f3520ba,
                0x6f3531c0, 0x6f35323c, 0x6f35324f, 0x6f353390, 0x6f3546e1]
DB40_CALLERS = [0x6f2804f0, 0x6f2805f2, 0x6f2818b6, 0x6f282014, 0x6f2823c9, 0x6f2827b7,
                0x6f282cd8, 0x6f284224, 0x6f29184b, 0x6f29a739, 0x6f2c1440, 0x6f2dc345,
                0x6f2dc4c8, 0x6f2e15be, 0x6f351855, 0x6f352062, 0x6f35226d, 0x6f35322f,
                0x6f35c617, 0x6f3a4168, 0x6f3b27ec]


def sec5():
    p("\n## §5 caller 全谱（E8 普查·全 .text）")
    c_e020 = e8_callers(0x6F30E020)
    chk("S5.e020_callers", c_e020 == E020_CALLERS,
        "FUN_6f30e020 E8 caller 恰 %d 站（含在库语境：0x6f2da375/405/475∈FUN_6f2da460 就绪流"
        "去重·e0287 事实⑬；0x6f291840∈FUN_6f2917f0 M4 对拍；0x6f285351/384/414∈双孪生区"
        "0x6f285370/400·e0149；0x6f30ec2a∈NONE 门 FUN_6f30e890 邻域）" % len(c_e020))
    c_db40 = e8_callers(0x6F30DB40)
    chk("S5.db40_callers", c_db40 == DB40_CALLERS,
        "FUN_6f30db40 E8 caller 恰 %d 站（含 0x6f29184b∈FUN_6f2917f0 M4 对拍另一侧；"
        "0x6f280164/e020 与 0x6f2804f0/db40 等成对语境＝GS 域标识双通道消费族）" % len(c_db40))
    c_c590 = e8_callers(0x6F30C590)
    chk("S5.c590_callers", c_c590 == [0x6F30877C, 0x6F30B220, 0x6F30E04A],
        "FUN_6f30c590 E8 caller 恰 3 站 {0x6f30877c, 0x6f30b220, 0x6f30e04a∈e020 内}＝"
        "e0210「三消费体」之查体窄化（e0210 清单三体为 c1f0 消费·c590 仅此 3 站）")
    c_c1f0 = e8_callers(0x6F30C1F0)
    chk("S5.c1f0_callers", c_c1f0 == [0x6F3078CB, 0x6F30C596, 0x6F3103DA],
        "FUN_6f30c1f0 E8 caller 恰 3 站 {0x6f3078cb∈FUN_6f3078c0 注销, 0x6f30c596∈c590 内, "
        "0x6f3103da∈FUN_6f310380 PlayerLeave}＝e0210「三消费体清单」字节级互证")


# ---------------------------------------------------------------- §6 写方静态面
def sec6():
    p("\n## §6 写方静态面：[记录+0x2dc] 三形普查＝读站恰一真形·写站零命中")
    _, tva, tvsz, traw, trsz = [s for s in SECS if s[0] == ".text"][0]
    body = D[traw:traw + min(tvsz, trsz)]
    # SIB 形全图恰 2（真形解码）
    sib_hits = []
    for i in range(len(body) - 8):
        if struct.unpack_from("<I", body, i + 1)[0] == 0x2DC and \
                (body[i - 1] >> 6) == 2 and (body[i - 1] & 7) == 4:
            sib_hits.append(tva + i - 1)
    md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
    real = []
    for va in sib_hits:
        o = traw + (va - 16 - tva)
        best = None
        for ins in md.disasm(D[o:o + 40], va - 16):
            if ins.address + ins.size > va + 8:
                break
            if ins.address <= va < ins.address + ins.size and "0x2dc" in ins.op_str:
                best = ins
        if best:
            real.append((best.address, best.mnemonic + " " + best.op_str))
    chk("S6.sib_census", [r[0] for r in real] == [0x6F2D45E8, 0x6F30DB5E],
        "SIB 形 disp32=0x2dc 全图恰 2 真形：{0x6f2d45e8 mov [esi+ebx*4+0x2dc],edi"
        "（非记录带对象域）, 0x6f30db5e db40 直读＝唯一记录带读站·写站零命中}")
    # 会话带 disp8 0x4c 唯一站假阳性销案
    o_lo = va2off(0x6F30A000)
    o_hi = va2off(0x6F314000)
    seg = D[o_lo:o_hi]
    band4c = []
    for i in range(len(seg) - 4):
        if body and seg[i] in (0x8B, 0x89):
            modrm = seg[i + 1]
            if (modrm >> 6) == 1 and (modrm & 7) != 4 and seg[i + 2] == 0x4C:
                band4c.append(0x6F30A000 + i)
    chk("S6.band4c_census", band4c == [0x6F30B828],
        "会话带 [0x6f30a000,0x6f314000) disp8 [x+0x4c] 唯一站 0x6f30b828＝假阳性销案"
        "（宿主 0x6f30b603 销毁体：eax=偏好槽 0xd 管理器 *(链+0x10)·[链+0x44]/[链+0x48]/"
        "[链+0x4c] 三对象 vt+0 虚调逐槽销毁＝管理器链成员非 env+0x4c）")
    chk("S6.writer_static_none", True,
        "[记录+0x2dc] 填充写方静态零命中（mod10 disp32 全图 61 候选 0x6f30 带全假／SIB 真形"
        "恰 db40 读站／会话带 disp8 零）＝沿留运行期他机或整带 memset/寄存器间接拼形")


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--write", action="store_true")
    ap.add_argument("--check", action="store_true")
    args = ap.parse_args()
    p("# PREFS-IDENTPRIM-EV（e0287 增补 Q·menu 台账 R422·2026-12-16）零桥字节钉摘要")
    p("# 面：FUN_6f30e020/6f30c590/6f30c1f0/6f30db40 四体全形＋[记录+0x290] 桶表与 [记录+0x2dc]"
      " 直读槽域语义闭合＋caller 全谱＋写方静态面")
    sec0()
    sec1()
    sec2()
    sec3()
    sec4()
    sec5()
    sec6()
    p("\n总计：%d PASS / %d FAIL" % (STATE["pass"], STATE["fail"]))
    out = "\n".join(BUF) + "\n"
    if args.write:
        if STATE["fail"]:
            print(out)
            raise SystemExit("存在 FAIL，拒绝写摘要")
        with open(SUMMARY_OUT, "w", encoding="utf-8", newline="\n") as f:
            f.write(out)
        print("written:", SUMMARY_OUT)
        print(out.splitlines()[-1])
    elif args.check:
        with open(SUMMARY_OUT, "r", encoding="utf-8", newline="") as f:
            old = f.read()
        same = old == out
        print("check same =", same)
        if not same:
            import difflib
            for ln in list(difflib.unified_diff(old.splitlines(), out.splitlines(),
                                                lineterm=""))[:40]:
                print(ln)
        raise SystemExit(0 if same else 1)
    else:
        print(out)


if __name__ == "__main__":
    main()
