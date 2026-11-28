"""Input roots, their fingerprints, and the engine readiness pre-flight.

The engine reads three kinds of input:

* the **Rhizo** research tree (registry, campaigns, data panels, code
  constants, Lean sources). After the port this is the repository root; in
  the lupine-science staging copy it is an external checkout named by
  ``--rhizo-root`` or ``$LUPINE_RHIZO_ROOT``.
* the **ledger** ontology source (lupine-ledger/content/ontology). Optional:
  without it the engine falls back to Rhizo's locked ontology snapshot.
* optional **extra** roots (for example the historical ``lupine`` monorepo)
  named ``name=path``. A requirement that points into an extra root that was
  not supplied resolves as *unverified*, never as missing.

There are no default local paths (Rhizo AGENTS.md data boundaries): when a
root is not given and cannot be inferred, readiness reports a blocker.
"""

from __future__ import annotations

import fnmatch
import os
import posixpath
import subprocess
from dataclasses import dataclass, field
from pathlib import Path
from typing import Any

ENGINE_ROOT = Path(__file__).resolve().parents[2]
REGISTRY_DIR = ENGINE_ROOT / "data" / "solvability"

RHIZO_MARKERS = ("registry/claims", "campaigns/v1", "data/candidates")
LEDGER_ONTOLOGY = "content/ontology/lupine-ontology.json"
LEDGER_PROVENANCE = "content/ontology/PROVENANCE.sha256"

# The engine's own files, at the paths they have once ported into Rhizo
# (PORTING.md). Globs, directory requirements, the capability test index and
# the gap detectors skip them: the engine must not satisfy a requirement
# with its own code, tests or docs (a must_contain such as "cascade" would
# otherwise match the pattern tables in tools/solvability, and an engine
# fixture naming a function would certify it). Naming one of them with an
# artifact "path" still works.
ENGINE_OWNED: tuple[str, ...] = (
    "tools/solvability/*",
    "data/solvability/*",
    "docs/solvability/*",
    "schemas/solvability-*.v1.schema.json",
    "python/tests/test_solvability_*.py",
)


def engine_owned(rel: str) -> bool:
    """Whether a Rhizo-relative path is one of the engine's own files.

    The path is normalized first, so ``tools/../tools/solvability/x.py`` is
    still recognized.
    """
    norm = posixpath.normpath(rel.replace("\\", "/"))
    return any(fnmatch.fnmatch(norm, pattern) for pattern in ENGINE_OWNED)


def root_flag(root: str) -> str:
    """The command-line flag that supplies a root."""
    if root in ("rhizo", ""):
        return "--rhizo-root <path> (or set LUPINE_RHIZO_ROOT)"
    if root == "ledger":
        return "--ledger-root <path> (or set LUPINE_LEDGER_ROOT)"
    return f"--extra-root {root}=<path>"


def root_flag_marker(root: str) -> str:
    """The part of :func:`root_flag` an authored checkout step must name."""
    if root in ("rhizo", ""):
        return "--rhizo-root"
    if root == "ledger":
        return "--ledger-root"
    return f"--extra-root {root}="


@dataclass
class SourceSet:
    rhizo: Path | None
    ledger: Path | None = None
    extras: dict[str, Path] = field(default_factory=dict)
    registry_dir: Path = REGISTRY_DIR

    def root(self, name: str) -> Path | None:
        if name in ("rhizo", "", None):
            return self.rhizo
        if name == "ledger":
            return self.ledger
        return self.extras.get(name)

    def resolve(self, ref: str, root: str = "rhizo") -> Path | None:
        base = self.root(root)
        if base is None:
            return None
        return base / ref

    def cited_exists(self, ref: str) -> bool:
        """Whether a question's cited source exists ("name:path" names another root).

        A source in a root this run was not given counts as present: its
        absence cannot be shown.
        """
        root, _, rel = ref.partition(":") if ":" in ref.split("/")[0] else ("rhizo", "", ref)
        base = self.root(root)
        return True if base is None else (base / rel).exists()

    def unchecked_roots(self, refs: Any) -> list[str]:
        """Roots named by cited sources ("name:path") that this run was not
        given, so :meth:`cited_exists` could not check them."""
        names = {ref.partition(":")[0] for ref in refs if ":" in ref.split("/")[0]}
        return sorted(name for name in names if self.root(name) is None)

    def display(self, path: Path) -> str:
        """Repo-relative display path; non-Rhizo roots get a ``name:`` prefix."""
        for name, base in (("rhizo", self.rhizo), ("ledger", self.ledger), *self.extras.items()):
            if base is None:
                continue
            try:
                rel = path.resolve().relative_to(base.resolve())
            except ValueError:
                continue
            text = rel.as_posix()
            return text if name == "rhizo" else f"{name}:{text}"
        try:
            return path.resolve().relative_to(ENGINE_ROOT).as_posix()
        except ValueError:
            return path.name

    def redact(self, text: str) -> str:
        """Replace every local root in ``text`` with its display prefix.

        Error strings (an OSError's filename, a traceback) carry absolute
        paths; outputs must stay repo-relative (architecture invariant 5).
        """
        roots: list[tuple[str, str]] = []
        for name, base in (("rhizo", self.rhizo), ("ledger", self.ledger), *self.extras.items()):
            if base is None:
                continue
            prefix = "" if name == "rhizo" else f"{name}:"
            for form in {str(base), str(base.resolve())}:
                roots.append((form.rstrip("/"), prefix))
        for form in {str(ENGINE_ROOT), str(ENGINE_ROOT.resolve())}:
            roots.append((form.rstrip("/"), ""))
        # Longest first, so a root nested inside another is replaced whole.
        for form, prefix in sorted(roots, key=lambda r: -len(r[0])):
            if not form or form == "/":
                continue
            text = text.replace(form + "/", prefix).replace(form, prefix.rstrip(":") or ".")
        return text


def looks_like_rhizo(path: Path) -> bool:
    return all((path / marker).exists() for marker in RHIZO_MARKERS)


def parse_extras(values: list[str] | None) -> dict[str, Path]:
    extras: dict[str, Path] = {}
    raw: list[str] = list(values or [])
    env = os.environ.get("LUPINE_SOLVABILITY_EXTRA_ROOTS", "")
    raw.extend(part for part in env.split(",") if part.strip())
    for item in raw:
        if "=" not in item:
            raise ValueError(f"extra root must be name=path, got {item!r}")
        name, value = item.split("=", 1)
        name = name.strip()
        if name in ("rhizo", "ledger") or not name:
            raise ValueError(f"extra root name {name!r} is reserved or empty")
        extras[name] = Path(value).expanduser()
    return extras


def discover(
    rhizo: str | None = None,
    ledger: str | None = None,
    extras: list[str] | None = None,
    registry_dir: str | None = None,
) -> SourceSet:
    rhizo_path: Path | None = None
    candidate = rhizo or os.environ.get("LUPINE_RHIZO_ROOT")
    if candidate:
        rhizo_path = Path(candidate).expanduser()
    elif looks_like_rhizo(ENGINE_ROOT):
        # Ported layout: the engine lives inside the Rhizo tree.
        rhizo_path = ENGINE_ROOT
    ledger_candidate = ledger or os.environ.get("LUPINE_LEDGER_ROOT")
    ledger_path = Path(ledger_candidate).expanduser() if ledger_candidate else None
    return SourceSet(
        rhizo=rhizo_path,
        ledger=ledger_path,
        extras=parse_extras(extras),
        registry_dir=Path(registry_dir) if registry_dir else REGISTRY_DIR,
    )


def _toplevel(path: Path) -> str | None:
    try:
        out = subprocess.run(
            ["git", "-C", str(path), "rev-parse", "--show-toplevel"],
            check=True,
            capture_output=True,
            text=True,
            timeout=20,
        ).stdout.strip()
    except (OSError, subprocess.SubprocessError):
        return None
    return str(Path(out).resolve()) if out else None


def git_fingerprint(path: Path | None) -> dict[str, Any]:
    """Commit and cleanliness of a checkout, or nulls outside git.

    When the root is the repository that holds the engine itself (the
    ported layout), the report is committed into that same repository, so
    its HEAD and dirty flag change with every regenerate-and-commit cycle.
    The fingerprint is then ``{"commit": null, "dirty": null, "self": true}``:
    the report describes the commit that contains it, and ``report --check``
    stays byte-stable.
    """
    if path is None or not path.exists():
        return {"commit": None, "dirty": None}
    top = _toplevel(path)
    if top is not None and top == _toplevel(ENGINE_ROOT):
        return {"commit": None, "dirty": None, "self": True}
    try:
        commit = subprocess.run(
            ["git", "-C", str(path), "rev-parse", "HEAD"],
            check=True,
            capture_output=True,
            text=True,
            timeout=20,
        ).stdout.strip()
        status = subprocess.run(
            ["git", "-C", str(path), "status", "--porcelain", "--untracked-files=no"],
            check=True,
            capture_output=True,
            text=True,
            timeout=20,
        ).stdout.strip()
    except (OSError, subprocess.SubprocessError):
        return {"commit": None, "dirty": None}
    return {"commit": commit or None, "dirty": bool(status)}


def readiness(sources: SourceSet, catalog_counts: dict[str, int] | None = None) -> dict[str, Any]:
    """Fold the input probes into ready / blockers / unverified.

    Mirrors the answerability readiness fold: a probe that is false is a
    blocker with remediation text; a probe that cannot be evaluated is
    *unverified*, not broken; ``ready`` is simply "no blockers".
    """
    blockers: list[str] = []
    unverified: list[str] = []
    facts: dict[str, Any] = {}

    if sources.rhizo is None:
        blockers.append(
            "No Rhizo root: pass --rhizo-root or set LUPINE_RHIZO_ROOT to a lupine-rhizo checkout."
        )
        facts["rhizo_present"] = False
    elif not looks_like_rhizo(sources.rhizo):
        blockers.append(
            "The Rhizo root does not look like lupine-rhizo (expected "
            + ", ".join(RHIZO_MARKERS)
            + ")."
        )
        facts["rhizo_present"] = False
    else:
        facts["rhizo_present"] = True

    if sources.ledger is None:
        unverified.append(
            "No ledger root: the ontology falls back to Rhizo's locked snapshot "
            "registry/ontology/atlas.v2.json, which predates the 2026-11-11 source edit."
        )
        facts["ledger_present"] = None
    elif not (sources.ledger / LEDGER_ONTOLOGY).is_file():
        blockers.append(f"The ledger root has no {LEDGER_ONTOLOGY}.")
        facts["ledger_present"] = False
    else:
        facts["ledger_present"] = True

    for name in ("questions.v1.json", "vocabulary.v1.json", "policy.v1.json"):
        if not (sources.registry_dir / name).is_file():
            blockers.append(f"Missing engine registry file data/solvability/{name}.")

    if catalog_counts is not None:
        facts["catalog"] = dict(sorted(catalog_counts.items()))
        for kind in ("reference", "prediction", "capability", "model", "claim", "manifest", "panel", "formal"):
            if catalog_counts.get(kind, 0) == 0:
                blockers.append(f"The catalog found no {kind} resources; an adapter failed or the root is wrong.")

    return {"ready": not blockers, "blockers": blockers, "unverified": unverified, "facts": facts}
