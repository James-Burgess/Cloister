<!--
  @component
  The sidebar: services (drag to reorder), the add button, and the rail action
  stack (downloads, notifications, focus, veil, presenting, lock, settings).
  During a focus session an ember line fills the rail's edge from the bottom.
-->
<script lang="ts">
  import { reorderable } from '$lib/actions/reorderable';
  import Icon from '$lib/components/common/Icon.svelte';
  import { app } from '$lib/stores/app.svelte';
  import { updates } from '$lib/stores/updates.svelte';
  import { IS_MAC, SHORTCUT_LABELS } from '$lib/utils/shortcuts';

  import RailTile from './RailTile.svelte';

  const focusProgress = $derived.by(() => {
    const focus = app.snapshot.focus;
    if (!focus) return 0;
    const total = focus.endsAtMs - focus.startedAtMs;
    return total > 0 ? Math.min(1, Math.max(0, 1 - app.focusRemainingMs / total)) : 0;
  });

  const focusLabel = $derived(
    `${app.snapshot.focus ? 'End focus session' : 'Start focus session'} (${SHORTCUT_LABELS.focus})`,
  );
  const veilLabel = $derived(
    `${app.snapshot.veil ? 'Turn off Veil' : 'Turn on Veil'} (${SHORTCUT_LABELS.veil})`,
  );
  const updateAvailable = $derived(IS_MAC && updates.status.kind === 'available');
  const settingsLabel = $derived(
    `Settings (${SHORTCUT_LABELS.settings})${updateAvailable ? ', update available' : ''}`,
  );
  const presenting = $derived(app.snapshot.presenting !== null);
  const presentingHeld = $derived(app.snapshot.presenting?.held ?? 0);
  const presentingLabel = $derived(
    `${presenting ? 'Stop presenting' : 'Presenting: hide from screen share'} (${SHORTCUT_LABELS.present})`,
  );
</script>

<nav class="rail" aria-label="Services and actions">
  <span class="focus-line" style:transform="scaleY({focusProgress})" aria-hidden="true"></span>

  {#if IS_MAC}
    <div class="rail-top" data-tauri-drag-region aria-hidden="true"></div>
  {/if}

  <div class="services">
    <div class="tiles" use:reorderable={{ onreorder: (id, toIndex) => app.moveService(id, toIndex) }}>
      {#each app.visibleServices as service, index (service.id)}
        <RailTile
          {service}
          position={index + 1}
          active={service.id === app.snapshot.active}
          veil={app.snapshot.veil}
          onselect={() => app.activate(service.id)}
          onmove={(delta) => app.moveService(service.id, index + delta)}
          onmenu={() => app.openServiceMenu(service)}
        />
      {/each}
    </div>

    <button
      type="button"
      class="add"
      aria-label="Add a service"
      title="Add a service"
      onclick={() => app.openDialog('add-service')}
    >
      <Icon name="plus" size={16} strokeWidth={2} />
    </button>
  </div>

  <div class="actions">
    {#if IS_MAC && app.snapshot.downloads.length > 0}
      <button
        type="button"
        class="action"
        aria-label={app.hasUnseenDownloads ? 'Downloads, new items' : 'Downloads'}
        title="Downloads"
        onclick={() => app.openDownloads()}
      >
        <Icon name="download" size={20} />
        {#if app.hasUnseenDownloads}<span class="dot" aria-hidden="true"></span>{/if}
      </button>
    {/if}
    <button
      type="button"
      class="action"
      aria-label={app.hasUnseenHistory ? 'Recent notifications, new items' : 'Recent notifications'}
      title="Recent notifications"
      onclick={() => app.openNotifications()}
    >
      <Icon name="bell" size={20} />
      {#if app.hasUnseenHistory}<span class="dot" aria-hidden="true"></span>{/if}
    </button>
    <button
      type="button"
      class="action"
      class:is-on={app.snapshot.focus}
      aria-pressed={app.snapshot.focus !== null}
      aria-label={focusLabel}
      title={focusLabel}
      onclick={() => app.toggleFocus()}
    >
      <Icon name="focus" size={20} />
    </button>
    <button
      type="button"
      class="action"
      class:is-veiled={app.snapshot.veil}
      aria-pressed={app.snapshot.veil}
      aria-label={veilLabel}
      title={veilLabel}
      onclick={() => app.toggleVeil()}
    >
      <Icon name={app.snapshot.veil ? 'eye-off' : 'eye'} size={20} />
    </button>
    {#if IS_MAC}
      <button
        type="button"
        class="action"
        class:is-on={presenting}
        aria-pressed={presenting}
        aria-label={presentingLabel}
        title={presentingLabel}
        onclick={() => app.togglePresenting()}
      >
        <Icon name="screen" size={20} />
        {#if presentingHeld > 0}<span class="held mono">{presentingHeld}</span>{/if}
      </button>
    {/if}
    {#if IS_MAC && app.snapshot.hasPin}
      <button
        type="button"
        class="action"
        aria-label="Lock Cloister"
        title="Lock ({SHORTCUT_LABELS.lock})"
        onclick={() => app.lock()}
      >
        <Icon name="lock" size={20} />
      </button>
    {/if}
    <button
      type="button"
      class="action"
      aria-label={settingsLabel}
      title={settingsLabel}
      onclick={() => app.openDialog('settings')}
    >
      <Icon name="sliders" size={20} />
      {#if updateAvailable}<span class="dot" aria-hidden="true"></span>{/if}
    </button>
  </div>
</nav>

<style>
  .rail {
    position: relative;
    display: flex;
    flex-direction: column;
    width: var(--rail-width);
    flex: none;
    border-right: 1px solid var(--line-subtle);
    background: var(--bg-rail);
  }

  .focus-line {
    position: absolute;
    top: 0;
    right: -1px;
    bottom: 0;
    width: 2px;
    background: var(--accent);
    transform-origin: bottom;
    transition: transform 1s linear;
  }

  .rail-top {
    flex: none;
    height: 40px;
  }

  .services {
    flex: 1;
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 10px;
    padding: 14px 0;
    overflow-y: auto;
    scrollbar-width: none;
  }

  .tiles {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 10px;
  }

  .add {
    display: flex;
    flex: none;
    align-items: center;
    justify-content: center;
    width: 44px;
    height: 44px;
    border: 1px dashed var(--line-strong);
    border-radius: var(--radius-tile);
    background: transparent;
    color: var(--text-faint);
    transition: color var(--duration-fast) var(--ease-out);
  }

  .add:hover {
    color: var(--text);
  }

  .actions {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 4px;
    padding: 10px 0 14px;
  }

  .action {
    position: relative;
    display: flex;
    align-items: center;
    justify-content: center;
    width: 44px;
    height: 44px;
    border: none;
    border-radius: var(--radius-lg);
    background: transparent;
    color: var(--text-muted);
    transition: background-color var(--duration-fast) var(--ease-out);
  }

  .dot {
    position: absolute;
    top: 10px;
    right: 10px;
    width: 6px;
    height: 6px;
    border-radius: 50%;
    background: var(--accent);
  }

  .held {
    position: absolute;
    top: 4px;
    right: 4px;
    min-width: 14px;
    height: 14px;
    padding: 0 3px;
    border-radius: 7px;
    background: var(--accent);
    color: var(--accent-ink);
    font-size: 9px;
    line-height: 14px;
    text-align: center;
  }

  .action:hover {
    background: var(--bg-hover);
  }

  .action.is-on {
    color: var(--accent);
  }

  .action.is-veiled {
    background: var(--bg-hover);
    color: var(--text);
  }
</style>
