/**
 * Encrust API client
 * Wraps all REST calls to the backend server.
 */

export const API_BASE = import.meta.env.VITE_API_BASE ?? '/api/v1';

// ── Auth store ─────────────────────────────────────────────────────────────────

let _apiKey: string | null = null;

export function setApiKey(key: string) {
  _apiKey = key;
  if (typeof localStorage !== 'undefined') {
    localStorage.setItem('encrust_api_key', key);
  }
}

export function getApiKey(): string | null {
  if (_apiKey) return _apiKey;
  if (typeof localStorage !== 'undefined') {
    _apiKey = localStorage.getItem('encrust_api_key');
  }
  return _apiKey;
}

export function clearApiKey() {
  _apiKey = null;
  if (typeof localStorage !== 'undefined') {
    localStorage.removeItem('encrust_api_key');
  }
}

export function isAuthenticated(): boolean {
  return !!getApiKey();
}

// ── HTTP helpers ───────────────────────────────────────────────────────────────

async function request<T>(
  method: string,
  path: string,
  body?: unknown
): Promise<T> {
  const key = getApiKey();
  const headers: Record<string, string> = {
    'Content-Type': 'application/json',
  };
  if (key) {
    headers['Authorization'] = `Bearer ${key}`;
  }

  const res = await fetch(`${API_BASE}${path}`, {
    method,
    headers,
    body: body !== undefined ? JSON.stringify(body) : undefined,
  });

  if (!res.ok) {
    let msg = `HTTP ${res.status}`;
    try {
      const err = await res.json();
      msg = err.error ?? msg;
    } catch {}
    throw new Error(msg);
  }

  if (res.status === 204) return undefined as T;
  return res.json();
}

const get = <T>(path: string) => request<T>('GET', path);
const post = <T>(path: string, body?: unknown) => request<T>('POST', path, body);
const del = <T>(path: string) => request<T>('DELETE', path);

// ── Types ──────────────────────────────────────────────────────────────────────

export type JobStatus =
  | 'pending' | 'splitting' | 'queued' | 'encoding'
  | 'reassembling' | 'complete' | 'degraded' | 'failed' | 'aborted';

export type ChunkStatus =
  | 'pending' | 'assigned' | 'encoding' | 'complete' | 'failed' | 'degraded';

export interface Job {
  id: string;
  user_id: string;
  priority: number;
  status: JobStatus;
  source_type: 'upload' | 'url';
  source_path: string;
  codec: string;
  encoder_name: string;
  encoder_params: Record<string, unknown>;
  resolution: string | null;
  hdr_to_sdr: boolean;
  reassembly_enabled: boolean;
  output_path: string | null;
  total_chunks: number;
  completed_chunks: number;
  failed_chunks: number;
  created_at: string;
  updated_at: string;
  started_at: string | null;
  completed_at: string | null;
  error_message: string | null;
}

export interface Chunk {
  id: string;
  job_id: string;
  scene_index: number;
  chunk_type: 'video' | 'audio';
  start_time_ms: number;
  duration_ms: number;
  priority: number;
  status: ChunkStatus;
  retry_count: number;
  max_retries: number;
  progress_pct: number;
  eta_seconds: number | null;
  assigned_client_id: string | null;
  error_message: string | null;
}

export interface ClientInfo {
  id: string;
  user_id: string;
  hostname: string | null;
  first_seen: string;
  last_seen: string;
  status: 'online' | 'offline' | 'unstable' | 'banned';
  trust_score: number;
  total_chunks: number;
  failed_chunks: number;
}

export interface CreateJobRequest {
  source_path: string;
  codec: string;
  encoder_name: string;
  encoder_params?: Record<string, unknown>;
  priority?: number;
  resolution?: string;
}

// ── Job API ────────────────────────────────────────────────────────────────────

export const jobs = {
  list: (params?: { status?: string; limit?: number; offset?: number }) => {
    const qs = params
      ? '?' + new URLSearchParams(
          Object.entries(params)
            .filter(([, v]) => v !== undefined)
            .map(([k, v]) => [k, String(v)])
        ).toString()
      : '';
    return get<Job[]>(`/jobs${qs}`);
  },

  get: (id: string) => get<Job>(`/jobs/${id}`),

  create: (req: CreateJobRequest) => post<Job>('/jobs', req),

  abort: (id: string) => del<{ status: string }>(`/jobs/${id}`),

  chunks: (id: string) => get<Chunk[]>(`/jobs/${id}/chunks`),

  /** Returns an EventSource for SSE job progress */
  stream: (id: string): EventSource => {
    const key = getApiKey();
    const url = `${API_BASE}/jobs/${id}/stream${key ? `?api_key=${encodeURIComponent(key)}` : ''}`;
    return new EventSource(url);
  },
};

// ── Client API ─────────────────────────────────────────────────────────────────

export const clients = {
  list: () => get<ClientInfo[]>('/clients'),
  get: (id: string) => get<ClientInfo>(`/clients/${id}`),
};

// ── Encoder API ────────────────────────────────────────────────────────────────

export const encoders = {
  list: () => get<{ encoders: unknown[] }>('/encoders'),
};

// ── Progress helpers ───────────────────────────────────────────────────────────

export function jobProgressPct(job: Job): number {
  if (job.total_chunks === 0) return 0;
  return Math.round((job.completed_chunks / job.total_chunks) * 100);
}

export function statusColor(status: JobStatus | ChunkStatus): string {
  switch (status) {
    case 'complete': return 'text-green-400';
    case 'encoding': return 'text-blue-400';
    case 'queued':
    case 'splitting':
    case 'reassembling': return 'text-yellow-400';
    case 'pending':
    case 'assigned': return 'text-gray-400';
    case 'degraded': return 'text-orange-400';
    case 'failed':
    case 'aborted': return 'text-red-400';
    default: return 'text-gray-400';
  }
}

export function statusBadge(status: JobStatus | ChunkStatus): string {
  switch (status) {
    case 'complete': return 'bg-green-900 text-green-300';
    case 'encoding': return 'bg-blue-900 text-blue-300';
    case 'queued':
    case 'splitting':
    case 'reassembling': return 'bg-yellow-900 text-yellow-300';
    case 'pending':
    case 'assigned': return 'bg-gray-800 text-gray-300';
    case 'degraded': return 'bg-orange-900 text-orange-300';
    case 'failed':
    case 'aborted': return 'bg-red-900 text-red-300';
    default: return 'bg-gray-800 text-gray-300';
  }
}
