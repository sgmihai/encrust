-- ============================================================
-- USERS
-- ============================================================
CREATE TABLE IF NOT EXISTS users (
    id          TEXT PRIMARY KEY,
    username    TEXT NOT NULL UNIQUE,
    api_key     TEXT NOT NULL UNIQUE,
    created_at  INTEGER NOT NULL,
    updated_at  INTEGER NOT NULL,
    is_active   INTEGER NOT NULL DEFAULT 1
);

-- ============================================================
-- CLIENTS
-- ============================================================
CREATE TABLE IF NOT EXISTS clients (
    id              TEXT PRIMARY KEY,
    user_id         TEXT NOT NULL REFERENCES users(id),
    api_key         TEXT NOT NULL,
    hostname        TEXT,
    first_seen      INTEGER NOT NULL,
    last_seen       INTEGER NOT NULL,
    status          TEXT NOT NULL DEFAULT 'offline',
    trust_score     REAL NOT NULL DEFAULT 1.0,
    total_chunks    INTEGER NOT NULL DEFAULT 0,
    failed_chunks   INTEGER NOT NULL DEFAULT 0
);

-- ============================================================
-- CLIENT CAPABILITIES
-- ============================================================
CREATE TABLE IF NOT EXISTS client_capabilities (
    client_id       TEXT PRIMARY KEY REFERENCES clients(id),
    cpu_cores       INTEGER NOT NULL,
    cpu_threads     INTEGER NOT NULL,
    ram_total_mb    INTEGER NOT NULL,
    ram_free_mb     INTEGER NOT NULL,
    cpu_score       REAL NOT NULL DEFAULT 1.0,
    gpu_available   INTEGER NOT NULL DEFAULT 0,
    gpu_type        TEXT,
    current_load    REAL NOT NULL DEFAULT 0.0,
    reported_at     INTEGER NOT NULL
);

-- ============================================================
-- ENCODERS
-- ============================================================
CREATE TABLE IF NOT EXISTS encoders (
    id              TEXT PRIMARY KEY,
    name            TEXT NOT NULL,
    version         TEXT NOT NULL,
    platform        TEXT NOT NULL,
    binary_hash     TEXT NOT NULL,
    download_url    TEXT,
    hosted_path     TEXT,
    is_active       INTEGER NOT NULL DEFAULT 1,
    created_at      INTEGER NOT NULL
);

-- ============================================================
-- CLIENT ENCODERS
-- ============================================================
CREATE TABLE IF NOT EXISTS client_encoders (
    client_id       TEXT NOT NULL REFERENCES clients(id),
    encoder_id      TEXT NOT NULL REFERENCES encoders(id),
    verified_at     INTEGER NOT NULL,
    PRIMARY KEY (client_id, encoder_id)
);

-- ============================================================
-- JOBS
-- ============================================================
CREATE TABLE IF NOT EXISTS jobs (
    id                  TEXT PRIMARY KEY,
    user_id             TEXT NOT NULL REFERENCES users(id),
    priority            INTEGER NOT NULL DEFAULT 50,
    status              TEXT NOT NULL DEFAULT 'pending',
    source_type         TEXT NOT NULL,
    source_path         TEXT NOT NULL,
    codec               TEXT NOT NULL,
    encoder_name        TEXT NOT NULL,
    encoder_params      TEXT NOT NULL DEFAULT '{}',
    resolution          TEXT,
    hdr_to_sdr          INTEGER NOT NULL DEFAULT 0,
    crop_params         TEXT,
    frame_range_start   INTEGER,
    frame_range_end     INTEGER,
    reassembly_enabled  INTEGER NOT NULL DEFAULT 1,
    output_path         TEXT,
    total_chunks        INTEGER NOT NULL DEFAULT 0,
    completed_chunks    INTEGER NOT NULL DEFAULT 0,
    failed_chunks       INTEGER NOT NULL DEFAULT 0,
    created_at          INTEGER NOT NULL,
    updated_at          INTEGER NOT NULL,
    started_at          INTEGER,
    completed_at        INTEGER,
    error_message       TEXT
);

-- ============================================================
-- CHUNKS
-- ============================================================
CREATE TABLE IF NOT EXISTS chunks (
    id                  TEXT PRIMARY KEY,
    job_id              TEXT NOT NULL REFERENCES jobs(id),
    scene_index         INTEGER NOT NULL,
    chunk_type          TEXT NOT NULL DEFAULT 'video',
    start_time_ms       INTEGER NOT NULL,
    duration_ms         INTEGER NOT NULL,
    priority            INTEGER NOT NULL DEFAULT 50,
    estimated_cost      REAL NOT NULL DEFAULT 1.0,
    source_path         TEXT NOT NULL,
    output_path         TEXT,
    assigned_client_id  TEXT REFERENCES clients(id),
    status              TEXT NOT NULL DEFAULT 'pending',
    retry_count         INTEGER NOT NULL DEFAULT 0,
    max_retries         INTEGER NOT NULL DEFAULT 3,
    progress_pct        REAL NOT NULL DEFAULT 0.0,
    eta_seconds         INTEGER,
    encoder_id          TEXT REFERENCES encoders(id),
    created_at          INTEGER NOT NULL,
    updated_at          INTEGER NOT NULL,
    assigned_at         INTEGER,
    completed_at        INTEGER,
    error_message       TEXT
);

-- ============================================================
-- EFFORT RECORDS
-- ============================================================
CREATE TABLE IF NOT EXISTS effort_records (
    id                  TEXT PRIMARY KEY,
    client_id           TEXT NOT NULL REFERENCES clients(id),
    user_id             TEXT NOT NULL REFERENCES users(id),
    job_id              TEXT NOT NULL REFERENCES jobs(id),
    chunk_id            TEXT NOT NULL REFERENCES chunks(id),
    wall_time_ms        INTEGER NOT NULL,
    cpu_time_ms         INTEGER,
    frames_encoded      INTEGER NOT NULL DEFAULT 0,
    data_mb             REAL NOT NULL DEFAULT 0.0,
    codec               TEXT NOT NULL,
    effort_score        REAL NOT NULL DEFAULT 0.0,
    recorded_at         INTEGER NOT NULL
);

-- ============================================================
-- TRUST SCORE HISTORY
-- ============================================================
CREATE TABLE IF NOT EXISTS trust_score_history (
    id              TEXT PRIMARY KEY,
    client_id       TEXT NOT NULL REFERENCES clients(id),
    score           REAL NOT NULL,
    reason          TEXT NOT NULL,
    delta           REAL NOT NULL,
    recorded_at     INTEGER NOT NULL
);

-- ============================================================
-- CLIENT METRICS
-- ============================================================
CREATE TABLE IF NOT EXISTS client_metrics (
    id              TEXT PRIMARY KEY,
    client_id       TEXT NOT NULL REFERENCES clients(id),
    cpu_load        REAL NOT NULL,
    ram_free_mb     INTEGER NOT NULL,
    active_chunks   INTEGER NOT NULL DEFAULT 0,
    recorded_at     INTEGER NOT NULL
);

-- ============================================================
-- CHUNK METRICS
-- ============================================================
CREATE TABLE IF NOT EXISTS chunk_metrics (
    id                  TEXT PRIMARY KEY,
    chunk_id            TEXT NOT NULL REFERENCES chunks(id),
    client_id           TEXT NOT NULL REFERENCES clients(id),
    expected_ms         INTEGER,
    actual_ms           INTEGER,
    fps_average         REAL,
    recorded_at         INTEGER NOT NULL
);

-- ============================================================
-- INDEXES
-- ============================================================
CREATE INDEX IF NOT EXISTS idx_jobs_user_id ON jobs(user_id);
CREATE INDEX IF NOT EXISTS idx_jobs_status ON jobs(status);
CREATE INDEX IF NOT EXISTS idx_jobs_priority ON jobs(priority DESC);
CREATE INDEX IF NOT EXISTS idx_chunks_job_id ON chunks(job_id);
CREATE INDEX IF NOT EXISTS idx_chunks_status ON chunks(status);
CREATE INDEX IF NOT EXISTS idx_chunks_assigned_client ON chunks(assigned_client_id);
CREATE INDEX IF NOT EXISTS idx_effort_client_id ON effort_records(client_id);
CREATE INDEX IF NOT EXISTS idx_effort_user_id ON effort_records(user_id);
CREATE INDEX IF NOT EXISTS idx_effort_job_id ON effort_records(job_id);
