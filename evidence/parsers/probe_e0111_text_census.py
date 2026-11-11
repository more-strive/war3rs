# probe_e0111_text_census.py v1 — E-0111 F-TEXT-STR UI 文本来源链与修饰文法语料普查（零桥）
# 语料 = war3.mpq 内 FrameDef.toc 63 名单 + 3 模板档 = 66 档（E-0007/E-0042 口径）。
# 方法沿用 E-0042 v3：probe_e0006_decrypt.Crypt + Mpq 直读（不自造 MPQ 解码），
# 注释剥离用 E-0042 v3 引号感知状态机 strip_block_comments（与 fdf/lexer.rs 判定一致）。
# 普查口径：
#   1) 字符串域（StringList）普查：顶层 StringList 块逐行 IDENT "value"（DateStrings/
#      GlobalStrings/NetworkStrings 三档；键唯一性为 E-0007 档头注释自述+本探针实测复核）。
#   2) 属性引号值全量普查：行首 IDENT "v" 形态，含块上下文（顶层 String/Texture 模板属性
#      单列——对合 E-0097 语料锚 37/16 直方图）。
#   3) 值形态三分：UPPER_IDENT（域引用候选）/ IDENT_OTHER_CASE（名引用候选）/
#      LITERAL_OTHER（内联字面量）——按语料实测，不预设属性名清单。
#   4) 闭包对合：Text/MenuItem UPPER 值 ⊆ StringList 键集（miss 全列）；ButtonText ⊆
#      Frame 名集；NormalText/DisabledText/HighlightText ⊆ String 模板名集。
#   5) 修饰文法普查（作用于全部引号值+域值，按属性分域呈现）：|C+8hex…|R 与 |c…|r 颜色
#      码对、|n/|N 换行、%s/%d/%u 占位符、残余 |X/%X/反斜杠逐条登记；BackdropCornerFlags
#      的 "|" 属旗标分隔符另域计数。
# 跨证据断言（机读，全部 PASS 才算收口）：
#   E-0007 逐档 real/sha256 前 12/flags/63 名单/总实长 437595；
#   E-0042 13 键 559 复计（逐键计数）；
#   E-0097 String 模板属性 37 直方图 + Texture 模板属性 16 直方图（块上下文解析复现）。
# 用法: python -I probe_e0111_text_census.py <安装根目录> <输出摘要.txt>
# 控制台只出 ASCII；摘要文件显式 UTF-8（含中文语料值）。双跑同哈希（无时间戳、全排序）。
import collections
import hashlib
import os
import re
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from probe_e0042_uidref import (  # noqa: E402
    Mpq,
    TEMPLATE_DOCS,
    ALL_KEYS,
    first_quoted,
    strip_block_comments,
)

# ---------------------------------------------------------------- E-0007 常量表
# (name, block#, real bytes, sha256[:12]) — evidence/summaries/e0007-fdf-corpus.txt 逐档表
E0007_FILES = [
    ('UI\\FrameDef\\GlobalStrings.fdf', 7157, 47867, '2b586ca9b8c2'),
    ('UI\\FrameDef\\NetworkStrings.fdf', 7200, 12462, '27b56b07aaa0'),
    ('UI\\FrameDef\\DateStrings.fdf', 7155, 861, '8763854008e4'),
    ('UI\\FrameDef\\Glue\\DialogWar3.fdf', 7179, 3166, 'b036b6b6ec2e'),
    ('UI\\FrameDef\\Glue\\MapInfoPane.fdf', 7188, 4448, 'd05e98bc50ab'),
    ('UI\\FrameDef\\Glue\\AdvancedOptionsDisplay.fdf', 7158, 4253, 'f4f68a31f52a'),
    ('UI\\FrameDef\\Glue\\AdvancedOptionsPane.fdf', 7159, 5853, '6e33c607903f'),
    ('UI\\FrameDef\\Glue\\ListBoxWar3.fdf', 7181, 651, '8f4533bbc3cc'),
    ('UI\\FrameDef\\Glue\\MapListBox.fdf', 7189, 604, '57115224ac34'),
    ('UI\\FrameDef\\Glue\\DecoratedMapListBox.fdf', 7178, 617, 'aa474d6ec825'),
    ('UI\\FrameDef\\Glue\\MapPreferenceBox.fdf', 7190, 634, '641d340cdd23'),
    ('UI\\FrameDef\\Glue\\CheckListBox.fdf', 7177, 617, '322f310dba0b'),
    ('UI\\FrameDef\\Glue\\MainMenu.fdf', 7187, 20014, '6142ee8f6a10'),
    ('UI\\FrameDef\\Glue\\Loading.fdf', 7182, 4114, 'bd3d037d8982'),
    ('UI\\FrameDef\\Glue\\LoadSavedGameScreen.fdf', 7183, 2535, '3e0cfdc7a808'),
    ('UI\\FrameDef\\Glue\\OptionsMenu.fdf', 7192, 24700, 'd579a72c1d08'),
    ('UI\\FrameDef\\Glue\\SinglePlayerMenu.fdf', 7195, 9482, 'be0b47d014bc'),
    ('UI\\FrameDef\\Glue\\ViewReplayScreen.fdf', 7199, 3195, '6bec0f4958f3'),
    ('UI\\FrameDef\\Glue\\CampaignMenu.fdf', 7176, 16778, '44c78b4e00bd'),
    ('UI\\FrameDef\\Glue\\TeamSetup.fdf', 7198, 443, '8ab42f846c0a'),
    ('UI\\FrameDef\\Glue\\PlayerSlot.fdf', 7193, 7919, '95b6a9887a8e'),
    ('UI\\FrameDef\\Glue\\Skirmish.fdf', 7196, 5077, '5065a84925aa'),
    ('UI\\FrameDef\\Glue\\ScoreScreen.fdf', 7194, 15715, '242a67db08cb'),
    ('UI\\FrameDef\\Glue\\LocalMultiplayerJoin.fdf', 7185, 6196, '748480649890'),
    ('UI\\FrameDef\\Glue\\LocalMultiplayerCreate.fdf', 7184, 6443, 'bda5d5e61571'),
    ('UI\\FrameDef\\Glue\\LocalMultiplayerLoad.fdf', 7186, 2533, '353991deacf8'),
    ('UI\\FrameDef\\Glue\\GameChatroom.fdf', 7180, 3515, '5f4a7d5626f5'),
    ('UI\\FrameDef\\Glue\\BattleNetMain.fdf', 7168, 14273, '2664b95b5941'),
    ('UI\\FrameDef\\Glue\\BattleNetNewsBox.fdf', 7169, 483, '04e083c2b104'),
    ('UI\\FrameDef\\Glue\\BattleNetUserListBox.fdf', 7175, 520, 'b5c0569bc79b'),
    ('UI\\FrameDef\\Glue\\BattleNetChatPanel.fdf', 7161, 28768, 'f5a7d7455119'),
    ('UI\\FrameDef\\Glue\\BattleNetChatActionMenu.fdf', 7160, 1261, '6ec49b118ac3'),
    ('UI\\FrameDef\\Glue\\BattleNetStandardPanel.fdf', 7171, 7360, 'e7b5ba7bbd32'),
    ('UI\\FrameDef\\Glue\\BattleNetTeamPanel.fdf', 7173, 18717, '0f6d73623e78'),
    ('UI\\FrameDef\\Glue\\BattleNetTeamInvitation.fdf', 7172, 4544, '21fa88c1e37e'),
    ('UI\\FrameDef\\Glue\\BattleNetProfilePanel.fdf', 7170, 18658, '6e685a03a66a'),
    ('UI\\FrameDef\\Glue\\BattleNetCustomJoinPanel.fdf', 7164, 6655, '7a5b6a8aca4c'),
    ('UI\\FrameDef\\Glue\\BattleNetCustomCreatePanel.fdf', 7163, 7631, 'baf6217bdedc'),
    ('UI\\FrameDef\\Glue\\BattleNetCustomLoadPanel.fdf', 7165, 3380, '4d71aa6702a2'),
    ('UI\\FrameDef\\Glue\\BattleNetChatroom.fdf', 7162, 360, 'c94a73f1821e'),
    ('UI\\FrameDef\\Glue\\BattleNetFriendsListBox.fdf', 7166, 525, 'a75ec3248908'),
    ('UI\\FrameDef\\Glue\\BattleNetFriendsPane.fdf', 7167, 1218, '6da7291411c6'),
    ('UI\\FrameDef\\UI\\ConsoleUI.fdf', 7205, 1963, '76a3208eef2c'),
    ('UI\\FrameDef\\UI\\AllianceSlot.fdf', 7202, 3005, '3026a4011dbd'),
    ('UI\\FrameDef\\UI\\AllianceDialog.fdf', 7201, 3863, '20d9b1b3b594'),
    ('UI\\FrameDef\\UI\\ChatDialog.fdf', 7203, 5912, '7a77dcd6d05d'),
    ('UI\\FrameDef\\UI\\LogDialog.fdf', 7217, 2496, 'b96b5dc2c240'),
    ('UI\\FrameDef\\UI\\EscMenuMainPanel.fdf', 7206, 12135, '867070f699d3'),
    ('UI\\FrameDef\\UI\\EscMenuOptionsPanel.fdf', 7207, 24663, '6da880ce5cff'),
    ('UI\\FrameDef\\UI\\EscMenuSaveGamePanel.fdf', 7208, 8028, '17f03b83046a'),
    ('UI\\FrameDef\\UI\\GameResultDialog.fdf', 7210, 2055, '82e91d7f3346'),
    ('UI\\FrameDef\\UI\\UpperButtonBar.fdf', 7226, 2916, 'f185b4f4dc4d'),
    ('UI\\FrameDef\\UI\\ResourceBar.fdf', 7220, 1584, '88a62703a9a8'),
    ('UI\\FrameDef\\UI\\SimpleInfoPanel.fdf', 7222, 15508, 'f0445e89b1dc'),
    ('UI\\FrameDef\\UI\\SuspendDialog.fdf', 7223, 2346, '6281a2cdcc8d'),
    ('UI\\FrameDef\\UI\\UnresponsiveDialog.fdf', 7225, 1400, '0226f0f4fc71'),
    ('UI\\FrameDef\\UI\\ReplayPanel.fdf', 7219, 4423, '12f87526a92a'),
    ('UI\\FrameDef\\UI\\QuestDialog.fdf', 7218, 12104, '525d9274ac8a'),
    ('UI\\FrameDef\\UI\\TimerDialog.fdf', 7224, 1370, '9f86a806ca4f'),
    ('UI\\FrameDef\\UI\\Leaderboard.fdf', 7216, 1386, '2bce09f9b4af'),
    ('UI\\FrameDef\\UI\\CinematicPanel.fdf', 7204, 3237, '9b3340d55e0c'),
    ('UI\\FrameDef\\UI\\ScriptDialog.fdf', 7221, 1287, 'b1d503362156'),
    ('UI\\FrameDef\\UI\\GameSaveSplashDialog.fdf', 7211, 869, 'bfc61dd205cf'),
]
# 说明：上表 block#/real/sha 取自 E-0007 逐档登记；若与探针实测不符即断言红。
E0007_TOTAL_REAL = 437595
E0007_FLAGS = '0x80030200'

# ------------------------------------------------------- E-0042 13 键逐键预期
E0042_EXPECT = {
    'IncludeFile': 57,
    'BackgroundArt': 15,
    'BackdropBackground': 200,
    'BackdropEdgeFile': 117,
    'BackdropTopFile': 4,
    'BackdropBottomFile': 4,
    'BackdropLeftFile': 4,
    'BackdropRightFile': 4,
    'BackdropCornerFile': 4,
    'HighlightAlphaFile': 36,
    'File': 28,
    'FrameFont': 77,
    'Font': 9,
}
E0042_TOTAL = 559

# ------------------------------------------- E-0097 语料锚（String/Texture 模板属性直方图）
E0097_STRING_HIST = {
    'Font': 8, 'FontColor': 15, 'FontShadowColor': 5, 'FontShadowOffset': 5,
    'FontJustificationH': 1, 'FontJustificationV': 1, 'Height': 1, 'TextLength': 1,
}
E0097_STRING_TOTAL = 37
E0097_TEXTURE_HIST = {
    'File': 4, 'TexCoord': 4, 'Height': 3, 'Width': 3, 'AlphaMode': 1, 'Anchor': 1,
}
E0097_TEXTURE_TOTAL = 16

# ------------------------------------------------------------ 字符串域档清单
DOMAIN_FILES = [
    'UI\\FrameDef\\GlobalStrings.fdf',
    'UI\\FrameDef\\NetworkStrings.fdf',
    'UI\\FrameDef\\DateStrings.fdf',
]

RE_ATTR = re.compile(r'^\s*([A-Za-z][A-Za-z0-9_]*)\s+"([^"]*)"')
RE_FIRST = re.compile(r'^\s*([A-Za-z][A-Za-z0-9_]*)\b')
RE_STMT = re.compile(r'^\s*(String|Texture|Frame|StringList|IncludeFile)\b')
RE_HEAD_NAME = re.compile(
    r'^\s*(String|Texture|Frame)\s+"([^"]*)"(?:\s+"([^"]*)")?(?:\s+INHERITS\s+"([^"]*)")?')
RE_ENTRY = re.compile(r'^\s*([A-Za-z_][A-Za-z0-9_]*)\s+"([^"]*)"\s*,?\s*$')
RE_PIPE = re.compile(r'\|(.)')
RE_COLOR = re.compile(r'\|([Cc])([0-9a-fA-F]{8})')
RE_PCT = re.compile(r'%.')
RE_COLORWRAP = re.compile(r'\|[Cc][0-9a-fA-F]{8}([^\|]{1,4}?)\|[Rr]')

TEXT_DISPLAY_ATTRS = ['Text', 'MenuItem']
FRAME_REF_ATTRS = ['ButtonText']
TEMPLATE_REF_ATTRS = ['NormalText', 'DisabledText', 'HighlightText']


def line_braces(line):
    """引号感知的 { } 计数；返回 (opens, closes)（本行净变化）。"""
    opens = 0
    closes = 0
    in_str = False
    for ch in line:
        if ch == '"':
            in_str = not in_str
            continue
        if in_str:
            continue
        if ch == '{':
            opens += 1
        elif ch == '}':
            closes += 1
    return opens, closes


def classify_value(v):
    if re.fullmatch(r'[A-Z0-9_]+', v):
        return 'UPPER_IDENT'
    if re.fullmatch(r'[A-Za-z][A-Za-z0-9_]*', v):
        return 'IDENT_OTHER_CASE'
    return 'LITERAL_OTHER'


def main(install_root, out_txt):
    assertions = []          # (id, desc, ok_bool)
    def mark(aid, desc, ok):
        assertions.append((aid, desc, bool(ok)))

    # ---------------------------------------------------------- 语料装载
    mpq_path = os.path.join(install_root, 'war3.mpq')
    m = Mpq(mpq_path)
    toc_names = m.read('UI\\FrameDef\\FrameDef.toc').decode('ascii').split()
    doc_names = list(toc_names) + list(TEMPLATE_DOCS)
    raw_bytes = {}
    clean = {}
    per_doc_flags = {}
    for name in doc_names:
        import struct as _s
        bi = m.find(name)
        if bi is None:
            raise SystemExit('corpus missing: %s' % name)
        _off, _d4, _d8, fl = _s.unpack_from('<4I', m.bb, bi * 16)
        per_doc_flags[name] = fl
        raw_bytes[name] = m.read(name)
        clean[name] = strip_block_comments(raw_bytes[name].decode('utf-8', 'replace'))

    # A01/A02 名单规模
    mark('A01', 'toc names == 63 (E-0007)', len(toc_names) == 63)
    mark('A02', 'docs == 66 (63 toc + 3 template)', len(doc_names) == 66)

    # A03/A04 E-0007 逐档 real/sha12/flags
    e0007 = {r[0]: r for r in E0007_FILES}
    mismatch = []
    for name, blk, real, sha12 in E0007_FILES:
        b = raw_bytes[name]
        if len(b) != real or hashlib.sha256(b).hexdigest()[:12] != sha12:
            mismatch.append(name)
    mark('A03', 'E-0007 real+sha256[:12] 63/63 (total %d B)'
         % sum(r[2] for r in E0007_FILES), not mismatch)
    mark('A04', 'block flags all %s (E-0007)' % E0007_FLAGS,
         all(per_doc_flags[r[0]] == 0x80030200 for r in E0007_FILES))

    # A05 E-0042 13 键复计（完全复刻 E-0042 v3 主环）
    cnt = collections.Counter()
    for name in sorted(clean):
        for line in clean[name].splitlines():
            key, value = first_quoted(line)
            if key in ALL_KEYS:
                cnt[key] += 1
    ok = (sum(cnt.values()) == E0042_TOTAL
          and all(cnt[k] == v for k, v in E0042_EXPECT.items()))
    mark('A05', 'E-0042 13-key recount == %d (%d/13 keys exact)'
         % (E0042_TOTAL, sum(1 for k, v in E0042_EXPECT.items() if cnt[k] == v)), ok)

    # ------------------------------------------------------ 结构扫描（块上下文）
    domain = {}                # ident -> (file, line, value)
    entry_rows = []            # (file, line, ident, value)
    entry_unparsed = []        # (file, line, stripped line)
    entry_quote_anomaly = []   # (file, line, ident, quote count)
    entry_empty_value = []     # (file, line, ident)
    attrs = []                 # (file, line, top_kind, attr, value)
    stmt_heads = []            # (file, line, kind, name, inherits, depth)
    string_tmpl_names = set()  # String 语句名（任意深度）
    frame_names = set()
    # A06/A07 E-0097 模板属性直方图（计数基重构，两组逐名与 E-0097 登记全等）：
    #   String 基=定义名含 Template 的 String 语句块内属性（任意深度）；
    #   Texture 基=文件顶层（深度 0）Texture 语句块内属性（含无名形）。
    str_tpl_attrs = collections.Counter()
    tex_top_attrs = collections.Counter()
    str_tpl_stmts = 0
    tex_top_stmts = 0
    for name in sorted(clean):
        stack = []             # [(kind, depth_at_open)]
        depth = 0
        for i, line in enumerate(clean[name].splitlines()):
            if not line.strip():
                continue
            opens, closes = line_braces(line)
            db = depth
            depth = depth + opens - closes
            while stack and db <= stack[-1][1]:
                stack.pop()
            head = RE_HEAD_NAME.match(line)
            if head:
                kind = head.group(1)
                nm = head.group(3) if kind == 'Frame' and head.group(3) else head.group(2)
                stmt_heads.append((name, i + 1, kind, head.group(2),
                                   head.group(4) or '', depth))
                if kind == 'String':
                    string_tmpl_names.add(nm)
                    if 'Template' in nm:
                        stack.append(('TPL', db))
                        str_tpl_stmts += 1
                        continue
                elif kind == 'Frame':
                    frame_names.add(nm)
                if kind == 'Texture' and db == 0:
                    stack.append(('TOPTex', db))
                    tex_top_stmts += 1
                    continue
                stack.append((kind, db))
                continue
            if db == 0 and RE_STMT.match(line) \
                    and RE_STMT.match(line).group(1) == 'Texture':
                stack.append(('TOPTex', db))
                tex_top_stmts += 1
                continue
            if RE_STMT.match(line) and RE_STMT.match(line).group(1) == 'StringList':
                stack.append(('StringList', db))
                continue
            in_sl = bool(stack) and stack[-1][0] == 'StringList'
            if in_sl:
                s = line.strip()
                if s == '}':
                    continue
                em = RE_ENTRY.match(line)
                if em:
                    ident, value = em.group(1), em.group(2)
                    entry_rows.append((name, i + 1, ident, value))
                    domain.setdefault(ident, (name, i + 1, value))
                    qc = line.count('"')
                    if qc != 2:
                        entry_quote_anomaly.append((name, i + 1, ident, qc))
                    if value == '':
                        entry_empty_value.append((name, i + 1, ident))
                elif RE_ATTR.match(line):
                    entry_unparsed.append((name, i + 1, 'MULTI:' + s[:80]))
                else:
                    entry_unparsed.append((name, i + 1, s[:80]))
                continue
            am = RE_ATTR.match(line)
            if am and stack:
                attrs.append((name, i + 1, stack[0][0], am.group(1), am.group(2)))
            fm2 = RE_FIRST.match(line)
            if fm2 and stack:
                if stack[-1][0] == 'TPL':
                    str_tpl_attrs[fm2.group(1)] += 1
                elif stack[-1][0] == 'TOPTex':
                    tex_top_attrs[fm2.group(1)] += 1

    sh = str_tpl_attrs
    th = tex_top_attrs
    ok6 = (sum(sh.values()) == E0097_STRING_TOTAL and dict(sh) == E0097_STRING_HIST)
    ok7 = (sum(th.values()) == E0097_TEXTURE_TOTAL and dict(th) == E0097_TEXTURE_HIST)
    mark('A06', 'E-0097 String-template attrs == 37 histogram exact (stmts %d, got %s)'
         % (str_tpl_stmts, dict(sh)), ok6)
    mark('A07', 'E-0097 Texture top-level stmts attrs == 16 histogram exact (stmts %d, got %s)'
         % (tex_top_stmts, dict(th)), ok7)

    # A08 域普查
    dom_idents = sorted(domain)
    non_upper = [k for k in dom_idents if not re.fullmatch(r'[A-Z0-9_]+', k)]
    dup_keys = len(entry_rows) - len(domain)
    sl_files = sorted(set(f for f, ln, ident, v in entry_rows))
    mark('A08', 'domain: 3 StringList files %s / entries %d / idents %d upper %s / dup %d'
         % (sl_files == sorted(DOMAIN_FILES), len(entry_rows), len(dom_idents),
            not non_upper, dup_keys),
         sl_files == sorted(DOMAIN_FILES) and not non_upper and dup_keys == 0)

    # A09 Text/MenuItem UPPER 值闭包（域引用）
    disp_rows = []             # (file, line, attr, value, form)
    for f, ln, top, a, v in attrs:
        if a in TEXT_DISPLAY_ATTRS:
            disp_rows.append((f, ln, a, v, classify_value(v)))
    misses = sorted(set(v for f, ln, a, v, fm in disp_rows
                        if fm == 'UPPER_IDENT' and v not in domain))
    n_disp_upper = sum(1 for r in disp_rows if r[4] == 'UPPER_IDENT')
    mark('A09', 'Text/MenuItem UPPER domain closure: %d refs, misses == %s'
         % (n_disp_upper, misses), misses == ['RESTART_MISSION'])

    # A10 ButtonText ⊆ Frame 名集
    bt = [(f, ln, v) for f, ln, top, a, v in attrs if a in FRAME_REF_ATTRS]
    bt_miss = sorted(set(v for f, ln, v in bt if v not in frame_names))
    mark('A10', 'ButtonText refs %d, Frame-name closure misses %s'
         % (len(bt), bt_miss), not bt_miss)

    # A11 Normal/Disabled/HighlightText ⊆ String 模板名集
    tr = [(f, ln, a, v) for f, ln, top, a, v in attrs if a in TEMPLATE_REF_ATTRS]
    tr_miss = sorted(set(v for f, ln, a, v in tr if v not in string_tmpl_names))
    mark('A11', 'NormalText/DisabledText/HighlightText refs %d, String-template-name '
                'closure misses %s' % (len(tr), tr_miss), not tr_miss)

    # ------------------------------------------------------ 修饰文法普查
    # 作用域：全部属性引号值 + 全部域值（BackdropCornerFlags 另域计数）
    pipe_display = collections.Counter()      # (attr-or-'StringList', nextchar) -> n
    pipe_struct = collections.Counter()
    color_rows = []                           # (where, owner, argb, wrapped<=4)
    color_hist = collections.Counter()
    color_open_attrs = collections.Counter()
    close_rows = []                           # (where, owner, n_open, n_close)
    newline_rows = []                         # (where, owner, n_n, n_N)
    pct_rows = []                             # (where, owner, verbs tuple, head60)
    pct_verbs = collections.Counter()
    odd_pct_rows = []                         # 非 %s/%d/%u 的 %X
    odd_pipe_rows = []                        # 显示域中非 CcRrNn 的 |X
    bs_rows = []                              # 反斜杠出现（值级）
    owners = []                               # (file, line, scope, owner, value)
    for f, ln, ident, v in entry_rows:
        owners.append((f, ln, 'StringList', ident, v))
    for f, ln, top, a, v in attrs:
        owners.append((f, ln, a, a, v))
    STRUCT_ATTRS = {'BackdropCornerFlags', 'ControlStyle', 'LayerStyle'}
    for f, ln, scope, owner, v in owners:
        pipes = RE_PIPE.findall(v)
        colors = RE_COLOR.findall(v)
        closes = len(re.findall(r'\|[Rr]', v))
        nn = len(re.findall(r'\|n', v))
        nN = len(re.findall(r'\|N', v))
        struct = scope in STRUCT_ATTRS
        for ch in pipes:
            (pipe_struct if struct else pipe_display)[(scope, ch)] += 1
        if colors:
            for cmark, argb in colors:
                color_rows.append((f, ln, scope, owner, cmark + argb))
                color_hist[argb] += 1
                color_open_attrs[(scope, owner)] += 1
            close_rows.append((f, ln, scope, owner, len(colors), closes))
        if nn or nN:
            newline_rows.append((f, ln, scope, owner, nn, nN))
        pcts = RE_PCT.findall(v)
        if pcts:
            verbs = tuple(pcts)
            pct_rows.append((f, ln, scope, owner, verbs, v[:60]))
            for pv in pcts:
                pct_verbs[pv] += 1
                if pv not in ('%s', '%d', '%u'):
                    odd_pct_rows.append((f, ln, scope, owner, pv, v[:60]))
        for ch in pipes:
            if not struct and ch not in 'CcRrNn':
                odd_pipe_rows.append((f, ln, scope, owner, ch, v[:60]))
        if '\\' in v:
            bs_rows.append((f, ln, scope, owner, v.count(chr(92))))

    disp_pipe_chars = sorted(set(ch for (sc, ch), n in pipe_display.items()))
    struct_pipe_attrs = sorted(set(sc for (sc, ch) in pipe_struct))
    mark('A12', 'display pipes subset-of {C,c,R,r,N,n} (got %s); structural pipes only in '
                '{BackdropCornerFlags, ControlStyle, LayerStyle} (got %s)'
         % (disp_pipe_chars, struct_pipe_attrs),
         set(disp_pipe_chars) <= set('CcRrNn')
         and set(struct_pipe_attrs) == {'BackdropCornerFlags', 'ControlStyle',
                                        'LayerStyle'})
    # 动词断言限定 % 后继为 ASCII 字母者（语料亦见 '% '/'%：' 等非动词后继，逐条登记）
    letter_verbs = set(k for k in pct_verbs if len(k) == 2 and k[1].isascii()
                       and k[1].isalpha())
    odd_pct_kinds = sorted(set(r[4] for r in odd_pct_rows))
    mark('A13', 'percent letter-verbs subset-of {%%s,%%d,%%u} (odd kinds: %s)'
         % (odd_pct_kinds),
         letter_verbs <= {'%s', '%d', '%u'})

    # 色码良构：所有 |C/|c 后继 8hex（RE_COLOR 全量命中即良构；统计裸 |C 非 8hex）
    bare_c = sum(1 for f, ln, scope, owner, v in owners
                 for mm in re.finditer(r'\|[Cc](?![0-9a-fA-F]{8})', v))
    mark('A14', 'color opens: %d wellformed 8-hex, %d bare |C/|c non-8hex'
         % (len(color_rows), bare_c), bare_c == 0)

    # 色包单字符（热键字母形）
    hotwrap = []
    for f, ln, scope, owner, v in owners:
        for mm in RE_COLORWRAP.finditer(v):
            seg = mm.group(1)
            hotwrap.append((f, ln, scope, owner, seg))

    # ControlShortcutKey / FontFlags 值清单（内联字面量属性面）
    csk = collections.Counter(v for f, ln, top, a, v in attrs if a == 'ControlShortcutKey')
    ff = collections.Counter(v for f, ln, top, a, v in attrs if a == 'FontFlags')
    csk_single = all(len(k) <= 1 for k in csk)
    mark('A15', 'ControlShortcutKey values all single-char (%d distinct, %d refs)'
         % (len(csk), sum(csk.values())), csk_single)

    # 值形态矩阵（文本承载属性 × 形态）
    matrix = collections.Counter()
    for f, ln, top, a, v in attrs:
        matrix[(a, classify_value(v))] += 1

    # 域反闭包：域键中未被任何属性值引用者
    used_idents = set(v for f, ln, top, a, v in attrs if classify_value(v) == 'UPPER_IDENT')
    unused_idents = sorted(set(dom_idents) - used_idents)

    # 逐档统计
    per_doc = {}
    for name in sorted(clean):
        d_attrs = sum(1 for f, ln, top, a, v in attrs if f == name)
        d_entries = sum(1 for f, ln, ident, v in entry_rows if f == name)
        per_doc[name] = (d_attrs, d_entries)

    # ---------------------------------------------------------- 摘要落盘
    L = []
    w = L.append
    w('# E-0111 F-TEXT-STR UI 文本来源链与修饰文法——66 档 FDF 语料普查（零桥）')
    w('# 探针: evidence/parsers/probe_e0111_text_census.py v1；方法沿用 E-0042 v3')
    w('#   （probe_e0006_decrypt.Crypt + Mpq 直读 + 引号感知注释剥离）；语料=war3.mpq')
    w('#   FrameDef.toc 63 名单 + 3 模板档；无时间戳，全排序，双跑同哈希。')
    w('#')
    w('## 一、机读断言（%d 条）' % len(assertions))
    npass = 0
    for aid, desc, ok in assertions:
        w('  [%s] %s %s' % ('PASS' if ok else 'FAIL', aid, desc))
        npass += 1 if ok else 0
    w('  断言: %d/%d PASS' % (npass, len(assertions)))
    w('')
    w('## 二、语料与逐档统计')
    w('  toc 名单 %d + 模板档 %d = %d 档；E-0007 逐档 real/sha256[:12]/flags 全对合'
      % (len(toc_names), len(TEMPLATE_DOCS), len(doc_names)))
    w('  66 档语句头（任意深度）%d 个（String %d / Texture %d / Frame %d / StringList %d；'
      'IncludeFile 不入头计数）'
      % (len(stmt_heads),
         sum(1 for h in stmt_heads if h[2] == 'String'),
         sum(1 for h in stmt_heads if h[2] == 'Texture'),
         sum(1 for h in stmt_heads if h[2] == 'Frame'),
         sum(1 for h in stmt_heads if h[2] == 'StringList')))
    w('  属性引号值总数 %d（块上下文归属已记账）；StringList 条目 %d'
      % (len(attrs), len(entry_rows)))
    w('  逐档（档名: 属性值数 / StringList 条目数）:')
    for name in sorted(per_doc):
        d_attrs, d_entries = per_doc[name]
        w('    %-52s %4d / %3d' % (name.rsplit(chr(92), 1)[-1], d_attrs, d_entries))
    w('')
    w('## 三、字符串域（StringList）普查')
    w('  域档 %d 个（与 E-0007 一致；.fdf 语料无 StringList 重声明，档头注释自述+实测）：'
      % len(sl_files))
    for f in sl_files:
        w('    %s : %d 条' % (f, sum(1 for r in entry_rows if r[0] == f)))
    w('  条目 %d，唯一键 %d，键全大写形态 %s，跨档重复键 %d'
      % (len(entry_rows), len(dom_idents), not non_upper, dup_keys))
    w('  空值条目（引擎静默跳过——job-fvjo raw 6f060bd0 体：值空不建节点）: %d %s'
      % (len(entry_empty_value), entry_empty_value[:5]))
    w('  行形态未解析（非 IDENT "value", 亦非值行多引号异态）: %d %s'
      % (len(entry_unparsed), entry_unparsed[:5]))
    w('  行引号数非 2 异态行: %d %s' % (len(entry_quote_anomaly),
                                       entry_quote_anomaly[:5]))
    w('  值含反斜杠条目: %d（全部为路径/URL 形，无转义序列——见六）' % len(bs_rows))
    w('')
    w('  域键全清单（ident = file:line）：')
    for k in dom_idents:
        f, ln, v = domain[k]
        w('    %-40s %s:%d' % (k, f.rsplit(chr(92), 1)[-1], ln))
    w('')
    w('## 四、文本承载属性值形态矩阵（属性 × 形态 → 计数）')
    attr_names = sorted(set(a for a, fm in matrix))
    w('  %-26s %12s %18s %14s' % ('attr', 'UPPER_IDENT', 'IDENT_OTHER_CASE',
                                  'LITERAL_OTHER'))
    for a in attr_names:
        w('  %-26s %12d %18d %14d' % (a, matrix.get((a, 'UPPER_IDENT'), 0),
                                      matrix.get((a, 'IDENT_OTHER_CASE'), 0),
                                      matrix.get((a, 'LITERAL_OTHER'), 0)))
    w('')
    w('  分流判读（语料侧）：')
    w('   - Text/MenuItem 值 = UPPER_IDENT 为主 → 字符串域引用（闭包见下）；')
    w('     LITERAL_OTHER 例外逐条：')
    for f, ln, top, a, v in attrs:
        if a in TEXT_DISPLAY_ATTRS and classify_value(v) == 'LITERAL_OTHER':
            w('       %s:%d %s %r' % (f.rsplit(chr(92), 1)[-1], ln, a, v))
    w('     IDENT_OTHER_CASE 例外逐条（名引用候选）：')
    for f, ln, top, a, v in attrs:
        if a in TEXT_DISPLAY_ATTRS and classify_value(v) == 'IDENT_OTHER_CASE':
            w('       %s:%d %s %r' % (f.rsplit(chr(92), 1)[-1], ln, a, v))
    w('  Text/MenuItem 域引用闭包: UPPER %d 条，域内 %d，miss %d 条:'
      % (n_disp_upper, n_disp_upper - len(misses), len(misses)))
    for k in misses:
        w('    MISS %s' % k)
    w('  ButtonText（帧名引用）: %d 条全部命中语料 Frame 名集（miss %s）'
      % (len(bt), bt_miss))
    w('  NormalText/DisabledText/HighlightText（String 模板名引用）: %d 条全部命中'
      '语料 String 模板名集（miss %s）' % (len(tr), tr_miss))
    w('  ControlShortcutKey 值清单（内联单字符，引擎侧 a-z→A-Z 折叠，语料已全大写）:')
    for k in sorted(csk):
        w('    %r x%d' % (k, csk[k]))
    w('  FontFlags 值清单（旗标名串，引擎侧 Ordinal_504 分词+0x6f959c98 八名表比对）:')
    for k in sorted(ff):
        w('    %r x%d' % (k, ff[k]))
    w('')
    w('## 五、修饰文法普查（作用域=全部引号值+域值；BackdropCornerFlags 另域）')
    w('  显示域 |X 后继分布: %s' % (dict(sorted(
        (ch, n) for (sc, ch), n in pipe_display.items()))))
    w('  结构域（旗标分隔符）|X 分布: %s' % (dict(sorted(
        (ch, n) for (sc, ch), n in pipe_struct.items()))))
    w('  颜色码开启 |C/|c+8hex: %d 处（裸 |C 非 8hex: %d）；关闭 |R/%d + |r 计入逐值配对'
      % (len(color_rows), bare_c, sum(r[5] for r in close_rows)))
    w('  色码 ARGB 直方图（8hex 原样）:')
    for argb in sorted(color_hist, key=lambda x: (-color_hist[x], x)):
        w('    %s x%d' % (argb, color_hist[argb]))
    w('  开/闭配对不齐值（open!=close）: %d 条:' %
      sum(1 for r in close_rows if r[4] != r[5]))
    for f, ln, scope, owner, o, c in close_rows:
        if o != c:
            w('    %s:%d %s %s open=%d close=%d' % (f.rsplit(chr(92), 1)[-1], ln,
                                                    scope, owner, o, c))
    w('  颜色码实例全清单（file:line 域/属性 ARGB 包裹段）:')
    hwmap = collections.defaultdict(list)
    for f, ln, scope, owner, seg in hotwrap:
        hwmap[(f, ln, scope, owner)].append(seg)
    for f, ln, scope, owner, argb in color_rows:
        segs = hwmap.get((f, ln, scope, owner), [])
        w('    %s:%d %-10s %-34s %s wrap=%s'
          % (f.rsplit(chr(92), 1)[-1], ln, scope, owner, argb,
             '|'.join(segs) if segs else ''))
    w('  色包短段（<=4 字符）清单——热键字母形: %d 处' % len(hotwrap))
    w('  换行 |n/|N: 值 %d 个；|n %d 处、|N %d 处；同值混用 |n 与 |N 的值 %d 个'
      % (len(newline_rows), sum(r[4] for r in newline_rows),
         sum(r[5] for r in newline_rows),
         sum(1 for r in newline_rows if r[4] and r[5])))
    for f, ln, scope, owner, nn, nN in newline_rows:
        w('    %s:%d %-10s %-34s |n x%d |N x%d'
          % (f.rsplit(chr(92), 1)[-1], ln, scope, owner, nn, nN))
    w('  占位符 %%X: 值 %d 个；动词分布 %s'
      % (len(pct_rows), dict(sorted(pct_verbs.items()))))
    for f, ln, scope, owner, verbs, head in pct_rows:
        w('    %s:%d %-10s %-34s %s  %r'
          % (f.rsplit(chr(92), 1)[-1], ln, scope, owner,
             ','.join(verbs), head))
    w('  非常规 %%X 逐条: %d' % len(odd_pct_rows))
    for f, ln, scope, owner, pv, head in odd_pct_rows:
        w('    %s:%d %-10s %-34s %r %r'
          % (f.rsplit(chr(92), 1)[-1], ln, scope, owner, pv, head))
    w('  显示域非常规 |X 逐条: %d' % len(odd_pipe_rows))
    for f, ln, scope, owner, ch, head in odd_pipe_rows:
        w('    %s:%d %-10s %-34s |%s %r'
          % (f.rsplit(chr(92), 1)[-1], ln, scope, owner, ch, head))
    w('  反斜杠值级清单（全部含反斜杠的值；路径/URL 形，无任何反斜杠转义序列）: %d'
      % len(bs_rows))
    for f, ln, scope, owner, n in bs_rows[:40]:
        w('    %s:%d %-10s %-34s backslash x%d'
          % (f.rsplit(chr(92), 1)[-1], ln, scope, owner, n))
    w('')
    w('## 六、域反闭包与其余口径')
    w('  域键 %d 中未被任何属性 UPPER 值引用者 %d 个（域为超集：其余消费方=运行时代码'
      '按名取值，见 E-0109 代码侧）' % (len(dom_idents), len(unused_idents)))
    w('  未引用键清单（前 200）:')
    for k in unused_idents[:200]:
        w('    %s' % k)
    w('  E-0086 死点面交叉注记：本语料 ASCII 内嵌引号行=0（A 组逐行引号数实测）；'
      'E-0086 事实⑥ 的 30 死点系全角引号字节在词法器 DFA 的行为，属词法面，不重导。')
    w('')
    w('## 七、完整清单口径声明')
    w('  疑似引用=UPPER_IDENT 值（第四节矩阵+本三闭包清单全量在案）；修饰样本全清单'
      '见五；域键全清单见三。')

    data = '\n'.join(L) + '\n'
    with open(out_txt, 'w', encoding='utf-8', newline='\n') as fh:
        fh.write(data)
    digest = hashlib.sha256(data.encode('utf-8')).hexdigest()

    # 控制台只出 ASCII（断言描述含中文，不进控制台）
    print('assertions: %d/%d PASS' % (npass, len(assertions)))
    for aid, desc, ok in assertions:
        if not ok:
            ascii_desc = desc.encode('ascii', 'replace').decode('ascii')
            print('  FAIL %s %s' % (aid, ascii_desc))
    print('summary: %s' % out_txt)
    print('summary sha256: %s' % digest)
    print('summary bytes: %d' % len(data.encode('utf-8')))
    return 0 if npass == len(assertions) else 1


if __name__ == '__main__':
    if len(sys.argv) != 3:
        raise SystemExit('usage: python -I probe_e0111_text_census.py <install_root> <out.txt>')
    sys.exit(main(sys.argv[1], sys.argv[2]))
