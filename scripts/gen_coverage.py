"""把 probe 输出 + src/api 的路径→方法映射合并成 docs/coverage.md。"""
import json
import re
from pathlib import Path

ROOT = Path(r"D:\workspace\rust\jx3api-rs")
PROBE = ROOT / "target" / "probe.md"


def path_to_method() -> dict[str, str]:
    """扫描 src/api/*.rs：`pub async fn NAME` 之后最近的路径字面量即该方法的路径。"""
    mapping: dict[str, str] = {}
    for file in (ROOT / "src" / "api").glob("*.rs"):
        text = file.read_text(encoding="utf-8")
        for match in re.finditer(r'pub async fn (\w+)[^{]*\{(.*?)\n    \}', text, re.S):
            name, body = match.group(1), match.group(2)
            path = re.search(r'"(/[a-z0-9/_]+)"', body)
            if path:
                mapping.setdefault(path.group(1), f"`{name}`")
    return mapping


def main() -> None:
    methods = path_to_method()

    rows = []
    for line in PROBE.read_text(encoding="utf-8").splitlines():
        if not line.startswith("| `/"):
            continue
        cells = [c.strip() for c in line.strip("|").split("|")]
        path = cells[0].strip("`")
        tier, status, envelope, note = cells[1], cells[2], cells[3], cells[4]
        rows.append((path, tier, status, envelope, note))

    ok = sum(1 for r in rows if "✅" in r[2])
    dead = [r for r in rows if "Not Found" in r[4]]
    unverified = sum(1 for r in rows if "未探测" in r[2])

    out: list[str] = []
    out.append("# 接口覆盖矩阵")
    out.append("")
    out.append("> 本文件由 `cargo run --example probe -- --markdown` 的实测结果 + `src/api` 的")
    out.append("> 路径映射生成，记录 **2026-11-29** 对 `https://www.jx3api.com` 的实测状态。")
    out.append(">")
    out.append("> 信封：当前线上全部为 **v1**（`{\"status\":200,\"detail\":…}`）；SDK 同时兼容")
    out.append("> 历史 v2（`{\"code\",\"msg\",\"data\",\"time\"}`），见 `docs/CONTRIBUTIONS.md` §0.2。")
    out.append("")
    out.append("## 摘要")
    out.append("")
    out.append("| 指标 | 数量 |")
    out.append("| --- | ---: |")
    out.append(f"| 上游路径总数 | {len(rows)} |")
    out.append(f"| 免费档实测成功 ✅ | {ok} |")
    out.append(f"| 因缺令牌 / 缺参数未探测 | {unverified} |")
    out.append(f"| 已下线（路由级 404 `Not Found`） | {len(dead)} |")
    out.append("")
    out.append("> 判定「已下线」的方法：业务错误会返回中文描述（如「未收录」「心法名称不正确」），")
    out.append("> 而路由级 404 的 `detail` 固定是英文 `Not Found`。")
    out.append("")
    out.append("## 主表")
    out.append("")
    out.append("| 上游路径 | 方法 | 档位 | SDK 方法 | 状态 | 备注 |")
    out.append("| --- | --- | --- | --- | --- | --- |")
    for path, tier, status, _envelope, note in rows:
        method = "GET"
        sdk = methods.get(path, "—（未封装）")
        note_cell = note.replace("|", "\\|")
        out.append(f"| `{path}` | {method} | {tier} | {sdk} | {status} | {note_cell} |")
    out.append("")

    if dead:
        out.append("## 已下线 / 路由不存在")
        out.append("")
        out.append("下列路径返回 `{\"status\":404,\"detail\":\"Not Found\"}`（HTTP 200，但业务码 404）：")
        out.append("")
        for path, _tier, _status, _env, _note in dead:
            out.append(f"- `{path}`")
        out.append("")
        out.append("SDK 暂时保留对应方法（服务端可能恢复），下游请勿依赖；确认永久下线后可移除。")
        out.append("")

    out.append("## 未复验的部分")
    out.append("")
    out.append("VIP1 / VIP2 路径需要站点令牌，本次未消耗额度。它们的状态来自规范快照 + 静态核对，")
    out.append("升级令牌或在 CI 里配置 `JX3API_TOKEN` 后可用下面命令补齐：")
    out.append("")
    out.append("```bash")
    out.append("cargo run --example probe -- --all --markdown")
    out.append("```")
    out.append("")

    (ROOT / "docs" / "coverage.md").write_text("\n".join(out), encoding="utf-8")
    print(f"docs/coverage.md 已生成：{len(rows)} 行，成功 {ok}，未探测 {unverified}，下线 {len(dead)}")


if __name__ == "__main__":
    main()