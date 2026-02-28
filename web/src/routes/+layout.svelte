<script lang="ts">
  import '../app.css';
  import { page } from '$app/stores';
  import { goto } from '$app/navigation';
  import { auth, isLoggedIn, toasts } from '$lib/stores';

  function logout() {
    auth.logout();
    goto('/login');
  }

  const navLinks = [
    { href: '/dashboard', label: 'Dashboard', icon: '⚡' },
    { href: '/jobs', label: 'Jobs', icon: '🎬' },
    { href: '/submit', label: 'Submit Job', icon: '➕' },
    { href: '/admin', label: 'Admin', icon: '🛠' },
  ];
</script>

<!-- Toast container -->
<div class="fixed top-4 right-4 z-50 flex flex-col gap-2 pointer-events-none">
  {#each $toasts as toast (toast.id)}
    <div
      class="pointer-events-auto px-4 py-3 rounded-lg shadow-lg text-sm font-medium max-w-sm
        {toast.type === 'success' ? 'bg-green-800 text-green-100' :
         toast.type === 'error' ? 'bg-red-800 text-red-100' :
         'bg-blue-800 text-blue-100'}"
    >
      {toast.message}
    </div>
  {/each}
</div>

{#if $isLoggedIn}
  <div class="min-h-screen flex">
    <!-- Sidebar -->
    <aside class="w-56 bg-gray-900 border-r border-gray-800 flex flex-col">
      <div class="p-4 border-b border-gray-800">
        <div class="flex items-center gap-2">
          <span class="text-2xl">🎞</span>
          <span class="font-bold text-indigo-400 text-lg">Encrust</span>
        </div>
        <p class="text-xs text-gray-500 mt-1">Distributed Video Encoding</p>
      </div>

      <nav class="flex-1 p-3 space-y-1">
        {#each navLinks as link}
          <a
            href={link.href}
            class="flex items-center gap-3 px-3 py-2 rounded-lg text-sm transition-colors
              {$page.url.pathname.startsWith(link.href)
                ? 'bg-indigo-600 text-white'
                : 'text-gray-400 hover:bg-gray-800 hover:text-white'}"
          >
            <span>{link.icon}</span>
            <span>{link.label}</span>
          </a>
        {/each}
      </nav>

      <div class="p-3 border-t border-gray-800">
        <button
          on:click={logout}
          class="w-full flex items-center gap-3 px-3 py-2 rounded-lg text-sm text-gray-400 hover:bg-gray-800 hover:text-white transition-colors"
        >
          <span>🚪</span>
          <span>Sign out</span>
        </button>
      </div>
    </aside>

    <!-- Main content -->
    <main class="flex-1 overflow-auto">
      <slot />
    </main>
  </div>
{:else}
  <slot />
{/if}
