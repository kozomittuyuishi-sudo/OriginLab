# ADES Mark I — Task 001 Experimental Verification

**Date:** 2026-12-25  
**Host:** `LAPTOP-E8MTFQVG`  
**Workspace:** `D:\Projects\OriginLab\ADES`  
**Scope:** Execute the experiment table from the TASK-001 follow-up on the actual machine, using only software already present. No installations, removals, updates, service changes, or system-setting changes were made. No ADES implementation was started.

**Verification status:** These are measured results from this machine on 2026-12-25, not theoretical comparisons. Timings are point-in-time and environment-specific.

---

## 1. Executive summary

- **Safety experiments: 14/14 passed.** Valid actions committed; invalid inputs were rejected without state changes; constraint violations and simulated failures rolled back; a write-lock conflict timed out and the holder rolled back, leaving the prior committed value intact.
- **SQLite resource measurements:** 500,000 rows inserted in about 1.71 s, a mixed workload completed in about 0.63 s, and the indexed database was about 27.57 MB on disk. Peak process private-memory growth was about 2.04 MB over baseline.
- **SQLite query measurements:** point lookup 62 µs median; indexed equality 16.1 ms; unindexed equality 32.4 ms (about 2.01× slower); indexed range 0.959 ms; join 21.2 ms; full group-by 53.1 ms.
- **SQLite ATTACH federation prototype:** a 100,000-row local table joined to a 1,000-row attached table in 11.1 ms median over 50 iterations. The plan scanned the local table and probed the remote primary key; this is not a pushdown federation engine.
- **Blocked without installation:** DuckDB, PostgreSQL, CLIPS, and Drools are not installed, and no Java runtime is present. Their comparisons/benchmarks could not be run. The workspace PDF could not be read by this model, so no ADES rule text was extracted.
- **Machine claims re-verified:** CPU 8C/16T, 23.69 GiB total RAM, 6 GiB GPU VRAM, and the installed runtimes were confirmed. Memory and free-space values drifted from the reconnaissance snapshot because they are point-in-time; C: free space increased to about 27.23 GiB at the verification point.

The machine is capable of the embedded SQLite experiments, but the broader PostgreSQL/DuckDB/rules-engine comparisons require explicit installation or provided artifacts.

---

## 2. Environment and method

| Item | Value |
|---|---|
| Python | 3.15.2 |
| SQLite library | 3.53.4 |
| Harness location | Isolated temporary directory under `%LOCALAPPDATA%\Temp\kilo\task002` |
| Harness script | `task002_experiments.py` in that directory |
| Results file | `results.json` in that directory |
| Data | Synthetic deterministic data: 1,000 entities, 20 categories, events with `id`, `entity_id`, `category`, `value`, `ts` |
| SQLite settings | Default `journal_mode=DELETE`; no WAL, no synchronous tuning, no `ANALYZE`/`VACUUM` |
| Measurement | `time.perf_counter`, medians/min/max; process private bytes sampled every 20 ms via Windows API |
| Constraints | No installs, no system changes, no service changes, no credentials/environment dumps |

The harness was run from a temporary directory, not from the workspace. Temporary database files were removed after measurement; the harness and `results.json` were retained for reproducibility. The only other workspace file, `Mark I phases.pdf`, could not be read because this model does not support PDF input, so no ADES rules were extracted from it.

Corrections made during harness development, disclosed for transparency:

1. An initial federation attempt created a SQLite view referencing an attached database. SQLite rejected it with “view v_cross cannot reference objects in database remote”; the prototype used a direct cross-database query instead.
2. An initial lock test expected the prior value after the lock holder committed; that assertion was wrong. The holder was changed to roll back, and all 14 safety cases then passed.
3. An initial query-plan pass used the indexed connection for both indexed and unindexed cases; it was corrected so the unindexed case reports `SCAN events`.

---

## 3. Machine claim re-verification

| Claim from TASK-001 | Re-measured | Note |
|---|---|---|
| AMD Ryzen 7 7435HS, 8 cores / 16 threads, 3100 MHz max | Same | Verified. |
| 23.69 GiB total visible RAM | 24,842,968 KB = 23.69 GiB | Same total. |
| ~12.09 GiB available / 15.30 GiB committed at reconnaissance | 13,067 MB available = 12.76 GiB; 15,822,483,456 bytes committed = 14.74 GiB; 13,188,952 KB free physical = 12.59 GiB | Point-in-time drift; “available” and “free physical” are different metrics. |
| C: 23.81 GiB free / 10.6% | 29,233,487,872 bytes free = 27.23 GiB / about 11.3% | Free space changed since reconnaissance. |
| D: 235.69 GiB free / 94.6% | 253,070,221,312 bytes free = 235.69 GiB / 94.6% | Stable at this check. |
| RTX 4050, 6141 MiB VRAM, driver 621.47, compute 8.9 | Same | VRAM used/free changed: 925 MiB used / 4996 MiB free at verification. |
| Rust/Cargo 1.100.0, Python 3.15.2, Node 22.23.4, npm 10.9.9, Git 2.55.0 | Same | Verified. |
| .NET 9.0.19 runtime, no SDK | Same runtime listing | No SDK check repeated; prior result stands. |
| DuckDB, PostgreSQL, CLIPS, Drools, Java, Docker, WSL services absent | `duckdb`, `postgres`, `psql`, `clips`, `drools`, `java`, `docker`, `wslservice`, `vmcompute`, `vmms`, `com.docker.service` not found | `wsl.exe` exists, but no WSL services/distros were found. |

Resource values are intentionally not treated as fixed. The reconnaissance report remains valid as a baseline; this section records the verification-point values.

---

## 4. SQLite resource consumption

Each size used a fresh database with 1,000 entities, 20 categories, and the stated number of event rows. Indexes were present on `events(category)` and `events(ts)` for this test.

| Rows | Insert time | Mixed workload time | Database file | Peak private-memory delta | Samples |
|---:|---:|---:|---:|---:|---:|
| 10,000 | 0.0336 s | 0.0217 s | 573,440 B (0.57 MB) | 1.92 MB | 4 |
| 100,000 | 0.3483 s | 0.1669 s | 5,459,968 B (5.46 MB) | 2.10 MB | 27 |
| 500,000 | 1.7083 s | 0.6266 s | 27,574,272 B (27.57 MB) | 2.04 MB | 116 |

The mixed workload was 50 point lookups, 20 indexed equality aggregates, 10 indexed range aggregates, and 10 joins. The 10,000-row case had only four memory samples because the run was very short; its memory figure is low-confidence. The 500,000-row file size includes both tables and indexes. The separate query test showed an unindexed 500,000-row table at 13,221,888 B (13.22 MB) versus 27,574,272 B (27.57 MB) with indexes, so the indexes added about 14.35 MB in that schema.

Memory measurement is process private bytes, not isolated SQLite C allocations. It includes the Python interpreter and harness baseline; the reported delta subtracts the pre-run baseline. It does not prove SQLite’s internal cache behavior.

---

## 5. Query experiments

Both databases contained 500,000 event rows and 1,000 entity rows. The indexed database had `idx_events_category` and `idx_events_ts`; the unindexed database had neither. Query timings use 20–200 iterations and report the median.

| Query | Plan (indexed database) | Median | Iterations | Note |
|---|---|---|---:|---|
| Point lookup by primary key | `SEARCH events USING INTEGER PRIMARY KEY (rowid=?)` | 0.000062 s (62 µs) | 200 | Very fast. |
| Equality on `category`, indexed | `SEARCH events USING INDEX idx_events_category (category=?)` | 0.016101 s (16.1 ms) | 50 | Selective category lookup. |
| Equality on `category`, unindexed | `SCAN events` | 0.032426 s (32.4 ms) | 50 | About 2.01× the indexed case. |
| Range on `ts`, indexed | `SEARCH events USING INDEX idx_events_ts (ts>? AND ts<?)` | 0.000959 s (0.959 ms) | 50 | Narrow 10,000-row range. |
| Join `events` to `entities` by category | `SEARCH e USING INDEX idx_events_category (category=?)`; `SEARCH x USING INTEGER PRIMARY KEY (rowid=?)` | 0.021179 s (21.2 ms) | 50 | Index-driven local join. |
| Full group-by by category | `SCAN events USING INDEX idx_events_category` | 0.053149 s (53.1 ms) | 20 | Scans all 500,000 rows; index only covers output ordering/access, not avoiding the scan. |

Key observations:

- The indexed equality path was about 2× faster than the full scan for this selective category query.
- The narrow range query was very fast because it used the `ts` index.
- The join was fast because the local category index reduced the outer row set and the entity primary key provided the inner lookup.
- The full group-by still cost about 53 ms for 500,000 rows; aggregation over a large table is inherently a full-scan workload unless a covering index or precomputed summary is used.
- The unindexed database was 13.22 MB versus 27.57 MB indexed, a trade-off of about 14.35 MB of index storage for the observed 2× equality improvement on this query.

These are single-user local timings on a warm-ish run with medians; they are not production benchmarks and do not include concurrency, caching controls, or WAL mode.

---

## 6. Federation prototype (SQLite ATTACH only)

**Setup:** local database with 100,000 event rows and 1,000 entities; attached remote database with 1,000 `remote_metrics` rows keyed by `entity_id`. The query joined local `events` to attached `remote.remote_metrics` and aggregated by category.

**Plan observed:**

```text
SCAN e
SEARCH r USING INTEGER PRIMARY KEY (rowid=?)
```

**Measured:** 11.111 ms median over 50 iterations; minimum 9.767 ms; maximum 14.977 ms.

**Interpretation:** SQLite can query an attached database and uses the remote table’s primary key for the inner lookup, but the local side is scanned. This is a cross-file query prototype, not a federated query engine with pushdown to a remote server. The plan shows no remote pushdown; any filtering/aggregation on the remote side would need a different engine or design. The initial view-based attempt failed because SQLite views cannot reference objects in an attached database.

At 100,000 local rows, the prototype is fast enough for a small test, but it does not establish scalability for larger cross-source workloads.

---

## 7. Safety experiments

An isolated file-backed SQLite database and a generic action validator were used. The validator accepted only `set` and `increment`, required integer values from 0 to 1,000, and used explicit transactions.

| Category | Cases | Result |
|---|---:|---|
| Valid path | 1 | 1/1 passed |
| Input validation and unchanged state | 8 | 8/8 passed |
| Constraint/failure rollback | 3 | 3/3 passed |
| Lock/conflict handling | 2 | 2/2 passed |
| **Total** | **14** | **14/14 passed** |

Covered cases included valid commit; rejection of negative, unknown-action, non-integer, boolean, out-of-range, and missing-increment-target values; state unchanged after rejected actions; unique-constraint rollback with no duplicate; simulated failure rollback; write-lock timeout; and preservation of the prior committed value after the lock holder rolled back.

This tests SQLite transaction and validation semantics for a generic action schema. It is not a production ADES policy engine, a distributed-safety proof, or a crash-durability test.

---

## 8. Blocked or not run

| Experiment / claim | Status | Reason |
|---|---|---|
| DuckDB resource consumption and comparison | Not run | `duckdb` CLI not found, Python `duckdb` module not installed, no standard install directory found. |
| PostgreSQL vs SQLite comparison | Not run | No PostgreSQL server/client/service/port/install directory found; `psql`/`postgres` not found. |
| True cross-source pushdown benchmark | Not run | Requires an engine with foreign-data wrappers/external tables or a real federated setup; SQLite ATTACH is not that. |
| CLIPS reasoning benchmark | Not run | `clips` not found; no Java runtime; no ADES rule text available (PDF unreadable by this model). |
| Drools reasoning benchmark | Not run | `drools` not found; no Java runtime; no ADES rule text available. |
| Crash durability / power-loss tests | Not run | Not requested in the experiment table; would require controlled fault injection. |
| Concurrency beyond one lock test | Not run | The safety suite includes one write-lock conflict; no multi-writer load test. |
| WAL / synchronous-mode comparison | Not run | Default `journal_mode=DELETE` was used; tuning comparisons were out of scope. |
| Production-data benchmarks | Not run | Synthetic data only. |

No installation was performed to unblock these items. They require explicit approval or provided artifacts.

---

## 9. Findings and interpretation

1. **SQLite is viable for embedded analytics at this scale.** 500,000 rows inserted in about 1.7 s, the mixed workload in about 0.63 s, and the full database was about 27.57 MB with indexes. Point lookups were microseconds; indexed equality and range queries were single-digit to sub-millisecond-to-20 ms depending on selectivity.
2. **Indexes materially help selective equality filters** in this test (about 2×), at the cost of roughly 14.35 MB of extra database file for the schema tested. Full group-by remains a scan and is not made free by an index.
3. **The ATTACH federation prototype works for small cross-file queries** but does not demonstrate pushdown; the plan scans the local table and probes the remote primary key. It should not be interpreted as a scalable federation result.
4. **The generic safety model passed all 14 cases**, including rollback and lock-conflict behavior. This supports the transaction-design direction but does not replace a formal ADES action/security review.
5. **The machine has enough resources for these tests.** The measured harness memory deltas were a few MB, and the database files were tens of MB. The larger constraints remain C: free-space headroom, 6 GiB VRAM, and the absence of DuckDB/PostgreSQL/rules engines.

---

## 10. Limitations

- Single execution per configuration; no warmup/cold-cache control, no confidence intervals, and no repeated-run variance.
- Medians/min/max only; no statistical significance testing.
- SQLite defaults, no WAL, no synchronous-mode tuning, no `ANALYZE`/`VACUUM`, no covering-index experiments beyond the existing indexes.
- Memory is process private bytes sampled every 20 ms, including interpreter baseline; the 10,000-row case had only four samples.
- Federation is a SQLite ATTACH prototype with a direct query, not a general federated query engine; no remote pushdown was demonstrated.
- Safety tests use a generic action schema, not the real ADES rule/action model; no crash recovery, power loss, or distributed concurrency tests.
- CLIPS/Drools/PostgreSQL/DuckDB comparisons were blocked by missing software and, for rules, missing rule text. The workspace PDF could not be read by this model.
- Timings are environment-specific and may change with background load, cache state, and data distribution.

---

## 11. Recommendations

1. **For DuckDB/PostgreSQL comparisons, request explicit installation approval** and provide representative datasets, schemas, and workloads. Do not infer those results from SQLite alone.
2. **For CLIPS/Drools, provide the representative ADES rules and either install Java/the engines or supply executable artifacts.** Without rule text, any benchmark would be invented rather than representative.
3. **Use SQLite for embedded, single-source prototyping** where its measured performance and simplicity fit. Consider DuckDB later for analytical columnar workloads if a comparison is required.
4. **Do not use SQLite ATTACH as evidence of scalable federation.** It is suitable for small cross-file tests; a real federated engine or a materialized/copied data pipeline is needed for larger workloads.
5. **Keep indexes for selective equality filters**, but measure write/storage cost and full-scan aggregations separately. The observed trade-off was about 14.35 MB and 2× on this query.
6. **Re-run benchmarks with warmup, multiple repetitions, and reported distributions** before making architectural decisions. Add crash-durability and multi-writer tests if the ADES design depends on them.
7. **Use D: for larger test databases** if C: free space becomes constrained; C: was about 27.23 GiB free at verification, but it remains the tighter volume.

---

## Appendix A: Artifacts and blocked commands

- Harness: `%LOCALAPPDATA%\Temp\kilo\task002\task002_experiments.py`
- Results: `%LOCALAPPDATA%\Temp\kilo\task002\results.json`
- Temporary databases: removed after measurement.
- Blocked commands/items: `duckdb`, `postgres`, `psql`, `clips`, `drools`, `java`, `docker`, `wslservice`, `vmcompute`, `vmms`, `com.docker.service`; Python modules `duckdb`, `psycopg2` absent.
- No credentials, API keys, passwords, or private environment variables were read or included.
