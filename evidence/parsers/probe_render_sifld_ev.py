# -*- coding: utf-8 -*-
"""RENDER-SIFLD-EV 探针（render worldrender 线·R190 沿留②＝R188 沿留①）：SoundInfo 字段域三
callee own-body＝FUN_6f6e7d60 float 域读原语（74B/32·缺省回退）＋FUN_6f6e7db0 串域读原语
（76B/36·缺省回退）＋FUN_6f6c5b90 条目工厂（500B/145·SEH·三串校验→目录拼装→切词环→查重
+存在门→登记→收尾）。R186 D1b「setter」措辞正名＝域读原语（caller 缺省压栈站机械坐实）。

用法：
  python -I evidence/parsers/probe_render_sifld_ev.py          # 打印并自检
  python -I evidence/parsers/probe_render_sifld_ev.py --write  # 落盘摘要（需 FAIL=0）
  python -I evidence/parsers/probe_render_sifld_ev.py --check  # 校验盘面摘要字节一致

面（查库先行＝三体 own-body 全库零在档：R184→R190 沿留承转五轮无一节转录＝空洞成立；R186 D1b
既钉三站 {0x6f6d7753/0x6f6d7779/0x6f6d77ab} 站级复验。零 REA job〔零桥 capstone PE 直读〕、
零 crates/ 行为改动、零 War3.exe 启动或 attach、零运行期探针、零视觉判读、零 unicorn/执行台；
只读盘面 Game.dll。）
"""
import hashlib
import os
import struct
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
sys.stdout.reconfigure(encoding="utf-8", newline="\n")

import capstone
from probe_e0324_doodad_audio_static import GAME_DLL_SHA256, load_pe, va2off

REPO = os.path.dirname(os.path.dirname(HERE))
SUMMARY_REL = os.path.join("evidence", "summaries", "render-sifld-ev.txt")
GAME = os.path.join(REPO, "testdata", "WarcraftIIIFrozenThrone", "Game.dll")

EMIT_LINES = []
CHECKS = []


def emit(line=""):
    EMIT_LINES.append(line)


def check(name, cond, detail=""):
    CHECKS.append((name, bool(cond)))
    emit(f"[{'PASS' if cond else 'FAIL'}] {name}" + (f"  {detail}" if detail else ""))


md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)

data, base, secs = load_pe(GAME)
sha_now = hashlib.sha256(data).hexdigest()
check("S0.Game.sha256", sha_now == GAME_DLL_SHA256, sha_now[:16] + "…")


def rb(va, n):
    o = va2off(secs, va)
    return data[o:o + n] if o is not None else b""


def decode_win(va, end):
    return [(x.address, x.bytes.hex(), x.mnemonic, x.op_str)
            for x in md.disasm(rb(va, end - va), va) if x.address + x.size <= end]


def hl(lst):
    return str([hex(x) for x in lst])


def dis_dump(va, end, tag):
    seq = decode_win(va, end)
    emit(f"  {tag} SEQ〔{len(seq)} 条·capstone 机器解码零手抄〕")
    for a, h, mn, op in seq:
        emit(f"  {a:#x}  {h:<14} {mn} {op}")
    return seq


def pins(va, end, want):
    d = dict((a, (mn, op)) for a, h, mn, op in decode_win(va, end))
    return [a for a, (mn, op) in want.items() if d.get(a) != (mn, op)]


def cstr(va, maxn=120):
    o = va2off(secs, va)
    if o is None:
        return None
    e = data.find(b"\0", o, o + maxn)
    return data[o:e].decode("utf-8", "replace") if e > o else ""


# ---------- S1 IAT 序号定谳（DD 存无基址 RVA＝+image base 后解析·机器读） ----------
def resolve_thunk(thunk_va):
    """jmp dword ptr [slot] → (dll, ordinal)"""
    ins = list(md.disasm(rb(thunk_va, 8), thunk_va))
    if not ins or ins[0].mnemonic != "jmp" or not ins[0].op_str.startswith("dword ptr ["):
        return None
    slot = int(ins[0].op_str[len("dword ptr ["):-1], 16)
    e = struct.unpack_from("<I", data, 0x3C)[0]
    opt = e + 24
    dd_imp = base + struct.unpack_from("<I", data, opt + 104)[0]
    o = va2off(secs, dd_imp)
    i = 0
    while True:
        oft, _tds, _fwd, namerva, ft = struct.unpack_from("<IIIII", data, o + 20 * i)
        if namerva == 0:
            break
        dll = cstr(base + namerva)
        tbl = oft if oft else ft
        j = 0
        while True:
            v = struct.unpack_from("<I", data, va2off(secs, base + tbl + 4 * j))[0]
            if v == 0:
                break
            if base + ft + 4 * j == slot:
                if v & 0x80000000:
                    return (dll, v & 0xFFFF)
                nm = cstr(base + v + 2)
                return (dll, nm)
            j += 1
        i += 1
    return None


emit("")
emit("[S1] IAT 序号定谳表（Storm.dll 按序号导入·jmp 跳板机器解析·DD 存无基址 RVA＋base 还原）")
THUNKS = [0x6F120634, 0x6F12063A, 0x6F1205D4, 0x6F12068E, 0x6F1206E2, 0x6F1205CE, 0x6F819118]
IAT_WANT = {0x6F120634: 501, 0x6F12063A: 503, 0x6F1205D4: 578, 0x6F12068E: 504,
            0x6F1206E2: 506, 0x6F1205CE: 403, 0x6F819118: 288}
iat_ok = True
for t in THUNKS:
    r = resolve_thunk(t)
    want = IAT_WANT[t]
    ok = bool(r) and r[0] == "Storm.dll" and r[1] == want
    iat_ok = iat_ok and ok
    emit(f"  thunk {t:#x} → jmp [slot] → Storm.dll!{r[1] if r else '?'}"
         f"{'  (期望 ' + str(want) + ')' if not ok else ''}")
for t in (0x6F120694, 0x6F120682):
    r = resolve_thunk(t)
    emit(f"  thunk {t:#x} → Storm.dll!{r[1] if r and r[0] == 'Storm.dll' and isinstance(r[1], int) else r}"
         "（协作体哈希/比对用·序号登记不断言）")
check("S1.iat_ordinals", iat_ok, "七跳板序号全符 {501,503,578,504,506,403,288}"
      if iat_ok else "序号漂移见上表")

# ---------- D1 FUN_6f6e7d60 own-body＝float 域读原语（缺省回退） ----------
emit("")
emit("[D1] FUN_6f6e7d60 own-body 全形＝float 域读原语·缺省回退（R190 沿留②·零既档空洞补钉）")
A1, A1END = 0x6F6E7D60, 0x6F6E7DAA
seq1 = dis_dump(A1, A1END, "D1")
check("D1a.extent", A1END - A1 == 74 and len(seq1) == 32,
      f"[{hex(A1)},{hex(A1END)}) 74B/{len(seq1)} 条·push ebp/ebx/esi 帧·双出口 ret 8"
      "（0x6f6e7d7b 缺省直返支/0x6f6e7da7 主尾）·尾垫 6 int3 后邻体 FUN_6f6e7db0")
bad1 = pins(A1, A1END, {
    0x6F6E7D64: ("mov", "ebx, edx"),                      # 参2(行值柄)→ebx＝读取宿主
    0x6F6E7D66: ("mov", "edx, dword ptr [ebp + 8]"),      # 参1=字段名串
    0x6F6E7D6C: ("call", hex(0x6F17BE80)),                # 按名查询（EV20 既档 query 形）
    0x6F6E7D71: ("test", "eax, eax"),
    0x6F6E7D73: ("jne", "0x6f6e7d7e"),                    # 非零→建域支
    0x6F6E7D75: ("fld", "dword ptr [ebp + 0xc]"),         # 缺省值直载
    0x6F6E7D7B: ("ret", "8"),                             # 缺省直返
    0x6F6E7D83: ("call", hex(0x6F17BDF0)),                # get-or-create HDBFIELD（e0229/e0340 既档）
    0x6F6E7D8C: ("je", "0x6f6e7d75"),                     # 域柄空→缺省支
    0x6F6E7D92: ("call", hex(0x6F17BF30)),                # float 读核（e0293 既档·ecx=柄, edx=域）
    0x6F6E7D99: ("fstp", "dword ptr [ebp + 8]"),
    0x6F6E7D9C: ("call", hex(0x6F17BC50)),                # 域柄收尾（e0229 既档）
    0x6F6E7DA1: ("fld", "dword ptr [ebp + 8]"),
    0x6F6E7DA7: ("ret", "8"),                             # 主尾返回读值
})
check("D1b.pins", not bad1, "关键站钉值全符" if not bad1 else "漂移站 " + hl(bad1))
emit("  协议定谳＝(ecx=条目 entry〔be80/bdf0 查询宿主〕, edx=行值柄〔ebx 保存·bf30 读取宿主·"
     "caller 由 FUN_6f17c1a0 列值取供给〕, 栈 [ebp+8]=字段名串, [ebp+0xc]=缺省 float)·ret 8＝"
     "FUN_6f17be80(条目, 名) 按名查询（EV20 既档 query 形·R191 增补五十七 ce7d0 同门 join）非零→"
     "FUN_6f17bdf0(条目, 名) get-or-create HDBFIELD（e0229 既档·R191 定谳②同 callee join）→"
     "查询零/域柄空→fld [ebp+0xc] 缺省直返｜域柄非空→FUN_6f17bf30(ecx=行值柄, edx=域柄) float "
     "读核（e0293 既档·R191 定谳③ ce8c0 同 callee join）→fstp 落盘→FUN_6f17bc50(域)收尾→"
     "fld [ebp+8] 返回读值＝**按字段名读 float 域值·读不到/不可建→调用方缺省值直返**"
     "（R186 沿留「setter」措辞正名素材·caller 0x6f6d7799 缺省压栈站机械坐实）")

# ---------- D2 FUN_6f6e7db0 own-body＝串域读原语（缺省回退） ----------
emit("")
emit("[D2] FUN_6f6e7db0 own-body 全形＝串域读原语·缺省回退（R190 沿留②·零既档空洞补钉·"
     "与 D1 同构三段形）")
A2, A2END = 0x6F6E7DB0, 0x6F6E7DFC
seq2 = dis_dump(A2, A2END, "D2")
check("D2a.extent", A2END - A2 == 76 and len(seq2) == 36,
      f"[{hex(A2)},{hex(A2END)}) 76B/{len(seq2)} 条·push ebp/ebx/esi/edi 帧·双出口 ret 8"
      "（0x6f6e7dcf 缺省直返支/0x6f6e7df9 主尾）·尾垫 4 int3 后邻体 0x6f6e7dfc")
bad2 = pins(A2, A2END, {
    0x6F6E7DB6: ("mov", "edi, dword ptr [ebp + 8]"),      # 参1=字段名串
    0x6F6E7DB9: ("mov", "ebx, edx"),                      # 参2(行值柄)→ebx＝读取宿主
    0x6F6E7DBF: ("call", hex(0x6F17BE80)),                # 按名查询（EV20 既档）
    0x6F6E7DC6: ("jne", "0x6f6e7dd2"),
    0x6F6E7DC8: ("mov", "eax, dword ptr [ebp + 0xc]"),    # 缺省串值直载
    0x6F6E7DCF: ("ret", "8"),                             # 缺省直返
    0x6F6E7DD6: ("call", hex(0x6F17BDF0)),                # get-or-create（e0229 既档）
    0x6F6E7DDF: ("je", "0x6f6e7dc8"),                     # 域柄空→缺省支
    0x6F6E7DE5: ("call", hex(0x6F17BFF0)),                # 单元格读核（e0229 既档 tag 三型 S/I/F）
    0x6F6E7DEE: ("call", hex(0x6F17BC50)),                # 域柄收尾（e0229 既档）
    0x6F6E7DF4: ("mov", "eax, esi"),                      # esi=读核返回值
    0x6F6E7DF9: ("ret", "8"),                             # 主尾返回读值
})
check("D2b.pins", not bad2, "关键站钉值全符" if not bad2 else "漂移站 " + hl(bad2))
emit("  协议定谳＝(ecx=条目 entry, edx=行值柄〔读取宿主〕, 栈 [ebp+8]=字段名串, [ebp+0xc]=缺省串值)"
     "·ret 8＝与 D1 同构三段形：FUN_6f17be80 查询→FUN_6f17bdf0 get-or-create→失败支 eax=[ebp+0xc]"
     " 缺省直返｜成功支 FUN_6f17bff0(ecx=行值柄, edx=域柄) 单元格读核（e0229 既档「tag 'I'→[eax+4] "
     "整型/'F'→cvttss2si/else 0」三型）→FUN_6f17bc50(域) 收尾→eax=esi 返回读值＝**按字段名读串域值·"
     "缺省回退**（caller 0x6f6d776d push 0＝version 缺省空柄机械坐实·R186 沿留「setter」正名素材）")

# ---------- D3 FUN_6f6c5b90 own-body＝条目工厂（SEH·三串校验→目录拼装→切词环→登记） ----------
emit("")
emit("[D3] FUN_6f6c5b90 own-body 全形＝SoundInfo 条目工厂（R190 沿留②·零既档空洞补钉）")
A3, A3END = 0x6F6C5B90, 0x6F6C5D84
seq3 = dis_dump(A3, A3END, "D3")
check("D3a.extent", A3END - A3 == 500 and len(seq3) == 145,
      f"[{hex(A3)},{hex(A3END)}) 500B/{len(seq3)} 条·SEH 帧（handler 0x6f930e3b）＋cookie "
      "0x6fb6a774·单出口 ret 0x10 @0x6f6c5d81·尾垫 12 int3 后邻体 0x6f6c5d84")
bad3 = pins(A3, A3END, {
    0x6F6C5B95: ("push", hex(0x6F930E3B)),                # SEH handler
    0x6F6C5BA7: ("mov", "eax, dword ptr [0x6fb6a774]"),   # security cookie
    0x6F6C5BDA: ("call", hex(0x6F6E8210)),                # arg1 校验（ecx=[ebp+8]）
    0x6F6C5BEC: ("call", hex(0x6F6E8210)),                # arg2 校验（ecx=edx=[ebp+0xc]）
    0x6F6C5BF7: ("call", hex(0x6F6E8210)),                # arg3 校验（ecx=ebx=[ebp+0x10]）
    0x6F6C5BE5: ("jmp", "0x6f6c5d66"),                    # 校验败→eax=0 收尾出口
    0x6F6C5C06: ("call", hex(0x6F6C0A80)),                # 局部对象 ctor（清零 +0xbc..+0xcc）
    0x6F6C5C21: ("call", hex(0x6F120634)),                # Storm!501 strncpy arg1→[ebp-0x314] 0x32
    0x6F6C5C35: ("call", hex(0x6F120634)),                # Storm!501 strncpy arg2→[ebp-0x2e2] 0x64
    0x6F6C5C41: ("call", hex(0x6F1206E2)),                # Storm!506 strlen(arg2 buf)
    0x6F6C5C46: ("cmp", "byte ptr [ebp + eax - 0x2e3], 0x5c"),   # 尾字符=='\\' 门
    0x6F6C5C61: ("call", hex(0x6F12063A)),                # Storm!503 strncat '\\'（0x6fa6acc0）
    0x6F6C5C66: ("mov", "byte ptr [ebp - 0x27e], 0"),     # 0x64 界强制终止
    0x6F6C5C7B: ("call", hex(0x6F120634)),                # Storm!501 strncpy arg3→[ebp-0x27e] 0x19
    0x6F6C5CAA: ("call", hex(0x6F12068E)),                # Storm!504 切词（源=arg4·定界 ' ,\\r\\t\\n'）
    0x6F6C5CAF: ("cmp", "byte ptr [ebp - 0x114], 0"),     # token 空→环出口
    0x6F6C5CB6: ("je", "0x6f6c5d34"),
    0x6F6C5CD7: ("call", hex(0x6F1205D4)),                # Storm!578 snprintf '%s%s'(目录,token)
    0x6F6C5CE9: ("call", hex(0x6F6DE9D0)),                # 容器 [edi+0x10] 查重
    0x6F6C5CF0: ("jne", "0x6f6c5c90"),                    # 已含→下一 token
    0x6F6C5CF9: ("call", hex(0x6F819118)),                # Storm!288 文件存在门
    0x6F6C5D00: ("je", "0x6f6c5c90"),                     # 不存在→下一 token
    0x6F6C5D08: ("call", hex(0x6F6DC320)),                # SoundDBFile 槽分配（stride 0x32）
    0x6F6C5D17: ("call", hex(0x6F120634)),                # Storm!501 strncpy token→槽 0x32
    0x6F6C5D2A: ("call", hex(0x6F6DCAE0)),                # 容器登记（this=[edi+0x10], path,0,0）
    0x6F6C5D2F: ("jmp", "0x6f6c5c90"),                    # 环回
    0x6F6C5D36: ("call", hex(0x6F6DC280)),                # 容器 finalize（容量对齐）
    0x6F6C5D46: ("call", hex(0x6F6C3710)),                # 局部对象应用到条目（esi）
    0x6F6C5D5F: ("call", hex(0x6F1205CE)),                # Storm!403 free SoundDBFile 数组（stpl.h）
    0x6F6C5D79: ("call", hex(0x6F771125)),                # __security_check_cookie
    0x6F6C5D81: ("ret", "0x10"),                          # 单出口
})
check("D3b.pins", not bad3, "关键站钉值全符" if not bad3 else "漂移站 " + hl(bad3))
emit("  协议定谳＝thiscall (ecx=edi=SoundDB 库对象, 栈 [ebp+8]/+0xc/+0x10/+0x14=四列值柄〔caller "
     "c1a0 环取五键列〕)·ret 0x10＝段①三串校验 FUN_6f6e8210(arg1/2/3)＝「非空且首字符≠'_'」SLK "
     "占位过滤（arg4 不校验＝切词源）任一败→eax=0 收尾；段②目录拼装＝arg1 拷 [ebp-0x314](0x32)·"
     "arg2 拷 [ebp-0x2e2](0x64)→strlen→尾字符≠'\\\\'→Storm!503 追 '\\\\'（0x6fa6acc0）→[ebp-0x27e]"
     "=0（0x64 界终止）→arg3 非空拷 [ebp-0x27e](0x19)＝二级路径域；段③切词环＝Storm!504(arg4,"
     " tok[0x104], ' ,\\r\\t\\n' 0x6f98a2fc, 0)＝FileNames 空格/逗号/CR/TAB/LF 多名切词→token 空"
     "出环→'%s%s'(Storm!578 0x6f952d1c) 拼全路径→FUN_6f6de9d0(容器 [edi+0x10], 路径) 哈希查重"
     "→已含跳过→Storm!288(0x6f819118) 文件存在门→不存在跳过→FUN_6f6dc320 槽分配（stride 0x32 "
     "SoundDBFile 记录）→Storm!501 拷 token(0x32)→FUN_6f6dcae0(容器, 路径, 0, 0) 哈希登记；段④"
     "收尾＝FUN_6f6dc280(库) 容量对齐 finalize→FUN_6f6c3710(esi, &局部) 摘要块应用（两 dword+0x32 "
     "字节拷）→Storm!403(.?AUSoundDBFile@@ 0x6fbb2b8c·stpl.h 0x6f9518fc 行 0xad7/0xad8) 释放局部"
     "持有的文件名数组→cookie 校验→eax=esi 返回＝**SLK 行→SoundInfo 条目工厂（FileNames 列展开＋"
     "存在过滤＋容器去重登记）**")

# ---------- C caller 三站复验（R186 D1b 既钉站·FUN_6f6d7600 体 B） ----------
emit("")
emit("[C] caller 三站复验＝FUN_6f6d7600 体 B（R186 D1b 既钉站级·本刀正名读法）")
CA, CEND = 0x6F6D7744, 0x6F6D77D0
dis_dump(CA, CEND, "C")
badc = pins(CA, CEND, {
    0x6F6D7753: ("call", hex(0x6F6C5B90)),                # 工厂站（R186 既钉）
    0x6F6D775B: ("mov", "esi, eax"),                      # esi=新条目
    0x6F6D776D: ("push", "0"),                            # version 缺省空柄
    0x6F6D776F: ("push", hex(0x6FA4DBD8)),                # 键 'version'
    0x6F6D7776: ("mov", "dword ptr [esi + 4], eax"),      # [条目+4]=装载 arg
    0x6F6D7779: ("call", hex(0x6F6E7DB0)),                # 串域读站①（R186 既钉）
    0x6F6D7783: ("mov", "dword ptr [esi], eax"),          # [条目+0]=version 读值
    0x6F6D7785: ("push", hex(0x6FA52D04)),                # 键 'Volume'
    0x6F6D778C: ("call", hex(0x6F6E7DB0)),                # 串域读站②
    0x6F6D77A5: ("mov", "dword ptr [esi + 0xcc], eax"),   # [条目+0xcc]=Volume 读值
    0x6F6D77AB: ("call", hex(0x6F6E7D60)),                # float 域读站①（R186 既钉·Pitch）
    0x6F6D77BF: ("fstp", "dword ptr [esi + 0xd0]"),       # [条目+0xd0]=Pitch 读值
    0x6F6D77C5: ("push", hex(0x6FA52D14)),                # 键 'PitchVariance'
    0x6F6D77CA: ("call", hex(0x6F6E7D60)),                # float 域读站②
})
check("C1.caller_pins", not badc, "三站五键序全符（工厂→version→Volume→Pitch→PitchVariance·"
      "缺省压栈站 0x6f6d776d/0x6f6d7799 机械坐实读原语正名）" if not badc else "漂移站 " + hl(badc))
keys = {0x6FA4DBD8: "version", 0x6FA52D04: "Volume", 0x6FA52D0C: "Pitch", 0x6FA52D14: "PitchVariance"}
badk = [hex(k) for k, v in keys.items() if cstr(k) != v]
check("C2.key_strings", not badk, "键串机器读全符 {'version','Volume','Pitch','PitchVariance'}"
      "（0x6fa4dbd8/0x6fa52d04/0x6fa52d0c/0x6fa52d14·R186「14 串机器读表」前四键复验）"
      if not badk else "漂移键 " + str(badk))

# ---------- K 协作体站级定性 ----------
emit("")
emit("[K] 工厂协作体站级定性（own-body 不展开·体级归沿留）")
emit("  FUN_6f6e8210＝串校验原语全形 [0x6f6e8210,0x6f6e8227) 23B/11 条＝test ecx/je→al=[ecx]/"
     "test al/je→cmp al,0x5f('_')/je→eax=1｜xor eax,eax＝「非空且首字符≠'_'」SLK 占位串过滤")
seqk = decode_win(0x6F6E8210, 0x6F6E8227)
badk2 = [a for a, h, mn, op in [(0x6F6E8210, "85c9", "test", "ecx, ecx"),
                                (0x6F6E821A, "3c5f", "cmp", "al, 0x5f"),
                                (0x6F6E821E, "b801000000", "mov", "eax, 1")] if
         (a, h, mn, op) not in seqk]
check("K1.6f6e8210_body", len(seqk) == 11 and not badk2,
      "23B/11 条·'_' 占位门字节钉全符" if len(seqk) == 11 and not badk2 else f"{len(seqk)} 条/漂移 {badk2}")
emit("  FUN_6f6c0a80＝局部对象 ctor 形（[ecx+0xbc]/+0xc0/+0xc4/+0xc8 四 dword 清零·eax=ecx 返 this）")
emit("  FUN_6f6de9d0＝容器哈希查重形（0x6f120694 哈希→and [ebx+0x24] 桶掩→[ebx+0x1c] 桶表→链环 "
     "[esi+4]→0x6f120682 串比对(0x7fffffff) [esi+0x14] 名→命中 eax=esi·未中 0）")
emit("  FUN_6f6dc320＝SoundDBFile 槽分配形（[+0]/[+4] 计数对·grow 姊妹 0x6f6c6b90/0x6f6dfd10·"
     "stride 0x32〔imul ecx,0x32〕＝50B 文件名记录）")
emit("  FUN_6f6dcae0＝容器哈希登记形（0x6f120694 哈希→FUN_6f6d4f00 桶插入→[edi]=hash→[edi+0x14] "
     "旧值 Storm!403(stpl.h 0x6f9518fc·行 0xad7/0xad8) 释放→新值登记）")
emit("  FUN_6f6dc280＝容器 finalize 形（[+4]+1>[+0]→grow→取模容量对齐·FUN_6f6c6b50 增容）")
emit("  FUN_6f6c3710＝摘要块应用体形（[ebx]/[ebx+4] 两 dword＋[ebx+8..0x3a) 0x32 字节循环拷入条目）")
emit("  FUN_6f819118＝jmp [0x6f94e720]＝Storm.dll!288 文件存在原语跳板（序号本刀新钉）")

# ---------- X 裁定 ----------
emit("")
emit("[X] 裁定")
emit("  R190 沿留②（＝R188 沿留①＝R186 沿留②）三体处置＝①FUN_6f6e7d60 本刀新钉（74B/32·零既档"
     "空洞补钉）②FUN_6f6e7db0 本刀新钉（76B/36·零既档空洞补钉）③FUN_6f6c5b90 本刀新钉（500B/145·"
     "零既档空洞补钉）＝**R190 沿留②就此闭合**")
emit("  勘正两笔（历史节原文不回改·本刀勘正位）＝①R186 D1b/沿留「FUN_6f6e7db0 串/FUN_6f6e7d60 "
     "浮点字段 setter」正名＝**域读原语（缺省回退）**——caller 缺省压栈站 0x6f6d776d push 0"
     "（version）/0x6f6d7799 movss [esp]（Pitch 缺省 [ebp-0x5c]）机械坐实：栈参2=缺省值非写入值·"
     "尾段 bf30/bff0=e0293/e0229 既档读核语义；②R186 C 节「Storm!502（thunk 0x6f12063a）拼接」"
     "序号讹＝IAT 机器读 Storm!**503**（jmp [0x6f94e684]·e0300 增补四十五 C3/e0035 既档同读 503）"
     "＝R186 沿留措辞笔误·真身序号 503")
emit("  语义正名余面＝条目 [esi+0xcc..0x100] 十四槽＝R186「[esi+0xcc..0x100] 布局」机器读数维持"
     "（本刀 +0xcc=Volume/+0xd0=Pitch 两槽实装复验）")

# ---------- J join 与沿留 ----------
emit("")
emit("[J] join 与沿留")
emit("  e0229＝FUN_6f17bdf0 get-or-create/FUN_6f17bc50 行柄收尾/FUN_6f17bff0 单元格 getter（tag "
     "三型 S/I/F）既档引用零重证（D1/D2 三站 join）；e0340＝6f17bdf0 HDBFIELD 域节点构造既档引用"
     "零重证；e0293＝FUN_6f17bf30 float 读核既档引用零重证；EV20＝FUN_6f17be80 query 形既档引用"
     "零重证；R191 增补五十七＝D1TAIL 五体 own-body 既档（定谳② FUN_6f6ce7d0＝be80 门+bdf0 "
     "get-or-create 同 callee join／定谳③ FUN_6f6ce8c0＝拼名行定位+FUN_6f17bf30 float 同读核 "
     "join＝本刀读法互证）；R186 增补五十二 D1b＝三既钉站 {0x6f6d7753/0x6f6d7779/0x6f6d77ab}＋"
     "14 串机器读表＋五键 HDBFIELD 既档语境复验；e0035/e0300 增补四十五＝Storm!503 序号既档同读")
emit("  沿留移交（第 193 轮起）＝①6f17 族四件 own-body {FUN_6f17be80 查询/FUN_6f17bf30 float 读/"
     "FUN_6f17bff0 单元格读/FUN_6f17c1a0 列值取}（e0229 域窗按需·bc50/bdf0 既档已定性）②工厂协作"
     "体六件 own-body {FUN_6f6de9d0 查重/FUN_6f6dc320 槽分配/FUN_6f6dcae0 登记/FUN_6f6dc280 "
     "finalize/FUN_6f6c3710 应用/FUN_6f6c0a80 ctor}（本刀站级已定性·体级按需）③Storm!504 切词/"
     "Storm!288 存在门/Storm!503 串接三原语 own-body（Storm 域窗）④0x6f120694/0x6f120682 两 "
     "thunk 序号登记（本刀 S1 表已读·序号沿留）⑤FUN_6f6d7600 体 B 14 字段环余十键槽写域（R186 "
     "既档 14 串表·本刀只复验前四键）⑥R191 节沿留①–④承原样（vt slot3 getter/d5800/cdd90/"
     "caa50/deb20/e6090 类型门）⑦R190 沿留③–⑪承原样＋E-0229「FUN_6f6d5740 目标库解析体」承"
     "原样＝**R190 沿留②就此闭合**·本刀落库即收班不自任接续〔落库即补位制〕＝调度检索锚：本刀按"
     "提交哈希（本提交）或台账 R192 节「R190 沿留②就此闭合」句核落库＝提交后收班")

# ---------- 汇总 ----------
emit("")
emit(f"TOTAL {len(CHECKS)}  PASS {sum(1 for _, ok in CHECKS if ok)}  FAIL {sum(1 for _, ok in CHECKS if not ok)}")
print("\n".join(EMIT_LINES))
if any(not ok for _, ok in CHECKS):
    sys.stderr.write("SELF-CHECK RED\n")
    sys.exit(1)

if "--write" in sys.argv:
    path = os.path.join(REPO, SUMMARY_REL)
    payload = ("\n".join(EMIT_LINES) + "\n").encode("utf-8")
    with open(path, "wb") as f:
        f.write(payload)
    print(f"summary written: {path} ({len(payload)} bytes)")

if "--check" in sys.argv:
    path = os.path.join(REPO, SUMMARY_REL)
    disk = open(path, "rb").read()
    want = ("\n".join(EMIT_LINES) + "\n").encode("utf-8")
    print("CHECK:", "SAME" if disk == want else "DIFF",
          hashlib.sha256(disk).hexdigest())
    if disk != want:
        sys.exit(2)
