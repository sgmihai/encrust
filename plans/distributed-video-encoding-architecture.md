# Distributed Video Encoding Backend — Architectural Blueprint

> **Version:** 1.0 (POC → Production Design)
> **Language:** Rust
> **Model:** Client/Server, Scene-Based Chunking
> **Author:** Architecture Plan

---

## Table of Contents

1. [System Overview](#1-system-overview)
2. [High-Level Architecture Diagram](#2-high-level-architecture-diagram)
3. [Crate Structure & Module Breakdown](#3-crate-structure--module-breakdown)
4. [Rust Crate Recommendations](#4-rust-crate-recommendations)
5. [Database Schema](#5-database-schema)
6. [JSON Protocol Specification](#6-json-protocol-specification)
7. [API Route Definitions](#7-api-route-definitions)
8. [Scheduling Algorithm](#8-scheduling-algorithm)
9. [Trust Scoring Model](#9-trust-scoring-model)
10. [Failure Handling Strategy](#10-failure-handling-strategy)
11. [Example Message Payloads](#11-example-message-payloads)
12. [Incremental Roadmap](#12-incremental-roadmap)
13. [Security Considerations](#13-security-considerations)
14. [Scalability Analysis](#14-scalability-analysis)
15. [Potential Bottlenecks](#15-potential-bottlenecks)
16. [Suggested Directory Structure](#16-suggested-directory-structure)

---

## 1. System Overview

The system is a **distributed video encoding pipeline** where:

- A central **server** accepts video jobs, splits them into scene-based chunks, and schedules encoding work
- **Clients** (Rust CLI daemons) connect, receive chunk jobs, encode using external binaries, and return results
- The server **reassembles** encoded chunks into final output
- A **web frontend** can track live job progress via REST/WebSocket/SSE

### Core Principles

| Principle | Description |
|-----------|-------------|
| **Modularity** | Each subsystem is a distinct crate or module with clear interfaces |
| **Extensibility** | Traits abstract DB, storage, encoders, and transport |
| **Fault Tolerance** | Chunk reassignment, client trust scoring, retry logic |
| **Priority Scheduling** | Job + chunk priority drives allocation |
| **Observability** | Designed for OpenTelemetry + Prometheus from day one |

---

## 2. High-Level Architecture Diagram

```mermaid
graph TB
    subgraph Users
        U[User / Web Frontend]
    end

    subgraph Server
        API[API Layer\nHTTP + WS + SSE]
        JM[Job Manager]
        SS[Scene Splitter]
        CS[Chunk Scheduler]
        CM[Client Manager]
        ER[Encoder Registry]
        SL[Storage Layer]
        DB[DB Abstraction\nSQLite / PostgreSQL]
        ME[Metrics Engine]
        TS[Trust Scorer]
        RA[Reassembly + Validation]
    end

    subgraph Clients
        C1[Client Daemon 1]
        C2[Client Daemon 2]
        CN[Client Daemon N]
    end

    U -->|Upload Job / Poll Status| API
    API --> JM
    JM --> SS
    SS --> SL
    JM --> CS
    CS --> CM
    CM <-->|WS / HTTP Poll| C1
    CM <-->|WS / HTTP Poll| C2
    CM <-->|WS / HTTP Poll| CN
    C1 -->|Upload Chunk Result| SL
    C2 -->|Upload Chunk Result| SL
    CN -->|Upload Chunk Result| SL
    SL --> RA
    RA --> DB
    ME --> DB
    TS --> DB
    API -->|SSE / WS Stream| U
```

### Data Flow

```mermaid
sequenceDiagram
    participant U as User
    participant API as API Layer
    participant JM as Job Manager
    participant SS as Scene Splitter
    participant CS as Chunk Scheduler
    participant CM as Client Manager
    participant C as Client Daemon
    participant SL as Storage
    participant RA as Reassembly

    U->>API: POST /jobs (video + params)
    API->>JM: create_job()
    JM->>SS: split_into_scenes(video)
    SS-->>JM: Vec<ChunkSpec>
    JM->>CS: enqueue_chunks(chunks)
    C->>CM: connect + authenticate
    CM->>CS: request_chunk(client_capabilities)
    CS-->>CM: ChunkAssignment
    CM->>C: assign_chunk(chunk)
    C->>C: encode_chunk(binary)
    C->>API: POST /chunks/{id}/result
    API->>SL: store_chunk_result()
    SL->>RA: trigger_reassembly_check()
    RA->>RA: all_chunks_done?
    RA->>SL: concatenate + remux
    RA->>JM: mark_job_complete()
    JM->>API: broadcast_status_update()
    API->>U: SSE/WS job_complete event
```

---

## 3. Crate Structure & Module Breakdown

### Workspace Layout

```
video-encoder/
├── Cargo.toml                  # workspace manifest
├── crates/
│   ├── server/                 # main server binary
│   ├── client/                 # client daemon binary
│   ├── common/                 # shared types, protocol, errors
│   ├── db/                     # database abstraction layer
│   ├── scheduler/              # chunk scheduling engine
│   ├── scene-splitter/         # scene detection + chunking
│   ├── reassembly/             # chunk concatenation + validation
│   ├── metrics/                # effort tracking + trust scoring
│   └── storage/                # filesystem + future object storage
```

### Crate Responsibilities

#### `crates/common`
Shared across server and client. Zero external binary dependencies.

| Module | Responsibility |
|--------|---------------|
| `types/job.rs` | Job, JobStatus, JobPriority structs |
| `types/chunk.rs` | Chunk, ChunkStatus, ChunkAssignment structs |
| `types/client.rs` | ClientInfo, ClientCapabilities, ClientStatus |
| `types/encoder.rs` | EncoderSpec, EncoderVersion, EncoderHash |
| `types/user.rs` | User, ApiKey structs |
| `protocol/messages.rs` | All WS/HTTP message envelopes |
| `protocol/version.rs` | Protocol version negotiation |
| `errors.rs` | Unified error types (thiserror) |
| `config.rs` | Shared config primitives |

#### `crates/db`
Database abstraction layer. Trait-based, SQLite in v1.

| Module | Responsibility |
|--------|---------------|
| `traits.rs` | `DbBackend` trait with all CRUD operations |
| `sqlite/mod.rs` | SQLite implementation via sqlx |
| `migrations/` | SQL migration files |
| `models/` | DB row structs (separate from domain types) |
| `queries/` | Typed query builders |

#### `crates/scheduler`
Pure scheduling logic, no I/O.

| Module | Responsibility |
|--------|---------------|
| `engine.rs` | `SchedulerEngine` — priority queue + assignment logic |
| `policy.rs` | `SchedulingPolicy` trait — pluggable strategies |
| `priority_queue.rs` | BinaryHeap-based priority queue with job+chunk weights |
| `assignment.rs` | Client-to-chunk matching logic |
| `retry.rs` | Retry policy, backoff, degraded marking |

#### `crates/scene-splitter`
Scene detection and physical chunk extraction.

| Module | Responsibility |
|--------|---------------|
| `detector.rs` | Scene change detection (av-scenechange or ffprobe) |
| `extractor.rs` | Physical file extraction via ffmpeg subprocess |
| `manifest.rs` | ChunkManifest generation |
| `audio.rs` | Audio track extraction as special chunk |

#### `crates/reassembly`
Chunk concatenation, remuxing, validation.

| Module | Responsibility |
|--------|---------------|
| `concatenator.rs` | ffmpeg concat demuxer invocation |
| `remuxer.rs` | Audio remux into final container |
| `validator.rs` | Output validation (duration, frame count) |
| `vmaf.rs` | Optional VMAF scoring (feature-gated) |
| `state_machine.rs` | Reassembly state tracking per job |

#### `crates/metrics`
Effort tracking and trust scoring.

| Module | Responsibility |
|--------|---------------|
| `effort.rs` | Per-client and per-user effort accumulation |
| `trust.rs` | Trust score computation and decay |
| `performance.rs` | Expected vs actual completion time tracking |
| `history.rs` | Historical performance window management |

#### `crates/storage`
Storage abstraction.

| Module | Responsibility |
|--------|---------------|
| `traits.rs` | `StorageBackend` trait |
| `filesystem.rs` | Local filesystem implementation |
| `paths.rs` | Canonical path generation for jobs/chunks |

#### `crates/server`
Main server binary. Composes all crates.

| Module | Responsibility |
|--------|---------------|
| `main.rs` | Startup, config loading, dependency injection |
| `api/routes.rs` | Axum router registration |
| `api/jobs.rs` | Job submission, status, listing handlers |
| `api/chunks.rs` | Chunk result upload, progress handlers |
| `api/clients.rs` | Client registration, capability reporting |
| `api/encoders.rs` | Encoder registry, download endpoints |
| `api/stream.rs` | SSE + WebSocket streaming handlers |
| `api/auth.rs` | API key middleware |
| `services/job_manager.rs` | Job lifecycle orchestration |
| `services/client_manager.rs` | Client connection pool + heartbeat |
| `services/chunk_dispatcher.rs` | Bridges scheduler ↔ client manager |
| `state.rs` | `AppState` — shared Arc<> state |
| `config.rs` | Server configuration (TOML) |

#### `crates/client`
Client daemon binary.

| Module | Responsibility |
|--------|---------------|
| `main.rs` | Startup, config, connection loop |
| `connection/websocket.rs` | Persistent WS connection with reconnect |
| `connection/polling.rs` | HTTP polling fallback |
| `connection/mod.rs` | `ConnectionStrategy` trait |
| `executor.rs` | Encoder binary subprocess management |
| `progress.rs` | Progress reporting loop |
| `encoder_manager.rs` | Local encoder discovery, download, verify |
| `capabilities.rs` | Hardware capability detection |
| `config.rs` | Client configuration (TOML) |

---

## 4. Rust Crate Recommendations

### Server-Side

| Purpose | Crate | Rationale |
|---------|-------|-----------|
| HTTP framework | `axum` 0.7 | Ergonomic, tower-based, excellent WS/SSE support |
| Async runtime | `tokio` 1.x | Industry standard, full feature set |
| WebSocket | `axum::extract::ws` + `tokio-tungstenite` | Native axum WS + client-side |
| SSE | `axum-extra` SSE | Built-in SSE support |
| Database | `sqlx` 0.7 | Async, compile-time checked queries, SQLite + PG |
| Serialization | `serde` + `serde_json` | Universal |
| Config | `config` crate + `toml` | Layered config |
| Logging | `tracing` + `tracing-subscriber` | Structured, async-aware |
| Error handling | `thiserror` + `anyhow` | Typed errors in libs, anyhow in bins |
| UUID | `uuid` (v4) | Client ID generation |
| Time | `chrono` + `time` | Timestamps, duration math |
| Priority queue | `std::collections::BinaryHeap` | Built-in, sufficient for v1 |
| Async channels | `tokio::sync::mpsc` + `broadcast` | Internal messaging |
| HTTP client | `reqwest` | Encoder downloads, URL source fetch |
| Process execution | `tokio::process::Command` | Encoder subprocess |
| Hash verification | `sha2` + `hex` | Encoder binary verification |
| Metrics (future) | `opentelemetry` + `prometheus` | Observability |
| Scene detection | `av-scenechange` or ffprobe subprocess | Scene splitting |

### Client-Side

| Purpose | Crate | Rationale |
|---------|-------|-----------|
| WS client | `tokio-tungstenite` | Async WS |
| HTTP client | `reqwest` | REST fallback + uploads |
| System info | `sysinfo` | CPU/RAM/load reporting |
| Progress | `indicatif` (optional) | CLI progress display |
| Config | `config` + `toml` | Same as server |

---

## 5. Database Schema

### Entity Relationship Overview

```mermaid
erDiagram
    users ||--o{ jobs : submits
    users ||--o{ effort_records : accumulates
    jobs ||--o{ chunks : contains
    clients ||--o{ chunks : encodes
    clients ||--o{ effort_records : generates
    clients ||--o{ trust_scores : has
    clients ||--o{ client_metrics : reports
    chunks ||--o{ chunk_metrics : tracks
    encoders ||--o{ chunks : used_by
```

### SQL Schema (SQLite-compatible, PostgreSQL-portable)

```sql
-- ============================================================
-- USERS
-- ============================================================
CREATE TABLE users (
    id          TEXT PRIMARY KEY,           -- UUID
    username    TEXT NOT NULL UNIQUE,
    api_key     TEXT NOT NULL UNIQUE,       -- hashed
    created_at  INTEGER NOT NULL,           -- Unix timestamp
    updated_at  INTEGER NOT NULL,
    is_active   INTEGER NOT NULL DEFAULT 1
);

-- ============================================================
-- CLIENTS
-- ============================================================
CREATE TABLE clients (
    id              TEXT PRIMARY KEY,       -- UUID (self-generated)
    user_id         TEXT NOT NULL REFERENCES users(id),
    api_key         TEXT NOT NULL,          -- hashed
    hostname        TEXT,
    first_seen      INTEGER NOT NULL,
    last_seen       INTEGER NOT NULL,
    status          TEXT NOT NULL DEFAULT 'offline',
    -- status: online | offline | unstable | banned
    trust_score     REAL NOT NULL DEFAULT 1.0,
    total_chunks    INTEGER NOT NULL DEFAULT 0,
    failed_chunks   INTEGER NOT NULL DEFAULT 0
);

-- ============================================================
-- CLIENT CAPABILITIES (latest snapshot)
-- ============================================================
CREATE TABLE client_capabilities (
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
CREATE TABLE encoders (
    id              TEXT PRIMARY KEY,       -- UUID
    name            TEXT NOT NULL,          -- e.g. "ffmpeg", "svt-av1"
    version         TEXT NOT NULL,
    platform        TEXT NOT NULL,          -- linux-x86_64, etc.
    binary_hash     TEXT NOT NULL,          -- SHA-256
    download_url    TEXT,
    hosted_path     TEXT,                   -- server-hosted path
    is_active       INTEGER NOT NULL DEFAULT 1,
    created_at      INTEGER NOT NULL
);

-- ============================================================
-- CLIENT ENCODERS (what each client has available)
-- ============================================================
CREATE TABLE client_encoders (
    client_id       TEXT NOT NULL REFERENCES clients(id),
    encoder_id      TEXT NOT NULL REFERENCES encoders(id),
    verified_at     INTEGER NOT NULL,
    PRIMARY KEY (client_id, encoder_id)
);

-- ============================================================
-- JOBS
-- ============================================================
CREATE TABLE jobs (
    id                  TEXT PRIMARY KEY,   -- UUID
    user_id             TEXT NOT NULL REFERENCES users(id),
    priority            INTEGER NOT NULL DEFAULT 50,  -- 0-100
    status              TEXT NOT NULL DEFAULT 'pending',
    -- pending | splitting | queued | encoding | reassembling
    -- complete | degraded | failed | aborted
    source_type         TEXT NOT NULL,      -- upload | url
    source_path         TEXT NOT NULL,      -- local path or URL
    codec               TEXT NOT NULL,      -- e.g. "av1", "h265"
    encoder_name        TEXT NOT NULL,      -- e.g. "svt-av1"
    encoder_params      TEXT NOT NULL,      -- JSON blob
    resolution          TEXT,               -- e.g. "1920x1080" or null=passthrough
    hdr_to_sdr          INTEGER NOT NULL DEFAULT 0,
    crop_params         TEXT,               -- JSON or null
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
CREATE TABLE chunks (
    id                  TEXT PRIMARY KEY,   -- UUID
    job_id              TEXT NOT NULL REFERENCES jobs(id),
    scene_index         INTEGER NOT NULL,
    chunk_type          TEXT NOT NULL DEFAULT 'video',  -- video | audio
    start_time_ms       INTEGER NOT NULL,
    duration_ms         INTEGER NOT NULL,
    priority            INTEGER NOT NULL DEFAULT 50,
    estimated_cost      REAL NOT NULL DEFAULT 1.0,      -- relative weight
    source_path         TEXT NOT NULL,      -- extracted chunk file
    output_path         TEXT,               -- encoded result path
    assigned_client_id  TEXT REFERENCES clients(id),
    status              TEXT NOT NULL DEFAULT 'pending',
    -- pending | assigned | encoding | complete | failed | degraded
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
CREATE TABLE effort_records (
    id                  TEXT PRIMARY KEY,   -- UUID
    client_id           TEXT NOT NULL REFERENCES clients(id),
    user_id             TEXT NOT NULL REFERENCES users(id),
    job_id              TEXT NOT NULL REFERENCES jobs(id),
    chunk_id            TEXT NOT NULL REFERENCES chunks(id),
    wall_time_ms        INTEGER NOT NULL,
    cpu_time_ms         INTEGER,
    frames_encoded      INTEGER NOT NULL DEFAULT 0,
    data_mb             REAL NOT NULL DEFAULT 0.0,
    codec               TEXT NOT NULL,
    effort_score        REAL NOT NULL DEFAULT 0.0,  -- codec-weighted
    recorded_at         INTEGER NOT NULL
);

-- ============================================================
-- TRUST SCORE HISTORY
-- ============================================================
CREATE TABLE trust_score_history (
    id              TEXT PRIMARY KEY,
    client_id       TEXT NOT NULL REFERENCES clients(id),
    score           REAL NOT NULL,
    reason          TEXT NOT NULL,
    -- timeout | success | hash_mismatch | corrupt_output | manual
    delta           REAL NOT NULL,
    recorded_at     INTEGER NOT NULL
);

-- ============================================================
-- CLIENT METRICS (periodic snapshots)
-- ============================================================
CREATE TABLE client_metrics (
    id              TEXT PRIMARY KEY,
    client_id       TEXT NOT NULL REFERENCES clients(id),
    cpu_load        REAL NOT NULL,
    ram_free_mb     INTEGER NOT NULL,
    active_chunks   INTEGER NOT NULL DEFAULT 0,
    recorded_at     INTEGER NOT NULL
);

-- ============================================================
-- CHUNK METRICS (performance tracking)
-- ============================================================
CREATE TABLE chunk_metrics (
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
CREATE INDEX idx_jobs_user_id ON jobs(user_id);
CREATE INDEX idx_jobs_status ON jobs(status);
CREATE INDEX idx_jobs_priority ON jobs(priority DESC);
CREATE INDEX idx_chunks_job_id ON chunks(job_id);
CREATE INDEX idx_chunks_status ON chunks(status);
CREATE INDEX idx_chunks_assigned_client ON chunks(assigned_client_id);
CREATE INDEX idx_effort_client_id ON effort_records(client_id);
CREATE INDEX idx_effort_user_id ON effort_records(user_id);
CREATE INDEX idx_effort_job_id ON effort_records(job_id);
```

---

## 6. JSON Protocol Specification

### Message Envelope

All WebSocket messages use this envelope:

```json
{
  "protocol_version": "1.0",
  "message_id": "uuid-v4",
  "timestamp": "2026-02-28T00:00:00Z",
  "type": "<MessageType>",
  "payload": { }
}
```

### Message Type Registry

| Direction | Type | Description |
|-----------|------|-------------|
| C → S | `client_hello` | Initial handshake |
| S → C | `server_hello` | Handshake acknowledgment |
| C → S | `capability_report` | Hardware capabilities |
| S → C | `capability_ack` | Capabilities accepted |
| S → C | `chunk_assignment` | Assign chunk to client |
| C → S | `chunk_accepted` | Client accepts chunk |
| C → S | `chunk_rejected` | Client rejects chunk |
| C → S | `chunk_progress` | Encoding progress update |
| C → S | `chunk_complete` | Chunk encoding finished |
| C → S | `chunk_failed` | Chunk encoding failed |
| S → C | `chunk_abort` | Server aborts chunk |
| C → S | `heartbeat` | Client keepalive |
| S → C | `heartbeat_ack` | Server keepalive response |
| S → C | `encoder_required` | Client must download encoder |
| C → S | `encoder_available` | Client confirms encoder ready |
| S → C | `disconnect` | Server-initiated disconnect |
| C → S | `disconnect` | Client-initiated disconnect |

### Protocol Version Negotiation

```json
{
  "protocol_version": "1.0",
  "message_id": "a1b2c3d4-...",
  "timestamp": "2026-02-28T00:00:00Z",
  "type": "client_hello",
  "payload": {
    "client_id": "uuid-v4",
    "api_key": "ak_...",
    "supported_versions": ["1.0"],
    "client_version": "0.1.0"
  }
}
```

```json
{
  "protocol_version": "1.0",
  "message_id": "b2c3d4e5-...",
  "timestamp": "2026-02-28T00:00:00Z",
  "type": "server_hello",
  "payload": {
    "negotiated_version": "1.0",
    "server_version": "0.1.0",
    "session_token": "st_...",
    "heartbeat_interval_ms": 15000,
    "heartbeat_timeout_ms": 45000
  }
}
```

---

## 7. API Route Definitions

### Authentication

All routes require `Authorization: Bearer <api_key>` header unless noted.

### Job Routes

| Method | Path | Description |
|--------|------|-------------|
| `POST` | `/api/v1/jobs` | Submit new encoding job |
| `GET` | `/api/v1/jobs` | List jobs (paginated, filterable) |
| `GET` | `/api/v1/jobs/{job_id}` | Get job details + status |
| `DELETE` | `/api/v1/jobs/{job_id}` | Abort job |
| `GET` | `/api/v1/jobs/{job_id}/chunks` | List all chunks for job |
| `GET` | `/api/v1/jobs/{job_id}/progress` | Detailed progress snapshot |
| `GET` | `/api/v1/jobs/{job_id}/stream` | SSE stream for job events |

### Chunk Routes

| Method | Path | Description |
|--------|------|-------------|
| `GET` | `/api/v1/chunks/{chunk_id}` | Get chunk details |
| `POST` | `/api/v1/chunks/{chunk_id}/result` | Upload encoded chunk result |
| `POST` | `/api/v1/chunks/{chunk_id}/progress` | Report encoding progress |
| `GET` | `/api/v1/chunks/{chunk_id}/source` | Download source chunk file |

### Client Routes

| Method | Path | Description |
|--------|------|-------------|
| `POST` | `/api/v1/clients/register` | Register new client |
| `GET` | `/api/v1/clients` | List clients (admin) |
| `GET` | `/api/v1/clients/{client_id}` | Get client details |
| `POST` | `/api/v1/clients/{client_id}/capabilities` | Report capabilities |
| `POST` | `/api/v1/clients/{client_id}/heartbeat` | HTTP heartbeat (polling mode) |
| `GET` | `/api/v1/clients/{client_id}/chunk` | Poll for next chunk (polling mode) |
| `GET` | `/api/v1/ws/client` | WebSocket upgrade endpoint |

### Encoder Routes

| Method | Path | Description |
|--------|------|-------------|
| `GET` | `/api/v1/encoders` | List available encoders |
| `GET` | `/api/v1/encoders/{encoder_id}` | Get encoder details |
| `GET` | `/api/v1/encoders/{encoder_id}/download` | Download encoder binary |
| `POST` | `/api/v1/encoders` | Register encoder (admin) |

### Admin Routes

| Method | Path | Description |
|--------|------|-------------|
| `GET` | `/api/v1/admin/metrics` | System metrics snapshot |
| `GET` | `/api/v1/admin/clients` | All clients with trust scores |
| `POST` | `/api/v1/admin/clients/{id}/ban` | Ban client |
| `GET` | `/api/v1/admin/jobs` | All jobs across all users |

### Streaming Routes

| Method | Path | Description |
|--------|------|-------------|
| `GET` | `/api/v1/stream/jobs` | SSE stream for all user jobs |
| `GET` | `/api/v1/stream/jobs/{job_id}` | SSE stream for specific job |
| `GET` | `/api/v1/ws/jobs` | WebSocket for job updates |

---

## 8. Scheduling Algorithm

### Priority Model

Each schedulable unit has a **composite priority score**:

```
chunk_score = (job_priority * 0.7) + (chunk_priority * 0.3)
```

Where `job_priority` and `chunk_priority` are integers 0–100 (higher = more urgent).

### Scheduler State Machine

```mermaid
stateDiagram-v2
    [*] --> Pending: chunk created
    Pending --> Assigned: client available
    Assigned --> Encoding: client_accepted
    Encoding --> Complete: chunk_complete
    Encoding --> Failed: chunk_failed or timeout
    Failed --> Pending: retry_count < max_retries
    Failed --> Degraded: retry_count >= max_retries
    Assigned --> Pending: client_timeout
    Assigned --> Pending: chunk_abort
    Degraded --> [*]: manual intervention
    Complete --> [*]
```

### Assignment Algorithm (Pseudocode)

```
function assign_next_chunk(available_clients):
    // 1. Get highest-priority pending chunk
    chunk = priority_queue.peek()
    if chunk is None: return

    // 2. Filter clients that have required encoder
    eligible = available_clients
        .filter(c => c.has_encoder(chunk.encoder))
        .filter(c => c.trust_score >= MIN_TRUST_THRESHOLD)
        .filter(c => c.current_load < MAX_LOAD_THRESHOLD)

    if eligible is empty: return

    // 3. Match chunk size to client capability
    if chunk.estimated_cost > LARGE_CHUNK_THRESHOLD:
        // Prefer faster clients for large chunks
        eligible.sort_by(c => -c.performance_score)
    else:
        // Smaller chunks can go to slower clients
        eligible.sort_by(c => c.current_load)

    // 4. Apply trust score weighting
    weighted = eligible.map(c => (c, c.trust_score * c.performance_score))
    client = weighted.max_by_weight()

    // 5. Assign
    chunk.status = Assigned
    chunk.assigned_client_id = client.id
    chunk.assigned_at = now()
    priority_queue.pop()
    send_assignment(client, chunk)
```

### Job Saturation Policy

- All chunks of the **highest-priority job** are assigned before any chunk of a lower-priority job
- Exception: if no eligible client can handle the top-priority job's encoder, fall through to next job
- This prevents encoder-incompatible clients from starving

### Retry Policy

| Retry Count | Action |
|-------------|--------|
| 0 → max_retries-1 | Re-enqueue with same priority |
| == max_retries | Mark chunk `degraded`, mark job `degraded` |

Retry backoff: exponential, capped at 60 seconds.

---

## 9. Trust Scoring Model

### Score Range

- **1.0** = fully trusted (new clients start here)
- **0.0** = banned threshold
- Minimum operational threshold: **0.3**

### Score Adjustments

| Event | Delta | Rationale |
|-------|-------|-----------|
| Chunk completed on time | +0.01 | Positive reinforcement |
| Chunk completed late (< 2x expected) | 0.00 | Neutral |
| Chunk completed very late (> 2x expected) | -0.02 | Unreliable timing |
| Chunk timeout (heartbeat lost) | -0.05 | Connection unreliable |
| Chunk failed (encoder error) | -0.03 | Execution failure |
| Output hash mismatch / corrupt | -0.15 | Serious integrity issue |
| Consecutive successes (10+) | +0.05 bonus | Sustained reliability |
| Manual admin restore | +N | Admin override |

### Score Decay

- Scores decay toward **0.8** over time if client is inactive (prevents stale high scores)
- Decay rate: `-0.001` per hour of inactivity, floored at 0.8

### Trust Tiers

| Score Range | Tier | Behavior |
|-------------|------|----------|
| 0.9 – 1.0 | Trusted | Gets large/high-priority chunks |
| 0.7 – 0.9 | Reliable | Normal scheduling |
| 0.5 – 0.7 | Cautious | Smaller chunks, more monitoring |
| 0.3 – 0.5 | Probation | Only gets low-priority chunks |
| < 0.3 | Suspended | No new assignments |

### Performance Score

Separate from trust score. Measures encoding speed:

```
performance_score = (expected_ms / actual_ms) * cpu_score_factor
```

Maintained as exponential moving average (EMA) with α = 0.2.

---

## 10. Failure Handling Strategy

### Client Failure Scenarios

| Scenario | Detection | Response |
|----------|-----------|----------|
| Heartbeat timeout | No ping within `heartbeat_timeout_ms` | Mark client unstable, reassign chunks |
| WS disconnect | TCP close / error | Immediate reassignment |
| Chunk timeout | No progress update within `chunk_timeout_ms` | Abort chunk, reassign |
| Corrupt output | Hash/duration mismatch | Reject result, penalize trust, retry |
| Encoder crash | Non-zero exit code | Mark chunk failed, retry |
| Client ban | Admin action | Abort all assigned chunks, reassign |

### Chunk Failure Flow

```mermaid
flowchart TD
    A[Chunk Fails] --> B{retry_count < max?}
    B -->|Yes| C[Increment retry_count]
    C --> D[Re-enqueue chunk as Pending]
    D --> E[Apply trust penalty to client]
    B -->|No| F[Mark chunk Degraded]
    F --> G[Mark job Degraded]
    G --> H[Notify user via SSE/WS]
    H --> I[Await manual intervention]
```

### Job Abort Flow

When a job is aborted:
1. All `assigned` chunks → send `chunk_abort` to clients
2. All `pending` chunks → removed from scheduler queue
3. Job status → `aborted`
4. Partial results retained in storage (configurable)

### Server Restart Recovery

On server startup:
1. Load all `encoding` chunks from DB
2. Check if assigned clients are still connected
3. If not: reset chunks to `pending`, re-enqueue
4. Resume scheduler

---

## 11. Example Message Payloads

### capability_report

```json
{
  "protocol_version": "1.0",
  "message_id": "c3d4e5f6-...",
  "timestamp": "2026-02-28T00:01:00Z",
  "type": "capability_report",
  "payload": {
    "client_id": "550e8400-e29b-41d4-a716-446655440000",
    "cpu_cores": 16,
    "cpu_threads": 32,
    "ram_total_mb": 65536,
    "ram_free_mb": 48000,
    "cpu_score": 2.4,
    "gpu_available": false,
    "gpu_type": null,
    "current_load": 0.05,
    "available_encoders": [
      {
        "name": "ffmpeg",
        "version": "6.1.0",
        "hash": "sha256:abc123..."
      },
      {
        "name": "svt-av1",
        "version": "1.8.0",
        "hash": "sha256:def456..."
      }
    ]
  }
}
```

### chunk_assignment

```json
{
  "protocol_version": "1.0",
  "message_id": "d4e5f6a7-...",
  "timestamp": "2026-02-28T00:01:05Z",
  "type": "chunk_assignment",
  "payload": {
    "chunk_id": "660e8400-e29b-41d4-a716-446655440001",
    "job_id": "770e8400-e29b-41d4-a716-446655440002",
    "scene_index": 3,
    "chunk_type": "video",
    "source_url": "/api/v1/chunks/660e8400-.../source",
    "start_time_ms": 45000,
    "duration_ms": 8500,
    "encoder": {
      "name": "svt-av1",
      "version": "1.8.0"
    },
    "encoder_params": {
      "preset": 6,
      "crf": 28,
      "film_grain": 8,
      "hdr": true
    },
    "output_format": "ivf",
    "expected_duration_ms": 120000,
    "priority": 85
  }
}
```

### chunk_progress

```json
{
  "protocol_version": "1.0",
  "message_id": "e5f6a7b8-...",
  "timestamp": "2026-02-28T00:02:30Z",
  "type": "chunk_progress",
  "payload": {
    "chunk_id": "660e8400-e29b-41d4-a716-446655440001",
    "progress_pct": 42.5,
    "fps_current": 18.3,
    "frames_done": 204,
    "frames_total": 480,
    "eta_seconds": 15,
    "encoder_stderr_tail": "frame=204 fps=18.3 q=28.0 size=1024kB time=00:00:08.16"
  }
}
```

### chunk_complete

```json
{
  "protocol_version": "1.0",
  "message_id": "f6a7b8c9-...",
  "timestamp": "2026-02-28T00:03:45Z",
  "type": "chunk_complete",
  "payload": {
    "chunk_id": "660e8400-e29b-41d4-a716-446655440001",
    "output_hash": "sha256:789abc...",
    "output_size_bytes": 2097152,
    "frames_encoded": 480,
    "wall_time_ms": 95000,
    "cpu_time_ms": 1520000,
    "fps_average": 5.05,
    "upload_url": "/api/v1/chunks/660e8400-.../result"
  }
}
```

### job_status (SSE event)

```json
{
  "event": "job_progress",
  "data": {
    "job_id": "770e8400-e29b-41d4-a716-446655440002",
    "status": "encoding",
    "total_chunks": 24,
    "completed_chunks": 7,
    "failed_chunks": 0,
    "progress_pct": 29.2,
    "eta_seconds": 340,
    "active_clients": [
      {
        "client_id": "550e8400-...",
        "chunk_id": "660e8400-...",
        "chunk_progress_pct": 42.5
      }
    ],
    "reassembly_status": "waiting"
  }
}
```

---

## 12. Incremental Roadmap

### v1 — Proof of Concept (Single Server, Trusted Network)

**Goal:** Working end-to-end pipeline on a single machine with a few clients.

**Scope:**
- [ ] Workspace + crate skeleton
- [ ] `common` types and protocol messages
- [ ] SQLite DB layer with migrations
- [ ] Basic job submission API (file upload)
- [ ] Scene splitting via ffprobe subprocess
- [ ] Physical chunk extraction via ffmpeg
- [ ] WebSocket client connection + authentication
- [ ] Capability reporting
- [ ] Priority scheduler (basic BinaryHeap)
- [ ] Chunk assignment via WebSocket
- [ ] Client executor (ffmpeg subprocess)
- [ ] Progress reporting
- [ ] Chunk result upload (multipart HTTP)
- [ ] Basic reassembly (ffmpeg concat)
- [ ] SSE job status stream
- [ ] Trust score tracking (basic)
- [ ] Effort recording
- [ ] HTTP polling fallback for clients
- [ ] Server restart recovery

**Not in v1:**
- VMAF validation
- GPU scheduling
- Object storage
- Multi-server clustering
- Quota system

### v2 — Production Hardening

**Goal:** Internet-facing deployment, multiple users, reliability.

**Scope:**
- [ ] PostgreSQL support in DB layer
- [ ] API key management UI/API
- [ ] Rate limiting + quota system (per-user)
- [ ] VMAF/SSIM output validation
- [ ] Encoder binary hosting + versioned downloads
- [ ] HDR metadata preservation
- [ ] Intelligent chunk size balancing (based on client history)
- [ ] Resume interrupted jobs
- [ ] Admin dashboard API
- [ ] OpenTelemetry tracing integration
- [ ] Prometheus metrics endpoint
- [ ] Configurable retry policies
- [ ] Job priority API (user-adjustable)
- [ ] Deterministic reassembly constraints
- [ ] Comprehensive audit logging

### v3 — Scale-Out

**Goal:** Thousands of clients, multi-server clustering.

**Scope:**
- [ ] Multi-server coordinator (Raft or external consensus)
- [ ] Distributed scheduler (consistent hashing or central coordinator)
- [ ] Object storage backend (S3-compatible)
- [ ] GPU scheduling abstraction
- [ ] Plugin encoder system (WASM sandbox or subprocess protocol)
- [ ] Streaming chunk extraction (frame-accurate HTTP seek)
- [ ] UDP lightweight heartbeat/progress packets
- [ ] Horizontal API server scaling (stateless API + shared DB)
- [ ] Job dependency graphs (encode → transcode → package)
- [ ] CDN integration for output delivery
- [ ] Multi-region support

---

## 13. Security Considerations

### Authentication

| Concern | Mitigation |
|---------|-----------|
| API key exposure | Keys stored as bcrypt/argon2 hashes in DB; transmitted over TLS only |
| Client impersonation | UUID + API key pair required; server rejects duplicate UUIDs |
| Replay attacks | Message IDs (UUID v4) + timestamp validation (±5 min window) |
| Brute force | Rate limiting on auth endpoints (tower middleware) |

### Input Validation

| Concern | Mitigation |
|---------|-----------|
| Path traversal in uploads | Canonical path validation; uploads to isolated directory |
| Malicious encoder params | Allowlist of valid encoder parameter keys |
| Oversized uploads | Configurable max upload size enforced at HTTP layer |
| URL source injection | URL allowlist/blocklist; SSRF protection via reqwest config |

### Client Security

| Concern | Mitigation |
|---------|-----------|
| Malicious client output | SHA-256 hash verification of all uploaded chunks |
| Client resource abuse | Trust score system; rate limiting on result uploads |
| Encoder binary tampering | Hash verification before execution |
| No sandboxing (v1) | Documented limitation; v3 adds WASM plugin sandbox |

### Transport Security

- TLS required for all production deployments (termination at reverse proxy or native)
- WebSocket connections over WSS only in production
- Internal service communication can use mTLS in v3

### Secrets Management

- API keys never logged
- DB connection strings via environment variables only
- No secrets in config files committed to VCS

---

## 14. Scalability Analysis

### Single Server (v1)

| Component | Capacity | Notes |
|-----------|----------|-------|
| API layer (Axum) | ~50k req/s | Tokio async, minimal overhead |
| WebSocket connections | ~10k concurrent | Per-server, limited by file descriptors |
| Scheduler | ~100k chunks/s | In-memory BinaryHeap, lock-free possible |
| SQLite DB | ~1k writes/s | WAL mode; bottleneck at high concurrency |
| Storage I/O | Disk-bound | NVMe recommended for chunk staging |

### Scaling Path

```mermaid
graph LR
    A[v1: Single Server\nSQLite + Local FS] -->|DB migration| B[v2: Single Server\nPostgreSQL + Local FS]
    B -->|Storage abstraction| C[v2.5: Single Server\nPostgreSQL + Object Storage]
    C -->|Stateless API| D[v3: Multi-Server\nShared DB + Object Storage]
    D -->|Distributed scheduler| E[v3+: Full Cluster\nRaft Coordinator]
```

### Bottleneck Mitigation

| Bottleneck | v1 Mitigation | v2+ Mitigation |
|------------|---------------|----------------|
| DB writes | SQLite WAL mode | PostgreSQL connection pool |
| Chunk staging I/O | Fast local disk | Object storage (S3) |
| Scheduler lock contention | Single-threaded scheduler actor | Sharded queues |
| WS connection limit | Increase ulimits | Multiple API servers |
| Scene splitting CPU | Async subprocess | Dedicated worker pool |

---

## 15. Potential Bottlenecks

### Identified Bottlenecks

1. **Scene Splitting is CPU-Intensive**
   - ffprobe/av-scenechange blocks during analysis
   - Mitigation: Run in `tokio::task::spawn_blocking`, limit concurrent splits

2. **Chunk Upload Throughput**
   - Many clients uploading simultaneously saturates disk I/O
   - Mitigation: Async streaming writes; object storage in v2

3. **SQLite Write Contention**
   - Progress updates from hundreds of clients hit DB simultaneously
   - Mitigation: Batch progress updates; in-memory progress cache with periodic flush

4. **Reassembly is Sequential**
   - ffmpeg concat is single-threaded per job
   - Mitigation: Queue reassembly jobs; limit concurrent reassemblies

5. **Scheduler Lock**
   - Single priority queue accessed by all client connections
   - Mitigation: `tokio::sync::Mutex` with short critical sections; v3 uses actor model

6. **Memory for Large Jobs**
   - Jobs with thousands of chunks load all chunk metadata
   - Mitigation: Paginated chunk loading; lazy chunk manifest

7. **WebSocket Fan-out for Status Updates**
   - Broadcasting job updates to many subscribers
   - Mitigation: `tokio::sync::broadcast` channel; SSE for read-only consumers

---

## 16. Suggested Directory Structure

```
video-encoder/
├── Cargo.toml                          # workspace
├── Cargo.lock
├── .env.example
├── config/
│   ├── server.toml.example
│   └── client.toml.example
├── docs/
│   ├── api.md
│   ├── protocol.md
│   └── deployment.md
├── migrations/
│   ├── 001_initial_schema.sql
│   ├── 002_add_trust_history.sql
│   └── ...
├── scripts/
│   ├── dev-server.sh
│   └── dev-client.sh
├── crates/
│   ├── common/
│   │   ├── Cargo.toml
│   │   └── src/
│   │       ├── lib.rs
│   │       ├── types/
│   │       │   ├── mod.rs
│   │       │   ├── job.rs
│   │       │   ├── chunk.rs
│   │       │   ├── client.rs
│   │       │   ├── encoder.rs
│   │       │   └── user.rs
│   │       ├── protocol/
│   │       │   ├── mod.rs
│   │       │   ├── messages.rs
│   │       │   └── version.rs
│   │       ├── errors.rs
│   │       └── config.rs
│   │
│   ├── db/
│   │   ├── Cargo.toml
│   │   └── src/
│   │       ├── lib.rs
│   │       ├── traits.rs
│   │       ├── models/
│   │       │   ├── mod.rs
│   │       │   ├── job.rs
│   │       │   ├── chunk.rs
│   │       │   └── client.rs
│   │       ├── sqlite/
│   │       │   ├── mod.rs
│   │       │   ├── jobs.rs
│   │       │   ├── chunks.rs
│   │       │   └── clients.rs
│   │       └── migrations.rs
│   │
│   ├── scheduler/
│   │   ├── Cargo.toml
│   │   └── src/
│   │       ├── lib.rs
│   │       ├── engine.rs
│   │       ├── policy.rs
│   │       ├── priority_queue.rs
│   │       ├── assignment.rs
│   │       └── retry.rs
│   │
│   ├── scene-splitter/
│   │   ├── Cargo.toml
│   │   └── src/
│   │       ├── lib.rs
│   │       ├── detector.rs
│   │       ├── extractor.rs
│   │       ├── manifest.rs
│   │       └── audio.rs
│   │
│   ├── reassembly/
│   │   ├── Cargo.toml
│   │   └── src/
│   │       ├── lib.rs
│   │       ├── concatenator.rs
│   │       ├── remuxer.rs
│   │       ├── validator.rs
│   │       ├── vmaf.rs
│   │       └── state_machine.rs
│   │
│   ├── metrics/
│   │   ├── Cargo.toml
│   │   └── src/
│   │       ├── lib.rs
│   │       ├── effort.rs
│   │       ├── trust.rs
│   │       ├── performance.rs
│   │       └── history.rs
│   │
│   ├── storage/
│   │   ├── Cargo.toml
│   │   └── src/
│   │       ├── lib.rs
│   │       ├── traits.rs
│   │       ├── filesystem.rs
│   │       └── paths.rs
│   │
│   ├── server/
│   │   ├── Cargo.toml
│   │   └── src/
│   │       ├── main.rs
│   │       ├── state.rs
│   │       ├── config.rs
│   │       ├── api/
│   │       │   ├── mod.rs
│   │       │   ├── routes.rs
│   │       │   ├── auth.rs
│   │       │   ├── jobs.rs
│   │       │   ├── chunks.rs
│   │       │   ├── clients.rs
│   │       │   ├── encoders.rs
│   │       │   └── stream.rs
│   │       └── services/
│   │           ├── mod.rs
│   │           ├── job_manager.rs
│   │           ├── client_manager.rs
│   │           └── chunk_dispatcher.rs
│   │
│   └── client/
│       ├── Cargo.toml
│       └── src/
│           ├── main.rs
│           ├── config.rs
│           ├── capabilities.rs
│           ├── executor.rs
│           ├── progress.rs
│           ├── encoder_manager.rs
│           └── connection/
│               ├── mod.rs
│               ├── websocket.rs
│               └── polling.rs
│
└── tests/
    ├── integration/
    │   ├── job_lifecycle.rs
    │   ├── client_connection.rs
    │   └── scheduler.rs
    └── fixtures/
        └── sample_video.mp4
```

---

## Appendix: Key Rust Trait Interfaces

### DbBackend Trait

```rust
#[async_trait]
pub trait DbBackend: Send + Sync + 'static {
    // Jobs
    async fn create_job(&self, job: &NewJob) -> Result<Job>;
    async fn get_job(&self, id: &Uuid) -> Result<Option<Job>>;
    async fn update_job_status(&self, id: &Uuid, status: JobStatus) -> Result<()>;
    async fn list_jobs(&self, filter: &JobFilter) -> Result<Vec<Job>>;

    // Chunks
    async fn create_chunks(&self, chunks: &[NewChunk]) -> Result<Vec<Chunk>>;
    async fn get_chunk(&self, id: &Uuid) -> Result<Option<Chunk>>;
    async fn update_chunk_status(&self, id: &Uuid, status: ChunkStatus) -> Result<()>;
    async fn assign_chunk(&self, chunk_id: &Uuid, client_id: &Uuid) -> Result<()>;
    async fn get_pending_chunks(&self, limit: usize) -> Result<Vec<Chunk>>;

    // Clients
    async fn register_client(&self, client: &NewClient) -> Result<Client>;
    async fn get_client(&self, id: &Uuid) -> Result<Option<Client>>;
    async fn update_client_trust(&self, id: &Uuid, score: f64) -> Result<()>;
    async fn update_client_last_seen(&self, id: &Uuid) -> Result<()>;

    // Effort
    async fn record_effort(&self, record: &EffortRecord) -> Result<()>;
    async fn get_client_effort(&self, client_id: &Uuid) -> Result<EffortSummary>;
}
```

### StorageBackend Trait

```rust
#[async_trait]
pub trait StorageBackend: Send + Sync + 'static {
    async fn store_chunk_source(&self, job_id: &Uuid, chunk_id: &Uuid, data: Bytes) -> Result<StoragePath>;
    async fn get_chunk_source(&self, path: &StoragePath) -> Result<impl AsyncRead>;
    async fn store_chunk_result(&self, chunk_id: &Uuid, data: Bytes) -> Result<StoragePath>;
    async fn get_chunk_result(&self, path: &StoragePath) -> Result<impl AsyncRead>;
    async fn store_final_output(&self, job_id: &Uuid, data: Bytes) -> Result<StoragePath>;
    async fn delete_job_artifacts(&self, job_id: &Uuid) -> Result<()>;
}
```

### SchedulingPolicy Trait

```rust
pub trait SchedulingPolicy: Send + Sync {
    fn score_chunk(&self, chunk: &Chunk, job: &Job) -> f64;
    fn select_client<'a>(&self, chunk: &Chunk, clients: &'a [ClientInfo]) -> Option<&'a ClientInfo>;
    fn should_retry(&self, chunk: &Chunk) -> bool;
}
```

### ConnectionStrategy Trait (Client)

```rust
#[async_trait]
pub trait ConnectionStrategy: Send + Sync {
    async fn connect(&mut self, server_url: &str, auth: &Auth) -> Result<()>;
    async fn send_message(&mut self, msg: &Message) -> Result<()>;
    async fn receive_message(&mut self) -> Result<Option<Message>>;
    async fn disconnect(&mut self) -> Result<()>;
    fn is_connected(&self) -> bool;
}
```
