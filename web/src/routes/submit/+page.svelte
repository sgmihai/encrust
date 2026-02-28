<script lang="ts">
  import { goto } from '$app/navigation';
  import { onMount } from 'svelte';
  import { jobs, type CreateJobRequest } from '$lib/api';
  import { isLoggedIn, toasts } from '$lib/stores';

  let form: CreateJobRequest = {
    source_path: '',
    codec: 'av1',
    encoder_name: 'svt-av1',
    priority: 50,
    resolution: '',
    encoder_params: {},
  };

  let paramsJson = '{}';
  let loading = false;
  let paramsError = '';

  const codecOptions = [
    { value: 'av1', label: 'AV1', encoders: ['svt-av1', 'aom-av1', 'rav1e'] },
    { value: 'h265', label: 'H.265 / HEVC', encoders: ['libx265', 'nvenc_hevc'] },
    { value: 'h264', label: 'H.264 / AVC', encoders: ['libx264', 'nvenc_h264'] },
    { value: 'vp9', label: 'VP9', encoders: ['libvpx-vp9'] },
  ];

  $: selectedCodec = codecOptions.find(c => c.value === form.codec) ?? codecOptions[0];

  onMount(() => {
    if (!$isLoggedIn) goto('/login');
  });

  function validateParams() {
    try {
      form.encoder_params = JSON.parse(paramsJson);
      paramsError = '';
      return true;
    } catch {
      paramsError = 'Invalid JSON';
      return false;
    }
  }

  async function handleSubmit() {
    if (!form.source_path.trim()) {
      toasts.error('Source path is required');
      return;
    }
    if (!validateParams()) return;

    loading = true;
    try {
      const req: CreateJobRequest = {
        ...form,
        resolution: form.resolution?.trim() || undefined,
      };
      const job = await jobs.create(req);
      toasts.success('Job submitted successfully!');
      goto(`/jobs/${job.id}`);
    } catch (e: any) {
      toasts.error(e.message ?? 'Failed to submit job');
    } finally {
      loading = false;
    }
  }

  const presets = [
    {
      name: 'AV1 High Quality',
      codec: 'av1',
      encoder_name: 'svt-av1',
      params: { preset: 6, crf: 28, film_grain: 8 },
    },
    {
      name: 'AV1 Fast',
      codec: 'av1',
      encoder_name: 'svt-av1',
      params: { preset: 10, crf: 32 },
    },
    {
      name: 'H.265 Balanced',
      codec: 'h265',
      encoder_name: 'libx265',
      params: { preset: 'medium', crf: 23 },
    },
    {
      name: 'H.264 Compatible',
      codec: 'h264',
      encoder_name: 'libx264',
      params: { preset: 'medium', crf: 20 },
    },
  ];

  function applyPreset(preset: typeof presets[0]) {
    form.codec = preset.codec;
    form.encoder_name = preset.encoder_name;
    paramsJson = JSON.stringify(preset.params, null, 2);
  }
</script>

<div class="p-6 max-w-2xl">
  <div class="flex items-center gap-4 mb-6">
    <a href="/jobs" class="text-gray-400 hover:text-white transition-colors">← Jobs</a>
    <h1 class="text-2xl font-bold text-white">Submit Encoding Job</h1>
  </div>

  <!-- Presets -->
  <div class="mb-6">
    <p class="text-sm text-gray-400 mb-3">Quick presets:</p>
    <div class="flex flex-wrap gap-2">
      {#each presets as preset}
        <button
          on:click={() => applyPreset(preset)}
          class="text-xs bg-gray-800 hover:bg-gray-700 border border-gray-700 text-gray-300 px-3 py-1.5 rounded-lg transition-colors"
        >
          {preset.name}
        </button>
      {/each}
    </div>
  </div>

  <form on:submit|preventDefault={handleSubmit} class="space-y-5">
    <!-- Source path -->
    <div>
      <label class="block text-sm font-medium text-gray-300 mb-2">
        Source File Path <span class="text-red-400">*</span>
      </label>
      <input
        type="text"
        bind:value={form.source_path}
        placeholder="/data/videos/input.mkv"
        class="w-full bg-gray-800 border border-gray-700 rounded-lg px-4 py-3 text-white
               placeholder-gray-500 focus:outline-none focus:ring-2 focus:ring-indigo-500 focus:border-transparent"
      />
      <p class="text-xs text-gray-500 mt-1">Absolute path on the server filesystem.</p>
    </div>

    <!-- Codec + Encoder -->
    <div class="grid grid-cols-2 gap-4">
      <div>
        <label class="block text-sm font-medium text-gray-300 mb-2">Codec</label>
        <select
          bind:value={form.codec}
          on:change={() => { form.encoder_name = selectedCodec.encoders[0]; }}
          class="w-full bg-gray-800 border border-gray-700 rounded-lg px-4 py-3 text-white
                 focus:outline-none focus:ring-2 focus:ring-indigo-500"
        >
          {#each codecOptions as opt}
            <option value={opt.value}>{opt.label}</option>
          {/each}
        </select>
      </div>
      <div>
        <label class="block text-sm font-medium text-gray-300 mb-2">Encoder</label>
        <select
          bind:value={form.encoder_name}
          class="w-full bg-gray-800 border border-gray-700 rounded-lg px-4 py-3 text-white
                 focus:outline-none focus:ring-2 focus:ring-indigo-500"
        >
          {#each selectedCodec.encoders as enc}
            <option value={enc}>{enc}</option>
          {/each}
        </select>
      </div>
    </div>

    <!-- Resolution + Priority -->
    <div class="grid grid-cols-2 gap-4">
      <div>
        <label class="block text-sm font-medium text-gray-300 mb-2">
          Resolution <span class="text-gray-500">(optional)</span>
        </label>
        <input
          type="text"
          bind:value={form.resolution}
          placeholder="1920x1080"
          class="w-full bg-gray-800 border border-gray-700 rounded-lg px-4 py-3 text-white
                 placeholder-gray-500 focus:outline-none focus:ring-2 focus:ring-indigo-500"
        />
        <p class="text-xs text-gray-500 mt-1">Leave blank to keep source resolution.</p>
      </div>
      <div>
        <label class="block text-sm font-medium text-gray-300 mb-2">
          Priority <span class="text-gray-500">(0–100)</span>
        </label>
        <input
          type="number"
          bind:value={form.priority}
          min="0"
          max="100"
          class="w-full bg-gray-800 border border-gray-700 rounded-lg px-4 py-3 text-white
                 focus:outline-none focus:ring-2 focus:ring-indigo-500"
        />
      </div>
    </div>

    <!-- Encoder params -->
    <div>
      <label class="block text-sm font-medium text-gray-300 mb-2">
        Encoder Parameters <span class="text-gray-500">(JSON)</span>
      </label>
      <textarea
        bind:value={paramsJson}
        on:blur={validateParams}
        rows="5"
        class="w-full bg-gray-800 border {paramsError ? 'border-red-500' : 'border-gray-700'} rounded-lg px-4 py-3 text-white font-mono text-sm
               placeholder-gray-500 focus:outline-none focus:ring-2 focus:ring-indigo-500 resize-none"
      ></textarea>
      {#if paramsError}
        <p class="text-xs text-red-400 mt-1">{paramsError}</p>
      {:else}
        <p class="text-xs text-gray-500 mt-1">
          Encoder-specific parameters. Example: <code class="text-indigo-400">{"{ \"crf\": 28, \"preset\": 6 }"}</code>
        </p>
      {/if}
    </div>

    <!-- Submit -->
    <div class="flex items-center gap-4 pt-2">
      <button
        type="submit"
        disabled={loading}
        class="bg-indigo-600 hover:bg-indigo-500 disabled:opacity-50 disabled:cursor-not-allowed
               text-white font-semibold px-8 py-3 rounded-lg transition-colors"
      >
        {loading ? 'Submitting…' : '🚀 Submit Job'}
      </button>
      <a href="/jobs" class="text-gray-400 hover:text-white transition-colors text-sm">
        Cancel
      </a>
    </div>
  </form>
</div>
