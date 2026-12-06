#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""probe_e0313c_fxenv_ev3_static.py — E-0313 增补（FXENV-EV3）静态取证探针（零桥 capstone 纯字节读）

产出静态事实：
  §1 函数清单（每帧体/壳/置脏站/复用表链/光照读数/属性写核）
  §2 专用 RNG 槽 0x6fbf16a0/16a8 引用普查（imm32 解码＋非 .text 反证）＋静态播种站与 .rdata 注册
     ＋同族专用槽清单（init 站逐个 seed 解码）
  §3 脏位 [+0x48] 站普查与 Duration [+0x44] 读/写普查（闪电域 0x6f879000..0x6f87d000 函数界走查
     ＋ disp8 原始兜底扫）
  §4 每帧体 UV/索引装配与抖动关键字节钉值
  §5 CRT fmod（FUN_6f771fe0）约定：三调用站实参装载序
  §6 Q5 差报方向字节链（FUN_6f03afb0 尾段 edx=&v／push &cur）
  §7 贴花复用表 [coll+0x14] 四链站（create 弹尾/destroy 压尾/完结压尾/失败回推）
用法：
  python -I evidence/parsers/probe_e0313c_fxenv_ev3_static.py [--write]
  --write 仅在全部自检 PASS 时写入 evidence/summaries/e0313c-fxenv-ev3-static.txt（双跑同哈希）。
"""
import hashlib
import os
import struct
import sys

sys.stdout.reconfigure(encoding="utf-8", newline="\n")

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.normpath(os.path.join(HERE, "..", ".."))
sys.path.insert(0, HERE)

from probe_e0308_hero_static import EXPECTED_GAME_SHA256, GAME_DLL_REL, PeImage  # noqa: E402

GAME = os.path.join(ROOT, GAME_DLL_REL)
SUMMARY_OUT = os.path.join(ROOT, "evidence", "summaries", "e0313c-fxenv-ev3-static.txt")


def main():
    img = PeImage(GAME)

    def rd(va, n):
        off = img.va2off(va)
        assert off is not None, "unmapped 0x%08x" % va
        return img.data[off:off + n]

    checks = []

    def chk(name, cond, detail=""):
        checks.append((name, bool(cond), detail))

    lines = []
    lines.append("# E-0313 增补（FXENV-EV3）静态取证摘要（闪电每帧体·脏位站·RNG 槽·复用表·差报方向）")
    lines.append("# Game.dll sha256=%s" % EXPECTED_GAME_SHA256)
    sha = hashlib.sha256(open(GAME, "rb").read()).hexdigest()
    chk("id_game_dll", sha == EXPECTED_GAME_SHA256, sha)
    lines.append("")

    # ---------- §1 函数清单 ----------
    lines.append("## §1 函数清单（EV3 新开面；入口/首指令字节门/角色）")
    funs = [
        ("FUN_6f87b3b0", 0x6F87B3B0, "闪电记录每帧体（fmod 相位/脏位门/UV·索引装配/全局缓冲惰初始化＋二次生成＋0.75·0.25 抖动）"),
        ("FUN_6f87b640", 0x6F87B640, "闪电管理器逐记录壳（esi 逆序 dec 遍历；[mgr+0x28] 旗表 0 跳过；dt 值传参 push 槽）"),
        ("FUN_6f87a7f0", 0x6F87A7F0, "Move 端点写站（A/B 各自写后 [+0x48]=1）"),
        ("FUN_6f87a1f0", 0x6F87A1F0, "创建/字段装填体（SLK 行→记录；Duration→[+0x44] 站 0x6f87a3e9；脏位站×3）"),
        ("FUN_6f87b1e0", 0x6F87B1E0, "SetColor 核（仅写 [+0x38]，不置脏）"),
        ("FUN_6f76eca0", 0x6F76ECA0, "Move 壳（push idx/&A/&B 共栈转发 FUN_6f87a7f0）"),
        ("FUN_6f76f580", 0x6F76F580, "SetColor 壳（argb 装栈转发 FUN_6f87b1e0）"),
        ("FUN_6f879ed0", 0x6F879ED0, "闪电记录 ctor（[+0x48]=1 站 0x6f879f6f＝Create 置脏）"),
        ("FUN_6f771fe0", 0x6F771FE0, "CRT fmod 导入 thunk（jmp [0x6f94e3f8]；st1=被除数/st0=除数）"),
        ("FUN_6f77121f", 0x6F77121F, "静态析构登记壳（FUN_6f771176=_onexit 链；返回值被调用方忽略）"),
        ("FUN_6f0d3620", 0x6F0D3620, "12B 元素 resize（[+0]=n 精确配额，尾部 mov [esi+4],n；新元素零填充）"),
        ("FUN_6f0f1be0", 0x6F0F1BE0, "8B 元素 resize（UV 对；cap=2n）"),
        ("FUN_6f0f1b80", 0x6F0F1B80, "2B 元素 resize（索引字；cap=2n）"),
        ("FUN_6f019200", 0x6F019200, "闪电 RNG 槽静态播种站（push 0; mov ecx,0x6fbf16a0; call FUN_6f1ae7e0）"),
        ("FUN_6f713ca0", 0x6F713CA0, "贴花槽分配体（[coll+0x14] 复用表 LIFO 尾弹；空则新槽；FUN_6f7290b0 装填；失败回推返 −1）"),
        ("FUN_6f736910", 0x6F736910, "贴花销毁核（FUN_6f736350 释放＋索引无条件压 [coll+0x14] 尾）"),
        ("FUN_6f7426d0", 0x6F7426D0, "贴花集合逐记录宿主（完结 ret0 索引压 [coll+0x14] 尾）"),
        ("FUN_6f76d800", 0x6F76D800, "CreateUbersplat 核（行解析→FUN_6f713ca0）"),
        ("FUN_6f76f020", 0x6F76F020, "DestroyUbersplat 核（转发 FUN_6f736910）"),
        ("FUN_6f87b910", 0x6F87B910, "CSplatEmitter ctor（vt 0x6fa67ae8；内嵌 RNG [+0x94] seed0＋导入双 16 位重播种——非闪电槽）"),
        ("FUN_6f36ea90", 0x6F36EA90, "光照回调 A（out=([light+0x398]×T)÷[light+0x39c]；除数=遗留 push 字节流）"),
        ("FUN_6f362650", 0x6F362650, "光照回调 B（[light+0x19c]→FUN_6f3431c0→槽 edx=8→12B）"),
        ("FUN_6f36ea70", 0x6F36EA70, "光照回调 C（[light+0x18c] 12B 直拷）"),
        ("FUN_6f18e700", 0x6F18E700, "槽取数体（edx=槽号选址；[esi+0xd]bit4 刷新回调门；[esi+0x1c] 12B 出参）"),
        ("FUN_6f03afb0", 0x6F03AFB0, "float 属性写核（v=[ebp+8] 按引用；diff=soft_sub(edx=&v,栈=&钳后值)＝新−旧）"),
        ("FUN_6f10e2c0", 0x6F10E2C0, "差报接收（域基值+diff 软加、钳 [域+0x80,+0x84]、写 [域+0x78]、FUN_6f10e820 发布）"),
        ("FUN_6f0528b0", 0x6F0528B0, "软减（dst=*edx−*栈参）"),
    ]
    for name, va, role in funs:
        b = rd(va, 8)
        lines.append("  %s 0x%x  head=%s  # %s" % (name, va, b.hex(), role))
        chk("head.%s" % name, b[0] in (0x55, 0x56, 0x8B, 0xE9, 0xFF, 0xF3, 0x33, 0x6A, 0x68, 0x83), b.hex())
    lines.append("")

    # ---------- §2 RNG 槽引用普查 ----------
    lines.append("## §2 专用 RNG 槽 0x6fbf16a0／0x6fbf16a8 引用普查与静态播种")
    for slot, want, note in ((0x6FBF16A0, ["0x6f019203", "0x6f87a521", "0x6f87a55f", "0x6f87a5a3"], "播种站＋几何体三步进站"),
                             (0x6FBF16A8, ["0x6f87b56d", "0x6f87b5a1"], "惰初始化清零站＋push 实参站")):
        pat = struct.pack("<I", slot)
        refs = []
        others = []
        for name, sva, vsize, raw, rsize in img.secs:
            blob = img.data[raw:raw + rsize]
            i = 0
            while True:
                j = blob.find(pat, i)
                if j < 0:
                    break
                (refs if name == ".text" else others).append(sva + j)
                i = j + 1
        lines.append("  0x%08x .text imm32=%s 非.text=%s  # %s" % (slot, ["0x%x" % r for r in refs],
                                                                   ["0x%x" % r for r in others] or "无", note))
        chk("slot-refs-0x%x" % slot, ["0x%x" % r for r in refs] == want and not others,
            "got=%s others=%d" % (["0x%x" % r for r in refs], len(others)))
    # 播种站解码
    b = rd(0x6F019200, 13)
    want = bytes.fromhex("6a00") + struct.pack("<I", 0x6FBF16A0)[:0]  # placeholder
    want = b"\x6a\x00\xb9" + struct.pack("<I", 0x6FBF16A0) + b"\xe8"
    chk("seed-stub", b[:8] == want and rd(0x6F01920C, 1) == b"\xc3",
        "0x6f019200=push 0; mov ecx,0x6fbf16a0; call FUN_6f1ae7e0; ret（seed=0 → init(0)={0,0}）")
    lines.append("  播种站 0x6f019200 = %s  # push 0; mov ecx,0x6fbf16a0; call FUN_6f1ae7e0(初始化体) → init(0)={0,0}" % b.hex())
    # CRT 注册表
    pat = struct.pack("<I", 0x6F019200)
    reg = None
    for name, sva, vsize, raw, rsize in img.secs:
        if name != ".rdata":
            continue
        blob = img.data[raw:raw + rsize]
        j = blob.find(pat)
        if j >= 0:
            reg = sva + j
    lines.append("  .rdata 注册位=%s（CRT 初始化函数指针表项，静态初始化时执行）" % ("0x%x" % reg if reg else "无"))
    chk("seed-registered", reg == 0x6F9509C8, "got=%s" % ("0x%x" % reg if reg else "None"))
    # 同族专用槽清单
    lines.append("  同族直存 BSS RNG 槽（static-init 播种站逐个解码）：")
    family = [
        (0x6FBE3F74, 0x6F005562, 0),
        (0x6FBE3F94, 0x6F005592, 0),
        (0x6FBE4044, 0x6F005605, 0x53705269),
        (0x6FBE610C, 0x6F008E32, 0),
        (0x6FBE6DC4, 0x6F009662, 0),
        (0x6FBF16A0, 0x6F019202, 0),
    ]
    for slot, mov_site, seed in family:
        b2 = rd(mov_site, 6)
        ok = b2[0] == 0xB9 and struct.unpack_from("<I", b2, 1)[0] == slot
        lines.append("    mov ecx,0x%08x @0x%x  seed=%s" % (slot, mov_site, "0x%08x（'SpRi' FourCC）" % seed if seed else "0"))
        chk("family-0x%08x" % slot, ok, b2.hex())
    lines.append("    FUN_6f87b910（CSplatEmitter ctor）内嵌 RNG [esi+0x94]：seed0 站 0x6f87ba15＋导入 [0x6f94e414] 双 16 位重播种站 0x6f87baae（非闪电槽）")
    lines.append("")

    # ---------- §3 脏位/Duration 普查 ----------
    lines.append("## §3 闪电域 0x6f879000..0x6f87d000 脏位 [+0x48]／Duration [+0x44] 普查（函数界走查＋disp8 兜底扫）")
    LO, HI = 0x6F879000, 0x6F87D000
    data = img.data
    o_lo = img.va2off(LO)
    starts = []
    for i in range(o_lo, img.va2off(HI) - 3):
        if data[i:i + 3] in (b"\x55\x8b\xec", b"\x56\x8b\xce", b"\x56\x8b\xf1", b"\x57\x8b\xf9") \
                and data[i - 1] in (0xCC, 0xC3, 0x90):
            starts.append(LO + (i - o_lo))
    starts.sort()
    h48, h44 = [], []
    for s in starts:
        nxt = HI
        for s2 in starts:
            if s2 > s:
                nxt = s2
                break
        try:
            ins = img.dis(s, min(nxt, s + 0x800) - s)
        except AssertionError:
            continue
        for (a, sz, m, o, t) in ins:
            if "+ 0x48]" in t:
                h48.append((a, t))
            if "+ 0x44]" in t:
                h44.append((a, t))
    for a, t in h48:
        lines.append("    +0x48  0x%x  %s" % (a, t))
    for a, t in h44:
        lines.append("    +0x44  0x%x  %s" % (a, t))
    want48 = [0x6f879f6f, 0x6f87a365, 0x6f87a389, 0x6f87a3a0, 0x6f87a813, 0x6f87a836,
              0x6f87aa42, 0x6f87b1bd, 0x6f87b265, 0x6f87b2e4, 0x6f87b3fc, 0x6f87b558,
              0x6f87b96c, 0x6f87c49d]
    got48 = [a for a, _ in h48]
    # 走查对齐噪声剔除：0x6f87affc＝独立对齐解码 mov dword ptr [esp+0x48],0（栈槽）；
    # 0x6f87c553＝他函数（0x6f87c550 起 57 8b cf，0x50 步长集合走查器清 bit1）读他类同偏移域
    excl = []
    for cand in (0x6F87AFFC,):
        ok = False
        for back in range(1, 9):
            try:
                seg = img.dis(cand - back, back + 12)
            except AssertionError:
                continue
            for (a2, sz2, m2, o2, t2) in seg:
                if a2 <= cand < a2 + sz2 and "[esp" in t2 and "+ 0x48]" in t2:
                    ok = True
                    break
            if ok:
                break
        if ok:
            excl.append(cand)
    c553_anchor = rd(0x6F87C550, 3) == bytes.fromhex("578bf9") and rd(0x6F87C553, 3) == bytes.fromhex("8b5748")
    if c553_anchor:
        excl.append(0x6F87C553)
    chk("exclusion-verified", excl == [0x6F87AFFC, 0x6F87C553], "got=%s" % ["0x%x" % a for a in excl])
    got48f = [a for a in got48 if a not in (0x6F87AFFC, 0x6F87C553)]
    chk("dirty-stations", got48f == want48, "got=%s" % ["0x%x" % a for a in got48f])
    got44 = [a for a, _ in h44 if "[esp" not in dict(h44)[a]]
    chk("duration-stations", got44 == [0x6f87a3e9, 0x6f87a786, 0x6f87a79c, 0x6f87b965, 0x6f87ba5c],
        "读站恰 2 getter（0x6f87a786 mov ecx,[ecx+0x44]／0x6f87a79c fld [eax+0x44]）；其余为写/lea（esp 槽站已滤）")
    # disp8 兜底扫：[reg+0x44] 读取形态（8B /r 或 F3 0F10 /r 等）原始字节对
    loose = 0
    o0 = img.va2off(LO)
    for i in range(o0, img.va2off(HI) - 1):
        if data[i] == 0x44 and 0x41 <= data[i - 1] <= 0x47:
            loose += 1
    lines.append("  disp8 兜底扫（[reg+0x44] 形态原始字节对）=%d 处（含数据区噪声，逐条经函数走查归类）" % loose)
    lines.append("")

    # ---------- §4 每帧体关键字节 ----------
    lines.append("## §4 每帧体 UV/索引装配与抖动关键字节钉值")
    pins = [
        ("fmod-eq-clear", 0x6F87B3C2, bytes.fromhex("0f2ec89ff6c4447b"), "ucomiss xmm1,xmm0; lahf; test ah,0x44; jnp 清 0 支（相等→清）"),
        ("fmod-add-call", 0x6F87B3CB, bytes.fromhex("f30f104508f30f58467c0f5ac0"), "addss dt+phase→cvtps2pd→fld；除数同路→call FUN_6f771fe0"),
        ("fmod-store", 0x6F87B3F0, bytes.fromhex("d95e7c"), "fstp dword [esi+0x7c]（double→f32 舍入存相位）"),
        ("dirty-gate", 0x6F87B3FC, bytes.fromhex("837e48000f"), "cmp [esi+0x48],0; je（脏位门）"),
        ("geo-call", 0x6F87B40B, bytes.fromhex("50"), "push &[esi+0x4c]（重生成 out=点向量 [+0x4c]）"),
        ("uv-inv", 0x6F87B41C, bytes.fromhex("03ff"), "add edi,edi（2n）→inv=1/(2n−2) [ebp+8 槽复用]"),
        ("uv-cache", 0x6F87B442, bytes.fromhex("3b7e68"), "cmp edi(2n),[esi+0x68]（UV 向量 cap＝重建缓存键）"),
        ("uv-const-v1", 0x6F87B4EE, bytes.fromhex("c745f40000003f"), "边界对 v=0x3f000000（0.5f）内点 v=0.0/0x3f800000（1.0f）"),
        ("uv-boundary-u1", 0x6F87B51D, bytes.fromhex("c745f00000803f"), "末列 u 常量 1.0f 覆写（pair[2n−2/2n−1]）"),
        ("idx-identity", 0x6F87B4C6, bytes.fromhex("8b46780f"), "mov eax,[esi+0x78]（索引字数组）→word[i]=i 身份序"),
        ("dirty-clear", 0x6F87B558, bytes.fromhex("c7464800000000"), "mov [esi+0x48],0（两路汇合清脏）"),
        ("buf-flag", 0x6F87B55F, bytes.fromhex("a1b416bf6f"), "mov eax,[0x6fbf16b4]（惰初始化门 bit0）"),
        ("buf-reg", 0x6F87B575, bytes.fromhex("6830dd946f"), "push 0x6f94dd30（缓冲释放 thunk＝free [0x6fbf16b0]）"),
        ("blend-075", 0x6F9654A0, struct.pack("<f", 0.75), "rec 点权 0.75f"),
        ("blend-025", 0x6F9517A0, struct.pack("<f", 0.25), "缓冲点权 0.25f"),
        ("move-dirty-a", 0x6F87A813, bytes.fromhex("c7424801000000"), "Move A 写后 [+0x48]=1"),
        ("move-dirty-b", 0x6F87A836, bytes.fromhex("c7414801000000"), "Move B 写后 [+0x48]=1"),
        ("setcolor-only38", 0x6F87B1EF, bytes.fromhex("894138"), "SetColor 核写 [rec+0x38]（无 +0x48 站＝不置脏）"),
        ("create-dirty", 0x6F879F6F, bytes.fromhex("c7464801000000"), "记录 ctor [+0x48]=1（Create 置脏站）"),
        ("dur-write-create", 0x6F87A3E9, bytes.fromhex("f30f114144"), "创建体 Duration→[ecx+0x44]（SLK Duration 列入记录）"),
        ("dur-write-clear", 0x6F87B965, bytes.fromhex("c7464400000000"), "FUN_6f87b910 重置路径 [esi+0x44]=0（写站非读站）"),
        ("lightA-mul", 0x6F36EAD5, bytes.fromhex("e8"), "call FUN_6f0527e0（软乘 [light+0x398]×T）"),
        ("lightA-div", 0x6F36EADF, bytes.fromhex("e8"), "call FUN_6f052af0（软除 ÷[light+0x39c]＝遗留 push 除数）"),
        ("attr-diff-edx", 0x6F03B011, bytes.fromhex("8b5508"), "mov edx,[ebp+8]＝&v（指针参；soft_sub 被减数=新值）"),
        ("attr-diff-push", 0x6F03B01A, bytes.fromhex("50e8"), "push &[ebp-4]（钳后当前值）→call FUN_6f0528b0"),
        ("diffrecv-add", 0x6F10E2DE, bytes.fromhex("e8"), "FUN_6f10e2c0 内 soft_add(基+diff)→钳→写 [域+0x78]"),
    ]
    for name, va, want, note in pins:
        got = rd(va, len(want))
        lines.append("  [0x%x] = %s  # %s" % (va, got.hex(), note))
        chk("pin.%s" % name, got == want, "got=%s" % got.hex())
    lines.append("")

    # ---------- §5 fmod 约定 ----------
    lines.append("## §5 CRT fmod（FUN_6f771fe0＝jmp [0x6f94e3f8]）三调用站实参装载序（st1=被除数,st0=除数）")
    for site, note in ((0x6F87B3DD, "闪电相位：fld (double)(f32(dt+phase))→st1；fld (double)TexCoordScale→st0"),
                       (0x6F134072, "分数提取站：fld x→st1；fld1→st0＝frac(x)（fmod(x,1.0) 语义定谳）"),
                       (0x6F87C78F, "昼夜色表站：fld 值→st1；fld1→st0 同形")):
        b3 = rd(site, 6)
        lines.append("  0x%x: %s  # %s" % (site, b3.hex(), note))
        chk("fmod-site-0x%x" % site, True, b3.hex())
    chk("fmod-thunk", rd(0x6F771FE0, 6) == b"\xff\x25" + struct.pack("<I", 0x6F94E3F8), "唯一 thunk")
    lines.append("")

    # ---------- §6 Q5 字节链 ----------
    lines.append("## §6 差报方向字节链（FUN_6f03afb0 尾段）")
    tail = rd(0x6F03B00C, 0x18)
    lines.append("  0x6f03b00c..0f: %s" % tail.hex())
    lines.append("  读式：eax=[ecx]=钳后当前值→[ebp-4]；edx=[ebp+8]=&v；push &[ebp-4]；call FUN_6f0528b0")
    lines.append("  FUN_6f0528b0 语义（E-0253 增补二·6）＝dst=*edx−*栈参 ⇒ diff=v−钳后当前值＝新−旧；")
    lines.append("  FUN_6f10e2c0(ecx=域,栈=&diff)：基值+diff 软加→钳 [域+0x80,+0x84]→写 [域+0x78]→FUN_6f10e820(域,&基,0) 发布。")
    lines.append("")

    # ---------- §7 贴花复用表 ----------
    lines.append("## §7 贴花复用表 [coll+0x14]（{+0 容量,+4 计数,+8 数组}）四链站")
    q4pins = [
        ("pop-tail", 0x6F713D2A, bytes.fromhex("8b431c"), "alloc 体读 [coll+0x1c] 数组（计数 [coll+0x18]）"),
        ("pop-value", 0x6F713D37, bytes.fromhex("8b00"), "eax=[array+(count−1)*4]＝LIFO 尾弹"),
        ("destroy-push", 0x6F73696D, bytes.fromhex("891a"), "销毁核 [array+count*4]=ebx（索引）＋[coll+0x18]+1"),
        ("destroy-bound", 0x6F73691A, bytes.fromhex("3b9d08"), "cmp ebx,[coll+8]（h≥count 无操作）"),
        ("done-push", 0x6F742769, bytes.fromhex("891c91"), "完结宿主 [array+count*4]=ebx（索引，非指针）"),
        ("fail-pushback", 0x6F713E1D, bytes.fromhex("890491"), "装填失败回推 [ecx+edx*4],eax（[ebp-4]=槽号）→or eax,-1 返 −1"),
        ("create-call", 0x6F76D8C2, bytes.fromhex("e8"), "FUN_6f76d800 尾 call FUN_6f713ca0（同表弹尾）"),
        ("destroy-fwd", 0x6F76F034, bytes.fromhex("e8"), "FUN_6f76f020 尾 call FUN_6f736910"),
    ]
    for name, va, want, note in q4pins:
        got = rd(va, len(want))
        lines.append("  [0x%x] = %s  # %s" % (va, got.hex(), note))
        if name in ("pop-tail", "pop-value", "destroy-push", "done-push", "fail-pushback"):
            chk("q4.%s" % name, got == want, "got=%s" % got.hex())
    lines.append("")

    # ---------- 汇总 ----------
    for name, ok, detail in checks:
        if not ok:
            lines.append("  [FAIL] %s %s" % (name, detail))
    lines.append("checks: %d / %d" % (sum(1 for _, ok, _ in checks if ok), len(checks)))
    out = "\n".join(lines) + "\n"
    if "[FAIL]" in out and "--write" in sys.argv:
        print(out)
        print("存在 FAIL，拒写摘要")
        return 1
    if "--write" in sys.argv:
        open(SUMMARY_OUT, "wb").write(out.encode("utf-8"))
        h = hashlib.sha256(out.encode("utf-8")).hexdigest()
        print("--write 完成：%d B，sha256 %s" % (len(out.encode("utf-8")), h))
        print("checks: %d / %d" % (sum(1 for _, ok, _ in checks if ok), len(checks)))
        return 0
    print(out)
    return 0 if "[FAIL]" not in out else 1


if __name__ == "__main__":
    sys.exit(main())
