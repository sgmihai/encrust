<script lang="ts">
  import { goto } from '$app/navigation';
  import { auth, toasts } from '$lib/stores';
  import { jobs } from '$lib/api';

  let apiKey = '';
  let loading = false;

  async function handleLogin() {
    if (!apiKey.trim()) {
      toasts.error('Please enter your API key');
      return;
    }
    loading = true;
    try {
      // Validate by making a test request
      auth.login(apiKey.trim());
      await jobs.list({ limit: 1 });
      toasts.success('Signed in successfully');
      goto('/dashboard');
    } catch (e) {
      auth.logout();
      toasts.error('Invalid API key — please try again');
    } finally {
      loading = false;
    }
  }
</script>

<div class="min-h-screen flex items-center justify-center bg-gray-950 px-4">
  <div class="w-full max-w-md">
    <!-- Logo -->
    <div class="text-center mb-8">
      <div class="text-5xl mb-3">🎞</div>
      <h1 class="text-3xl font-bold text-white">Encrust</h1>
      <p class="text-gray-400 mt-2">Distributed Video Encoding Platform</p>
    </div>

    <!-- Card -->
    <div class="bg-gray-900 rounded-2xl border border-gray-800 p-8 shadow-2xl">
      <h2 class="text-xl font-semibold text-white mb-6">Sign in</h2>

      <form on:submit|preventDefault={handleLogin} class="space-y-5">
        <div>
          <label for="apikey" class="block text-sm font-medium text-gray-300 mb-2">
            API Key
          </label>
          <input
            id="apikey"
            type="password"
            bind:value={apiKey}
            placeholder="ak_…"
            autocomplete="current-password"
            class="w-full bg-gray-800 border border-gray-700 rounded-lg px-4 py-3 text-white
                   placeholder-gray-500 focus:outline-none focus:ring-2 focus:ring-indigo-500
                   focus:border-transparent transition"
          />
          <p class="text-xs text-gray-500 mt-2">
            Your API key is provided by the server administrator.
          </p>
        </div>

        <button
          type="submit"
          disabled={loading}
          class="w-full bg-indigo-600 hover:bg-indigo-500 disabled:opacity-50 disabled:cursor-not-allowed
                 text-white font-semibold py-3 px-4 rounded-lg transition-colors"
        >
          {loading ? 'Signing in…' : 'Sign in'}
        </button>
      </form>
    </div>

    <p class="text-center text-gray-600 text-sm mt-6">
      Encrust v0.1.0 — Distributed Video Encoding
    </p>
  </div>
</div>
