"""Extract unmodified Python functions for the read-only source viewer."""

import ast
import json
from pathlib import Path

from starforge import browser_preview

# Every sample seeks the weather clock. Walks begin at the player spawn.
previews = {
    "seasons": browser_preview(4, ("right", 0.63), ("left", 0.63)),
    "daylight": browser_preview(8.5),
    "companion": browser_preview(23),
    "shadows": browser_preview(19, ("right", 0.54), ("up", 0.41)),
    "surface": browser_preview(24, ("down", 0.43), ("right", 0.48)),
    "sparks": browser_preview(
        3,
        ("left", 0.72),
        ("down", 0.43),
        ("right", 1.27),
        ("up", 1.1),
        ("right", 1.12),
    ),
    "garden": browser_preview(29.4),
    "storm": browser_preview(37),
    "autumn": browser_preview(56, ("left", 0.82), ("right", 1.4)),
    "soundtrack": browser_preview(42.6),
}
path = Path(__file__).with_name("frostlight.py")
source = path.read_text(encoding="utf-8")
guide = {
    node.name: {
        "preview": previews[node.name],
        "line": node.lineno,
        "code": ast.get_source_segment(source, node),
    }
    for node in ast.parse(source).body
    if isinstance(node, ast.FunctionDef) and node.name not in {"point", "project"}
}
guide["seasons"]["thaw"] = browser_preview(18.5)
(path.parents[1] / "docs" / "guide.json").write_bytes(
    json.dumps(guide, indent=2, ensure_ascii=False).encode()
)
