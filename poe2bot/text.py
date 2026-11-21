"""Helpers for fitting text into Discord messages."""
from __future__ import annotations

WRAP = 500  # wrap long comma-separated lines at about this length


def units(s: str) -> int:
    """Length as Discord counts it (UTF-16 code units)."""
    return len(s.encode("utf-16-le")) // 2


def wrap_items(prefix: str, cont_prefix: str, items: list[str], width: int = WRAP) -> list[str]:
    """Join items with ', ' after prefix; start a new line (with cont_prefix) instead of exceeding width."""
    out, cur, fresh = [], prefix, True
    for item in items:
        piece = item if fresh else ", " + item
        if not fresh and units(cur + piece) > width:
            out.append(cur)
            cur, fresh = cont_prefix + item, False
        else:
            cur, fresh = cur + piece, False
    out.append(cur)
    return out


def split_messages(lines: list[str], limit: int = 2000) -> list[str]:
    """Pack lines into messages of at most `limit` units, splitting only between lines."""
    chunks: list[str] = []
    buf: list[str] = []
    size = 0
    for ln in lines:
        line = ln
        while units(line) > limit:  # a single absurdly long line is truncated rather than breaking the split
            line = line[:-1]
        extra = units(line) + (1 if buf else 0)
        if buf and size + extra > limit:
            chunks.append("\n".join(buf).strip("\n"))
            buf, size = [], 0
            extra = units(line)
        if not buf and line == "":
            continue
        buf.append(line)
        size += extra
    if buf:
        chunks.append("\n".join(buf).strip("\n"))
    return chunks
