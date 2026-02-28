<script lang="ts">
  import { onMount } from 'svelte';
  import { goto } from '$app/navigation';
  import { jobs, jobProgressPct, statusBadge, type Job, type JobStatus } from '$lib/api';
  import { isLoggedIn, toasts } from '$lib/stores';

  let allJobs: Job[] = [];
  let loading = true;
  let filterStatus: JobStatus | '' = '';

  const statusOptions: Array<{ value: JobStatus | ''; label: string }> = [
    { value: '', label: 'All statuses' },
    { value: 'encoding', label: 'Encoding' },
    { value: 'queued', label: 'Queued' },
    { value: 'complete', label: 'Complete' },
    { value: 'failed', label: 'Failed' },
    { value: 'aborted', label: 'Aborted' },
  ];

  onMount(async () => {
    if (!$isLoggedIn) { goto('/login'); return; }
    await load();
  });

  async function load() {
    loading = true;
    try {
      allJobs = await jobs.list(filterStatus ? { status: filterStatus } : {});
    } catch (e) {
      toasts.error('Failed to load jobs');
    } finally {
      loading = false;
    }
  }

  async function abortJob(id: string) {
    if (!confirm('Abort this job?')) return;
    try {
      await jobs.abort(id);
      toasts.success('Job aborted');
      await load();
    } catch (e) {
      toasts.error('Failed to abort job');
    }
  }

  function formatDate(iso: string) {
    return new Date(iso).toLocaleString();
  }
</script>

<div class="p-6 space-y-5">
  <div class="flex items-center justify-between">
    <h1 class="text-2xl font-bold text-white">Jobs</h1>
    <div class="flex items-center gap-3">
      <select
        bind:value={filterStatus}
        on:change={load}
        class="bg-gray-800 border border-gray-700 text-gray-300 text-sm rounded-lg px-3 py-2 focus:outline-none focus:ring-2 focus:ring-indigo-500"
      >
        {#each statusOptions as opt}
          <option value={opt.value}>{opt.label}</option>
        {/each}
      </select>
      <a
        href="/submit"
        class="bg-indigo-600 hover:bg-indigo-500 text-white text-sm font-semibold px-4 py-2 rounded-lg transition-colors"
      >
        ➕ New Job
      </a>
    </div>
  </div>

  {#if loading}
    <div class="text-center text-gray-500 py-16">Loading jobs…</div>
  {:else if allJobs.length === 0}
    <div class="text-center py-16">
      <div class="text-4xl mb-3">📭</div>
      <p class="text-gray-400">No jobs found.</p>
    </div>
  {:else}
    <div class="bg-gray-900 rounded-xl border border-gray-800 overflow-hidden">
      <table class="w-full text-sm">
        <thead>
          <tr class="text-left text-gray-500 border-b border-gray-800 bg-gray-900/50">
            <th class="px-4 py-3">ID</th>
            <th class="px-4 py-3">Codec</th>
            <th class="px-4 py-3">Status</th>
            <th class="px-4 py-3">Progress</th>
            <th class="px-4 py-3">Priority</th>
            <th class="px-4 py-3">Created</th>
            <th class="px-4 py-3"></th>
          </tr>
        </thead>
        <tbody class="divide-y divide-gray-800">
          {#each allJobs as job}
            {@const pct = jobProgressPct(job)}
            <tr class="hover:bg-gray-800/50 transition-colors">
              <td class="px-4 py-3">
                <a href="/jobs/{job.id}" class="font-mono text-xs text-indigo-400 hover:text-indigo-300">
                  {job.id.slice(0, 8)}…
                </a>
              </td>
              <td class="px-4 py-3 text-gray-300">
                <span class="font-semibold">{job.codec.toUpperCase()}</span>
                <span class="text-gray-500 ml-1">via {job.encoder_name}</span>
              </td>
              <td class="px-4 py-3">
                <span class="text-xs px-2 py-0.5 rounded-full {statusBadge(job.status)}">
                  {job.status}
                </span>
              </td>
              <td class="px-4 py-3">
                <div class="flex items-center gap-2">
                  <div class="w-20 bg-gray-700 rounded-full h-1.5">
                    <div
                      class="bg-indigo-500 h-1.5 rounded-full"
                      style="width: {pct}%"
                    ></div>
                  </div>
                  <span class="text-xs text-gray-400">{pct}%</span>
                </div>
                <div class="text-xs text-gray-600 mt-0.5">{job.completed_chunks}/{job.total_chunks} chunks</div>
              </td>
              <td class="px-4 py-3 text-gray-400">{job.priority}</td>
              <td class="px-4 py-3 text-xs text-gray-500">{formatDate(job.created_at)}</td>
              <td class="px-4 py-3">
                <div class="flex items-center gap-2">
                  <a
                    href="/jobs/{job.id}"
                    class="text-xs text-gray-400 hover:text-white transition-colors"
                  >
                    View
                  </a>
                  {#if ['encoding', 'queued', 'splitting', 'pending'].includes(job.status)}
                    <button
                      on:click={() => abortJob(job.id)}
                      class="text-xs text-red-500 hover:text-red-400 transition-colors"
                    >
                      Abort
                    </button>
                  {/if}
                </div>
              </td>
            </tr>
          {/each}
        </tbody>
      </table>
    </div>
  {/if}
</div>
