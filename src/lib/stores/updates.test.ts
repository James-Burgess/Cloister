import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';

const mocks = vi.hoisted(() => ({
  findUpdate: vi.fn(),
  installUpdate: vi.fn(),
}));

vi.mock('$lib/api/updater', () => ({
  findUpdate: mocks.findUpdate,
  installUpdate: mocks.installUpdate,
}));

async function loadStore() {
  vi.resetModules();
  return (await import('./updates.svelte')).updates;
}

describe('updates store', () => {
  beforeEach(() => {
    vi.useFakeTimers();
    mocks.findUpdate.mockReset();
    mocks.installUpdate.mockReset();
    mocks.findUpdate.mockResolvedValue(null);
  });

  afterEach(() => {
    vi.useRealTimers();
  });

  it('does not check when automatic checks are off', async () => {
    const updates = await loadStore();
    updates.setAutomatic(false);

    await vi.advanceTimersByTimeAsync(24 * 60 * 60 * 1000);

    expect(mocks.findUpdate).not.toHaveBeenCalled();
  });

  it('checks shortly after start when automatic checks are on', async () => {
    const updates = await loadStore();
    updates.setAutomatic(true);

    await vi.advanceTimersByTimeAsync(20_000);

    expect(mocks.findUpdate).toHaveBeenCalledTimes(1);
  });

  it('clears scheduled checks when turned off', async () => {
    const updates = await loadStore();
    updates.setAutomatic(true);
    updates.setAutomatic(false);

    await vi.advanceTimersByTimeAsync(24 * 60 * 60 * 1000);

    expect(mocks.findUpdate).not.toHaveBeenCalled();
  });

  it('still checks manually when automatic checks are off', async () => {
    const updates = await loadStore();
    updates.setAutomatic(false);

    await updates.check();

    expect(mocks.findUpdate).toHaveBeenCalledTimes(1);
    expect(updates.status).toEqual({ kind: 'current', checkedAt: expect.any(Number) });
  });
});
