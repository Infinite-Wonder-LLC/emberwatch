"""Extract unmodified Python functions for the read-only source viewer."""

import ast
import json
from pathlib import Path

path = Path(__file__).with_name("frostlight.py")
source = path.read_text(encoding="utf-8")
guide = {
    node.name: {"line": node.lineno, "code": ast.get_source_segment(source, node)}
    for node in ast.parse(source).body
    if isinstance(node, ast.FunctionDef) and node.name not in {"point", "project"}
}
(path.parents[1] / "docs" / "guide.json").write_bytes(
    json.dumps(guide, indent=2, ensure_ascii=False).encode()
)
