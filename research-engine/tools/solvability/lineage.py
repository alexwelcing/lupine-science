"""File lineage helpers: hashes, sha256 sidecars, JSON pointers and row counts.

Rhizo pins locked artifacts with a ``<file>.sha256`` sidecar holding
``<hex>  <repo-relative path>``. A sidecar that matches is what certifies a
locked panel; a missing or mismatched sidecar is reported, never repaired.
"""

from __future__ import annotations

import hashlib
import json
from functools import lru_cache
from pathlib import Path
from typing import Any


def sha256_file(path: Path) -> str:
    digest = hashlib.sha256()
    with path.open("rb") as handle:
        for chunk in iter(lambda: handle.read(1 << 20), b""):
            digest.update(chunk)
    return "sha256:" + digest.hexdigest()


def sidecar_status(path: Path) -> tuple[str, str | None]:
    """Return (verdict, recorded_hash) for ``path``'s ``.sha256`` sidecar.

    verdict is one of ``match``, ``mismatch``, ``absent`` or ``unreadable``.
    """
    sidecar = path.with_name(path.name + ".sha256")
    if not sidecar.is_file():
        return "absent", None
    try:
        text = sidecar.read_text(encoding="utf-8").strip()
    except OSError:
        return "unreadable", None
    if not text:
        return "unreadable", None
    recorded = text.split()[0].lower()
    if recorded.startswith("sha256:"):
        recorded = recorded[len("sha256:") :]
    actual = sha256_file(path)[len("sha256:") :]
    return ("match" if recorded == actual else "mismatch"), "sha256:" + recorded


@lru_cache(maxsize=512)
def _load_json_cached(path_str: str, mtime_ns: int, size: int) -> Any:
    with open(path_str, encoding="utf-8") as handle:
        return json.load(handle)


def load_json(path: Path) -> Any:
    """Load JSON with a small cache keyed on (path, mtime, size)."""
    stat = path.stat()
    return _load_json_cached(str(path), stat.st_mtime_ns, stat.st_size)


def resolve_pointer(document: Any, pointer: str) -> Any:
    """Resolve an RFC 6901 JSON pointer. Raises KeyError when absent."""
    if pointer in ("", "/"):
        return document
    if not pointer.startswith("/"):
        raise KeyError(f"JSON pointer must start with '/': {pointer!r}")
    current = document
    for raw in pointer[1:].split("/"):
        token = raw.replace("~1", "/").replace("~0", "~")
        if isinstance(current, list):
            current = current[int(token)]
        elif isinstance(current, dict):
            current = current[token]
        else:
            raise KeyError(pointer)
    return current


def count_items(path: Path, pointer: str | None = None) -> int:
    """Count rows: JSONL lines, or the length of a JSON array/object at pointer."""
    if path.suffix == ".jsonl":
        with path.open(encoding="utf-8") as handle:
            return sum(1 for line in handle if line.strip())
    document = load_json(path)
    target = resolve_pointer(document, pointer or "")
    if isinstance(target, (list, dict)):
        return len(target)
    raise KeyError(f"{pointer!r} in {path.name} is not an array or object")


def canonical_json_bytes(document: Any) -> bytes:
    """Rhizo's stdlib canonical form (tools/generate_assumptions.py)."""
    return json.dumps(document, sort_keys=True, separators=(",", ":"), ensure_ascii=False).encode(
        "utf-8"
    )


def content_hash(document: Any, drop: str | None = None) -> str:
    """sha256 over the canonical form, optionally without a self-hash field."""
    if drop and isinstance(document, dict):
        document = {k: v for k, v in document.items() if k != drop}
    return "sha256:" + hashlib.sha256(canonical_json_bytes(document)).hexdigest()
