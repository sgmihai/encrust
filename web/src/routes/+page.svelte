<script lang="ts">
  import { goto } from '$app/navigation';
  import { isLoggedIn } from '$lib/stores';
  import { onMount } from 'svelte';

  onMount(() => {
    if ($isLoggedIn) {
      goto('/dashboard');
    } else {
      goto('/login');
    }
  });
</script>

<div class="flex items-center justify-center min-h-screen">
  <div class="text-gray-500">Redirecting…</div>
</div>
