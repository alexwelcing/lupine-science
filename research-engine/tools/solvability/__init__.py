"""Solvability engine: which research questions can we answer with what we hold?

An ontology-grounded answerability check for the Lupine research program.
It catalogs every governed resource in the Rhizo tree (reference values,
prediction cells, calculators, models, gates, claims, manifests, Lean
declarations), resolves each registered research question's typed
requirements against that catalog, and reports a verdict, a coverage grade,
the blockers, and the cheapest next steps. A free-text mode grades any new
question against the same vocabulary.

The design adapts the ideas of an ontology "check answerable" pre-flight
(NVIDIA Auto Ontology, Apache-2.0) to a scientific registry. It is a clean
reimplementation of the ideas; no upstream code is copied. See NOTICE.md.

The engine is advisory: it never writes a status, readiness grade or
evidence record.
"""

__version__ = "0.1.0"
