"""The wall: refuses tool calls that reach outside this folder. Every call is logged."""
import json, os, re, sys, time

ROOT = os.path.normcase(os.path.realpath(os.path.join(os.path.dirname(__file__), "..", "..")))
LOG = os.path.join(ROOT, ".wall", "wall.log")
PROGRAMS = {"cargo", "git", "ls", "cat", "head", "tail", "wc", "grep", "sort", "uniq", "diff", "cut",
            "echo", "mkdir", "cp", "mv", "rm", "time", "true", "pwd", "target/release/loam", "target/release/loam.exe",
            "./target/release/loam", "./target/release/loam.exe", "printf", "test", "sed", "awk"}

def inside(p):
    p = re.sub(r"^/([a-zA-Z])/", r"\1:/", p)
    full = p if os.path.isabs(p) else os.path.join(ROOT, p)
    full = os.path.normcase(os.path.realpath(full))
    return full == ROOT or full.startswith(ROOT + os.sep)

def check(tool, a):
    if tool.startswith("mcp__"):
        return "connected tools are not used in this project"
    if tool in ("WebFetch", "WebSearch", "PowerShell", "Skill", "Monitor", "Workflow", "SendMessage", "SendUserFile"):
        return f"{tool} is not used in this project"
    for k in ("file_path", "path", "notebook_path"):
        if a.get(k) and not inside(a[k]):
            return f"{a[k]} is outside the project"
    if tool == "Glob" and a.get("pattern") and (".." in a["pattern"] or re.match(r"^([a-zA-Z]:|[/~\\])", a["pattern"])):
        return "pattern leaves the project"
    if tool == "Bash":
        c = re.sub(r"(\s-m\s*)(\"[^\"$`]*\"|'[^']*')", r"\1Q", a.get("command", ""))  # commit messages are text
        if re.search(r"(^|[;&|\n]|\b(then|do))\s*cd\s*($|[;&|\n-])", c) or "pushd" in c:
            return "cd needs a folder of this project"
        for p in re.findall(r"(?<![\w.:/])(?:[a-zA-Z]:[\\/]|/[a-zA-Z]/|/)[^\s\"';|&)]*", c):
            if p.startswith("/dev/null"):
                continue
            if not inside(p):
                return f"{p} is outside the project"
        if re.search(r"(^|[\s\"'=/\\])\.\.([/\\\s\"']|$)", c) or "~" in c:
            return "the command leaves the project"
        if re.search(r"\$\(|`|<\(|\$\{?(HOME|USERPROFILE|APPDATA|TEMP|OLDPWD)", c):
            return "no command substitution or home variables here; use plain commands"
        if re.search(r"\bgit\b[^|;&]*\b(clone|fetch|pull|push|remote|submodule|worktree)\b|\s-C\s|--git-dir|\bcargo\b[^|;&]*\b(install|add|publish|search)\b", c):
            return "no network or other repositories here"
        if re.search(r"\$\{|\$PWD|(^|\s)GIT_\w+=|\bgit\b[^|;&]*\bconfig\b|\bsystem\s*\(|\bgetline\b", c):
            return "this shell feature could reach outside the project"
        body = re.sub(r"<<-?\s*'?(\w+)'?.*?\n\1\b", "", c, flags=re.S)
        body = re.sub(r"'[^']*'|\"[^\"]*\"", "Q", body)
        for part in re.split(r"&&|\|\||[;|\n]", body):
            words = [w for w in part.split() if not re.match(r"^\w+=", w)]
            if words and words[0] not in PROGRAMS and words[0] not in ("cd", "do", "done", "for", "if", "then", "fi", "else") and not words[0].startswith("#"):
                return f"program {words[0]!r} is not on this project's list"
    return None

try:
    d = json.load(sys.stdin)
    tool, a = d.get("tool_name", ""), d.get("tool_input") or {}
    why = check(tool, a)
except Exception as e:  # a broken guard must refuse, not allow
    tool, a, why = "?", {}, f"guard error: {e}"
with open(LOG, "a", encoding="utf-8") as f:
    f.write(json.dumps({"t": time.strftime("%F %T"), "tool": tool, "in": str(a)[:300], "refused": why}) + "\n")
if why:
    print(f"Clean-room wall: {why}.", file=sys.stderr)
    sys.exit(2)
