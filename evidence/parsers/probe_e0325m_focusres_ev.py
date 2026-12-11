# probe_e0325m_focusres_ev.py v1 -- 菜单线纯取证（MENU-EV17，E-0325 增补十一，2026-12-11）：
#   清账 MENU-EV16（R182 增补十）沿留六项（零桥 capstone＋byte-scan＋全域普查；零 REA job；零 War3.exe；
#   零运行期探针；零视觉判读；零 crates/ 触碰）：
#   ①+0xb0 低两位位级语义名定谳——写站 16 复现＋slot52(Hide)/slot53(Show) 全体（or 1／and ~1）＋
#     FUN_6f09aa40 可见族查询＋FUN_6f099610 子链 bit1 重写器＋FUN_6f09d2b0 attach 规则
#     (child.bit1=(parent.&3!=0)*2)＋FUN_6f09d3a0 显式 setter＋CLayer ctor 初始化窗（清 0/1/4/5、
#     力置 2/3、尾调 d2b0(父,1,1)）⇒ bit0=自隐藏位、bit1=父隐藏继承位（E-0059「位0 可见」极性勘正候选；
#     E-0177 槽52=隐/槽53=显＋传播逻辑＋aa40 三重锁定）＋xor/or/and 站逐站定名＋test mask 3 读站普查。
#   ②双端容器端点哨兵形态定谳——FUN_6f0909c0 栈上三 dword 头 {+0=0,+4=自指锚,+8=~自指锚}
#     （站 0x6f090a02/09/0e）＝「锚头自哨兵」双端链（首插 [c+8]=head 经锚写 0x6f092bcd、tail=[c+4]=new
#     0x6f092bd3；遍历终止=负 ~锚；E-0163「空态=~锚 负值终止」同族）＋apply 0x14B 记录 alloc/init/splice
#     全段＋SHORTCUTREG/TSHashTable 串搜索（零命中=登记面）。
#   ③slot66 状态索引位语义名＋0x64..0x67 纹理槽位名定谳——FUN_6f0aadd0 全体（基槽66→取样源→外态
#     [ebp-8]：0x66(Up) 默认／0x67(Down)=域A bit2∧~域B bit9〔EV16 外态读法勘正候选：bit2 清→0x66〕／
#     内态 [ebp-4]：0x65(Disabled)=域A bit0 清／0x64(Hilighted)=bit1∧bit4∧域B bit0→FUN_6f186590
#     (ebx,&ids,1|2,0)）＋域A bit0=焦点资格位（E-0074 三线维持）／bit1=激活·持焦显示位（slot43 push 2
#     set／slot44 push 2 clear 字节坐实）＋FUN_6f09cca0 焦点移交全体（旧 vt+0xb0→候选 vt+0xac→全局槽
#     0x6fbb9d98）＋FUN_6f0befd0 三门＋auto-defocus＋fire＋slot66 尾＋名表三张（{Hilighted,Disabled}@
#     0x6f95cbc0→FUN_6f0bf210／{Up,Down}@0x6f95b2f0→FUN_6f0aad60＝按钮四态注册体／{Checked,Unchecked,
#     Depressed}@0x6f95b848→FUN_6f0ac630）。
#   ④屏带 d040 其余宿主逐屏 slot55 名对合——全域 d040 caller 普查 35 站/12 宿主复现（EV16 计数精确）＋
#     七 vtable slot55 宿主 RTTI 名（CBattleNetChatPanel/CBattleNetClanInviteDialog/CBattleNetCustomJoin
#     Panel/CBattleNetStandardPanel/CCampaignMenu〔=屏7 E-0243 精确对合〕/CLoadingPlayerSlot/
#     CSinglePlayerMenu）＋两 helper 宿主（0x6f2e60d0←CBattleNetCustomFilterDialog slot25；0x6f38cd80←
#     FUN_6f38cfa0←FUN_6f226580←0x6f1f2xxx 带三站）＋EV16 站址全表对合（LMCreate 站 0x6f2bdd26/37 实落
#     CLoadingPlayerSlot 宿主、LMLoad 站 0x6f2be23d/24e 实落 CLocalMultiplayerJoin 宿主＝两处勘正候选）。
#   ⑤FUN_6f09ae00/6f09c130/6f09d7d0/6f095cb0 四体转录——ae00=170B 多结构摘除原语（哈希算术 unlink×2
#     段＋零化；d040 双站 caller 复验）／c130=56B id 数组哈希查找器（mask [esi+0x24]／桶 stride 12／cmp
#     key 链走）／d7d0=121B 双端容器双段清空器／95cb0=1334B 帧创建助手（0x6f095d4d call 090750 站复验
#     ＋call inventory）＝机制面下探定谳。
#   ⑥push 0x23c 对局带 2 站同族推定核实——7 站普查复现（E-0325 事实㉝ 计数）＝0x23c=alloc 第一参=尺寸
#     0x23c=572B（0x6f120628 池）；屏带样例 ctor=FUN_6f288a90（0x6f2a3026 实证＝CListBoxWar3，名串
#     "…glue\CListBoxWar3.h"，E-0169 对合）；对局带 ctor=FUN_6f381fc0（"…UI/CLeaderBoard.cpp"）／
#     FUN_6f3bf420（"CMultiBoard.cpp"）异族⇒同族推定证伪（同池同尺寸 ctor 异族）＋EV16「0xae 字节」
#     读法勘正候选（0xae=alloc 第三参非尺寸）。
# 用法：
#   python -I evidence/parsers/probe_e0325m_focusres_ev.py <Game.dll> [--write|--check]
#   缺省只打印 PASS/FAIL；--write 全 PASS 时写 evidence/summaries/e0325m-focusres-ev.txt；
#   --check 与既有摘要逐字节比对。确定性输出（无时间戳）。纯 Game.dll 零 MPQ 档。
import hashlib
import os
import struct
import sys

sys.stdout.reconfigure(encoding="utf-8", newline="\n")
HERE = os.path.dirname(os.path.abspath(__file__)).replace("\\", "/")
if HERE not in sys.path:
    sys.path.insert(0, HERE)

from probe_e0325e_chatroom_textarea import Dis, PE, Report  # noqa: E402
from probe_e0325j_refocus_defocus_ev import host_of  # noqa: E402
from probe_e0325l_tabring_ev import (  # noqa: E402
    body_calls,
    e8_callers,
    int3_end,
    ops_at,
    seq,
    write_station_scan,
)

GAME_DLL_SHA256 = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
SUMMARY_OUT = os.path.normpath(os.path.join(HERE, "..", "summaries", "e0325m-focusres-ev.txt"))

B0_STATIONS_EV16 = [
    0x6F0971B9, 0x6F09912D, 0x6F0995E8, 0x6F099637, 0x6F0998E0, 0x6F099900,
    0x6F09A330, 0x6F09B991, 0x6F09BB16, 0x6F09D331, 0x6F09D3B1, 0x6F09D460,
    0x6F0A1FF2, 0x6F0A202F, 0x6F0A21C2, 0x6F0A222C,
]
B0_FORMS = {
    0x6F0971B9: "mov dword ptr [esi + 0xb0], ecx",
    0x6F09912D: "and dword ptr [esi + 0xb0], 0xffffffef",
    0x6F0995E8: "mov dword ptr [edi + 0xb0], eax",
    0x6F099637: "mov dword ptr [esi + 0xb0], eax",
    0x6F0998E0: "or dword ptr [ecx + 0xb0], 0x10",
    0x6F099900: "and dword ptr [ecx + 0xb0], 0xffffffef",
    0x6F09A330: "mov dword ptr [edi + 0xb0], eax",
    0x6F09B991: "and dword ptr [esi + 0xb0], 0xffffffef",
    0x6F09BB16: "or dword ptr [esi + 0xb0], 0x10",
    0x6F09D331: "xor dword ptr [esi + 0xb0], eax",
    0x6F09D3B1: "xor dword ptr [ecx + 0xb0], eax",
    0x6F09D460: "mov dword ptr [edi + 0xb0], eax",
    0x6F0A1FF2: "or dword ptr [esi + 0xb0], 8",
    0x6F0A202F: "mov dword ptr [esi + 0xb0], eax",
    0x6F0A21C2: "xor dword ptr [esi + 0xb0], eax",
    0x6F0A222C: "mov dword ptr [esi + 0xb0], eax",
}
HOSTS_SLOT55 = [
    (0x6F2B7560, 0x6F97E340, "CBattleNetChatPanel", 3),
    (0x6F2B8690, 0x6F97DC60, "CBattleNetClanInviteDialog", 2),
    (0x6F2B92C0, 0x6F98023C, "CBattleNetCustomJoinPanel", 4),
    (0x6F2BB770, 0x6F981AD8, "CBattleNetStandardPanel", 2),
    (0x6F2BC760, 0x6F982CA0, "CCampaignMenu", 2),
    (0x6F2BDA00, 0x6F983570, "CLoadingPlayerSlot", 2),
    (0x6F2BF6C0, 0x6F983DF4, "CSinglePlayerMenu", 9),
]
D040_SITE_HOSTS_EV16 = {
    0x6F2B8519: 0x6F2B7560, 0x6F2B852A: 0x6F2B7560, 0x6F2B853B: 0x6F2B7560,
    0x6F2B914F: 0x6F2B8690, 0x6F2B9160: 0x6F2B8690,
    0x6F2B9647: 0x6F2B92C0, 0x6F2B9658: 0x6F2B92C0, 0x6F2B983A: 0x6F2B92C0, 0x6F2B984B: 0x6F2B92C0,
    0x6F2BBA8A: 0x6F2BB770, 0x6F2BBA9B: 0x6F2BB770,
    0x6F2BCD26: 0x6F2BC760, 0x6F2BCD37: 0x6F2BC760,
    0x6F2BD404: 0x6F2BCD60, 0x6F2BD415: 0x6F2BCD60,
    0x6F2BDD26: 0x6F2BDA00, 0x6F2BDD37: 0x6F2BDA00,
    0x6F2BE08B: 0x6F2BDD90, 0x6F2BE09C: 0x6F2BDD90, 0x6F2BE23D: 0x6F2BDD90, 0x6F2BE24E: 0x6F2BDD90,
    0x6F2BFBFB: 0x6F2BF6C0, 0x6F2BFC0C: 0x6F2BF6C0, 0x6F2BFC1D: 0x6F2BF6C0,
    0x6F2BFC2E: 0x6F2BF6C0, 0x6F2BFC3F: 0x6F2BF6C0,
    0x6F2BFF77: 0x6F2BF6C0, 0x6F2BFF88: 0x6F2BF6C0, 0x6F2C0153: 0x6F2BF6C0, 0x6F2C0164: 0x6F2BF6C0,
}
NAME_TABLES = [
    (0x6F95B2F0, [("Up", 0x66), ("Down", 0x67)], 0x6F0AAD60),
    (0x6F95B848, [("Checked", 0x66), ("Unchecked", 0x67), ("Depressed", 0x68)], 0x6F0AC630),
    (0x6F95CBC0, [("Hilighted", 0x64), ("Disabled", 0x65)], 0x6F0BF210),
]


def vbase_of(pe, hit):
    """回扫 .text 指针槽至 vtable 基（前一槽非 .text 指针即基）。"""
    k = hit
    while True:
        prev = pe.u32(k - 4)
        if not (0x6F001000 <= prev < 0x6F94D89A):
            return k
        k -= 4
        if hit - k > 0x400:
            return None


def rtti_of(pe, vbase):
    """vtable 基 → COL（td 存绝对 VA 的构建形）→ 类名。"""
    col = pe.u32(vbase - 4)
    o = pe.off(col)
    sig, _off, _cd, td, _cd2 = struct.unpack_from("<IIIII", pe.raw[o:o + 20])
    if sig != 0:
        return None
    return pe.cstr(td + 8, 96)


def data_refs(pe, target):
    """全 .rdata/.data 内 dword==target 的地址（4 对齐）。"""
    out = []
    for name, vaddr, vsize, rawptr, rawsize in pe.secs:
        if name not in (".rdata", ".data"):
            continue
        blob = pe.raw[rawptr:rawptr + rawsize]
        bva = pe.base + vaddr
        pat = struct.pack("<I", target)
        pos = 0
        while True:
            k = blob.find(pat, pos)
            if k == -1:
                break
            if k % 4 == 0:
                out.append(bva + k)
            pos = k + 1
    return out


def slot_of(pe, hit):
    vb = vbase_of(pe, hit)
    return (vb, (hit - vb) // 4) if vb else (None, None)


def extent_of(pe, start):
    """[start, 首段 >=3 CC) 体界。"""
    o = pe.off(start)
    blob = pe.raw
    i = o
    while i < o + 0x2000:
        if blob[i] == 0xCC and blob[i + 1:i + 4] == b"\xcc\xcc\xcc":
            return start + (i - o)
        i += 1
    return None


# ---------------------------------------------------------------- 基准门
def section_gate(rep, pe, dis, dll_path):
    rep.head("\n== 0. 基准门（哈希＋段面）")
    sha = hashlib.sha256(pe.raw).hexdigest()
    rep.check(sha == GAME_DLL_SHA256, "G1 Game.dll sha256 全钉", sha)
    rep.check(pe.base == 0x6F000000, "G2 image base 0x6f000000", hex(pe.base))
    tsec = [s for s in pe.secs if s[0] == ".text"][0]
    rep.check(tsec[1] == 0x1000 and tsec[4] == 0x94D000, "G3 .text 原始段界", "%08x/%08x" % (tsec[1], tsec[4]))
    sum_path = os.path.normpath(os.path.join(HERE, "..", "summaries", "e0325l-tabring-ev.txt"))
    try:
        raw = open(sum_path, "rb").read()
        lf = raw.replace(b"\r\n", b"\n")
        h = hashlib.sha256(lf).hexdigest()
        rep.check(h == "e5e3c1b5fe22bdea439efe9f8c84e1a63f7e69f7df226e46802a257725441480",
                  "G4 e0325l 摘要 LF 归一 sha256 复核", h)
    except OSError:
        rep.check(False, "G4 e0325l 摘要存在", "missing")


# ---------------------------------------------------------------- ① +0xb0
def section_b0(rep, pe, dis):
    rep.head("\n## A. ①+0xb0 低两位位级语义名（沿留1 定谳）")
    st = write_station_scan(pe, dis, 0x6F090000, 0x6F0B0000)
    addrs = [a for a, _m, _o in st]
    rep.check(sorted(addrs) == sorted(B0_STATIONS_EV16) and len(st) == 16,
              "A1 写站恰 16 复现（EV16 事实㊲ 站集全等）", str([hex(a) for a in sorted(addrs)]))
    forms_ok = all(ops_at(dis, a, 1) == [(m.split()[0], m.split(None, 1)[1])] for a, m in B0_FORMS.items())
    rep.check(forms_ok, "A2 16 站指令形逐站全等（mov/or/and/xor 形）", "")

    ins = ops_at(dis, 0x6F09D30D, 1)
    rep.check(ins == [("test", "byte ptr [ecx + 0xb0], 3")],
              "A3 d2b0 attach 规则源＝父 +0xb0&3 测（0x6f09d30d）", str(ins))
    w = ops_at(dis, 0x6F09D31F, 6)
    rep.check(w == [("xor", "eax, eax"), ("test", "edx, edx"), ("sete", "al"), ("add", "eax, eax"),
                    ("xor", "eax, dword ptr [esi + 0xb0]"), ("and", "eax, 2")],
              "A4 d2b0 bit1 计算＝((父&3==0)?0:1)*2 xor-trick（0x6f09d31f 起）", str(w))
    rep.check(ops_at(dis, 0x6F09D331, 1) == [("xor", "dword ptr [esi + 0xb0], eax")],
              "A5 xor 站 0x6f09d331＝d2b0 尾写（child.bit1=(parent.&3!=0)*2）", "")
    rep.check(ops_at(dis, 0x6F09D3A0, 7) == [("push", "ebp"), ("mov", "ebp, esp"),
              ("mov", "eax, dword ptr [ebp + 8]"), ("add", "eax, eax"),
              ("xor", "eax, dword ptr [ecx + 0xb0]"), ("and", "eax, 2"),
              ("xor", "dword ptr [ecx + 0xb0], eax")] and ops_at(dis, 0x6F09D3B8, 1) == [("ret", "4")],
              "A6 FUN_6f09d3a0＝bit1 显式 setter（thiscall arg*2 xor-trick，ret 4）＝xor 站 0x6f09d3b1 宿主", "")

    s52 = ops_at(dis, 0x6F09A320, 8)
    rep.check(s52 == [("push", "edi"), ("mov", "edi, ecx"), ("mov", "eax, dword ptr [edi + 0xb0]"),
                      ("test", "al, 1"), ("jne", "0x6f09a367"), ("or", "eax, 1"),
                      ("mov", "dword ptr [edi + 0xb0], eax"), ("test", "al, 2")],
              "A7 slot52=0x6f09a320（隐）＝test bit1 位1 门→or eax,1→写＋test al,2 子链门", str(s52))
    s53 = ops_at(dis, 0x6F09D450, 8)
    rep.check(s53 == [("push", "edi"), ("mov", "edi, ecx"), ("mov", "eax, dword ptr [edi + 0xb0]"),
                      ("test", "al, 1"), ("je", "0x6f09d494"), ("and", "eax, 0xfffffffe"),
                      ("mov", "dword ptr [edi + 0xb0], eax"), ("test", "al, 2")],
              "A8 slot53=0x6f09d450（显）＝bit0 已清短路→and eax,~1→写＋test al,2 子链门", str(s53))
    vt52 = [slot_of(pe, r) for r in data_refs(pe, 0x6F09A320)]
    vt53 = [slot_of(pe, r) for r in data_refs(pe, 0x6F09D450)]
    rep.check(all(s == 52 for _v, s in vt52) and len(vt52) >= 3,
              "A9 slot52 vtable 槽位＝52（vt+0xd0）≥3 表", str([(hex(v), s) for v, s in vt52]))
    rep.check(all(s == 53 for _v, s in vt53) and len(vt53) >= 3,
              "A10 slot53 vtable 槽位＝53（vt+0xd4）≥3 表（E-0177 槽52=隐/槽53=显 极性锚）", str([(hex(v), s) for v, s in vt53]))

    rep.check(ops_at(dis, 0x6F09AA40, 2) == [("test", "byte ptr [ecx + 0xb0], 3"), ("jne", "0x6f09aa4f")]
              and ops_at(dis, 0x6F09AA49, 1) == [("mov", "eax, 1")] and ops_at(dis, 0x6F09AA4F, 1) == [("xor", "eax, eax")],
              "A11 FUN_6f09aa40＝可见族查询（(+0xb0&3)==0→1 else 0）", "")
    walk = ops_at(dis, 0x6F09A349, 7)
    rep.check(walk == [("mov", "ecx, dword ptr [esi + 0xc]"), ("neg", "eax"), ("sbb", "eax, eax"),
                       ("inc", "eax"), ("push", "eax"), ("call", "0x6f099610"),
                       ("mov", "esi, dword ptr [esi + 8]")],
              "A12 slot52/53 子链趟＝逐子 call 6f09aa40(self)→bool 取反→FUN_6f099610(child,arg)", str(walk))
    rw = ops_at(dis, 0x6F099617, 8)
    rep.check(rw == [("mov", "ecx, dword ptr [esi + 0xb0]"), ("test", "cl, 3"), ("jne", "0x6f099629"),
                     ("mov", "edx, 1"), ("jmp", "0x6f09962b"), ("xor", "edx, edx"),
                     ("mov", "eax, dword ptr [ebp + 8]"), ("add", "eax, eax")],
              "A13 FUN_6f099610＝bit1 重写器（0x6f099617 起）：edx=旧&3 门＋arg*2", str(rw))
    rep.check(ops_at(dis, 0x6F099630, 4) == [("xor", "eax, ecx"), ("and", "eax, 2"), ("xor", "eax, ecx"),
              ("mov", "dword ptr [esi + 0xb0], eax")] and ops_at(dis, 0x6F09963D, 1) == [("test", "al, 3")],
              "A14 6f099610 写＝child.bit1=arg*2（xor-trick 保其余位）＋test al,3 状态变门→递归", "")
    rep.check(ops_at(dis, 0x6F0971AE, 6) == [("and", "eax, 0xffffffcc"), ("add", "ecx, ecx"),
              ("push", "1"), ("or", "ecx, eax"), ("push", "1"),
              ("mov", "dword ptr [esi + 0xb0], ecx")],
              "A15 CLayer ctor 初始化（0x6f0971ae 起）＝清 bit0/1/4/5＋力置 bit2/3(0xC)→写 0x6f0971b9", "")
    rep.check(ops_at(dis, 0x6F0971BF, 3) == [("mov", "ecx, esi"), ("push", "edx"),
              ("call", "0x6f09d2b0")] and ops_at(dis, 0x6F0971B3, 1) == [("push", "1")]
              and ops_at(dis, 0x6F0971B7, 1) == [("push", "1")],
              "A16 ctor 尾调 d2b0(child,父=edx,1,1)＝父 &3 继承走 A3-A5 规则（E-0021 对合）", "")

    bit4clr = sorted(a for a, m, _o in st if m == "and" and "0xffffffef" in _o)
    bit4set = sorted(a for a, m, _o in st if m == "or" and "0x10" in _o)
    rep.check(bit4clr == [0x6F09912D, 0x6F099900, 0x6F09B991] and bit4set == [0x6F0998E0, 0x6F09BB16],
              "A17 bit4(0x10) 键盘焦点上下位＝清 3 站（拆除/卸载族）＋置 2 站（装上下文族）",
              "clr=%s set=%s" % ([hex(a) for a in bit4clr], [hex(a) for a in bit4set]))
    rep.check(ops_at(dis, 0x6F0A1FF2, 1) == [("or", "dword ptr [esi + 0xb0], 8")],
              "A18 bit3(8) 几何脏＝slot47 内衬矩形 or 站 0x6f0a1ff2（E-0059 对合）", "")
    xors = sorted(a for a, m, _o in st if m == "xor" and _o.endswith(", eax"))
    rep.check(xors == [0x6F09D331, 0x6F09D3B1, 0x6F0A21C2],
              "A19 xor 站恰 3＝d2b0 attach 规则/d3a0 setter/slot46 位2 边界有效（0x6f0a21c2）",
              str([hex(a) for a in xors]))
    rep.check(ops_at(dis, 0x6F0A21C2, 1) == [("xor", "dword ptr [esi + 0xb0], eax")]
              and ops_at(dis, 0x6F0A222C, 1) == [("mov", "dword ptr [esi + 0xb0], eax")],
              "A20 slot46 位2（0x4 边界/相交有效）＝xor+mov 形站（EV16「xor 值变形」定名）", "")
    # test-mask 读站普查
    from capstone import Cs, CS_ARCH_X86, CS_MODE_32
    md = Cs(CS_ARCH_X86, CS_MODE_32)
    md.skipdata = True
    reads = []
    for name, vaddr, vsize, rawptr, rawsize in pe.secs:
        if name != ".text":
            continue
        lo_va = pe.base + vaddr
        blob = pe.raw[rawptr:rawptr + rawsize]
        for i in md.disasm(blob, lo_va):
            if i.mnemonic in ("test", "cmp") and "+ 0xb0]" in i.op_str:
                reads.append((i.address, i.mnemonic, i.op_str))
    m3 = [a for a, _m, o in reads if o.endswith(", 3")]
    rep.check(0x6F09AA40 in m3 and 0x6F0BEF43 in m3 and 0x6F09D30D in m3 and 0x6F0AB274 in m3,
              "A21 &3 可见族门读站锚（aa40/d2b0/0x6f0ab274〔E-0169 增补②〕/0x6f0bef43∈slot43 宿主带）",
              str([hex(a) for a in m3]))
    rep.note("read census 全 .text +0xb0 test/cmp 站 %d（mask3 站 %d）＝摘要表" % (len(reads), len(m3)))
    rep.check(len(reads) == 133 and len(m3) == 98,
              "A22 读站普查＝133 test/cmp（mask3 恰 98）（多域同偏移坐实）",
              "%d/%d" % (len(reads), len(m3)))
    rep.note("READ_TABLE_BEG")
    for a, m, o in sorted(reads):
        h = host_of(pe, dis, a)
        rep.note("RD %08x %s %s host=%s" % (a, m, o, hex(h) if h else None))
    rep.note("READ_TABLE_END")


# ---------------------------------------------------------------- ② 哨兵
def section_sentinel(rep, pe, dis):
    rep.head("\n## B. ②双端容器端点哨兵形态（沿留2 定谳）")
    init = ops_at(dis, 0x6F0909FF, 7)
    rep.check(init == [("lea", "eax, [ebp - 0x14]"), ("mov", "dword ptr [ebp - 0x18], 0"),
                       ("mov", "dword ptr [ebp - 0x14], eax"), ("not", "eax"),
                       ("mov", "dword ptr [ebp - 0x10], eax"), ("lea", "eax, [ebp - 0x18]"),
                       ("mov", "dword ptr [ebp - 4], 0")],
              "B1 容器栈头初始化（FUN_6f0909c0 站 0x6f0909ff-1b）＝{+0=0,+4=&自,+8=~&自}", str(init))
    rep.check(ops_at(dis, 0x6F090A1B, 2) == [("push", "eax"), ("push", "dword ptr [ebp + 0x10]")]
              and ops_at(dis, 0x6F090A27, 1) == [("call", "0x6f090750")],
              "B2 arg4=容器（lea eax,[ebp-0x18]→push）→FUN_6f090750（0x6f090a27，callers 恰 5 首站）", "")
    alloc = ops_at(dis, 0x6F092B57, 5)
    rep.check(alloc == [("push", "8"), ("push", "-2"), ("push", "0x6fb7c984"),
                        ("push", "0x14"), ("call", "0x6f120628")],
              "B3 apply 注册记录 alloc＝(size=0x14, name='.?AUTABCHAINNODE@@', -2, 8)", str(alloc))
    rep.check(pe.cstr(0x6FB7C984, 32) == ".?AUTABCHAINNODE@@", "B4 alloc 名串=' .?AUTABCHAINNODE@@'", "")
    ni = ops_at(dis, 0x6F092B6D, 4)
    rep.check(ni == [("mov", "dword ptr [ebx], 0"), ("mov", "edx, ebx"),
                     ("mov", "dword ptr [ebx + 4], 0"), ("jmp", "0x6f092b86")],
              "B5 新记录 {+0=0,+4=0}（0x6f092b6d/75）＋成功路 edx=new", str(ni))
    fail = ops_at(dis, 0x6F092B7E, 3)
    rep.check(fail == [("mov", "edx, dword ptr [ebp + 0x10]"), ("xor", "ebx, ebx"),
                       ("add", "edx, 4")],
              "B6 分配失败支 edx=&[arg3+4]（0x6f092b7e-83）＝复用容器锚作链头", str(fail))
    sp = ops_at(dis, 0x6F092BBC, 7)
    rep.check(sp == [("mov", "eax, dword ptr [ebp + 0x10]"), ("mov", "ecx, dword ptr [eax + 4]"),
                     ("mov", "dword ptr [edx], ecx"), ("mov", "eax, dword ptr [ecx + 4]"),
                     ("mov", "dword ptr [edx + 4], eax"), ("mov", "eax, dword ptr [ebp + 0x10]"),
                     ("mov", "dword ptr [ecx + 4], ebx")],
              "B7 双端 splice＝node+0=[arg3+4]／node+4=[旧端+4]／[旧端+4]=new（0x6f092bbc-d3 前段）", str(sp))
    rep.check(ops_at(dis, 0x6F092BD0, 2) == [("lea", "ecx, [esi + 0x1c]"),
              ("mov", "dword ptr [eax + 4], edx")],
              "B8 [arg3+4]=new 尾写（0x6f092bd3）＋[旧端+4]=new 经锚＝首插 [arg3+8]=head", "")
    rep.check(ops_at(dis, 0x6F091430, 2) == [("push", "esi"), ("mov", "esi, dword ptr [ecx + 8]")]
              and ops_at(dis, 0x6F091436, 1) == [("jle", "0x6f091485")],
              "B9 消费首端=[ecx+8]（0x6f091431）＋遍历终止 jle（负 ~锚 编码终止）", "")
    b = pe.raw
    n_shortcut = b.count(b"SHORTCUTREG")
    n_tshash = b.count(b"TSHashTable")
    off_node = b.find(b".?AUSHORTCUTREGNODE@@")
    va_node = None
    for nm, vaddr, vsize, rawptr, rawsize in pe.secs:
        if rawptr <= off_node < rawptr + rawsize:
            va_node = pe.base + vaddr + (off_node - rawptr)
    rep.check(n_shortcut >= 3 and n_tshash >= 100 and va_node is not None
              and pe.cstr(va_node, 24) == ".?AUSHORTCUTREGNODE@@",
              "B10 RTTI 实名在档＝.?AUSHORTCUTREGNODE@@（VA %s）＋TSExplicitList/TSHashTable 模板名"
              "（SHORTCUTREG×%d／TSHashTable×%d）＝沿留2 TSHashTable<USHORTCUTREGNODE> 标签正面证实"
              % (hex(va_node) if va_node else None, n_shortcut, n_tshash), "")
    rep.note("哨兵定谳：容器=栈上三 dword 头 {+0=0, +4=自指锚(&+4), +8=~自指锚}（B1 站序）；插入=锚头自哨兵"
             "双端链（旧端=[arg3+4]，首插旧端=锚自身→[锚+4]=[arg3+8]=head 写（B7-B8 [ecx+4]=ebx 落锚槽）；"
             "续插旧端=尾记录）；消费首端=[arg3+8]（B9）步进 node+4 终止 jle（负值=~锚）。E-0163「空态=~锚 "
             "负值终止」同族编码。")


# ---------------------------------------------------------------- ③ slot66
def section_slot66(rep, pe, dis):
    rep.head("\n## C. ③slot66 状态索引位语义名＋0x64..0x67 纹理槽位名（沿留3 定谳）")
    h43 = ops_at(dis, 0x6F0BEED0, 16)
    rep.check(h43 == [("push", "ebp"), ("mov", "ebp, esp"), ("push", "esi"), ("push", "1"),
                      ("mov", "esi, ecx"), ("call", "0x6f0be360"), ("test", "eax, eax"),
                      ("je", "0x6f0bef04"), ("push", "0x80"), ("mov", "ecx, esi"),
                      ("call", "0x6f0be380"), ("test", "eax, eax"), ("jne", "0x6f0bef04"),
                      ("push", "2"), ("mov", "ecx, esi"), ("call", "0x6f0be2d0")],
              "C1 slot43=0x6f0beed0 前段＝域A bit0 门→域B 0x80 门→接受路 push 2→be2d0（置 bit1）", str(h43))
    rep.check(ops_at(dis, 0x6F0BEEFA, 4) == [("mov", "eax, 1"), ("pop", "esi"), ("pop", "ebp"), ("ret", "8")],
              "C2 slot43 接受路返 1 ret 8（vt+0xac 试接）", "")
    rb = ops_at(dis, 0x6F0BEF04, 9)
    rep.check(rb == [("cmp", "dword ptr [ebp + 8], 0"), ("mov", "ecx, esi"), ("je", "0x6f0bef13"),
                     ("call", "0x6f099d50"), ("jmp", "0x6f0bef18"), ("call", "0x6f099cb0"),
                     ("test", "eax, eax"), ("je", "0x6f0bef2b"), ("push", "dword ptr [ebp + 0xc]")],
              "C3 slot43 改派路＝[ebp+8] 分流 9d50/9cb0→查得 cca0(查得,1,[ebp+8],[ebp+0xc])", str(rb))
    rep.check(ops_at(dis, 0x6F0BEFA0, 3) == [("push", "2"), ("call", "0x6f0bf2f0"), ("ret", "")],
              "C4 slot44=0x6f0befa0（失焦）＝push 2→bf2f0（清 bit1）→ret", "")
    b2d = ops_at(dis, 0x6F0BE2D0, 10)
    rep.check(b2d == [("push", "ebp"), ("mov", "ebp, esp"), ("mov", "eax, dword ptr [ecx + 0x1d4]"),
                      ("mov", "edx, dword ptr [ecx + 0x1d8]"), ("or", "edx, eax"),
                      ("or", "edx, dword ptr [ebp + 8]"), ("mov", "dword ptr [ecx + 0x1d4], edx"),
                      ("xor", "edx, eax"), ("je", "0x6f0be2fa"), ("mov", "eax, dword ptr [ecx]")],
              "C5 域A setter be2d0＝(cur|sticky|p) 只-OR＋变化尾跳 [vt+0xf0]（E-0169 形字节坐实）", str(b2d))
    bf2 = ops_at(dis, 0x6F0BF2F0, 8)
    rep.check(bf2 == [("push", "ebp"), ("mov", "ebp, esp"), ("mov", "edx, dword ptr [ebp + 8]"),
                      ("mov", "eax, dword ptr [ecx + 0x1d4]"), ("not", "edx"), ("and", "edx, eax"),
                      ("or", "edx, dword ptr [ecx + 0x1d8]"),
                      ("mov", "dword ptr [ecx + 0x1d4], edx")],
              "C6 域A 清除器 bf2f0＝(~p&cur)|sticky（E-0169 形字节坐实）", str(bf2))
    ca = ops_at(dis, 0x6F09CCA0, 9)
    rep.check(ca == [("push", "ebp"), ("mov", "ebp, esp"), ("cmp", "dword ptr [0x6fbb9d9c], 0"),
                     ("push", "esi"), ("mov", "esi, ecx"), ("jne", "0x6f09ccfc"),
                     ("mov", "ecx, dword ptr [0x6fbb9d98]"), ("test", "ecx, ecx"), ("je", "0x6f09ccc1")],
              "C7 cca0 头＝守卫 [0x6fbb9d9c] 门→旧焦点 [0x6fbb9d98] 读取", str(ca))
    rep.check(ops_at(dis, 0x6F09CCB9, 2) == [("mov", "eax, dword ptr [ecx]"),
              ("call", "dword ptr [eax + 0xb0]")]
              and ops_at(dis, 0x6F09CCDA, 2) == [("push", "dword ptr [ebp + 0xc]"),
              ("call", "dword ptr [edx + 0xac]")]
              and ops_at(dis, 0x6F09CCE7, 1) == [("mov", "dword ptr [0x6fbb9d98], esi")]
              and ops_at(dis, 0x6F09CCF2, 1) == [("mov", "dword ptr [0x6fbb9d98], 0")],
              "C8 cca0 移交＝旧→vt+0xb0(slot44)／候选→vt+0xac(slot43)／全局槽置 esi|0（E-0061 对合）", "")
    bd = ops_at(dis, 0x6F0BEFD0, 10)
    rep.check(bd == [("push", "ebp"), ("mov", "ebp, esp"), ("test", "byte ptr [ebp + 8], 1"),
                     ("push", "esi"), ("mov", "esi, ecx"), ("je", "0x6f0beff9"),
                     ("cmp", "dword ptr [0x6fbb9d98], esi"), ("jne", "0x6f0beff9"),
                     ("push", "1"), ("call", "0x6f0be360")],
              "C9 vt+0xf0 基体 befd0＝delta bit0 门∧全局焦点==this∧be360(1)==0 三门", str(bd))
    rep.check(ops_at(dis, 0x6F0BEFEF, 5) == [("push", "eax"), ("push", "eax"), ("push", "eax"),
              ("mov", "ecx, esi"), ("call", "0x6f09cca0")] and ops_at(dis, 0x6F0BEFF9, 2) == [("mov", "ecx, esi"),
              ("call", "0x6f0be4f0")] and ops_at(dis, 0x6F0BF004, 1) == [("call", "dword ptr [eax + 0x108]")],
              "C10 befd0 尾＝cca0(0,0,0) auto-defocus（0x6f0beff4）＋be4f0 0x40090068 fire＋slot66 尾跳", "")
    a0 = ops_at(dis, 0x6F0AADD0, 7)
    rep.check(a0 == [("push", "ebp"), ("mov", "ebp, esp"), ("sub", "esp, 8"), ("push", "ebx"),
                     ("push", "edi"), ("mov", "edi, ecx"), ("call", "0x6f0bf4f0")]
              and ops_at(dis, 0x6F0AADDF, 3) == [("mov", "ecx, edi"), ("call", "0x6f0a3300"),
              ("mov", "ebx, eax")] and ops_at(dis, 0x6F0AADE8, 2) == [("test", "ebx, ebx"),
              ("je", "0x6f0aae7b")],
              "C11 slot66=0x6f0aadd0 前段＝基槽66 可见性传播→取样源 6f0a3300→零跳过", "")
    outer = ops_at(dis, 0x6F0AADF1, 10)
    rep.check(outer == [("push", "4"), ("mov", "ecx, edi"), ("call", "0x6f0be360"),
                        ("push", "0x200"), ("mov", "ecx, edi"), ("mov", "esi, eax"),
                        ("call", "0x6f0be380"), ("test", "esi, esi"), ("je", "0x6f0aae17"),
                        ("mov", "dword ptr [ebp - 8], 0x67")],
              "C12 外态双测＝be360(4) 域A bit2→esi／be380(0x200) 域B bit9→eax", str(outer))
    rep.check(ops_at(dis, 0x6F0AAE13, 2) == [("test", "eax, eax"), ("je", "0x6f0aae1e")]
              and ops_at(dis, 0x6F0AAE17, 1) == [("mov", "dword ptr [ebp - 8], 0x66")],
              "C13 外态分支＝bit2 清→0x66（默认站 0x6f0aae17）／bit2 置∧bit9 清→0x67（0x6f0aae0c）／"
              "bit2∧bit9→0x66＝EV16 外态读法勘正候选（bit2 清非 0x67）", "")
    inner = ops_at(dis, 0x6F0AAE1E, 12)
    rep.check(inner == [("mov", "esi, 1"), ("mov", "ecx, edi"), ("push", "esi"),
                        ("call", "0x6f0be360"), ("test", "eax, eax"), ("jne", "0x6f0aae38"),
                        ("mov", "dword ptr [ebp - 4], 0x65"), ("jmp", "0x6f0aae66"),
                        ("push", "2"), ("mov", "ecx, edi"), ("call", "0x6f0be360"),
                        ("test", "eax, eax")],
              "C14 内态＝be360(1) 清→0x65(Disabled)／bit1(2) 门", str(inner))
    rep.check(ops_at(dis, 0x6F0AAE45, 8) == [("push", "0x10"), ("mov", "ecx, edi"),
              ("call", "0x6f0be360"), ("test", "eax, eax"), ("je", "0x6f0aae6b"),
              ("push", "1"), ("mov", "ecx, edi"), ("call", "0x6f0be380")]
              and ops_at(dis, 0x6F0AAE5F, 2) == [("mov", "dword ptr [ebp - 4], 0x64"),
              ("mov", "esi, 2")],
              "C15 0x64(Hilighted)＝bit1∧bit4(0x10)∧域B bit0 三门全过→count=2", "")
    rep.check(ops_at(dis, 0x6F0AAE6B, 5) == [("push", "0"), ("push", "esi"),
              ("lea", "edx, [ebp - 8]"), ("mov", "ecx, ebx"), ("call", "0x6f186590")],
              "C16 取样＝FUN_6f186590(ebx=6f0a3300 源, edx=&[ebp-8] id 数组, 栈=(count 1|2, 0))（E-0233 请求形）", "")
    ok = True
    for tbl, rows, consumer in NAME_TABLES:
        got = []
        off = 0
        while True:
            p = pe.u32(tbl + off)
            v = pe.u32(tbl + off + 4)
            if p == 0:
                break
            got.append((pe.cstr(p, 32), v))
            off += 8
        hosts = sorted({h for h in (host_of(pe, dis, r) for r in _xrefs_tbl(pe, tbl)) if h})
        if got != rows or hosts != [consumer]:
            ok = False
        rep.note("TBL %08x rows=%s consumer=%s" % (tbl, got, hex(consumer)))
    rep.check(ok, "C17 状态名表三张（{Up,66}/{Down,67}·{Checked,Unchecked,Depressed}·{Hilighted,Disabled}）"
              "＋消费方（aad60/ac630/bf210）全等", "")
    aad = ops_at(dis, 0x6F0AAD60, 8)
    rep.check(aad == [("push", "ebp"), ("mov", "ebp, esp"), ("push", "esi"), ("push", "edi"),
                      ("mov", "edi, dword ptr [ebp + 8]"), ("push", "edi"),
                      ("call", "0x6f0bf210"), ("mov", "eax, dword ptr [0x6f95b2f0]")],
              "C18 按钮四态注册体 FUN_6f0aad60＝先 bf210({Hilighted,Disabled})→直走 {Up,Down} 表", str(aad))
    rep.check(ops_at(dis, 0x6F0AAD80, 5) == [("push", "dword ptr [ecx + 0x6f95b2f4]"),
              ("mov", "edx, eax"), ("mov", "ecx, edi"), ("call", "0x6f18e490"),
              ("lea", "esi, [esi + 1]")],
              "C19 注册体走查＝{名指针,值} 对逐条 FUN_6f18e490 intern（E-0163 登记体）", "")
    vt66 = [slot_of(pe, r) for r in data_refs(pe, 0x6F0AADD0)]
    rep.check((0x6F95B318, 66) in vt66,
              "C20 slot66=0x6f0aadd0∈CButtonFrame vt 0x6f95b318 槽66（E-0333 对合；其余表 %s）" %
              str([hex(v) for v, _s in vt66 if v != 0x6F95B318]), "")
    vt60 = [slot_of(pe, r) for r in data_refs(pe, 0x6F0BEFD0)]
    rep.check((0x6F95B318, 60) in vt60 and (0x6F95B050, 60) in vt60,
              "C21 slot60=0x6f0befd0∈0x6f95b318/0x6f95b050（vt+0xf0 分派在档 +0x6f95b884 第三表）",
              str([(hex(v), s) for v, s in vt60]))
    for f, want_slot, vts in ((0x6F0BEED0, 43, [0x6F95B050, 0x6F95B318, 0x6F95B468]),
                              (0x6F0BEFA0, 44, [0x6F95B050, 0x6F95B318, 0x6F95B468]),
                              (0x6F0BF010, 61, [0x6F95B050, 0x6F95B318, 0x6F95B468]),
                              (0x6F0BE850, 65, [0x6F95B050, 0x6F95B318, 0x6F95B468]),
                              (0x6F0A95F0, 67, [0x6F95B050, 0x6F95B318, 0x6F95B468])):
        hits = [slot_of(pe, r) for r in data_refs(pe, f)]
        good = all((v, want_slot) in hits for v in vts)
        rep.check(good, "C22 vt 槽锚 slot%d=%08x 三表同值（0x6f95b050/b318/b468）" % (want_slot, f),
                  str([(hex(v), s) for v, s in hits]))


def _xrefs_tbl(pe, tbl):
    out = []
    for name, vaddr, vsize, rawptr, rawsize in pe.secs:
        if name != ".text":
            continue
        lo = pe.base + vaddr
        blob = pe.raw[rawptr:rawptr + rawsize]
        pat = struct.pack("<I", tbl)
        pos = 0
        while True:
            k = blob.find(pat, pos)
            if k == -1:
                break
            out.append(lo + k)
            pos = k + 1
    return out


# ---------------------------------------------------------------- ④ 宿主
def section_hosts(rep, pe, dis):
    rep.head("\n## D. ④屏带 d040 其余宿主逐屏 slot55 名（沿留4 定谳）")
    cl = e8_callers(pe, 0x6F09D040)
    hosts = {}
    for s in cl:
        h = host_of(pe, dis, s)
        hosts.setdefault(h, []).append(s)
    rep.check(len(cl) == 35 and len(hosts) == 12,
              "D1 d040 callers 恰 35／恰 12 宿主（EV16 事实㊱ 计数复现）",
              "sites=%d hosts=%d" % (len(cl), len(hosts)))
    rep.check(0x6F091478 in hosts.get(0x6F0913D0, []),
              "D2 解析站体站 0x6f091478∈宿主 0x6f0913d0（55 8B EC 序言＝FUN_6f091430 体内入口勘正候选）", "")
    for site, host in sorted(D040_SITE_HOSTS_EV16.items()):
        rep.check(site in cl and host_of(pe, dis, site) == host,
                  "D3 EV16 站址宿主对合 %08x→%s" % (site, hex(host)), "")
    rep.check(host_of(pe, dis, 0x6F2BDD26) == 0x6F2BDA00 and host_of(pe, dis, 0x6F2BE23D) == 0x6F2BDD90,
              "D4 勘正候选实证＝EV16「LMCreate 窻」站 0x6f2bdd26/37 宿主=CLoadingPlayerSlot(0x6f2bda00)／"
              "「LMLoad 窻」站 0x6f2be23d/24e 宿主=CLocalMultiplayerJoin(0x6f2bdd90)（0x6f2bda90/0x6f2be0e0 "
              "零 d040 站）", "")
    for host, vbase, cls, nst in HOSTS_SLOT55:
        hits = [x for x in data_refs(pe, host) if slot_of(pe, x) == (vbase, 55)]
        nm = rtti_of(pe, vbase)
        n = len(hosts.get(host, []))
        rep.check(bool(hits) and nm == ".?AV%s@@" % cls and n == nst,
                  "D5 %08x＝%s slot55（vt %08x）d040 站 %d" % (host, cls, vbase, n),
                  "rtti=%s" % nm)
    rep.check(hosts.get(0x6F2BCD60, []) == [0x6F2BD404, 0x6F2BD415]
              and rtti_of(pe, 0x6F982F7C) == ".?AVCGameChatroom@@",
              "D6 LAN 锚复验＝CGameChatroom slot55 0x6f2bcd60（站 0x6f2bd404/415，E-0243/EV16 对合）", "")
    rep.check(rtti_of(pe, 0x6F984674) == ".?AVCLocalMultiplayerCreate@@"
              and 0x6F2BDA90 not in hosts,
              "D7 LMCreate slot55 0x6f2bda90 vtable RTTI 对合＋零 d040 站（EV16 宿主归属勘正候选 B 面）", "")
    rep.check(rtti_of(pe, 0x6F98450C) == ".?AVCLocalMultiplayerJoin@@"
              and sorted(hosts.get(0x6F2BDD90, [])) == [0x6F2BE08B, 0x6F2BE09C, 0x6F2BE23D, 0x6F2BE24E],
              "D8 LMJoin slot55 持 4 站（0x6f2be08b/09c/23d/24e）＝EV16「LMJoin 2＋LMLoad 2」并宿主", "")
    e_d = e8_callers(pe, 0x6F2E60D0)
    e_f = e8_callers(pe, 0x6F38CD80)
    rep.check(hosts.get(0x6F2E60D0, []) == [0x6F2E620F, 0x6F2E6220, 0x6F2E6231]
              and e_d == [0x6F2D7EC1]
              and rtti_of(pe, 0x6F9800BC) == ".?AVCBattleNetCustomFilterDialog@@",
              "D9 helper 宿主 0x6f2e60d0＝3 站共享环构建器，唯一 caller 0x6f2d7e70＝"
              "CBattleNetCustomFilterDialog slot25（vt 0x6f9800bc）", "")
    rep.check(hosts.get(0x6F38CD80, []) == [0x6F38CEE7] and e_f == [0x6F38CFDC]
              and host_of(pe, dis, 0x6F38CFDC) == 0x6F38CFA0
              and e8_callers(pe, 0x6F38CFA0) == [0x6F22680D]
              and host_of(pe, dis, 0x6F22680D) == 0x6F226580
              and sorted(e8_callers(pe, 0x6F226580)) == [0x6F1F2089, 0x6F1F20B4, 0x6F1F2169],
              "D10 helper 宿主 0x6f38cd80＝1 站，链 0x6f38cfa0→0x6f226580→0x6f1f2089/b4/69 三站"
              "（零 vtable＝helper 链登记面）", "")
    rep.note("④定谳：12 宿主域＝解析站 0x6f0913d0（体内入口 0x6f091430）＋7 vtable slot55 宿主"
             "（CBattleNetChatPanel 3/CBattleNetClanInviteDialog 2/CBattleNetCustomJoinPanel 4/"
             "CBattleNetStandardPanel 2/CCampaignMenu〔屏7〕2/CLoadingPlayerSlot 2/CSinglePlayerMenu 9）＋"
             "CGameChatroom 2＋CLocalMultiplayerJoin 4＋两 helper（0x6f2e60d0 3／0x6f38cd80 1）＝35。"
             "BN 族四类＋单机/装载/屏7＝屏带对合；helper 链身份＝登记面（类名不可静态定谳）。")


# ---------------------------------------------------------------- ⑤ 四体
def section_bodies(rep, pe, dis):
    rep.head("\n## E. ⑤FUN_6f09ae00/6f09c130/6f09d7d0/6f095cb0 四体（沿留5 定谳）")
    exts = {f: extent_of(pe, f) for f in (0x6F09AE00, 0x6F09C130, 0x6F09D7D0, 0x6F095CB0)}
    rep.check(exts[0x6F09AE00] == 0x6F09AEAA and exts[0x6F09C130] == 0x6F09C168
              and exts[0x6F09D7D0] == 0x6F09D849 and exts[0x6F095CB0] == 0x6F0961E6,
              "E1 四体界（≥3 CC 终止）＝170/56/121/1334 字节",
              str({hex(k): hex(v) for k, v in exts.items()}))
    c1 = ops_at(dis, 0x6F09C130, 8)
    rep.check(c1 == [("push", "ebp"), ("mov", "ebp, esp"), ("push", "esi"), ("mov", "esi, ecx"),
                     ("mov", "eax, dword ptr [esi + 0x24]"), ("cmp", "eax, -1"), ("je", "0x6f09c161"),
                     ("mov", "edx, dword ptr [ebp + 8]")],
              "E2 FUN_6f09c130 头＝mask [esi+0x24]（-1 未初始化门）＋key [ebp+8]", str(c1))
    rep.check(ops_at(dis, 0x6F09C141, 5) == [("and", "eax, edx"), ("lea", "ecx, [eax + eax*2]"),
              ("mov", "eax, dword ptr [esi + 0x1c]"), ("lea", "esi, [eax + ecx*4]"),
              ("mov", "eax, dword ptr [esi + 8]")]
              and ops_at(dis, 0x6F09C153, 2) == [("cmp", "dword ptr [eax], edx"),
              ("je", "0x6f09c163")],
              "E3 c130 查找＝桶基 [esi+0x1c]＋stride 12（key&mask×12）＋[桶+8] 链走 cmp key"
              "（E-0061 id 数组双索引查找侧）", "")
    rep.check(e8_callers(pe, 0x6F09C130) == [0x6F09C799],
              "E4 c130 唯一 caller＝0x6f09c799∈FUN_6f09c760（快捷键注册支）", "")
    d7 = ops_at(dis, 0x6F09D7D0, 5)
    rep.check(d7 == [("push", "ebp"), ("mov", "ebp, esp"), ("push", "esi"),
                     ("mov", "esi, dword ptr [ebp + 8]"), ("cmp", "dword ptr [esi + 8], 0")]
              and ops_at(dis, 0x6F09D803, 3) == [("mov", "dword ptr [esi + 4], 0"),
              ("mov", "dword ptr [esi + 8], 0"), ("lea", "edx, [esi + 0xc]")]
              and ops_at(dis, 0x6F09D846, 1) == [("ret", "4")],
              "E5 FUN_6f09d7d0＝双段清空器（{+4,+8} 门控 unlink＋零化→{+0xc} 段同形）ret 4", str(d7))
    rep.check(sorted(e8_callers(pe, 0x6F09D7D0)) == [0x6F09C7A5, 0x6F09DE34],
              "E6 d7d0 callers 恰 2＝0x6f09c7a5∈c760＋0x6f09de34∈FUN_6f09de10（注销体）", "")
    ae = ops_at(dis, 0x6F09AE00, 6)
    rep.check(ae == [("push", "ebp"), ("mov", "ebp, esp"), ("push", "ebx"),
                     ("mov", "ebx, dword ptr [ebp + 8]"), ("push", "esi"), ("push", "edi")]
              and ops_at(dis, 0x6F09AE0B, 3) == [("test", "ebx, ebx"), ("je", "0x6f09ae15"),
              ("mov", "edx, dword ptr [edi]")]
              and ops_at(dis, 0x6F09AE3A, 2) == [("mov", "dword ptr [edx], 0"),
              ("mov", "dword ptr [edx + 4], 0")],
              "E7 FUN_6f09ae00＝多结构摘除原语（key 选择 [edi]+ebx／edi+4→哈希算术 unlink→零化）", str(ae))
    rep.check(ops_at(dis, 0x6F09AE57, 3) == [("dec", "dword ptr [ebp + 0xc]"), ("je", "0x6f09ae72"),
              ("mov", "ecx, dword ptr [esi]")],
              "E8 ae00 第二段＝[ebp+0xc] 计数门→第二结构 unlink（d040 支3 双表摘除）", "")
    rep.check(sorted(e8_callers(pe, 0x6F09AE00)) == [0x6F09D1E8, 0x6F09D209],
              "E9 ae00 callers 恰 2＝d040 支3 双站（0x6f09d1e8/0x6f09d209；EV16「环插入助手」标签→"
              "摘除原语精化候选）", "")
    inv = body_calls(pe, dis, 0x6F095CB0, 0x6F0961E6)
    tgt = [t for _a, t in inv]
    rep.check(("0x6f090750" in tgt) and any(a == 0x6F095D4D for a, _t in inv),
              "E10 FUN_6f095cb0＝帧创建助手（1334B；0x6f095d4d call 0x6f090750 站＝090750 第四 caller 复验）", "")
    rep.check("0x6f120628" in tgt and "0x6f0516f0" in tgt,
              "E11 95cb0 call inventory 含池分配 0x6f120628＋RCString 0x6f0516f0（帧创建机制面）",
              str(len(inv)))
    rep.note("CALLS_95CB0_BEG")
    for a, t in inv:
        rep.note("CL %08x -> %s" % (a, t))
    rep.note("CALLS_95CB0_END")


# ---------------------------------------------------------------- ⑥ 0x23c
def section_pool23c(rep, pe, dis):
    rep.head("\n## F. ⑥push 0x23c 对局带 2 站同族推定核实（沿留6 定谳）")
    tsec = [s for s in pe.secs if s[0] == ".text"][0]
    lo = pe.base + tsec[1]
    blob = pe.raw[tsec[3]:tsec[3] + tsec[4]]
    pat = b"\x68\x3c\x02\x00\x00"
    hits = []
    pos = 0
    while True:
        k = blob.find(pat, pos)
        if k == -1:
            break
        hits.append(lo + k)
        pos = k + 1
    want = sorted([0x6F092C03, 0x6F2A3004, 0x6F2A3511, 0x6F2A3591, 0x6F2A3BA1, 0x6F396B06, 0x6F3C0998])
    rep.check(sorted(hits) == want, "F1 push 0x23c 恰 7 站（E-0325 事实㉝ 计数复现）",
              str([hex(a) for a in sorted(hits)]))
    scr = ops_at(dis, 0x6F2A2FF8, 7)
    rep.check(scr == [("push", "0"), ("push", "0xae"), ("push", "0x6f97d438"), ("push", "0x23c"),
                      ("call", "0x6f120628"), ("mov", "dword ptr [ebp - 0x10], eax"),
                      ("mov", "dword ptr [ebp - 0x14], eax")],
              "F2 屏带样例（0x6f2a3004∈FUN_6f2a2fd0）＝alloc(0x23c, 名, 0xae, 0)", str(scr))
    rep.check(pe.cstr(0x6F97D438, 120) ==
              "d:\\buildserver\\3\\work-git\\warcraft3-repository\\war3\\source\\glue\\CListBoxWar3.h",
              "F3 屏带名串＝CListBoxWar3.h 全路径", "")
    rep.check(ops_at(dis, 0x6F2A301F, 5) == [("push", "0"), ("push", "0"), ("push", "esi"),
              ("mov", "ecx, eax"), ("call", "0x6f288a90")],
              "F4 屏带 ctor 调用＝FUN_6f288a90（0x6f2a3026）＝CListBoxWar3（E-0169 对合）", "")
    rep.check(rtti_of(pe, 0x6F976390) == ".?AVCListBoxWar3@@",
              "F5 CListBoxWar3 vtable 0x6f976390 RTTI 锚", "")
    b1 = ops_at(dis, 0x6F396AFC, 7)
    rep.check(b1 == [("push", "0x272"), ("push", "0x6f992a48"), ("push", "0x23c"),
                     ("mov", "dword ptr [edi + 0x170], eax"), ("call", "0x6f120628"),
                     ("mov", "dword ptr [ebp + 8], eax"), ("mov", "dword ptr [ebp - 0x10], eax")],
              "F6 对局带站1（0x6f396b06∈FUN_6f396aa0）＝alloc(0x23c, 名, 0x272)", str(b1))
    rep.check(pe.cstr(0x6F992A48, 120) ==
              "D:\\BuildServer\\3\\work-git\\warcraft3-repository\\War3\\Source\\UI/CLeaderBoard.cpp",
              "F7 站1 名串＝UI/CLeaderBoard.cpp", "")
    rep.check(ops_at(dis, 0x6F396B27, 4) == [("push", "dword ptr [edi + 0x170]"), ("mov", "ecx, eax"),
              ("call", "0x6f381fc0"), ("jmp", "0x6f396b38")],
              "F8 站1 ctor＝FUN_6f381fc0（0x6f396b2f）＝CLeaderBoard 域", "")
    b2 = ops_at(dis, 0x6F3C098E, 6)
    rep.check(b2 == [("push", "0x3b3"), ("push", "0x6f995438"), ("push", "0x23c"),
                     ("call", "0x6f120628"), ("mov", "dword ptr [ebp + 8], eax"),
                     ("mov", "dword ptr [ebp - 0x10], eax")],
              "F9 对局带站2（0x6f3c0998∈FUN_6f3c08a0）＝alloc(0x23c, 名, 0x3b3)", str(b2))
    rep.check(pe.cstr(0x6F995438, 60) == "CMultiBoard.cpp", "F10 站2 名串＝CMultiBoard.cpp", "")
    rep.check(ops_at(dis, 0x6F3C09B3, 4) == [("push", "dword ptr [edi + 0x1a8]"), ("mov", "ecx, eax"),
              ("call", "0x6f3bf420"), ("jmp", "0x6f3c09c4")],
              "F11 站2 ctor＝FUN_6f3bf420（0x6f3c09bb）＝CMultiBoard 域", "")
    rep.note("⑥定谳：7 站全 alloc(size=0x23c=572B, __FILE__ 名, 第三参, 旗)＝同池同尺寸；屏带 ctor="
             "FUN_6f288a90（CListBoxWar3），对局带 ctor=FUN_6f381fc0（CLeaderBoard）/FUN_6f3bf420"
             "（CMultiBoard）异族⇒EV16「对局带 2 站同族推定」证伪；EV16「0xae 字节」＝alloc 第三参"
             "（非对象尺寸）勘正候选。第三参屏带 0xae／对局带 0x272/0x3b3＝对象族分配参数差异（语义沿留）。")


# ---------------------------------------------------------------- main
def main():
    args = [a for a in sys.argv[1:] if not a.startswith("--")]
    if not args:
        print("usage: probe_e0325m_focusres_ev.py <Game.dll> [--write|--check]")
        return 2
    dll = args[0]
    pe = PE(dll)
    dis = Dis(pe)
    rep = Report()
    rep.head("# e0325m-focusres-ev -- MENU-EV17 六沿留清账（E-0325 增补十一取证人；零桥 capstone；纯 Game.dll）")
    rep.head("Game.dll sha256=%s" % GAME_DLL_SHA256)
    section_gate(rep, pe, dis, dll)
    section_b0(rep, pe, dis)
    section_sentinel(rep, pe, dis)
    section_slot66(rep, pe, dis)
    section_hosts(rep, pe, dis)
    section_bodies(rep, pe, dis)
    section_pool23c(rep, pe, dis)
    lines = rep.lines
    text = "\n".join(lines).replace("\r\n", "\n") + "\n"
    npass = sum(1 for l in lines if "[PASS]" in l)
    nfail = sum(1 for l in lines if "[FAIL]" in l)
    nskip = sum(1 for l in lines if "[SKIP]" in l)
    text += "\n-- SUMMARY PASS=%d FAIL=%d SKIP=%d\n" % (npass, nfail, nskip)
    print(text)
    if nfail:
        print("FAIL=%d -- 摘要不写" % nfail)
        return 1
    if "--write" in sys.argv:
        os.makedirs(os.path.dirname(SUMMARY_OUT), exist_ok=True)
        with open(SUMMARY_OUT, "w", encoding="utf-8", newline="\n") as f:
            f.write(text)
        print("WRITTEN %s (%d B) sha256=%s" % (SUMMARY_OUT, len(text.encode("utf-8")),
                                               hashlib.sha256(text.encode("utf-8")).hexdigest()))
    elif "--check" in sys.argv:
        try:
            old = open(SUMMARY_OUT, "rb").read().decode("utf-8").replace("\r\n", "\n")
        except OSError:
            print("CHECK: 摘要不存在")
            return 1
        if old == text:
            print("CHECK OK")
            return 0
        print("CHECK MISMATCH")
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())
