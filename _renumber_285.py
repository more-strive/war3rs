import io
import subprocess


def run(*a):
    return subprocess.run(a, capture_output=True, text=True, encoding="utf-8", errors="replace")


# 1) 文件改名 e0284.md→e0285.md
r = run("git", "mv", "docs/evidence/e0284.md", "docs/evidence/e0285.md")
assert r.returncode == 0, r.stderr

# 2) 内容重编 E-0284→E-0285（保留 e0283 前缀文件名/job 名）
files = [
    "docs/evidence/e0285.md",
    "docs/EVIDENCE.md",
    "docs/TRACKS.md",
    "evidence/parsers/probe_e0283_render_writers.py",
    "evidence/summaries/e0283-render-writers.txt",
    ".zcode/plans/menu-parity-ledger.md",
]
for f in files:
    s = io.open(f, encoding="utf-8").read()
    s = s.replace("E-0284", "E-0285").replace(
        "[e0284.md](evidence/e0284.md)", "[e0285.md](evidence/e0285.md)"
    )
    io.open(f, "w", encoding="utf-8", newline="").write(s)
    print("renumbered", f)

# 3) e0285.md 号位注记追加二度让号实录
s = io.open("docs/evidence/e0285.md", encoding="utf-8").read()
old = "- 号位注记：**让号实录 E-0283→E-0284**（认领落库后他窗重整 main，音频旗标班同名在先——按存活 main 先提交保号让号；jobs/raw 文件名循 E-0120 让号先例保留 e0283 前缀）；"
assert s.count(old) == 1
s = s.replace(
    old,
    "- 号位注记：**两度让号实录 E-0283→E-0284→E-0285**（首让=认领落库后他窗重整 main 音频旗标班同名在先；二让=E-0284 重编待落时运动链 G 清单班 41d8ee10 又先落——两度按存活 main 先提交保号让号；jobs/raw 文件名循 E-0120 让号先例保留 e0283 前缀）；",
    1,
)
io.open("docs/evidence/e0285.md", "w", encoding="utf-8", newline="").write(s)
print("detail renumber-note updated")

# 4) 概要（summary）重生成（内容已重编，重跑保证一致）
r = run("python", "-X", "utf8", "-I", "evidence/parsers/probe_e0283_render_writers.py")
assert "14/14 PASS" in r.stdout, r.stdout + r.stderr
io.open("evidence/summaries/e0283-render-writers.txt", "w", encoding="utf-8", newline="").write(
    r.stdout
)
print("summary regenerated")
