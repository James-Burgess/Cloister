<!--
  @component
  The custom title bar for Windows and Linux: status and window controls.
  macOS uses native traffic lights and no title bar.
  Empty areas are draggable (`data-tauri-drag-region`).
-->
<script lang="ts">
  import FocusPill from '$lib/components/focus/FocusPill.svelte';
  import UpdatePill from './UpdatePill.svelte';
  import PresentingPill from './PresentingPill.svelte';
  import DownloadPill from '$lib/components/downloads/DownloadPill.svelte';
  import Icon from '$lib/components/common/Icon.svelte';
  import { app } from '$lib/stores/app.svelte';
  import { SHORTCUT_LABELS } from '$lib/utils/shortcuts';

  import WindowControls from './WindowControls.svelte';
</script>

<header class="titlebar" data-tauri-drag-region>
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
    justify-content: flex-end;
    height: var(--titlebar-height);
    padding-left: var(--space-4);
    border-bottom: 1px solid var(--line-subtle);
    background: var(--bg-chrome);
  }

  .end {
    display: flex;
    align-items: center;
    justify-content: flex-end;
    gap: var(--space-2);
    height: 100%;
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
