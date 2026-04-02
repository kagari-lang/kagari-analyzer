# Kagari Analyzer

Kagari Analyzer is the editor tooling repository for the Kagari language. It is intended to host the language server, IDE-facing query layer, file-system abstraction, and analysis infrastructure that will integrate with the core language crates from the separate `kagari` repository.

This repository is intentionally separate from the language implementation itself. The goal is to let tooling evolve on its own release cadence while still following a clear architecture inspired by rust-analyzer: a thin LSP-facing layer on top of reusable IDE queries, which in turn sit on top of a lower database and VFS boundary.

It is not meant to become a second home for Kagari's parser, syntax tree, HIR, or semantic model. Those layers belong to the language repository and should be consumed here as shared language infrastructure.

## Status

The repository is currently in the skeleton stage. The code here establishes crate boundaries and core entry points, but does not yet implement real Kagari language intelligence.

At this stage, the local `base-db` and `ide` crates are intentionally lightweight. They provide the shape of the analyzer pipeline, not a competing implementation of the language frontend.

## Repository Layout

- `kagari-vfs`: editor-facing virtual file storage, file identities, and change application
- `kagari-base-db`: analysis inputs and the future incremental database boundary
- `kagari-ide`: reusable IDE queries exposed through `AnalysisHost` and `Analysis`
- `kagari-analyzer`: the thin language-server-facing layer and bootstrap entry point

The missing language-facing layers such as syntax, HIR, and semantic analysis are expected to come from the separate `kagari` repository rather than being reimplemented locally.

## Architectural Direction

The intended layering is:

- Transport and session management in the analyzer crate
- Reusable editor queries in the IDE crate
- Input storage and future incremental analysis in the database crate
- File identity and text snapshots in the VFS crate

This mirrors the broad shape of rust-analyzer's design without attempting to copy its full implementation before Kagari's own frontend and semantic model are ready.

In other words, this repository focuses on tooling orchestration, editor queries, and transport. Language ownership remains with the language repository.

## Integration Plan

This repository is expected to integrate with the separate Kagari language repository over time. In practice that likely means:

- depending on `kagari-syntax` for parsing
- depending on `kagari-hir` for language-oriented semantic structure
- depending on `kagari-sema` for semantic analysis
- keeping LSP transport separate from language semantics
- preserving a stable IDE API even as the language internals evolve

## Near-Term Priorities

- Wire the analyzer database to real Kagari parsing, HIR, and diagnostics
- Add a real LSP transport layer
- Implement diagnostics, document symbols, and go-to-definition
- Establish a clean test strategy for editor features
