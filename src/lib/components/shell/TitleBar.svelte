<!--
  @component
  The custom title bar: brand, active service, status and window controls.
  Empty areas are draggable (`data-tauri-drag-region`).
-->
<script lang="ts">
  import FocusPill from '$lib/components/focus/FocusPill.svelte';
  import UpdatePill from './UpdatePill.svelte';
  import PresentingPill from './PresentingPill.svelte';
  import DownloadPill from '$lib/components/downloads/DownloadPill.svelte';
  import Icon from '$lib/components/common/Icon.svelte';
  import { app } from '$lib/stores/app.svelte';
  import { IS_MAC, SHORTCUT_LABELS } from '$lib/utils/shortcuts';

  import WindowControls from './WindowControls.svelte';
</script>

<header class="titlebar" class:mac={IS_MAC} data-tauri-drag-region>
  <div class="start" data-tauri-drag-region>
    <span class="brand" data-tauri-drag-region>cloister</span>
    {#if app.activeService}
      <span class="divider" aria-hidden="true"></span>
      <span class="active truncate" data-tauri-drag-region>{app.activeService.name}</span>
    {/if}
  </div>

  <div class="end" data-tauri-drag-region>
    {#if app.snapshot.veil}
      <span class="veil-pill"><Icon name="eye-off" size={12} strokeWidth={2} />Veil</span>
    {/if}
    <UpdatePill />
    <PresentingPill />
    <FocusPill />
    <DownloadPill />
    {#if app.snapshot.hasPin}
      <button
        type="button"
        class="icon-btn"
        aria-label="Lock Cloister"
        title="Lock ({SHORTCUT_LABELS.lock})"
        onclick={() => app.lock()}
      >
        <Icon name="lock" size={16} />
      </button>
    {/if}
    <WindowControls />
  </div>
</header>

<style>
  .titlebar {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-3);
    height: var(--titlebar-height);
    padding-left: var(--space-4);
    border-bottom: 1px solid var(--line-subtle);
    background: var(--bg-chrome);
  }

  .titlebar.mac .start {
    padding-left: 64px;
  }

  .start,
  .end {
    display: flex;
    align-items: center;
    gap: var(--space-2);
    height: 100%;
    min-width: 0;
  }

  .start {
    flex: 1;
  }

  .end {
    flex: none;
    justify-content: flex-end;
  }

  .brand {
    font-size: var(--text-md);
    font-weight: 600;
  }

  .divider {
    width: 1px;
    height: 14px;
    margin: 0 var(--space-1);
    background: var(--line);
  }

  .active {
    font-size: 13px;
    color: var(--text-muted);
  }

  .veil-pill {
    display: flex;
    align-items: center;
    gap: 6px;
    height: 24px;
    padding: 0 10px;
    border-radius: 999px;
    background: var(--bg-hover);
    color: var(--veil-text);
    font-size: var(--text-xs);
    font-weight: 500;
  }
</style>
