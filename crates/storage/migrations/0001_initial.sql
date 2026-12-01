CREATE TABLE IF NOT EXISTS snapshots (
    snapshot_id TEXT PRIMARY KEY,
    row_count INTEGER NOT NULL,
    input_schema_hash BLOB NOT NULL,
    data_json TEXT NOT NULL,
    created_at TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS run_states (
    run_id TEXT PRIMARY KEY,
    pipeline_id TEXT NOT NULL,
    pipeline_version INTEGER NOT NULL,
    snapshot_id TEXT NOT NULL,
    row_count INTEGER NOT NULL,
    input_schema_hash BLOB NOT NULL,
    step_states_json TEXT NOT NULL,
    started_at TEXT NOT NULL,
    last_updated TEXT NOT NULL,
    FOREIGN KEY (snapshot_id) REFERENCES snapshots(snapshot_id)
);
