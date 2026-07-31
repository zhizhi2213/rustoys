<script lang="ts">
  import { invoke } from "@tauri-apps/api/core";
  import { onMount } from "svelte";

  interface Settings {
    background_resident: boolean;
    hide_dock_when_closed: boolean;
  }

  let settings = $state<Settings>({ background_resident: true, hide_dock_when_closed: true });
  let open = $state(false);

  onMount(async () => {
    try {
      settings = await invoke<Settings>("get_settings");
    } catch {
      // keep defaults if backend is unavailable
    }
  });

  async function update() {
    await invoke("set_settings", { settings: $state.snapshot(settings) });
  }
</script>

<div class="settings">
  <button class="gear" onclick={() => (open = !open)}>设置</button>
  {#if open}
    <div class="panel">
      <label>
        <input type="checkbox" bind:checked={settings.background_resident} onchange={update} />
        关闭窗口后保持后台驻留
      </label>
      <label>
        <input type="checkbox" bind:checked={settings.hide_dock_when_closed} onchange={update} />
        驻留时隐藏 Dock 图标
      </label>
    </div>
  {/if}
</div>

<style>
  .settings {
    margin-top: auto;
    padding-top: 8px;
    border-top: 1px solid var(--border);
  }
  .gear {
    width: 100%;
    text-align: left;
    padding: 6px 8px;
    border: none;
    border-radius: 6px;
    background: transparent;
    font-size: 13px;
    cursor: pointer;
  }
  .gear:hover {
    background: var(--hover-bg);
  }
  .panel {
    display: flex;
    flex-direction: column;
    gap: 8px;
    padding: 8px;
    font-size: 12px;
  }
  label {
    display: flex;
    align-items: center;
    gap: 6px;
  }
</style>
