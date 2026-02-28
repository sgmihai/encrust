<script lang="ts">
  import { onMount, onDestroy } from 'svelte';
  import { goto } from '$app/navigation';
  import { page } from '$app/stores';
  import { jobs, jobProgressPct, statusBadge, type Job, type Chunk } from '$lib/api';
  import { isLoggedIn, toasts } from '$lib/stores';

  let job: Job | null = null;
  let chunks: Chunk[] = [];
  let loading = true;
  let eventSource: EventSource | null = null;

  $: jobId = $page.params.id;

  onMount(async () => {
    if (!$isLoggedIn) { goto('/login'); return; }
    await loadJob();
    startSSE();
  });

  onDestroy(() => {
    eventSource?.close();
  });

  async function loadJob() {
    loading = true;
    try {
      [job, chunks] = await Promise.all([
        jobs.get(jobId),
        jobs.chunks(jobId),
      ]);
    } catch (e) {
      toasts.error('Failed to load job');
    } finally {
      loading = false;
    }
  }

  function startSSE() {
    eventSource = jobs.stream(jobId);
    eventSource.addEventListener('job_progress', (e: MessageEvent) => {
      try {
        const data = JSON.parse(e.data);
        if (job) {
          job = {
            ...job,
            status: data.status,
            completed_chunks: data.completed_chunks,
            total_chunks: data.total_chunks,
          };
        }
      } catch {}
    });
    eventSource.onerror = () => {
      // Reconnect handled by browser
    };
  }

  async function abortJob() {
    if (!confirm('Abort this job?')) return;
    try {
      await jobs.abort(jobId);
      toasts.success('Job aborted');
      await loadJob();
    } catch (e) {
      toasts.error('Failed to abort job');
    }
  }

  function formatMs(ms: number): string {
    if (ms < 1000) return `${ms}ms`;
    if (ms < 60000) return `${(ms / 1000).toFixed(1)}s`;
    return `${Math.floor(ms / 60000)}m ${Math.floor((ms % 60000) / 1000)}s`;
  }

  function formatDate(iso: string | null): string {
    if (!iso) return '—';
    return new Date(iso).toLocaleString();
  }
</script>

<div class="p-6 space-y-6">
  <!-- Header -->
  <div class="flex items-center gap-4">
    <a href="/jobs" class="text-gray-400 hover:text-white transition-colors">← Jobs</a>
    <h1 class="text-2xl font-bold text-white">Job Detail</h1>
  </div>

  {#if loading}
    <div class="text-center text-gray-500 py-16">Loading…</div>
  {:else if !job}
    <div class="text-center py-16 text-gray-400">Job not found.</div>
  {:else}
    {@const pct = jobProgressPct(job)}

    <!-- Job overview card -->
    <div class="bg-gray-900 rounded-xl border border-gray-800 p-6">
      <div class="flex items-start justify-between mb-4">
        <div>
          <div class="font-mono text-sm text-gray-400 mb-1">{job.id}</div>
          <div class="flex items-center gap-3">
            <span class="text-xl font-bold text-white">{job.codec.toUpperCase()}</span>
            <span class="text-gray-400">via {job.encoder_name}</span>
            <span class="text-xs px-2 py-0.5 rounded-full {statusBadge(job.status)}">
              {job.status}
            </span>
          </div>
        </div>
        {#if ['encoding', 'queued', 'splitting', 'pending'].includes(job.status)}
          <button
            on:click={abortJob}
            class="text-sm bg-red-900 hover:bg-red-800 text-red-300 px-4 py-2 rounded-lg transition-colors"
          >
            Abort Job
          </button>
        {/if}
      </div>

      <!-- Progress bar -->
      <div class="mb-4">
        <div class="flex justify-between text-sm text-gray-400 mb-2">
          <span>{job.completed_chunks} / {job.total_chunks} chunks</span>
          <span>{pct}%</span>
        </div>
        <div class="bg-gray-700 rounded-full h-3">
          <div
            class="h-3 rounded-full transition-all duration-700
              {job.status === 'complete' ? 'bg-green-500' :
               job.status === 'failed' ? 'bg-red-500' :
               'bg-indigo-500'}"
            style="width: {pct}%"
          ></div>
        </div>
      </div>

      <!-- Metadata grid -->
      <div class="grid grid-cols-2 md:grid-cols-4 gap-4 text-sm">
        <div>
          <div class="text-gray-500">Priority</div>
          <div class="text-white font-medium">{job.priority}</div>
        </div>
        <div>
          <div class="text-gray-500">Resolution</div>
          <div class="text-white font-medium">{job.resolution ?? 'passthrough'}</div>
        </div>
        <div>
          <div class="text-gray-500">Created</div>
          <div class="text-white font-medium">{formatDate(job.created_at)}</div>
        </div>
        <div>
          <div class="text-gray-500">Completed</div>
          <div class="text-white font-medium">{formatDate(job.completed_at)}</div>
        </div>
      </div>

      {#if job.error_message}
        <div class="mt-4 bg-red-900/30 border border-red-800 rounded-lg p-3 text-sm text-red-300">
          <strong>Error:</strong> {job.error_message}
        </div>
      {/if}
    </div>

    <!-- Chunks table -->
    {#if chunks.length > 0}
      <div class="bg-gray-900 rounded-xl border border-gray-800 overflow-hidden">
        <div class="px-5 py-4 border-b border-gray-800">
          <h2 class="text-lg font-semibold text-white">Chunks ({chunks.length})</h2>
        </div>
        <div class="overflow-x-auto">
          <table class="w-full text-sm">
            <thead>
              <tr class="text-left text-gray-500 border-b border-gray-800">
                <th class="px-4 py-3">#</th>
                <th class="px-4 py-3">Type</th>
                <th class="px-4 py-3">Start</th>
                <th class="px-4 py-3">Duration</th>
                <th class="px-4 py-3">Status</th>
                <th class="px-4 py-3">Progress</th>
                <th class="px-4 py-3">Retries</th>
              </tr>
            </thead>
            <tbody class="divide-y divide-gray-800">
              {#each chunks as chunk}
                <tr class="hover:bg-gray-800/30 transition-colors">
                  <td class="px-4 py-2 text-gray-400">{chunk.scene_index}</td>
                  <td class="px-4 py-2 text-gray-300">{chunk.chunk_type}</td>
                  <td class="px-4 py-2 text-gray-400">{formatMs(chunk.start_time_ms)}</td>
                  <td class="px-4 py-2 text-gray-400">{formatMs(chunk.duration_ms)}</td>
                  <td class="px-4 py-2">
                    <span class="text-xs px-2 py-0.5 rounded-full {statusBadge(chunk.status)}">
                      {chunk.status}
                    </span>
                  </td>
                  <td class="px-4 py-2">
                    <div class="flex items-center gap-2">
                      <div class="w-16 bg-gray-700 rounded-full h-1.5">
                        <div
                          class="h-1.5 rounded-full {chunk.status === 'complete' ? 'bg-green-400' : 'bg-indigo-400'}"
                          style="width: {chunk.progress_pct}%"
                        ></div>
                      </div>
                      <span class="text-xs text-gray-500">{chunk.progress_pct.toFixed(0)}%</span>
                    </div>
                  </td>
                  <td class="px-4 py-2 text-gray-500">{chunk.retry_count}/{chunk.max_retries}</td>
                </tr>
              {/each}
            </tbody>
          </table>
        </div>
      </div>
    {/if}
  {/if}
</div>
