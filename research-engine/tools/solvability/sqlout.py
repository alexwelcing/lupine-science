"""Emit D1 SQL so glim-think can schedule from solvability assessments.

The table mirrors ``literature_reprioritization_queue`` (one row per cycle
and question). Writes are idempotent (``INSERT OR REPLACE`` on the primary
key) and advisory: nothing here touches a status, readiness or evidence
table. ``D1_SCHEMA`` is the migration text to add when the engine is ported.
"""

from __future__ import annotations

import json
from typing import Any

from .lineage import content_hash

D1_SCHEMA = """\
-- Solvability assessments: advisory planning rows written by
-- tools/solvability (report --out-sql). Never a status or evidence table.
CREATE TABLE IF NOT EXISTS solvability_assessments (
  cycle_date TEXT NOT NULL CHECK (cycle_date GLOB '[0-9][0-9][0-9][0-9]-[0-9][0-9]-[0-9][0-9]'),
  question_id TEXT NOT NULL,
  rank INTEGER NOT NULL CHECK (rank >= 1),
  verdict TEXT NOT NULL CHECK (verdict IN ('answerable_now','runnable','gated','unverified','blocked')),
  coverage REAL NOT NULL CHECK (coverage >= 0 AND coverage <= 1),
  chain_ids_json TEXT NOT NULL CHECK (json_valid(chain_ids_json)),
  blockers_json TEXT NOT NULL CHECK (json_valid(blockers_json)),
  next_steps_json TEXT NOT NULL CHECK (json_valid(next_steps_json)),
  unblock_json TEXT NOT NULL CHECK (json_valid(unblock_json)),
  rhizo_commit TEXT,
  content_hash TEXT NOT NULL CHECK (content_hash GLOB 'sha256:*' AND length(content_hash) = 71),
  created_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ','now')),
  PRIMARY KEY (cycle_date, question_id)
);
CREATE INDEX IF NOT EXISTS idx_solvability_assessments_verdict
  ON solvability_assessments (cycle_date, verdict, rank);
"""


def _q(value: Any) -> str:
    if value is None:
        return "NULL"
    if isinstance(value, (int, float)):
        return repr(value)
    return "'" + str(value).replace("'", "''") + "'"


def _j(value: Any) -> str:
    return _q(json.dumps(value, ensure_ascii=False, sort_keys=True, separators=(",", ":")))


def report_to_sql(report: dict[str, Any], transaction: bool = True) -> str:
    cycle = report["as_of"]
    commit = report["sources"]["rhizo"].get("commit")
    lines = []
    if transaction:
        lines.append("BEGIN TRANSACTION;")
    # A cycle's rows are exactly the current report: a removed or renamed
    # question must not keep its old row (and rank) for this cycle.
    lines.append(f"DELETE FROM solvability_assessments WHERE cycle_date = {_q(cycle)};")
    for q in report["questions"]:
        row = {
            "question_id": q["id"],
            "verdict": q["verdict"],
            "coverage": q["coverage"],
            "chains": q["bindings"].get("chains", []),
            "blockers": q["blockers"],
            "next_steps": q["next_steps"],
            "unblock": q["unblock"],
        }
        lines.append(
            "INSERT OR REPLACE INTO solvability_assessments (cycle_date, question_id, rank, verdict, "
            "coverage, chain_ids_json, blockers_json, next_steps_json, unblock_json, rhizo_commit, "
            "content_hash) VALUES ("
            + ", ".join(
                [
                    _q(cycle),
                    _q(q["id"]),
                    _q(int(q["rank"])),
                    _q(q["verdict"]),
                    _q(float(q["coverage"])),
                    _j(row["chains"]),
                    _j(row["blockers"]),
                    _j(row["next_steps"]),
                    _j(row["unblock"]),
                    _q(commit),
                    _q(content_hash(row)),
                ]
            )
            + ");"
        )
    if transaction:
        lines.append("COMMIT;")
    return "\n".join(lines) + "\n"
