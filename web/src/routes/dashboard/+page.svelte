<script lang="ts">
  import { onMount } from 'svelte';
  import { goto } from '$app/navigation';
  import { jobs, clients, jobProgressPct, statusBadge, type Job, type ClientInfo } from '$lib/api';
  import { isLoggedIn, toasts } from '$lib/stores';

  let recentJobs: Job[] = [];
  let connectedClients: ClientInfo[] = [];
  let loading = true;

  onMount(async () => {
    if (!$isLoggedIn) { goto('/login'); return; }
    await refresh();
    const interval = setInterval(refresh, 10000);
    return () => clearInterval(interval);
  });

  async function refresh() {
    try {
      [recentJobs, connectedClients] = await Promise.all([
        jobs.list({ limit: 10 }),
        clients.list(),
      ]);
    } catch (e) {
      toasts.error('Failed to load dashboard data');
    } finally {
      loading = false;
    }
  }

  $: activeJobs = recentJobs.filter(j => ['encoding', 'queued', 'splitting', 'reassembling'].includes(j.status));
  $: completedJobs = recentJobs.filter(j => j.status === 'complete');
  $: failedJobs = recentJobs.filter(j => ['failed', 'degraded', 'aborted'].includes(j.status));
  $: onlineClients = connectedClients.filter(c => c.status === 'online');
</script>

<div class="p-6 space-y-6">
  <div class="flex items-center justify-between">
    <h1 class="text-2xl font-bold text-white">Dashboard</h1>
    <button
      on:click={refresh}
      class="text-sm text-gray-400 hover:text-white transition-colors flex items-center gap-1"
    >
      🔄 Refresh
    </button>
  </div>

  <!-- Stats cards -->
  <div class="grid grid-cols-2 lg:grid-cols-4 gap-4">
    <div class="bg-gray-900 rounded-xl border border-gray-800 p-4">
      <div class="text-3xl font-bold text-blue-400">{activeJobs.length}</div>
      <div class="text-sm text-gray-400 mt-1">Active Jobs</div>
    </div>
    <div class="bg-gray-900 rounded-xl border border-gray-800 p-4">
      <div class="text-3xl font-bold text-green-400">{completedJobs.length}</div>
      <div class="text-sm text-gray-400 mt-1">Completed</div>
    </div>
    <div class="bg-gray-900 rounded-xl border border-gray-800 p-4">
      <div class="text-3xl font-bold text-red-400">{failedJobs.length}</div>
      <div class="text-sm text-gray-400 mt-1">Failed</div>
    </div>
    <div class="bg-gray-900 rounded-xl border border-gray-800 p-4">
      <div class="text-3xl font-bold text-indigo-400">{onlineClients.length}</div>
      <div class="text-sm text-gray-400 mt-1">Online Clients</div>
    </div>
  </div>

  <!-- Active jobs -->
  {#if activeJobs.length > 0}
    <div class="bg-gray-900 rounded-xl border border-gray-800 p-5">
      <h2 class="text-lg font-semibold text-white mb-4">Active Encoding Jobs</h2>
      <div class="space-y-4">
        {#each activeJobs as job}
          {@const pct = jobProgressPct(job)}
          <a href="/jobs/{job.id}" class="block hover:bg-gray-800 rounded-lg p-3 -mx-3 transition-colors">
            <div class="flex items-center justify-between mb-2">
              <div class="flex items-center gap-3">
                <span class="text-sm font-mono text-gray-400">{job.id.slice(0, 8)}…</span>
                <span class="text-sm text-white">{job.codec.toUpperCase()} · {job.encoder_name}</span>
              </div>
              <span class="text-xs px-2 py-0.5 rounded-full {statusBadge(job.status)}">
                {job.status}
              </span>
            </div>
            <div class="flex items-center gap-3">
              <div class="flex-1 bg-gray-700 rounded-full h-2">
                <div
                  class="bg-indigo-500 h-2 rounded-full transition-all duration-500"
                  style="width: {pct}%"
                ></div>
              </div>
              <span class="text-xs text-gray-400 w-10 text-right">{pct}%</span>
            </div>
            <div class="text-xs text-gray-500 mt-1">
              {job.completed_chunks}/{job.total_chunks} chunks
            </div>
          </a>
        {/each}
      </div>
    </div>
  {/if}

  <!-- Connected clients -->
  {#if connectedClients.length > 0}
    <div class="bg-gray-900 rounded-xl border border-gray-800 p-5">
      <h2 class="text-lg font-semibold text-white mb-4">Worker Clients</h2>
      <div class="overflow-x-auto">
        <table class="w-full text-sm">
          <thead>
            <tr class="text-left text-gray-500 border-b border-gray-800">
              <th class="pb-2 pr-4">Hostname</th>
              <th class="pb-2 pr-4">Status</th>
              <th class="pb-2 pr-4">Trust</th>
              <th class="pb-2 pr-4">Chunks Done</th>
              <th class="pb-2">Last Seen</th>
            </tr>
          </thead>
          <tbody class="divide-y divide-gray-800">
            {#each connectedClients as client}
              <tr class="text-gray-300">
                <td class="py-2 pr-4 font-mono text-xs">{client.hostname ?? client.id.slice(0, 8)}</td>
                <td class="py-2 pr-4">
                  <span class="inline-flex items-center gap-1">
                    <span class="w-2 h-2 rounded-full {client.status === 'online' ? 'bg-green-400' : 'bg-gray-500'}"></span>
                    {client.status}
                  </span>
                </td>
                <td class="py-2 pr-4">
                  <div class="flex items-center gap-2">
                    <div class="w-16 bg-gray-700 rounded-full h-1.5">
                      <div
                        class="h-1.5 rounded-full {client.trust_score >= 0.7 ? 'bg-green-400' : client.trust_score >= 0.4 ? 'bg-yellow-400' : 'bg-red-400'}"
                        style="width: {client.trust_score * 100}%"
                      ></div>
                    </div>
                    <span class="text-xs">{(client.trust_score * 100).toFixed(0)}%</span>
                  </div>
                </td>
                <td class="py-2 pr-4">{client.total_chunks}</td>
                <td class="py-2 text-xs text-gray-500">
                  {new Date(client.last_seen).toLocaleTimeString()}
                </td>
              </tr>
            {/each}
          </tbody>
        </table>
      </div>
    </div>
  {/if}

  {#if loading}
    <div class="text-center text-gray-500 py-12">Loading…</div>
  {:else if recentJobs.length === 0 && connectedClients.length === 0}
    <div class="text-center py-16">
      <div class="text-5xl mb-4">🎬</div>
      <h3 class="text-xl font-semibold text-white mb-2">No activity yet</h3>
      <p class="text-gray-400 mb-6">Submit your first encoding job to get started.</p>
      <a
        href="/submit"
        class="inline-flex items-center gap-2 bg-indigo-600 hover:bg-indigo-500 text-white font-semibold px-6 py-3 rounded-lg transition-colors"
      >
        ➕ Submit a Job
      </a>
    </div>
  {/if}
</div>
