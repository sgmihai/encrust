import { writable, derived } from 'svelte/store';
import { getApiKey, setApiKey as _setApiKey, clearApiKey as _clearApiKey } from './api';

// ── Auth store ─────────────────────────────────────────────────────────────────

function createAuthStore() {
  const { subscribe, set } = writable<string | null>(
    typeof localStorage !== 'undefined' ? getApiKey() : null
  );

  return {
    subscribe,
    login(apiKey: string) {
      _setApiKey(apiKey);
      set(apiKey);
    },
    logout() {
      _clearApiKey();
      set(null);
    },
  };
}

export const auth = createAuthStore();
export const isLoggedIn = derived(auth, ($auth) => !!$auth);

// ── Toast notifications ────────────────────────────────────────────────────────

export type ToastType = 'success' | 'error' | 'info';

export interface Toast {
  id: number;
  type: ToastType;
  message: string;
}

let toastId = 0;

function createToastStore() {
  const { subscribe, update } = writable<Toast[]>([]);

  function add(type: ToastType, message: string, duration = 4000) {
    const id = ++toastId;
    update((toasts) => [...toasts, { id, type, message }]);
    setTimeout(() => {
      update((toasts) => toasts.filter((t) => t.id !== id));
    }, duration);
  }

  return {
    subscribe,
    success: (msg: string) => add('success', msg),
    error: (msg: string) => add('error', msg, 6000),
    info: (msg: string) => add('info', msg),
  };
}

export const toasts = createToastStore();
