# M1.0 Sample Databases

Generate the sample databases with:

```powershell
cargo run -p ades-adapter-sqlite --example create_samples
```

Samples:

- `healthy.sqlite` — tables with primary keys, a foreign key, a unique constraint, and an index.
- `no_pk.sqlite` — a table without a primary key.
- `fk_non_unique.sqlite` — a foreign key whose parent key is not a primary key or unique index.
- `empty.sqlite` — no user tables.
- `corrupt.sqlite` — invalid SQLite file, used for malformed-input handling.

The metadata database is separate and ADES-owned. Inspect/diagnose/report commands open the sample source read-only and write only to the metadata store.

Example:

```powershell
cargo run -p ades-cli -- run --db samples\healthy.sqlite --metadata .ades\metadata.db
cargo run -p ades-cli -- run --db samples\no_pk.sqlite --metadata .ades\metadata.db
cargo run -p ades-cli -- run --db samples\fk_non_unique.sqlite --metadata .ades\metadata.db
cargo run -p ades-cli -- run --db samples\empty.sqlite --metadata .ades\metadata.db
cargo run -p ades-cli -- audit verify --metadata .ades\metadata.db
```
