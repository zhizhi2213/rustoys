<script lang="ts">
  import { onMount } from "svelte";
  import Sidebar from "./lib/components/Sidebar.svelte";
  import ToolPage from "./lib/components/ToolPage.svelte";
  import CommandPalette from "./lib/components/CommandPalette.svelte";
  import { appState, loadTools } from "./lib/state.svelte";

  onMount(loadTools);

  const selectedTool = $derived(appState.tools.find((t) => t.id === appState.selectedToolId));

  function onWindowKeydown(e: KeyboardEvent) {
    if (e.metaKey && e.key.toLowerCase() === "k") {
      e.preventDefault();
      appState.paletteOpen = !appState.paletteOpen;
    } else if (e.key === "Escape") {
      appState.paletteOpen = false;
    }
  }
</script>

<svelte:window onkeydown={onWindowKeydown} />

<div class="layout">
  <Sidebar />
  <section class="content">
    {#if selectedTool}
      {#key selectedTool.id}
        <ToolPage tool={selectedTool} />
      {/key}
    {/if}
  </section>
</div>

{#if appState.paletteOpen}
  <CommandPalette />
{/if}

<style>
  .layout {
    display: flex;
    height: 100vh;
  }
  .content {
    flex: 1;
    padding: 16px;
    overflow: hidden;
    display: flex;
    flex-direction: column;
  }
</style>
