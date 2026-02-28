<script lang="ts">
  import { onMount } from 'svelte';
  import { goto } from '$app/navigation';
  import { clients, jobs, type ClientInfo, type Job } from '$lib/api';
  import { isLoggedIn, toasts } from '$lib/stores';

  let allClients: ClientInfo[] = [];
  let allJobs: Job[] = [];
  let loading = true;
  let activeTab: 'clients' | 'jobs' = 'clients';

  onMount(async () => {
    if (!$isLoggedIn) { goto('/login'); return; }
    await refresh();
    const interval = setInterval(refresh, 15000);
    return () => clearInterval(interval);
  });

  async function refresh() {
    try {
      [allClients, allJobs] = await Promise.all([
        clients.list(),
        jobs.list({ limit: 50 }),
      ]);
    } catch (e) {
      toasts.error('Failed to load admin data');
    } finally {
      loading = false;
    }
  }

  function trustTier(score: number): { label: string; color: string } {
    if (score >= 0.9) return { label: 'Trusted', color: 'text-green-400' };
    if (score >= 0.7) return { label: 'Reliable', color: 'text-blue-400' };
    if (score >= 0.5) return { label: 'Cautious', color: 'text-yellow-400' };
    if (score >= 0.3) return { label: 'Probation', color: 'text-orange-400' };
    return { label: 'Suspended', color: 'text-red-400' };
  }

  function formatDate(iso: string) {
    return new Date(iso).toLocaleString();
  }

  // Stats
  $: totalChunksEncoded = allClients.reduce((s, c) => s + c.total_chunks, 0);
  $: totalChunksFailed = allClients.reduce((s, c) => s + c.failed_chunks, 0);
  $: onlineCount = allClients.filter(c => c.status === 'online').length;
  $: avgTrust = allClients.length
    ? (allClients.reduce((s, c) => s + c.trust_score, 0) / allClients.length)
    : 0;
</script>

<div class="p-6 space-y-6">
  <div class="flex items-center justify-between">
    <h1 class="text-2xl font-bold text-white">Admin Panel</h1>
    <button
      on:click={refresh}
      class="text-sm text-gray-400 hover:text-white transition-colors"
    >
      🔄 Refresh
    </button>
  </div>

  <!-- System stats -->
  <div class="grid grid-cols-2 lg:grid-cols-4 gap-4">
    <div class="bg-gray-900 rounded-xl border border-gray-800 p-4">
      <div class="text-3xl font-bold text-indigo-400">{allClients.length}</div>
      <div class="text-sm text-gray-400 mt-1">Total Clients</div>
      <div class="text-xs text-green-400 mt-0.5">{onlineCount} online</div>
    </div>
    <div class="bg-gray-900 rounded-xl border border-gray-800 p-4">
      <div class="text-3xl font-bold text-blue-400">{totalChunksEncoded.toLocaleString()}</div>
      <div class="text-sm text-gray-400 mt-1">Chunks Encoded</div>
      <div class="text-xs text-red-400 mt-0.5">{totalChunksFailed} failed</div>
    </div>
    <div class="bg-gray-900 rounded-xl border border-gray-800 p-4">
      <div class="text-3xl font-bold text-green-400">{allJobs.length}</div>
      <div class="text-sm text-gray-400 mt-1">Total Jobs</div>
    </div>
    <div class="bg-gray-900 rounded-xl border border-gray-800 p-4">
      <div class="text-3xl font-bold text-yellow-400">{(avgTrust * 100).toFixed(0)}%</div>
      <div class="text-sm text-gray-400 mt-1">Avg Trust Score</div>
    </div>
  </div>

  <!-- Tabs -->
  <div class="flex gap-1 bg-gray-900 rounded-lg p-1 w-fit border border-gray-800">
    <button
      on:click={() => activeTab = 'clients'}
      class="px-4 py-2 rounded-md text-sm font-medium transition-colors
        {activeTab === 'clients' ? 'bg-indigo-600 text-white' : 'text-gray-400 hover:text-white'}"
    >
      Clients
    </button>
    <button
      on:click={() => activeTab = 'jobs'}
      class="px-4 py-2 rounded-md text-sm font-medium transition-colors
        {activeTab === 'jobs' ? 'bg-indigo-600 text-white' : 'text-gray-400 hover:text-white'}"
    >
      All Jobs
    </button>
  </div>

  {#if loading}
    <div class="text-center text-gray-500 py-12">Loading…</div>
  {:else if activeTab === 'clients'}
    <!-- Clients table -->
    {#if allClients.length === 0}
      <div class="text-center py-12 text-gray-400">No clients registered yet.</div>
    {:else}
      <div class="bg-gray-900 rounded-xl border border-gray-800 overflow-hidden">
        <table class="w-full text-sm">
          <thead>
            <tr class="text-left text-gray-500 border-b border-gray-800">
              <th class="px-4 py-3">Client ID</th>
              <th class="px-4 py-3">Hostname</th>
              <th class="px-4 py-3">Status</th>
              <th class="px-4 py-3">Trust Score</th>
              <th class="px-4 py-3">Tier</th>
              <th class="px-4 py-3">Chunks</th>
              <th class="px-4 py-3">Last Seen</th>
            </tr>
          </thead>
          <tbody class="divide-y divide-gray-800">
            {#each allClients as client}
              {@const tier = trustTier(client.trust_score)}
              <tr class="hover:bg-gray-800/30 transition-colors">
                <td class="px-4 py-3 font-mono text-xs text-indigo-400">{client.id.slice(0, 12)}…</td>
                <td class="px-4 py-3 text-gray-300">{client.hostname ?? '—'}</td>
                <td class="px-4 py-3">
                  <span class="inline-flex items-center gap-1.5 text-sm">
                    <span class="w-2 h-2 rounded-full {
                      client.status === 'online' ? 'bg-green-400' :
                      client.status === 'unstable' ? 'bg-yellow-400' :
                      client.status === 'banned' ? 'bg-red-400' :
                      'bg-gray-500'
                    }"></span>
                    {client.status}
                  </span>
                </td>
                <td class="px-4 py-3">
                  <div class="flex items-center gap-2">
                    <div class="w-20 bg-gray-700 rounded-full h-2">
                      <div
                        class="h-2 rounded-full {
                          client.trust_score >= 0.7 ? 'bg-green-400' :
                          client.trust_score >= 0.4 ? 'bg-yellow-400' :
                          'bg-red-400'
                        }"
                        style="width: {client.trust_score * 100}%"
                      ></div>
                    </div>
                    <span class="text-xs text-gray-300">{(client.trust_score * 100).toFixed(1)}%</span>
                  </div>
                </td>
                <td class="px-4 py-3 text-xs {tier.color} font-medium">{tier.label}</td>
                <td class="px-4 py-3 text-gray-400">
                  <span class="text-green-400">{client.total_chunks}</span>
                  {#if client.failed_chunks > 0}
                    <span class="text-red-400 ml-1">/ {client.failed_chunks} failed</span>
                  {/if}
                </td>
                <td class="px-4 py-3 text-xs text-gray-500">{formatDate(client.last_seen)}</td>
              </tr>
            {/each}
          </tbody>
        </table>
      </div>
    {/if}
  {:else}
    <!-- All jobs table -->
    {#if allJobs.length === 0}
      <div class="text-center py-12 text-gray-400">No jobs found.</div>
    {:else}
      <div class="bg-gray-900 rounded-xl border border-gray-800 overflow-hidden">
        <table class="w-full text-sm">
          <thead>
            <tr class="text-left text-gray-500 border-b border-gray-800">
              <th class="px-4 py-3">Job ID</th>
              <th class="px-4 py-3">Codec</th>
              <th class="px-4 py-3">Status</th>
              <th class="px-4 py-3">Chunks</th>
              <th class="px-4 py-3">Priority</th>
              <th class="px-4 py-3">Created</th>
            </tr>
          </thead>
          <tbody class="divide-y divide-gray-800">
            {#each allJobs as job}
              <tr class="hover:bg-gray-800/30 transition-colors">
                <td class="px-4 py-3">
                  <a href="/jobs/{job.id}" class="font-mono text-xs text-indigo-400 hover:text-indigo-300">
                    {job.id.slice(0, 12)}…
                  </a>
                </td>
                <td class="px-4 py-3 text-gray-300">{job.codec.toUpperCase()}</td>
                <td class="px-4 py-3">
                  <span class="text-xs px-2 py-0.5 rounded-full {
                    job.status === 'complete' ? 'bg-green-900 text-green-300' :
                    job.status === 'encoding' ? 'bg-blue-900 text-blue-300' :
                    job.status === 'failed' ? 'bg-red-900 text-red-300' :
                    'bg-gray-800 text-gray-300'
                  }">
                    {job.status}
                  </span>
                </td>
                <td class="px-4 py-3 text-gray-400">{job.completed_chunks}/{job.total_chunks}</td>
                <td class="px-4 py-3 text-gray-400">{job.priority}</td>
                <td class="px-4 py-3 text-xs text-gray-500">{formatDate(job.created_at)}</td>
              </tr>
            {/each}
          </tbody>
        </table>
      </div>
    {/if}
  {/if}
</div>
